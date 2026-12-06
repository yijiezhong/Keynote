//! 图片画廊：Keynote 把画廊存在 `TSD.ImageArchive` 的扩展字段 200（f200）。
//! 结构：f200 { f1 repeated (f1=GalleryItem ident) , f2 = 数值 }
use crate::{schema, write};

const GALLERY_FIELD: u64 = 200;

fn gallery_items(image_bytes: &[u8]) -> Option<Vec<u64>> {
    let nodes = crate::iwa::pb_parse_nodes(image_bytes).ok()?;
    let ext = nodes.iter().find(|n| n.field == GALLERY_FIELD)?;
    let crate::iwa::NodeValue::Bytes(v) = &ext.value else { return None };
    let sub = crate::iwa::pb_parse_nodes(v).ok()?;
    let mut out = Vec::new();
    for item in &sub {
        if item.field != 1 { continue }
        let crate::iwa::NodeValue::Bytes(iv) = &item.value else { continue };
        if let Ok(inner) = crate::iwa::pb_parse_nodes(iv) {
            for f in &inner {
                if f.field == 1 {
                    if let crate::iwa::NodeValue::Varint(id) = &f.value { out.push(*id); }
                }
            }
        }
    }
    Some(out)
}

/// 列出文档里的图片画廊（ImageArchive + f200）。
pub fn list(path: &str, limit: Option<usize>) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut n = 0usize;
    let cap = limit.unwrap_or(usize::MAX);
    for (id, (t, b)) in &map {
        if n >= cap { break }
        if schema::type_name(*t) != Some("TSD.ImageArchive") { continue }
        let Some(items) = gallery_items(b.as_slice()) else { continue };
        println!("画廊（图片对象 #{id}）：{} 个条目", items.len());
        for (i, ident) in items.iter().enumerate() {
            let kind = map.get(ident).and_then(|(t, _)| schema::type_name(*t)).unwrap_or("?");
            println!("  [{i}] GalleryItem #{ident}（{kind}）");
        }
        n += 1;
    }
    if n == 0 { println!("文档里没有图片画廊"); } else { println!("共 {n} 个画廊"); }
    Ok(n)
}

fn rewrite_items(src: &str, dst: &str, image_id: u64, items: &[u64]) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let (t, b) = map.get(&image_id).ok_or("找不到图片对象")?;
    if schema::type_name(*t) != Some("TSD.ImageArchive") { return Err("该 ident 不是图片对象".into()) }
    let mut nodes = crate::iwa::pb_parse_nodes(b.as_slice()).map_err(|e| e.to_string())?;
    let mut found = false;
    for n in nodes.iter_mut() {
        if n.field != GALLERY_FIELD { continue }
        let crate::iwa::NodeValue::Bytes(v) = &n.value else { continue };
        let mut sub = crate::iwa::pb_parse_nodes(v).map_err(|e| e.to_string())?;
        // 保留非 items 字段，重建 items 列表
        sub.retain(|x| x.field != 1);
        for ident in items {
            let refmsg = crate::iwa::pb_serialize_nodes(&[crate::iwa::Node {
                field: 1,
                value: crate::iwa::NodeValue::Varint(*ident),
            }]);
            sub.push(crate::iwa::Node {
                field: 1,
                value: crate::iwa::NodeValue::Bytes(refmsg),
            });
        }
        n.value = crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
        found = true;
    }
    if !found { return Err("该图片不是画廊（没有 f200 扩展字段）".into()) }
    let bytes = crate::iwa::pb_serialize_nodes(&nodes);
    let mut docs = docs;
    let (di, si, oi) = write::find_object(&docs, image_id, "").ok_or("找不到图片对象")?;
    docs[di].segs[si].objs[oi] = bytes;
    write::save_docs(src, dst, &docs)?;
    Ok(())
}

