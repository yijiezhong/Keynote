//! Read-only inspections: hyperlinks, builds, transitions.
use prost::Message;

use crate::write;
use crate::{kn, tsd, tswp};

pub fn links(path: &str, json: bool, limit: Option<usize>) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut n = 0usize;
    let mut rows = Vec::new();
    let cap = limit.unwrap_or(usize::MAX);
    for (id, (t, b)) in &map {
        if n >= cap { break }
        // 路径 1：TSWP.HyperlinkFieldArchive（独立链接对象）
        if let Ok(m) = <tswp::HyperlinkFieldArchive as Message>::decode(b.as_slice()) {
            let url = m.url_ref.clone().unwrap_or_default();
            if is_link_url(&url) {
                record_link(*id, &url, json, &mut rows, &mut n);
                continue;
            }
        }
        // 路径 2：DrawableArchive.hyperlink_url —— set-link 写的就是这里
        // 2026-12-05 修复：此前 links 只读 HyperlinkFieldArchive，导致 set-link 写入后读不到
        let name = crate::schema::type_name(*t).unwrap_or("");
        let depth = match name {
            "TSD.ImageArchive" | "TSD.ShapeArchive" | "TSD.MovieArchive" => 1usize,
            "TSWP.ShapeInfoArchive" | "TST.TableInfoArchive" => 3usize,
            _ => 0usize,
        };
        if depth == 0 { continue }
        let mut cur = b.clone();
        let mut ok = true;
        for _ in 0..depth {
            let Ok(nodes) = crate::iwa::pb_parse_nodes(cur.as_slice()) else { ok = false; break };
            let mut next = None;
            for nd in nodes.iter() {
                if nd.field == 1 {
                    if let crate::iwa::NodeValue::Bytes(v) = &nd.value { next = Some(v.clone()); break; }
                }
            }
            match next { Some(v) => cur = v, None => { ok = false; break } }
        }
        if !ok { continue }
        if let Ok(nodes) = crate::iwa::pb_parse_nodes(cur.as_slice()) {
            for nd in nodes.iter() {
                if nd.field == 4 {
                    if let crate::iwa::NodeValue::Bytes(v) = &nd.value {
                        if let Ok(s) = std::str::from_utf8(v.as_slice()) {
                            if is_link_url(s) {
                                record_link(*id, s, json, &mut rows, &mut n);
                            }
                        }
                    }
                    break;
                }
            }
        }
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
    } else {
        println!("共 {n} 个超链接");
    }
    Ok(())
}

fn is_link_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://") || s.starts_with("mailto:") || s.starts_with("?slideid=")
}

fn record_link(id: u64, url: &str, json: bool, rows: &mut Vec<serde_json::Value>, n: &mut usize) {
    let kind = if url.starts_with("?slideid=") { "页内跳转" } else { "URL" };
    if json {
        rows.push(serde_json::json!({ "ident": id, "kind": kind, "url": url }));
    } else {
        println!("{id:>10}  {kind}  {url}");
    }
    *n += 1;
}

pub fn transitions(path: &str, json: bool, limit: Option<usize>) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let mut n = 0usize;
    let mut rows = Vec::new();
    let cap = limit.unwrap_or(usize::MAX);
    for (i, sa) in slides.iter().enumerate() {
        if n >= cap { break }
        let attrs = sa.transition.attributes.animation_attributes.as_ref();
        let effect = attrs.and_then(|a| a.effect.clone()).unwrap_or_default();
        let dur = attrs.and_then(|a| a.duration).unwrap_or(0.0);
        // 2026-12-07 改进：一并展示 timing/delivery（round 8 加了写入，但这里一直没显示）
        let timing = sa.transition.attributes.custom_timing_curve;
        let delivery = sa.transition.attributes.custom_text_delivery_type;
        if effect.is_empty() && dur == 0.0 && timing.is_none() && delivery.is_none() {
            continue;
        }
        let timing_name = timing.map(|t| match t {
            1 => "Linear", 2 => "EaseIn", 3 => "EaseOut", 4 => "EaseInEaseOut", 5 => "Custom",
            _ => "?",
        });
        let delivery_name = delivery.map(|d| match d {
            1 => "按对象", 2 => "按词", 3 => "按字", 4 => "按行",
            _ => "?",
        });
        if json {
            rows.push(serde_json::json!({
                "page": i + 1, "effect": effect, "duration": dur,
                "timing": timing_name, "delivery": delivery_name,
            }));
        } else {
            let mut extra = String::new();
            if let Some(t) = timing_name { extra.push_str(&format!(" timing={t}")); }
            if let Some(d) = delivery_name { extra.push_str(&format!(" delivery={d}")); }
            println!("第 {} 页：effect={} duration={dur}{extra}", i + 1, if effect.is_empty() { "(默认)" } else { &effect });
        }
        n += 1;
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
    } else {
        println!("共 {n} 页有转场");
    }
    Ok(())
}

