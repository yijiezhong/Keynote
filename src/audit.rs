//! Structural audit and presenter-note checks.
use std::collections::HashMap;

use crate::{iwa, write};

pub fn audit(path: &str, json: bool, strict: bool, md: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let mut segments = 0usize;
    let mut objects = 0usize;
    let mut idents: HashMap<u64, usize> = HashMap::new();
    for d in &docs {
        for seg in &d.segs {
            segments += 1;
            objects += seg.objs.len();
            if let Some(id) = iwa::ident_of(seg) {
                *idents.entry(id).or_insert(0) += 1;
            }
        }
    }
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);

    // 内容体检：空标题 / 空正文 / 缺备注
    let mut empty_title = 0usize;
    let mut empty_body = 0usize;
    let mut no_note = 0usize;
    for sa in &slides {
        let (t, b) = write::title_body_storage_ids(&map, sa);
        let text_of = |sid: Option<u64>| -> String {
            let Some(sid) = sid else { return String::new() };
            let Some((_, raw)) = map.get(&sid) else { return String::new() };
            <crate::tswp::StorageArchive as prost::Message>::decode(raw.as_slice())
                .map(|s| s.text.join(""))
                .unwrap_or_default()
        };
        if text_of(t).trim().is_empty() { empty_title += 1 }
        if text_of(b).trim().is_empty() { empty_body += 1 }
        if write::note_text(&map, sa).unwrap_or_default().trim().is_empty() { no_note += 1 }
    }
    // 无障碍体检：图片是否有 alt-text（2026-12-07 新增，配合 `kn images` 的 alt 展示）
    let mut images_total = 0usize;
    let mut images_no_alt: Vec<u64> = Vec::new();
    for (id, (t, _b)) in &map {
        if crate::schema::type_name(*t) != Some("TSD.ImageArchive") { continue }
        images_total += 1;
        let alt = crate::reflect::decode_ident(&map, *id).ok().and_then(|(_n, msg)| {
            for path in ["super.super.accessibility_description", "super.accessibility_description", "accessibility_description"] {
                if let Ok(v) = crate::reflect::get_path(&msg, path) {
                    if let Some(t) = v.as_str() { if !t.trim().is_empty() { return Some(t.to_string()) } }
                }
            }
            None
        });
        if alt.is_none() { images_no_alt.push(*id) }
    }
    // 分辨率体检（2026-12-08）：图片被放大超过 1.5 倍时，投影到 1920x1080 会明显模糊。
    let mut images_upscaled: Vec<(u64, f32)> = Vec::new();
    for (id, (t, b)) in &map {
        if crate::schema::type_name(*t) != Some("TSD.ImageArchive") { continue }
        let Ok(m) = <crate::tsd::ImageArchive as prost::Message>::decode(b.as_slice()) else { continue };
        let (Some(nat), Some(geo)) = (m.natural_size.as_ref(), m.super_.geometry.as_ref()) else { continue };
        let Some(sz) = geo.size.as_ref() else { continue };
        if nat.width <= 0.0 || nat.height <= 0.0 || sz.width <= 0.0 || sz.height <= 0.0 { continue }
        let ratio = (sz.width / nat.width).max(sz.height / nat.height);
        if ratio > 1.5 { images_upscaled.push((*id, ratio)) }
    }
    images_upscaled.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    // 图片复用统计（2026-12-08）：同一个 data 被多张图引用 = 同一张图在文档里出现多次。
    // 不是问题（Keynote 已去重存储），但对「这张图用了多少次」有用。
    let mut data_use: std::collections::BTreeMap<u64, usize> = std::collections::BTreeMap::new();
    for (id, (t, b)) in &map {
        if crate::schema::type_name(*t) != Some("TSD.ImageArchive") { continue }
        let Ok(m) = <crate::tsd::ImageArchive as prost::Message>::decode(b.as_slice()) else { continue };
        if let Some(d) = m.data.as_ref() { *data_use.entry(d.identifier).or_insert(0) += 1 }
        let _ = id;
    }
    let reused_images: Vec<(u64, usize)> = data_use.into_iter().filter(|(_, n)| *n > 1).collect();
    // 排版体检：正文超长的页（2026-12-07 新增；演讲时正文超过 ~120 字通常说明该拆页）
    // 内容体检补充：重复标题（2026-12-07；同一标题多次出现，多半是复制页没改标题）
    let mut dup_titles: Vec<(String, Vec<usize>)> = Vec::new();
    {
        let mut by_text: std::collections::BTreeMap<String, Vec<usize>> = std::collections::BTreeMap::new();
        for (i, sa) in slides.iter().enumerate() {
            let (t, _) = write::title_body_storage_ids(&map, sa);
            let Some(sid) = t else { continue };
            let Some((_, raw)) = map.get(&sid) else { continue };
            if let Ok(st) = <crate::tswp::StorageArchive as prost::Message>::decode(raw.as_slice()) {
                let text = st.text.join("").trim().to_string();
                if !text.is_empty() { by_text.entry(text).or_default().push(i + 1) }
            }
        }
        for (t, pgs) in by_text { if pgs.len() > 1 { dup_titles.push((t, pgs)) } }
    }
    let mut long_body_pages: Vec<(usize, usize)> = Vec::new();
    for (i, sa) in slides.iter().enumerate() {
        let (_, b) = write::title_body_storage_ids(&map, sa);
        let Some(sid) = b else { continue };
        let Some((_, raw)) = map.get(&sid) else { continue };
        if let Ok(st) = <crate::tswp::StorageArchive as prost::Message>::decode(raw.as_slice()) {
            let n = st.text.join("").chars().count();
            if n > 200 { long_body_pages.push((i + 1, n)) }
        }
    }
    // 媒体体检（2026-12-08）：影片是否设了海报帧（posterTime）、是否有音量/循环等基本配置
    let mut movie_total = 0usize;
    let mut movies_no_poster: Vec<u64> = Vec::new();
    for (id, (t, b)) in &map {
        if crate::schema::type_name(*t) != Some("TSD.MovieArchive") { continue }
        movie_total += 1;
        #[allow(deprecated)]
        let has_poster = <crate::tsd::MovieArchive as prost::Message>::decode(b.as_slice())
            .ok()
            .and_then(|m| m.poster_time)
            .map(|p| p > 0.0)
            .unwrap_or(false);
        if !has_poster { movies_no_poster.push(*id) }
    }
    // 媒体体检补充（2026-12-08）：时长为 0 的媒体——通常是空占位/误插入，
    // 播放时什么都不会发生。`endTime` 为 0 或等于 `startTime` 都算。
    let mut movies_zero_duration: Vec<u64> = Vec::new();
    for (id, (t, b)) in &map {
        if crate::schema::type_name(*t) != Some("TSD.MovieArchive") { continue }
        let Ok(m) = <crate::tsd::MovieArchive as prost::Message>::decode(b.as_slice()) else { continue };
        let st = m.start_time.unwrap_or(0.0);
        let et = m.end_time.unwrap_or(0.0);
        if et <= 0.0 || (et - st).abs() < 0.01 { movies_zero_duration.push(*id) }
    }
    let dups: Vec<u64> = idents.iter().filter(|(_, c)| **c > 1).map(|(id, _)| *id).collect();
    // 2026-12-08：--md 输出可直接贴进交付文档的体检报告
    if md {
        // 2026-12-08：报告头带文件名与生成时间，贴给别人时能看出来源
        let fname = std::path::Path::new(path)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        println!("# 文档体检报告\n");
        println!("- 文件：`{fname}`");
        println!("- 统计：{} 页 / {} 个对象\n", slides.len(), objects);
        println!("| 类别 | 数量 | 说明 |");
        println!("|---|---|---|");
        println!("| 结构问题 | {} | 重复 identifier |", dups.len());
        println!("| 空标题 | {} | |", empty_title);
        println!("| 空正文 | {} | |", empty_body);
        println!("| 重复标题 | {} | 复制页忘改标题 |", dup_titles.len());
        println!("| 正文超长 | {} | >200 字，演讲看不清 |", long_body_pages.len());
        println!("| 缺 alt-text | {} | 无障碍 |", images_no_alt.len());
        println!("| 海报帧缺失 | {} | 视频封面可能是黑屏 |", movies_no_poster.len());
        println!("| 媒体 0 时长 | {} | 空占位（模板自带属正常） |", movies_zero_duration.len());
        println!("| 图片放大 | {} | >1.5 倍投影会糊 |", images_upscaled.len());
        println!("| 图片复用 | {} | 同一 data 多处使用（正常） |", reused_images.len());
        println!();
        let n_err = dups.len() + empty_title + empty_body + images_no_alt.len() + long_body_pages.len();
        if n_err == 0 {
            println!("**结论**：通过（0 项错误）——**可以交付**");
        } else {
            println!("**结论**：{n_err} 项错误——**需处理后再交付**");
        }
        println!();
        println!("---\n\n统计：{} 页 / {} 个对象 / {} 个 IWA 文档", slides.len(), objects, docs.len());
        // 2026-12-08：附录——列出具体位置，方便直接跳到那页去改
        let mut has_appendix = false;
        let mut appendix: Vec<String> = Vec::new();
        if !dup_titles.is_empty() {
            appendix.push("### 重复标题\n".to_string());
            for (t, pages) in &dup_titles {
                let ps: Vec<String> = pages.iter().map(|p| format!("第{p}页")).collect();
                appendix.push(format!("- 「{t}」出现在 {}", ps.join("、")));
            }
            appendix.push(String::new());
            has_appendix = true;
        }
        if !long_body_pages.is_empty() {
            appendix.push("### 正文超长的页\n".to_string());
            let ps: Vec<String> = long_body_pages.iter().take(20).map(|(p, n)| format!("第{p}页({n}字)")).collect();
            appendix.push(format!("- {}", ps.join("、")));
            appendix.push(String::new());
            has_appendix = true;
        }
        if !images_upscaled.is_empty() {
            appendix.push("### 放大的图片（可能糊）\n".to_string());
            for (id, r) in images_upscaled.iter().take(10) {
                appendix.push(format!("- 对象 #{id}：放大 {r:.1} 倍"));
            }
            if images_upscaled.len() > 10 {
                appendix.push(format!("- …另有 {} 张", images_upscaled.len() - 10));
            }
            appendix.push(String::new());
            has_appendix = true;
        }
        if has_appendix {
            println!("## 具体位置\n");
            for l in &appendix { println!("{l}"); }
        }
        return if dups.is_empty() { Ok(()) } else { Err("identifier 重复".into()) };
    }
    if json {
        let out = serde_json::json!({
            "empty_title_pages": empty_title,
            "empty_body_pages": empty_body,
            "pages_without_notes": no_note,
            "iwa_docs": docs.len(),
            "segments": segments,
            "objects": objects,
            "pages": slides.len(),
            // 2026-12-08：一行的汇总（方便脚本用 jq .summary 直接看总数）
            "summary": {
                "errors": dups.len() + empty_title + empty_body + images_no_alt.len() + long_body_pages.len(),
                "warnings": dup_titles.len() + movies_no_poster.len() + movies_zero_duration.len() + images_upscaled.len() + reused_images.len(),
                "ok": dups.is_empty() && empty_title == 0 && empty_body == 0 && images_no_alt.is_empty() && long_body_pages.is_empty(),
                // 2026-12-08：按类别给明细数字（看哪类问题最多）
                "by_category": {
                    "structure": dups.len(),
                    "content": empty_title + empty_body + dup_titles.len(),
                    "layout": long_body_pages.len(),
                    "a11y": images_no_alt.len(),
                    "media": movies_no_poster.len() + movies_zero_duration.len(),
                    "resolution": images_upscaled.len(),
                    "image": reused_images.len(),
                },
                // 2026-12-08：列出这次实际跑过的检查类，避免「以为查了其实没查」
                "checks": [
                    "structure:duplicate-identifier",
                    "content:empty-title", "content:empty-body", "content:duplicate-title", "content:missing-notes",
                    "layout:overlong-body",
                    "a11y:missing-alt-text",
                    "media:missing-poster", "media:zero-duration",
                    "resolution:upscaled-image",
                    "image:reused-data",
                ],
            },
            "duplicate_identifiers": dups,
            "images_total": images_total,
            "images_without_alt_text": images_no_alt,
            "images_upscaled": images_upscaled.iter().map(|(id, r)| serde_json::json!({"ident": id, "ratio": r})).collect::<Vec<_>>(),
            "reused_image_data": reused_images.iter().map(|(d, n)| serde_json::json!({"data": d, "uses": n})).collect::<Vec<_>>(),
            "duplicate_titles": dup_titles.iter().map(|(t, pgs)| serde_json::json!({"title": t, "pages": pgs})).collect::<Vec<_>>(),
            "movies_total": movie_total,
            "movies_without_poster": movies_no_poster.clone(),
            "movies_zero_duration": movies_zero_duration.clone(),
            "long_body_pages": long_body_pages.iter().map(|(p, n)| serde_json::json!({"page": p, "chars": n})).collect::<Vec<_>>(),
        });
        println!("{}", serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?);
    } else {
        // 结构问题最严重，先说（2026-12-08 调整顺序）
        if dups.is_empty() {
            println!("结构体检：通过（identifier 无重复）");
        } else {
            println!("结构体检：发现 {} 个重复 identifier：{:?}", dups.len(), dups);
        }
        println!("内容体检：空标题 {empty_title} 页，空正文 {empty_body} 页，无备注 {no_note} 页");
        if !long_body_pages.is_empty() {
            let list: Vec<String> = long_body_pages.iter().take(5).map(|(p, n)| format!("第{p}页({n}字)")).collect();
        if !dup_titles.is_empty() {
            let list: Vec<String> = dup_titles.iter().take(3)
                .map(|(t, pgs)| format!("「{}」出现在 {:?}", t.chars().take(16).collect::<String>(), pgs))
                .collect();
            println!("内容体检补充：{} 个标题重复：{}", dup_titles.len(), list.join("；"));
        }
            if !long_body_pages.is_empty() {
            println!("排版体检：{} 页正文超过 200 字：{}", long_body_pages.len(), list.join("、"));
            }
        }
        if images_total > 0 {
            println!(
                "无障碍体检：{images_total} 张图片，{} 张缺 alt-text{}",
                images_no_alt.len(),
                if images_no_alt.is_empty() { String::new() } else { format!("（ident: {:?}）", images_no_alt.iter().take(5).collect::<Vec<_>>()) }
            );
        }
        if movie_total > 0 {
            println!("媒体体检：{movie_total} 个影片，{} 个没设海报帧", movies_no_poster.len());
        }
        if !movies_zero_duration.is_empty() {
            println!("媒体体检补充：{} 个媒体时长为 0（空占位，播放时无内容）：{:?}", movies_zero_duration.len(), movies_zero_duration.iter().take(5).collect::<Vec<_>>());
        }
        if !images_upscaled.is_empty() {
            let list: Vec<String> = images_upscaled.iter().take(3).map(|(id, r)| format!("{id}(放大{r:.1}倍)")).collect();
            println!("分辨率体检：{} 张图片被放大超过 1.5 倍（投影会糊）：{}", images_upscaled.len(), list.join("、"));
        }
        if !reused_images.is_empty() {
            println!("图片复用：{} 份 data 被多张图引用（Keynote 已去重存储，不占额外空间）", reused_images.len());
        }
        println!("IWA 文档：{} 个", docs.len());
        // 2026-12-08：末尾给一行汇总（人看一眼就知道「能不能交付」）
        let n_errors = dups.len() + empty_title + empty_body + images_no_alt.len() + long_body_pages.len();
        let n_warnings = dup_titles.len() + movies_no_poster.len() + movies_zero_duration.len() + images_upscaled.len() + reused_images.len();
        if n_errors == 0 {
            println!("体检结论：通过（0 项错误，{} 项建议）——可以交付", n_warnings);
        } else {
            println!("体检结论：{} 项错误、{} 项建议——需处理后再交付", n_errors, n_warnings);
        }
        println!("段：{segments}，对象：{objects}，页面：{}", slides.len());
    }
    // 2026-12-07：--strict 时任何问题都返回非零（便于 CI / 批量检查）
    let mut problems: Vec<String> = Vec::new();
    if !dups.is_empty() { problems.push(format!("{} 个重复 identifier", dups.len())) }
    if strict {
        if empty_title > 0 { problems.push(format!("{empty_title} 页空标题")) }
        if empty_body > 0 { problems.push(format!("{empty_body} 页空正文")) }
        if images_total > 0 && !images_no_alt.is_empty() {
            problems.push(format!("{} 张图片缺 alt-text", images_no_alt.len()))
        }
        // 2026-12-07：排版体检也纳入 --strict（此前只查空标题/空正文/alt-text）
        if !long_body_pages.is_empty() {
            problems.push(format!("{} 页正文超长（>200 字）", long_body_pages.len()))
        }
    }
    if problems.is_empty() {
        // 2026-12-08：明确告知 --strict 的检查边界（哪些算致命、哪些故意不查）
        if strict {
            eprintln!("--strict 已检查：结构/内容/排版/无障碍；未含：媒体（海报帧/0 时长）、分辨率（放大图）、备注（用 kn check-notes）");
        }
        Ok(())
    } else {
        Err(format!("体检未通过：{}", problems.join("；")))
    }
}