/// 追加一个条目到画廊。
///
/// `item_id` 可以是已有的 `TSA.GalleryItem`，也可以是 `TSD.ImageArchive`
/// （后者会复制画廊里第一个条目作模板、换成该图片 data/thumbnail，自动建一个新条目）。
pub fn add_item(src: &str, dst: &str, gallery_id: u64, item_id: u64) -> Result<usize, String> {
    
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let (t, b) = map.get(&gallery_id).ok_or("找不到画廊")?;
    if schema::type_name(*t) != Some("TSD.ImageArchive") { return Err("该 ident 不是图片（画廊）对象".into()) }
    let mut items = gallery_items(b.as_slice()).ok_or("该图片不是画廊")?;

    let item_type = map.get(&item_id).and_then(|(t2, _)| schema::type_name(*t2));
    let new_item = match item_type {
        Some("TSA.GalleryItem") => item_id,
        Some("TSD.ImageArchive") => {
            let template_id = *items.first().ok_or("画廊里没有可复制的模板条目")?;
            let (_, tb) = map.get(&template_id).ok_or("模板条目不存在")?;
            let (_, ib) = map.get(&item_id).ok_or("图片不存在")?;
            let img_nodes = crate::iwa::pb_parse_nodes(ib).map_err(|e| e.to_string())?;
            let data_node = img_nodes.iter().find(|n| n.field == 11).ok_or("图片没有 data 字段")?;
            let thumb = img_nodes.iter().find(|n| n.field == 12);
            let mut tmpl = crate::iwa::pb_parse_nodes(tb).map_err(|e| e.to_string())?;
            for n in tmpl.iter_mut() {
                match n.field {
                    3 => n.value = data_node.value.clone(),
                    4 => { if let Some(t) = thumb { n.value = t.value.clone(); } }
                    _ => {}
                }
            }
            let blob = crate::iwa::pb_serialize_nodes(&tmpl);
            let new_id = crate::textcmd::max_ident(&docs) + 1;
            let type_id = schema::type_id("TSA.GalleryItem").ok_or("registry 缺 GalleryItem")?;
            let (di, si, _oi) = write::find_object(&docs, template_id, "").ok_or("找不到模板条目")?;
            let tpl = docs[di].segs[si].clone();
            crate::textcmd::append_object(&mut docs, di, type_id, blob, new_id, Some(&tpl));
            new_id
        }
        _ => return Err("被追加的对象既不是 GalleryItem 也不是图片".into()),
    };
    items.push(new_item);
    rewrite_items_in_docs(&mut docs, gallery_id, &items)?;
    write::save_docs(src, dst, &docs)?;
    Ok(items.len())
}

/// 在内存 docs 上重写画廊条目列表（供 add_item 与 append 后的统一保存）。
fn rewrite_items_in_docs(docs: &mut [write::Doc], image_id: u64, items: &[u64]) -> Result<(), String> {
    use crate::iwa::{Node, NodeValue};
    let map = write::ident_map(docs);
    let (_, b) = map.get(&image_id).ok_or("找不到图片对象")?;
    let b = b.clone();
    let mut nodes = crate::iwa::pb_parse_nodes(&b).map_err(|e| e.to_string())?;
    let mut found = false;
    for n in nodes.iter_mut() {
        if n.field != GALLERY_FIELD { continue }
        let NodeValue::Bytes(v) = &n.value else { continue };
        let mut sub = crate::iwa::pb_parse_nodes(v).map_err(|e| e.to_string())?;
        sub.retain(|x| x.field != 1);
        for ident in items {
            let refmsg = crate::iwa::pb_serialize_nodes(&[Node { field: 1, value: NodeValue::Varint(*ident) }]);
            sub.push(Node { field: 1, value: NodeValue::Bytes(refmsg) });
        }
        n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
        found = true;
    }
    if !found { return Err("找不到画廊条目字段".into()) }
    let (di, si, oi) = write::find_object(docs, image_id, "").ok_or("找不到图片")?;
    docs[di].segs[si].objs[oi] = crate::iwa::pb_serialize_nodes(&nodes);
    Ok(())
}

/// 移除画廊里的第 index 个条目。
pub fn remove_item(src: &str, dst: &str, gallery_id: u64, index: usize) -> Result<usize, String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let (_, b) = map.get(&gallery_id).ok_or("找不到画廊")?;
    let mut items = gallery_items(b.as_slice()).ok_or("该图片不是画廊")?;
    if index >= items.len() { return Err(format!("条目索引越界：0..{}", items.len().saturating_sub(1))) }
    items.remove(index);
    rewrite_items(src, dst, gallery_id, &items)?;
    Ok(items.len())
}
