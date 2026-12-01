//! 图片画廊（TSA.GalleryInfo）：列举与条目增删。
use prost::Message;

use crate::{schema, tsa, tsp, write};

/// 列出文档里的画廊及其条目。
pub fn list(path: &str) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut n = 0usize;
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("TSA.GalleryInfo") { continue }
        let Ok(g) = <tsa::GalleryInfo as Message>::decode(b.as_slice()) else { continue };
        println!("画廊 #{id}：{} 个条目，caption_mode={:?}", g.items.len(), g.caption_mode);
        for (i, r) in g.items.iter().enumerate() {
            let kind = map.get(&r.identifier).and_then(|(t, _)| schema::type_name(*t)).unwrap_or("?");
            println!("  [{i}] ident={} ({kind})", r.identifier);
        }
        n += 1;
    }
    if n == 0 {
        println!("文档里没有图片画廊");
    } else {
        println!("共 {n} 个画廊");
    }
    Ok(n)
}

/// 往画廊里追加一个条目（引用已有图片对象）。
pub fn add_item(src: &str, dst: &str, gallery_id: u64, image_id: u64) -> Result<usize, String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let (t, b) = map.get(&gallery_id).ok_or("找不到画廊")?;
    if schema::type_name(*t) != Some("TSA.GalleryInfo") { return Err("该 ident 不是 GalleryInfo 对象".into()) }
    let Some((it, _)) = map.get(&image_id) else { return Err("找不到被引用的图片对象".into()) };
    if schema::type_name(*it) != Some("TSD.ImageArchive") { return Err("被引用对象不是图片".to_string()) }
    let mut g = <tsa::GalleryInfo as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
    g.items.push(tsp::Reference { identifier: image_id, ..Default::default() });
    let (di, si, oi) = write::find_object(&docs, gallery_id, "").ok_or("找不到画廊对象")?;
    let mut docs = docs;
    docs[di].segs[si].objs[oi] = g.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(g.items.len())
}

/// 从画廊里移除一个条目（按索引）。
pub fn remove_item(src: &str, dst: &str, gallery_id: u64, index: usize) -> Result<usize, String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let (t, b) = map.get(&gallery_id).ok_or("找不到画廊")?;
    if schema::type_name(*t) != Some("TSA.GalleryInfo") { return Err("该 ident 不是 GalleryInfo 对象".into()) }
    let mut g = <tsa::GalleryInfo as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
    if index >= g.items.len() { return Err(format!("条目索引越界：0..{}", g.items.len().saturating_sub(1))) }
    g.items.remove(index);
    let (di, si, oi) = write::find_object(&docs, gallery_id, "").ok_or("找不到画廊对象")?;
    let mut docs = docs;
    docs[di].segs[si].objs[oi] = g.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(g.items.len())
}
