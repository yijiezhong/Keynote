//! Character-level text style/color overrides (title/body placeholders).
use std::collections::BTreeMap;
use prost::Message;

use crate::iwa::{self, Node, NodeValue, Segment};
use crate::{schema, tsp, tss, tswp, write};

pub fn rgb_pub(s: &str) -> Result<(f32, f32, f32), String> { rgb(s) }

fn rgb(s: &str) -> Result<(f32, f32, f32), String> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 { return Err("颜色格式应为 #RRGGBB".into()); }
    let r = u8::from_str_radix(&s[0..2], 16).map_err(|_| "颜色格式错误")?;
    let g = u8::from_str_radix(&s[2..4], 16).map_err(|_| "颜色格式错误")?;
    let b = u8::from_str_radix(&s[4..6], 16).map_err(|_| "颜色格式错误")?;
    Ok((r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0))
}

fn max_ident(docs: &[write::Doc]) -> u64 {
    let mut top = 0;
    for d in docs { for s in &d.segs { if let Some(id) = iwa::ident_of(s) { top = top.max(id); } } }
    top
}

fn style_of(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>, id: u64) -> Option<tswp::ParagraphStyleArchive> {
    let (_t, b) = map.get(&id)?;
    <tswp::ParagraphStyleArchive as Message>::decode(b.as_slice()).ok()
}

fn merged_props(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>, ps: Option<&tswp::ParagraphStyleArchive>) -> tswp::CharacterStylePropertiesArchive {
    let mut merged = tswp::CharacterStylePropertiesArchive::default();
    let mut cur = ps.cloned();
    let mut depth = 0;
    let mut chain = Vec::new();
    while let Some(p) = cur {
        chain.push(p.clone());
        depth += 1;
        if depth >= 6 { break; }
        let pid = p.super_.parent.as_ref().map(|r| r.identifier).unwrap_or(0);
        if pid == 0 { break; }
        cur = style_of(map, pid);
    }
    for p in chain.iter().rev() {
        if let Some(cp) = p.char_properties.as_ref() { let b = cp.encode_to_vec(); let _ = merged.merge(b.as_slice()); }
    }
    merged
}

fn base_char_style(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>) -> Option<u64> {
    let mut first = None;
    for (id, (t, b)) in map {
        if schema::type_name(*t) != Some("TSWP.CharacterStyleArchive") { continue; }
        let m = <tswp::CharacterStyleArchive as Message>::decode(b.as_slice()).ok()?;
        if first.is_none() { first = Some(*id); }
        if m.super_.name.as_deref() == Some("无") || m.super_.name.as_deref() == Some("None") { return Some(*id); }
    }
    first
}

fn apply_range(tbl: &mut tswp::ObjectAttributeTable, start: usize, end: usize, style_id: u64, text_len: usize) {
    let mut cur: Vec<(u32, u64)> = tbl.entries.iter().map(|e| (e.character_index, e.object.as_ref().map(|r| r.identifier).unwrap_or(0))).collect();
    cur.sort();
    let mut default = 0u64;
    for (idx, sid) in &cur { if (*idx as usize) <= start { default = *sid; } }
    let mut out: BTreeMap<u32, u64> = BTreeMap::new();
    for (i, s) in &cur { if (*i as usize) < start { out.insert(*i, *s); } }
    if start > 0 && !out.contains_key(&0) { out.insert(0, default); }
    out.insert(start as u32, style_id);
    if end < text_len {
        let existing = cur.iter().find(|(i, _)| *i as usize == end).map(|(_, s)| *s);
        out.insert(end as u32, existing.unwrap_or(default));
    }
    for (i, s) in &cur { if (*i as usize) > end { out.insert(*i, *s); } }
    tbl.entries = out.into_iter().map(|(i, s)| tswp::object_attribute_table::ObjectAttribute {
        character_index: i,
        object: Some(tsp::Reference { identifier: s, ..Default::default() }),
    }).collect();
}