fn collect_builds(path: &str) -> Result<(Vec<serde_json::Value>, usize), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let mut rows = Vec::new();
    let mut pages = 0usize;
    for (i, sa) in slides.iter().enumerate() {
        if sa.builds.is_empty() { continue; }
        pages += 1;
        for r in &sa.builds {
            let Some((_, b)) = map.get(&r.identifier) else { continue };
            let Ok(build) = <kn::BuildArchive as Message>::decode(b.as_slice()) else { continue };
            let target = build.drawable.as_ref().map(|d| d.identifier).unwrap_or(0);
            let anim = build.attributes.animation_attributes.as_ref();
            let effect = anim.and_then(|a| a.effect.clone()).unwrap_or_default();
            let dur = anim.and_then(|a| a.duration).unwrap_or(0.0);
            // 2026-12-07 改进：一并展示 round 9-17 加的这些字段（此前写入支持但这里看不到）
            let direction = anim.and_then(|a| a.direction);
            let delay = anim.and_then(|a| a.delay);
            let automatic = anim.and_then(|a| a.is_automatic);
            let seed = anim.and_then(|a| a.random_number_seed);
            rows.push(serde_json::json!({
                "page": i + 1,
                "ident": r.identifier,
                "drawable": target,
                "delivery": build.delivery,
                "effect": effect,
                "duration": dur,
                "direction": direction,
                "delay": delay,
                "automatic": automatic,
                "random_seed": seed,
            }));
        }
    }
    Ok((rows, pages))
}

