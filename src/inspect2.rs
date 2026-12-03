//! Read-only inspections: hyperlinks, builds, transitions.
use prost::Message;

use crate::write;
use crate::{kn, tsd, tswp};

pub fn links(path: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut n = 0usize;
    let mut rows = Vec::new();
    for (id, (_t, b)) in &map {
        if let Ok(m) = <tswp::HyperlinkFieldArchive as Message>::decode(b.as_slice()) {
            let url = m.url_ref.clone().unwrap_or_default();
            let ok = url.starts_with("http://")
                || url.starts_with("https://")
                || url.starts_with("mailto:")
                || url.starts_with("?slideid=");
            if !ok {
                continue;
            }
            let kind = if url.starts_with("?slideid=") { "页内跳转" } else { "URL" };
            if json {
                rows.push(serde_json::json!({ "ident": id, "kind": kind, "url": url }));
            } else {
                println!("{id:>10}  {kind}  {url}");
            }
            n += 1;
        }
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
    } else {
        println!("共 {n} 个超链接");
    }
    Ok(())
}

pub fn transitions(path: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let mut n = 0usize;
    let mut rows = Vec::new();
    for (i, sa) in slides.iter().enumerate() {
        let attrs = sa.transition.attributes.animation_attributes.as_ref();
        let effect = attrs.and_then(|a| a.effect.clone()).unwrap_or_default();
        let dur = attrs.and_then(|a| a.duration).unwrap_or(0.0);
        if effect.is_empty() && dur == 0.0 {
            continue;
        }
        if json {
            rows.push(serde_json::json!({ "page": i + 1, "effect": effect, "duration": dur }));
        } else {
            println!("第 {} 页：effect={} duration={dur}", i + 1, if effect.is_empty() { "(默认)" } else { &effect });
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
            rows.push(serde_json::json!({
                "page": i + 1,
                "ident": r.identifier,
                "drawable": target,
                "delivery": build.delivery,
                "effect": effect,
                "duration": dur,
            }));
        }
    }
    Ok((rows, pages))
}

pub fn builds(path: &str, detail: bool, json: bool) -> Result<(), String> {
    let (rows, pages) = collect_builds(path)?;
    let total = rows.len();
    if json {
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if detail {
        for row in &rows {
            println!("{row}");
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
    let (di, si, oi) = write::find_object(&docs, ident, "link").ok_or("找不到链接对象")?;
    let mut m = <tswp::HyperlinkFieldArchive as Message>::decode(
        docs[di].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    m.url_ref = Some(url.to_string());
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &m.encode_to_vec())?;
    println!("超链接 {ident} → {url}");
    Ok(())
}


pub fn images(path: &str, json: bool, only_page: Option<usize>) -> Result<(), String> {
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
    let mut rows = Vec::new();
    for (id, (_t, b)) in &map {
        if let Ok(m) = <tsd::ImageArchive as Message>::decode(b.as_slice()) {
            let Some(data) = m.data.as_ref() else { continue };
            if let Some(f) = &page_filter { if !f.contains(id) { continue } }
            if json {
                rows.push(serde_json::json!({
                    "ident": id,
                    "data": data.identifier,
                    "natural_width": m.natural_size.as_ref().map(|s| s.width),
                    "natural_height": m.natural_size.as_ref().map(|s| s.height),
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
            println!("{id:>10}  pos={geo:<18} natural={nat:<12} data={}", data.identifier);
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


pub fn set_transition(src: &str, dst: &str, page: usize, effect: &str, duration: Option<f64>) -> Result<(), String> {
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
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &sa.encode_to_vec())?;
    println!("第 {page} 页转场 → effect={effect} duration={}", duration.map(|d| d.to_string()).unwrap_or_else(|| "(不变)".into()));
    Ok(())
}

pub fn set_build(src: &str, dst: &str, ident: u64, duration: Option<f64>, automatic: Option<bool>) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let (di, si, oi) = write::find_object(&docs, ident, "buildchunk").ok_or("找不到 BuildChunkArchive")?;
    let mut b = <kn::BuildChunkArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    if let Some(d) = duration { b.duration = Some(d); }
    if let Some(a) = automatic { b.automatic = Some(a); }
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &b.encode_to_vec())?;
    println!("构建块 {ident}：duration={:?} automatic={:?}", b.duration, b.automatic);
    Ok(())
}