pub fn check_notes(path: &str, requires: &[String]) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    if slides.is_empty() {
        return Err("未找到幻灯片树".into());
    }
    let mut missing = 0usize;
    for (i, sa) in slides.iter().enumerate() {
        let note = write::note_text(&map, sa).unwrap_or_default();
        let lack: Vec<&str> = requires.iter().filter(|r| !note.contains(r.as_str())).map(|s| s.as_str()).collect();
        if !lack.is_empty() {
            missing += 1;
            println!("第 {} 页缺少：{}", i + 1, lack.join("、"));
        }
    }
    if missing == 0 {
        println!("共 {} 页，备注检查通过", slides.len());
        Ok(())
    } else {
        Err(format!("{} / {} 页缺少必需备注", missing, slides.len()))
    }
}

/// 内容统计：页数、对象数、字数分布。
pub fn stats_json(path: &str) -> Result<(), String> {
    stats_impl(path, true)
}

pub fn stats(path: &str) -> Result<(), String> {
    stats_impl(path, false)
}

fn stats_impl(path: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let mut total_chars = 0usize;
    let mut per_page: Vec<usize> = Vec::new();
    for sa in &slides {
        let mut n = write::note_text(&map, sa).map(|t| t.chars().count()).unwrap_or(0);
        // 页面文本对象（标题/正文占位符 + 形状内文字）
        let (t, b) = write::title_body_storage_ids(&map, sa);
        for sid in [t, b].into_iter().flatten() {
            if let Some((_, raw)) = map.get(&sid) {
                if let Ok(st) = <crate::tswp::StorageArchive as prost::Message>::decode(raw.as_slice()) {
                    n += st.text.join("").chars().count();
                }
            }
        }
        total_chars += n;
        per_page.push(n);
    }
    let pages = slides.len();
    let avg = total_chars.checked_div(pages).unwrap_or(0);
    if json {
        let out = serde_json::json!({
            "pages": pages,
            "total_chars": total_chars,
            "avg_per_page": avg,
            "max_per_page": per_page.iter().max(),
            "min_per_page": per_page.iter().min(),
            "per_page": per_page,
        });
        println!("{}", serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("页数：{pages}");
    println!("字数：{total_chars}（平均每页 {avg}）");
    if let (Some(max), Some(min)) = (per_page.iter().max(), per_page.iter().min()) {
        println!("单页字数：最多 {max}，最少 {min}");
    }
    Ok(())
}

/// 读取演讲者备注（全部页或指定页）。
pub fn read_notes(path: &str, only_page: Option<usize>, json_out: bool) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let mut n = 0usize;
    let mut items: Vec<serde_json::Value> = Vec::new();
    for (i, sa) in slides.iter().enumerate() {
        let page = i + 1;
        if let Some(want) = only_page {
            if page != want { continue }
        }
        let text = write::note_text(&map, sa).unwrap_or_default();
        if text.is_empty() { continue }
        if json_out {
            items.push(serde_json::json!({"page": page, "note": text}));
        } else {
            println!("--- 第 {page} 页 ---");
            println!("{text}");
        }
        n += 1;
    }
    if json_out {
        // 输出标准 JSON 数组（空时是 `[]`），便于脚本直接消费（2026-12-06）
        println!("{}", serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?);
    } else if n == 0 {
        println!("没有演讲者备注");
    } else {
        println!("共 {n} 页有备注");
    }
    Ok(n)
}