pub fn builds(path: &str, detail: bool, json: bool, limit: Option<usize>) -> Result<(), String> {
    let (rows, pages) = collect_builds(path)?;
    let rows: Vec<_> = rows.into_iter().take(limit.unwrap_or(usize::MAX)).collect();
    let total = rows.len();
    if json {
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if detail {
        // 2026-12-07 改进：此前是裸 JSON，改成可读的表格行
        for row in &rows {
            let mut extra = String::new();
            if let Some(d) = row["direction"].as_u64() { extra.push_str(&format!("  dir={d}")); }
            if let Some(d) = row["delay"].as_f64() { if d != 0.0 { extra.push_str(&format!("  delay={d}")); } }
            if let Some(a) = row["automatic"].as_bool() { extra.push_str(&format!("  auto={a}")); }
            if let Some(sd) = row["random_seed"].as_u64() { extra.push_str(&format!("  seed={sd}")); }
            println!(
                "  页{}  #{}  {}  {}s  {}{}",
                row["page"],
                row["ident"],
                row["effect"].as_str().unwrap_or(""),
                row["duration"].as_f64().unwrap_or(0.0),
                row["delivery"].as_str().unwrap_or(""),
                extra
            );
        }
    }
    if detail {
        println!("共 {total} 个构建动画（{pages} 页）");
    } else {
        println!("共 {total} 个构建动画");
    }
    Ok(())
}


pub fn set_link(src: &str, dst: &str, ident: u64, url: &str) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    // 1) 先试 HyperlinkFieldArchive（独立链接对象）
    if let Some((di, si, oi)) = write::find_object(&docs, ident, "link") {
        if let Ok(mut m) = <tswp::HyperlinkFieldArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice()) {
            m.url_ref = Some(url.to_string());
            write::save_rewrite(src, dst, &docs[di].name, si, oi, &m.encode_to_vec())?;
            println!("超链接 {ident} → {url}");
            return Ok(());
        }
    }
    // 2) 再试 DrawableArchive.hyperlink_url（f4），按对象类型选 super 层数
    let (t, b) = map.get(&ident).ok_or("找不到对象")?;
    let name = crate::schema::type_name(*t).unwrap_or("");
    let depth = match name {
        "TSD.ImageArchive" | "TSD.ShapeArchive" | "TSD.MovieArchive" => 1,
        "TSWP.ShapeInfoArchive" | "TST.TableInfoArchive" => 3,
        _ => 0,
    };
    if depth == 0 { return Err(format!("{name} 不支持超链接（只支持图片/形状/表格/媒体）")) }
    // 用 IWA 层级改：顶层 super 逐层
    let mut cur = b.clone();
    for _ in 0..depth {
        let nodes = crate::iwa::pb_parse_nodes(cur.as_slice()).map_err(|e| e.to_string())?;
        let mut next = None;
        for n in nodes.iter() {
            if n.field == 1 {
                if let crate::iwa::NodeValue::Bytes(v) = &n.value { next = Some(v.clone()); break; }
            }
        }
        cur = next.ok_or(format!("{name} 第 {} 层 super 不存在", depth))?;
    }
    // 在 cur（DrawableArchive）里加 f4 = url
    let mut out = cur.clone();
    crate::iwa::uvarint_encode(&mut out, (4 << 3) | 2);
    crate::iwa::uvarint_encode(&mut out, url.len() as u64);
    out.extend_from_slice(url.as_bytes());
    // 递归写回：从内到外重建
    fn rebuild(orig: &[u8], new_inner: &[u8], depth: usize) -> Result<Vec<u8>, String> {
        if depth == 0 { return Ok(new_inner.to_vec()) }
        let nodes = crate::iwa::pb_parse_nodes(orig).map_err(|e| e.to_string())?;
        let mut out = Vec::with_capacity(orig.len() + new_inner.len());
        let mut found = false;
        for n in nodes.iter() {
            if n.field == 1 && !found {
                if let crate::iwa::NodeValue::Bytes(v) = &n.value {
                    let child = rebuild(v, new_inner, depth - 1)?;
                    crate::iwa::uvarint_encode(&mut out, (1 << 3) | 2);
                    crate::iwa::uvarint_encode(&mut out, child.len() as u64);
                    out.extend_from_slice(&child);
                    found = true;
                    continue;
                }
            }
            match &n.value {
                crate::iwa::NodeValue::Varint(z) => { crate::iwa::uvarint_encode(&mut out, n.field << 3); crate::iwa::uvarint_encode(&mut out, *z); }
                crate::iwa::NodeValue::Bytes(z) => { crate::iwa::uvarint_encode(&mut out, (n.field << 3) | 2); crate::iwa::uvarint_encode(&mut out, z.len() as u64); out.extend_from_slice(z); }
                crate::iwa::NodeValue::F32(z) => { crate::iwa::uvarint_encode(&mut out, (n.field << 3) | 5); out.extend_from_slice(z); }
                crate::iwa::NodeValue::F64(z) => { crate::iwa::uvarint_encode(&mut out, (n.field << 3) | 1); out.extend_from_slice(z); }
            }
        }
        Ok(out)
    }
    let new_bytes = rebuild(b, &out, depth)?;
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到对象")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &new_bytes)?;
    println!("超链接 {ident} → {url}（DrawableArchive.hyperlink_url）");
    Ok(())
}


/// 列出文档里的影片/音频对象（2026-12-08 新增）。
/// 一行媒体信息（ident, 页, 起, 止, 循环, 音量, 自动播放）。
type MovieRow = (u64, Option<usize>, f32, f32, u32, f32, bool, bool, bool, Option<String>);

/// 媒体类型过滤（2026-12-08）。
#[derive(Clone, Copy, PartialEq)]
pub enum MovieKind { All, AudioOnly, VideoOnly }