#[allow(clippy::too_many_arguments)]
pub fn apply(
    src: &str,
    dst: &str,
    page: usize,
    which: &str,
    size: Option<f32>,
    bold: Option<bool>,
    italic: Option<bool>,
    color: Option<(f32, f32, f32)>,
    substr: Option<&str>,
) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    if page == 0 || page > slides.len() { return Err(format!("页码越界：1..{}", slides.len())); }
    let (title, body) = write::title_body_storage_ids(&map, &slides[page - 1]);
    let sid = match which { "title" => title, "body" => body, _ => return Err("which 必须是 title 或 body".into()) }
        .ok_or_else(|| format!("第 {page} 页没有 {which} 文本"))?;
    let (di, si, oi) = write::find_object(&docs, sid, "storage").ok_or("找不到文本容器")?;
    let mut st = <tswp::StorageArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let para_id = st.table_para_style.as_ref()
        .and_then(|t| t.entries.first())
        .and_then(|e| e.object.as_ref()).map(|r| r.identifier).ok_or("该文本没有段落样式记录")?;
    let ps = style_of(&map, para_id);
    let stylesheet = ps.as_ref().and_then(|p| p.super_.stylesheet.as_ref()).map(|r| r.identifier);
    let mut cp = merged_props(&map, ps.as_ref());
    if let Some(v) = size { cp.font_size = Some(v); }
    if let Some(v) = bold { cp.bold = Some(v); }
    if let Some(v) = italic { cp.italic = Some(v); }
    if let Some((r, g, b)) = color {
        cp.font_color = Some(tsp::Color { model: 1, r: Some(r), g: Some(g), b: Some(b), a: Some(1.0), rgbspace: Some(1), ..Default::default() });
    }
    let base = base_char_style(&map);
    let new_id = max_ident(&docs) + 1;
    // 对照样本实测（2026-12-05）：Keynote 改文字颜色/字号的做法是
    //   ① 新建 ParagraphStyleArchive（parent = 当前段落样式）
    //   ② 颜色写进它的 char_properties（f11.f7）
    //   ③ 在样式表里加「原样式 → 新样式」的映射（f5 = {f1, f2}）
    //   ④ storage 的 table_para_style 指向新样式
    // 只建 CharacterStyleArchive 写 run 覆盖是无效的（Keynote 不采用）。
    // 严格按对照样本（渲染成功的那份）构造：**不设名字**、parent 指向原段落样式
    let mut sup = tss::StyleArchive::default();
    sup.parent = Some(tsp::Reference { identifier: para_id, ..Default::default() });
    sup.is_variation = Some(true);
    sup.stylesheet = stylesheet.map(|id| tsp::Reference { identifier: id, ..Default::default() });
    let mut ps_new = tswp::ParagraphStyleArchive { super_: sup, override_count: Some(1), ..Default::default() };
    // 对照样本实测：新段落样式的 char_properties 只放改动的属性（颜色），
    // 塞入合并后的全部属性会让 Keynote 拒绝渲染
    // 对照样本实测：char_properties 里只有 f7（颜色）+ f46（同一颜色的副本）
    let mut cp_min = tswp::CharacterStylePropertiesArchive::default();
    if let Some(c) = cp.font_color.clone() { cp_min.font_color = Some(c); }
    if let Some(v) = cp.font_size { cp_min.font_size = Some(v); }
    if let Some(v) = cp.bold { cp_min.bold = Some(v); }
    if let Some(v) = cp.italic { cp_min.italic = Some(v); }
    ps_new.char_properties = Some(cp_min);
    let mut ps_blob = ps_new.encode_to_vec();
    // 补 f11.f46：与 f7 相同的颜色块（对照样本有，缺了 Keynote 不认）
    if let Some((r0, g0, b0)) = color {
        if let Ok(mut nodes) = crate::iwa::pb_parse_nodes(&ps_blob) {
            for n in nodes.iter_mut() {
                if n.field != 11 { continue }
                let NodeValue::Bytes(v) = &n.value else { continue };
                let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
                if sub.iter().any(|x| x.field == 46) { break }
                let color_block = vec![
                    Node { field: 1, value: NodeValue::Varint(1) },
                    Node { field: 3, value: NodeValue::F32(r0.to_le_bytes()) },
                    Node { field: 4, value: NodeValue::F32(g0.to_le_bytes()) },
                    Node { field: 5, value: NodeValue::F32(b0.to_le_bytes()) },
                    Node { field: 6, value: NodeValue::F32(1.0f32.to_le_bytes()) },
                    Node { field: 12, value: NodeValue::Varint(1) },
                    Node { field: 13, value: NodeValue::F32(1.0f32.to_le_bytes()) },
                ];
                let f46 = vec![Node { field: 1, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color_block)) }];
                sub.push(Node { field: 46, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&f46)) });
                n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                break;
            }
            ps_blob = crate::iwa::pb_serialize_nodes(&nodes);
        }
    }

    // 样式表里加映射：f5 = { f1: 原样式, f2: 新样式 }
    if let Some(ss) = stylesheet {
        if let Some((edi, esi, eoi)) = write::find_object(&docs, ss, "") {
            let mut sheet = <crate::tss::StylesheetArchive as Message>::decode(docs[edi].segs[esi].objs[eoi].as_slice())
                .map_err(|e| e.to_string())?;
            sheet.styles.push(tsp::Reference { identifier: new_id, ..Default::default() });
            docs[edi].segs[esi].objs[eoi] = sheet.encode_to_vec();
            // f5 映射：用节点级写（反射消息没有该字段）
            let blob = docs[edi].segs[esi].objs[eoi].clone();
            if let Ok(mut nodes) = crate::iwa::pb_parse_nodes(&blob) {
                // 对照样本实测：f5 = { f1: {f1: 原样式id}, f2: {f1: 新样式id} }（两个独立 TSP.Reference）
                let old_ref = vec![Node { field: 1, value: NodeValue::Varint(para_id) }];
                let new_ref = vec![Node { field: 1, value: NodeValue::Varint(new_id) }];
                let entry = vec![
                    Node { field: 1, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&old_ref)) },
                    Node { field: 2, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&new_ref)) },
                ];
                nodes.push(Node { field: 5, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&entry)) });
                docs[edi].segs[esi].objs[eoi] = crate::iwa::pb_serialize_nodes(&nodes);
            }
        }
    }

    let full = st.text.join("");
    let text_len = full.chars().count();
    let (start, end) = if let Some(sub) = substr {
        let pos = full.find(sub).ok_or_else(|| format!("文字里找不到「{sub}」：{full:?}"))?;
        (full[..pos].chars().count(), full[..pos + sub.len()].chars().count())
    } else { (0, text_len) };
    let _ = (start, end, text_len);
    // storage 的 table_para_style 指向新段落样式（Keynote 认这个，不认 run 级字符样式）
    if let Some(tbl2) = st.table_para_style.as_mut() {
        if let Some(first) = tbl2.entries.first_mut() {
            first.object = Some(tsp::Reference { identifier: new_id, ..Default::default() });
        } else {
            tbl2.entries.push(tswp::object_attribute_table::ObjectAttribute {
                character_index: 0,
                object: Some(tsp::Reference { identifier: new_id, ..Default::default() }),
            });
        }
    }
    docs[di].segs[si].objs[oi] = st.encode_to_vec();

    let type_id = schema::type_id("TSWP.ParagraphStyleArchive").ok_or("registry 缺少 ParagraphStyleArchive")?;
    let mi = vec![
        Node { field: 1, value: NodeValue::Varint(type_id) },
        Node { field: 2, value: NodeValue::Bytes(vec![1, 0, 5]) },
        Node { field: 3, value: NodeValue::Varint(ps_blob.len() as u64) },
    ];
    let ainfo = vec![
        Node { field: 1, value: NodeValue::Varint(new_id) },
        Node { field: 2, value: NodeValue::Bytes(iwa::pb_serialize_nodes(&mi)) },
    ];
    docs[di].segs.push(Segment { ainfo, objs: vec![ps_blob], meta: vec![(type_id, 0)] });
    write::save_docs(src, dst, &docs)?;
    println!("第 {page} 页 {which} 文字样式已更新（新段落样式 ident={new_id}）");
    Ok(())
}

pub fn set_color(src: &str, dst: &str, page: usize, which: &str, hex: &str) -> Result<(), String> {
    let (r, g, b) = rgb(hex)?;
    apply(src, dst, page, which, None, None, None, Some((r, g, b)), None)
}