#[allow(deprecated)] // loop_option_as_integer / auto_play 在 protobuf 标了 deprecated，但仍是现役渲染字段
pub fn movies(path: &str, json: bool, only_page: Option<usize>, kind: MovieKind) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let page_of = write::page_map(&map);
    let mut rows: Vec<MovieRow> = Vec::new();
    for (id, (t, b)) in &map {
        if crate::schema::type_name(*t) != Some("TSD.MovieArchive") { continue }
        let Ok(m) = <tsd::MovieArchive as prost::Message>::decode(b.as_slice()) else { continue };
        rows.push((
            *id,
            page_of.get(id).copied(),
            m.start_time.unwrap_or(0.0),
            m.end_time.unwrap_or(0.0),
            m.loop_option_as_integer.unwrap_or(0),
            m.volume.unwrap_or(1.0),
            m.auto_play.unwrap_or(false),
            m.audio_only.unwrap_or(false),
            m.streaming.unwrap_or(false),
            m.movie_remote_url.clone(),
        ));
    }
    rows.sort_by_key(|r| r.0);
    if let Some(pg) = only_page {
        let slides = write::slides(&map);
        if pg == 0 || pg > slides.len() { return Err(format!("页码越界：1..{}", slides.len())) }
        rows.retain(|r| r.1 == Some(pg));
    }
    match kind {
        MovieKind::All => {}
        MovieKind::AudioOnly => rows.retain(|r| r.7),
        MovieKind::VideoOnly => rows.retain(|r| !r.7),
    }
    if json {
        let arr: Vec<serde_json::Value> = rows.iter().map(|r| serde_json::json!({
            "ident": r.0, "page": r.1,
            "start_time": r.2, "end_time": r.3,
            "loop": r.4, "volume": r.5, "auto_play": r.6,
            "audio_only": r.7, "streaming": r.8, "remote_url": r.9,
        })).collect();
        println!("{}", serde_json::to_string_pretty(&arr).map_err(|e| e.to_string())?);
    } else {
        if rows.is_empty() { return Err("文档中没有影片/音频".into()) }
        println!("共 {} 个影片/音频：", rows.len());
        for (id, pg, st, et, lp, vol, ap, audio, streaming, url) in &rows {
            let pgt = pg.map(|p| format!(" 第{p}页")).unwrap_or_default();
            let loopn = match lp { 0 => "不循环", 1 => "循环", 2 => "往返", _ => "?" };
            let kind = if *audio { "音频" } else { "视频" };
            let mut extra = String::new();
            if *ap { extra.push_str("  自动播放"); }
            if *streaming { extra.push_str("  流式"); }
            if let Some(u) = url { if !u.is_empty() { extra.push_str(&format!("  {u}")); } }
            println!("  {id:<10} {kind}  {st:.1}~{et:.1}s  音量{vol:.1}  {loopn}{extra}{pgt}");
        }
    }
    Ok(rows.len())
}

pub fn images(path: &str, json: bool, only_page: Option<usize>, limit: Option<usize>) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    // --page N：只列该页 owned_drawables 里的图片
    let page_filter: Option<std::collections::HashSet<u64>> = match only_page {
        Some(pg) => {
            let slides = write::slides(&map);
            if pg == 0 || pg > slides.len() { return Err(format!("页码越界：1..{}", slides.len())) }
            let ids = write::slide_node_ids(&map);
            let node = <kn::SlideNodeArchive as Message>::decode(map.get(&ids[pg - 1]).ok_or("节点不存在")?.1.as_slice()).map_err(|e| e.to_string())?;
            let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
            let (_, sb) = map.get(&slide_id).ok_or("找不到 SlideArchive")?;
            let sa = <kn::SlideArchive as Message>::decode(sb.as_slice()).map_err(|e| e.to_string())?;
            Some(sa.owned_drawables.iter().map(|r| r.identifier).collect())
        }
        None => None,
    };
    let mut n = 0usize;
    // 2026-12-08 抽出为公共函数（原三处各写一份）
    let page_of = write::page_map(&map);
    let mut rows = Vec::new();
    let cap = limit.unwrap_or(usize::MAX);
    for (id, (_t, b)) in &map {
        if n >= cap { break }
        if let Ok(m) = <tsd::ImageArchive as Message>::decode(b.as_slice()) {
            let Some(data) = m.data.as_ref() else { continue };
            if let Some(f) = &page_filter { if !f.contains(id) { continue } }
            // 2026-12-07 改进：读 alt-text（`kn alt-text` 写入后此前看不到）
            let alt = crate::reflect::decode_ident(&map, *id)
                .ok()
                .and_then(|(_n, msg)| {
                    for path in ["super.super.accessibility_description", "super.accessibility_description", "accessibility_description"] {
                        if let Ok(v) = crate::reflect::get_path(&msg, path) {
                            if let Some(t) = v.as_str() {
                                if !t.is_empty() { return Some(t.to_string()) }
                            }
                        }
                    }
                    None
                });
            // 2026-12-08：JSON 也输出显示几何（此前只有文本有），便于判断「是否被放大」
            let geom = m.super_.geometry.as_ref();
            let gx = geom.and_then(|g| g.position.as_ref()).map(|p| p.x);
            let gy = geom.and_then(|g| g.position.as_ref()).map(|p| p.y);
            let gw = geom.and_then(|g| g.size.as_ref()).map(|s| s.width);
            let gh = geom.and_then(|g| g.size.as_ref()).map(|s| s.height);
            if json {
                rows.push(serde_json::json!({
                    "ident": id,
                    "data": data.identifier,
                    "natural_width": m.natural_size.as_ref().map(|s| s.width),
                    "natural_height": m.natural_size.as_ref().map(|s| s.height),
                    "alt_text": alt,
                    "page": page_of.get(id).copied(),
                    "x": gx, "y": gy, "w": gw, "h": gh,
                }));
                n += 1;
                continue;
            }
            let nat = m.natural_size.as_ref()
                .map(|s| format!("{}x{}", s.width as i64, s.height as i64))
                .unwrap_or_else(|| "?".into());
            let geo = m.super_.geometry.as_ref()
                .map(|g| {
                    let p = g.position.as_ref()
                        .map(|p| format!("{:.0},{:.0}", p.x, p.y))
                        .unwrap_or_else(|| "?".into());
                    let s = g.size.as_ref()
                        .map(|s| format!("{:.0}x{:.0}", s.width, s.height))
                        .unwrap_or_else(|| "?".into());
                    format!("({p}) {s}")
                })
                .unwrap_or_else(|| "?".into());
            let alt_note = alt.as_ref()
                .map(|t| format!("  «{}»", if t.chars().count() > 24 { t.chars().take(24).collect::<String>() + "…" } else { t.clone() }))
                .unwrap_or_default();
            let pgn = page_of.get(id).map(|p| format!(" 第{p}页")).unwrap_or_default();
            println!("{id:>10}  pos={geo:<18} natural={nat:<12} data={}{}{}", data.identifier, pgn, alt_note);
            n += 1;
        }
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
    } else {
        println!("共 {n} 张图片");
    }
    Ok(())
}


pub fn set_transition(src: &str, dst: &str, page: usize, effect: &str, duration: Option<f64>, timing: Option<i32>, delivery: Option<i32>) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ids = write::slide_node_ids(&map);
    if page == 0 || page > ids.len() { return Err(format!("页码越界：1..{}", ids.len())); }
    let node = <kn::SlideNodeArchive as Message>::decode(map.get(&ids[page - 1]).ok_or("节点不存在")?.1.as_slice())
        .map_err(|e| e.to_string())?;
    let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
    let (di, si, oi) = write::find_object(&docs, slide_id, "slidearchive").ok_or("找不到 SlideArchive")?;
    let mut sa = <kn::SlideArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    let attrs = sa.transition.attributes.animation_attributes.get_or_insert_with(Default::default);
    attrs.effect = Some(effect.to_string());
    if let Some(d) = duration { attrs.duration = Some(d); }
    // 缓动曲线与文字出现方式（2026-12-06 逆向确认在 TransitionAttributesArchive 上）
    let ta = &mut sa.transition.attributes;
    if let Some(t) = timing {
        if !(1..=5).contains(&t) { return Err("timing 需 1..5（1=Linear 2=EaseIn 3=EaseOut 4=EaseInEaseOut 5=Custom）".into()) }
        ta.custom_timing_curve = Some(t);
    }
    if let Some(d) = delivery {
        if !(1..=4).contains(&d) { return Err("delivery 需 1..4（1=按对象 2=按词 3=按字 4=按行）".into()) }
        ta.custom_text_delivery_type = Some(d);
    }
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &sa.encode_to_vec())?;
    let mut extra = Vec::new();
    if let Some(t) = timing { extra.push(format!("timing={t}")) }
    if let Some(d) = delivery { extra.push(format!("delivery={d}")) }
    println!("第 {page} 页转场 → effect={effect} duration={}{}", duration.map(|d| d.to_string()).unwrap_or_else(|| "(不变)".into()), if extra.is_empty() { String::new() } else { format!(" {}", extra.join(" ")) });
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn set_build(
    src: &str, dst: &str, ident: u64,
    duration: Option<f64>, automatic: Option<bool>,
    effect: Option<&str>, direction: Option<u32>, delay: Option<f64>,
    anim_type: Option<&str>, delivery: Option<&str>, random_seed: Option<u32>,
) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    // 用户从 `kn builds` 拿到的是 BuildArchive 的 ident，但属性在对应的
    // BuildChunkArchive 上。两种 ident 都接受：传 build 时自动找 chunk（2026-12-04）。
    let mut target = ident;
    let mut is_build = false;
    if let Some((t, _)) = map.get(&ident) {
        if crate::schema::type_name(*t) == Some("KN.BuildArchive") {
            is_build = true;
            let mut found = None;
            for (cid, (ct, cb)) in &map {
                if crate::schema::type_name(*ct) != Some("KN.BuildChunkArchive") {
                    continue;
                }
                let Ok(chunk) = <kn::BuildChunkArchive as Message>::decode(cb.as_slice()) else { continue };
                if chunk.build.as_ref().map(|r| r.identifier) == Some(ident) {
                    found = Some(*cid);
                    break;
                }
            }
            target = found.ok_or_else(|| format!("找不到 build {ident} 对应的 BuildChunkArchive"))?;
        }
    }
    // 传的是 build ident：改 BuildArchive（Keynote 的时长/自动播放读这里，
    // 只改 chunk 的 duration 不会反映到放映）
    if is_build {
        let (_n, mut msg) = crate::reflect::decode_ident(&map, ident)?;
        if let Some(d) = duration {
            let v = d.to_string();
            crate::reflect::set_path(&mut msg, "duration", &v)?;
            crate::reflect::set_path(&mut msg, "attributes.animationAttributes.duration", &v)?;
        }
        if let Some(a) = automatic {
            crate::reflect::set_path(&mut msg, "attributes.animationAttributes.is_automatic", if a { "true" } else { "false" })?;
        }
        // 2026-12-06 修复：help 声称支持的 effect/direction/delay/animation-type/delivery 此前未实现
        if let Some(e) = effect {
            crate::reflect::set_path(&mut msg, "attributes.animationAttributes.effect", e)?;
        }
        if let Some(d) = direction {
            crate::reflect::set_path(&mut msg, "attributes.animationAttributes.direction", &d.to_string())?;
        }
        if let Some(d) = delay {
            crate::reflect::set_path(&mut msg, "attributes.animationAttributes.delay", &d.to_string())?;
        }
        if let Some(t) = anim_type {
            crate::reflect::set_path(&mut msg, "attributes.animationAttributes.animation_type", t)?;
        }
        if let Some(dv) = delivery {
            // 2026-12-07 修复：delivery 在 BuildAttributesArchive 上是独立枚举 custom_textDelivery（与 kn build 一致）
            crate::reflect::set_path(&mut msg, "attributes.custom_textDelivery", dv)?;
        }
        if let Some(rs) = random_seed {
            crate::reflect::set_path(&mut msg, "attributes.animationAttributes.random_number_seed", &rs.to_string())?;
        }
        let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到 BuildArchive")?;
        write::save_rewrite(src, dst, &docs[di].name, si, oi, &msg.encode_to_vec())?;
        println!("构建块 {ident}：duration={:?} automatic={:?} effect={:?} direction={:?} delay={:?}",
            duration, automatic, effect, direction, delay);
        return Ok(());
    }
    // 传的是 chunk ident：保持原有行为
    let (di, si, oi) = write::find_object(&docs, target, "buildchunk").ok_or("找不到 BuildChunkArchive")?;
    let mut b = <kn::BuildChunkArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    if let Some(d) = duration { b.duration = Some(d); }
    if let Some(a) = automatic { b.automatic = Some(a); }
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &b.encode_to_vec())?;
    println!("构建块 {target}（chunk）：duration={:?} automatic={:?}", b.duration, b.automatic);
    Ok(())
}
