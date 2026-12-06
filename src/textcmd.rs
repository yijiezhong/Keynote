//! 文本对象：任意形状/文本框/占位符/备注的文字读写与字符/段落样式。
use prost::Message;
use prost_reflect::ReflectMessage;

use crate::{iwa, object, reflect, schema, tsp, tss, tswp, write};

/// 解析任意文本对象到 TSWP.StorageArchive 的 ident。
/// 按 ident 定位对象：取「最后一个 ident 匹配的 seg 的第一个对象」，
/// 与 `write::ident_map`（ref 解析用的）语义一致（find_object 取第一个，可能不同）。
fn locate_like_map(docs: &[write::Doc], id: u64) -> Option<(usize, usize, usize)> {
    let mut hit = None;
    for (di, d) in docs.iter().enumerate() {
        for (si, seg) in d.segs.iter().enumerate() {
            if crate::iwa::ident_of(seg) == Some(id) && !seg.objs.is_empty() {
                hit = Some((di, si, 0));
            }
        }
    }
    hit
}

pub fn storage_of(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    ident: u64,
) -> Result<u64, String> {
    let (t, b) = map.get(&ident).ok_or_else(|| format!("对象不存在：{ident}"))?;
    let name = schema::type_name(*t).ok_or("未知类型")?;
    let get_ref = |r: &Option<tsp::Reference>| r.as_ref().map(|x| x.identifier);
    match name {
        "TSWP.StorageArchive" => Ok(ident),
        "TSWP.ShapeInfoArchive" => {
            let si = <tswp::ShapeInfoArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
            // 旧版字段回退（2026-12-08）
            #[allow(deprecated)]
            get_ref(&si.owned_storage).or_else(|| get_ref(&si.deprecated_storage))
                .ok_or_else(|| "该形状没有文本存储".to_string())
        }
        "KN.PlaceholderArchive" => {
            let ph = <crate::kn::PlaceholderArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
            // 旧版字段回退（2026-12-08）
            #[allow(deprecated)]
            get_ref(&ph.super_.owned_storage).or_else(|| get_ref(&ph.super_.deprecated_storage))
                .ok_or_else(|| "该占位符没有文本存储".to_string())
        }
        "KN.NoteArchive" => {
            let na = <crate::kn::NoteArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
            Ok(na.contained_storage.identifier)
        }
        other => Err(format!("{other} 不是文本对象")),
    }
}

fn load_storage(
    docs: &[write::Doc],
    ident: u64,
) -> Result<(usize, usize, usize, tswp::StorageArchive), String> {
    let (di, si, oi) = write::find_object(docs, ident, "storage").ok_or("找不到文本存储")?;
    let st = <tswp::StorageArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    Ok((di, si, oi, st))
}

/// 读文字。
pub fn get_text(path: &str, ref_str: &str) -> Result<String, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let sid = storage_of(&map, ident)?;
    let (_di, _si, _oi, st) = load_storage(&docs, sid)?;
    Ok(st.text.join("\n"))
}

/// 写文字。按换行拆成段落写入。
pub fn set_text(src: &str, dst: &str, ref_str: &str, text: &str) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let sid = storage_of(&map, ident)?;
    let (di, si, oi, mut st) = load_storage(&docs, sid)?;
    st.text = text.split('\n').map(|s| s.to_string()).collect();
    let bytes = st.encode_to_vec();
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &bytes)?;
    // 读回校验
    let docs2 = write::load_docs(dst)?;
    let map2 = write::ident_map(&docs2);
    let (_, _, _, st2) = load_storage(&docs2, sid)?;
    if st2.text.join("\n") != text {
        return Err("写后读回不一致".into());
    }
    let _ = map2;
    Ok(())
}

/// 追加一个样式对象到指定文档，返回新 ident。
///
/// `template` 是同类对象的原段：复制它的 MessageInfo（含 Keynote 写入的
/// 版本字节与引用列表 field 5），只改对象类型与长度。缺省时用最小结构。
pub fn append_object(
    docs: &mut [write::Doc],
    di: usize,
    type_id: u64,
    blob: Vec<u8>,
    ident: u64,
    template: Option<&iwa::Segment>,
) {
    use iwa::{Node, NodeValue, Segment};
    let mut mi = match template
        .and_then(|seg| seg.ainfo.iter().find(|n| n.field == 2))
        .and_then(|n| match &n.value {
            NodeValue::Bytes(b) => iwa::pb_parse_nodes(b).ok(),
            _ => None,
        }) {
        Some(nodes) => nodes,
        None => vec![
            Node { field: 1, value: NodeValue::Varint(type_id) },
            Node { field: 2, value: NodeValue::Bytes(vec![1, 0, 5]) },
            Node { field: 3, value: NodeValue::Varint(blob.len() as u64) },
        ],
    };
    let mut has_type = false;
    for n in &mut mi {
        match n.field {
            1 => { n.value = NodeValue::Varint(type_id); has_type = true; }
            3 => { n.value = NodeValue::Varint(blob.len() as u64); }
            _ => {}
        }
    }
    if !has_type {
        mi.insert(0, Node { field: 1, value: NodeValue::Varint(type_id) });
    }
    let ainfo = vec![
        Node { field: 1, value: NodeValue::Varint(ident) },
        Node { field: 2, value: NodeValue::Bytes(iwa::pb_serialize_nodes(&mi)) },
    ];
    let len = blob.len() as u64;
    docs[di].segs.push(Segment { ainfo, objs: vec![blob], meta: vec![(type_id, len)] });
}

pub fn max_ident(docs: &[write::Doc]) -> u64 {
    let mut top = 0u64;
    for d in docs {
        for s in &d.segs {
            if let Some(id) = iwa::ident_of(s) {
                top = top.max(id);
            }
        }
    }
    top
}

/// 解析颜色 #RRGGBB。
pub fn rgb(hex: &str) -> Result<(f32, f32, f32), String> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() != 6 {
        return Err("颜色格式应为 #RRGGBB".into());
    }
    let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).map(|v| v as f32 / 255.0).map_err(|_| "颜色格式错误".to_string());
    Ok((p(0)?, p(2)?, p(4)?))
}

/// 找基础段落样式（super 名为「无」或空）。
pub fn base_para_style(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>) -> Option<u64> {
    let mut first = None;
    for (id, (t, b)) in map {
        if schema::type_name(*t) != Some("TSWP.ParagraphStyleArchive") {
            continue;
        }
        let Ok(p) = <tswp::ParagraphStyleArchive as Message>::decode(b.as_slice()) else { continue };
        if first.is_none() {
            first = Some(*id);
        }
        if matches!(p.super_.name.as_deref(), Some("无") | Some("None") | Some("")) {
            return Some(*id);
        }
    }
    first
}

pub fn base_char_style(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>) -> Option<u64> {
    let mut first = None;
    for (id, (t, b)) in map {
        if schema::type_name(*t) != Some("TSWP.CharacterStyleArchive") {
            continue;
        }
        let Ok(c) = <tswp::CharacterStyleArchive as Message>::decode(b.as_slice()) else { continue };
        if first.is_none() {
            first = Some(*id);
        }
        if matches!(c.super_.name.as_deref(), Some("无") | Some("None") | Some("")) {
            return Some(*id);
        }
    }
    first
}

pub fn stylesheet_of(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>, style_id: u64) -> Option<u64> {
    let (t, b) = map.get(&style_id)?;
    match schema::type_name(*t)? {
        "TSWP.ParagraphStyleArchive" => {
            let p = <tswp::ParagraphStyleArchive as Message>::decode(b.as_slice()).ok()?;
            p.super_.stylesheet.as_ref().map(|r| r.identifier)
        }
        "TSWP.CharacterStyleArchive" => {
            let c = <tswp::CharacterStyleArchive as Message>::decode(b.as_slice()).ok()?;
            c.super_.stylesheet.as_ref().map(|r| r.identifier)
        }
        _ => None,
    }
}

pub fn style_sheet_of_storage(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    sid: u64,
) -> Option<u64> {
    let (t, b) = map.get(&sid)?;
    if schema::type_name(*t)? != "TSWP.StorageArchive" {
        return None;
    }
    let st = <tswp::StorageArchive as Message>::decode(b.as_slice()).ok()?;
    st.style_sheet.as_ref().map(|r| r.identifier)
}

/// 段落样式对象构造。
pub fn make_para_style(
    props: tswp::ParagraphStylePropertiesArchive,
    parent: Option<u64>,
    stylesheet: Option<u64>,
    name: &str,
) -> tswp::ParagraphStyleArchive {
    let mut sup = tss::StyleArchive::default();
    sup.name = Some(name.to_string());
    sup.parent = parent.map(|id| tsp::Reference { identifier: id, ..Default::default() });
    sup.is_variation = Some(true);
    sup.stylesheet = stylesheet.map(|id| tsp::Reference { identifier: id, ..Default::default() });
    tswp::ParagraphStyleArchive { super_: sup, override_count: Some(2), char_properties: None, para_properties: Some(props) }
}

/// 字符样式对象构造。
pub fn make_char_style(
    props: tswp::CharacterStylePropertiesArchive,
    parent: Option<u64>,
    stylesheet: Option<u64>,
    name: &str,
) -> tswp::CharacterStyleArchive {
    let mut sup = tss::StyleArchive::default();
    sup.name = Some(name.to_string());
    sup.parent = parent.map(|id| tsp::Reference { identifier: id, ..Default::default() });
    sup.is_variation = Some(true);
    sup.stylesheet = stylesheet.map(|id| tsp::Reference { identifier: id, ..Default::default() });
    tswp::CharacterStyleArchive { super_: sup, override_count: Some(4), char_properties: Some(props) }
}

/// 写 ObjectAttributeTable 的范围（start..end 用 style_id，其余保留）。
#[allow(dead_code)]
pub fn apply_range(tbl: &mut tswp::ObjectAttributeTable, start: usize, end: usize, style_id: u64, text_len: usize) {
    use std::collections::BTreeMap;
    let mut cur: Vec<(u32, u64)> = tbl
        .entries
        .iter()
        .map(|e| (e.character_index, e.object.as_ref().map(|r| r.identifier).unwrap_or(0)))
        .collect();
    cur.sort();
    let mut default = 0u64;
    for (idx, sid) in &cur {
        if (*idx as usize) <= start {
            default = *sid;
        }
    }
    let mut out: BTreeMap<u32, u64> = BTreeMap::new();
    for (i, s) in &cur {
        if (*i as usize) < start {
            out.insert(*i, *s);
        }
    }
    if start > 0 && !out.contains_key(&0) {
        out.insert(0, default);
    }
    out.insert(start as u32, style_id);
    if end < text_len {
        let existing = cur.iter().find(|(i, _)| *i as usize == end).map(|(_, s)| *s);
        out.insert(end as u32, existing.unwrap_or(default));
    }
    for (i, s) in &cur {
        if (*i as usize) > end {
            out.insert(*i, *s);
        }
    }
    tbl.entries = out
        .into_iter()
        .map(|(i, s)| tswp::object_attribute_table::ObjectAttribute {
            character_index: i,
            object: Some(tsp::Reference { identifier: s, ..Default::default() }),
        })
        .collect();
}

// ── 样式：字符 / 段落 ─────────────────────────────────────────

/// 合并继承链上的字符属性。
pub fn merged_char_props(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    style_id: u64,
) -> tswp::CharacterStylePropertiesArchive {
    let mut chain = Vec::new();
    let mut cur = Some(style_id);
    let mut depth = 0;
    while let Some(id) = cur {
        let Some((t, b)) = map.get(&id) else { break };
        let Ok(c) = <tswp::CharacterStyleArchive as Message>::decode(b.as_slice()) else { break };
        let parent = c.super_.parent.as_ref().map(|r| r.identifier);
        let _ = t;
        chain.push(c);
        depth += 1;
        if depth >= 8 { break }
        cur = parent;
    }
    let mut merged = tswp::CharacterStylePropertiesArchive::default();
    for c in chain.iter().rev() {
        if let Some(cp) = c.char_properties.as_ref() {
            let _ = merged.merge(cp.encode_to_vec().as_slice());
        }
    }
    merged
}

pub fn merged_para_props(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    style_id: u64,
) -> tswp::ParagraphStylePropertiesArchive {
    let mut chain = Vec::new();
    let mut cur = Some(style_id);
    let mut depth = 0;
    while let Some(id) = cur {
        let Some((_t, b)) = map.get(&id) else { break };
        let Ok(p) = <tswp::ParagraphStyleArchive as Message>::decode(b.as_slice()) else { break };
        let parent = p.super_.parent.as_ref().map(|r| r.identifier);
        chain.push(p);
        depth += 1;
        if depth >= 8 { break }
        cur = parent;
    }
    let mut merged = tswp::ParagraphStylePropertiesArchive::default();
    for p in chain.iter().rev() {
        if let Some(pp) = p.para_properties.as_ref() {
            let _ = merged.merge(pp.encode_to_vec().as_slice());
        }
    }
    merged
}

/// 字符属性选项。
#[derive(Default)]
pub struct CharOpts {
    pub size: Option<f32>,
    pub font: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub color: Option<(f32, f32, f32)>,
    pub underline: Option<String>,
    pub strikethru: Option<String>,
    pub baseline: Option<f32>,
    pub tracking: Option<f32>,
    pub caps: Option<String>,
    pub outline: Option<f32>,
    pub outline_color: Option<(f32, f32, f32)>,
    pub highlight: Option<(f32, f32, f32)>,
    pub shadow: Option<bool>,
    pub shadow_color: Option<(f32, f32, f32)>,
    pub shadow_offset: Option<f32>,
    pub shadow_radius: Option<i32>,
    pub shadow_opacity: Option<f32>,
    pub emphasis: Option<String>,
    pub underline_color: Option<(f32, f32, f32)>,
    pub underline_width: Option<f32>,
    pub strike_color: Option<(f32, f32, f32)>,
    pub language: Option<String>,
    pub direction: Option<String>,
}

fn color_of(rgb: (f32, f32, f32)) -> tsp::Color {
    tsp::Color {
        model: 1,
        r: Some(rgb.0),
        g: Some(rgb.1),
        b: Some(rgb.2),
        a: Some(1.0),
        rgbspace: Some(1),
        ..Default::default()
    }
}

/// 改字符样式（范围默认整个文本，可 --substr 限定）。
/// 把 CharOpts 应用到字符属性上（从 `style_text` 抽出，供单页/批量共用）。
fn apply_char_opts(cp: &mut tswp::CharacterStylePropertiesArchive, opts: &CharOpts) -> Result<(), String> {
if let Some(v) = opts.size { cp.font_size = Some(v); }
if let Some(v) = &opts.font { cp.font_name = Some(v.clone()); cp.font_name_null = Some(false); }
if let Some(v) = opts.bold { cp.bold = Some(v); }
if let Some(v) = opts.italic { cp.italic = Some(v); }
if let Some(c) = opts.color { cp.font_color = Some(color_of(c)); cp.font_color_null = Some(false); }
if let Some(c) = opts.outline_color { cp.outline_color = Some(color_of(c)); cp.outline_color_null = Some(false); }
if let Some(c) = opts.highlight { cp.background_color = Some(color_of(c)); cp.background_color_null = Some(false); }
if let Some(l) = &opts.language {
    cp.language = Some(l.clone());
    cp.language_null = Some(false);
}
if let Some(d) = &opts.direction {
    cp.writing_direction = Some(match d.as_str() {
        "ltr" | "left-to-right" => 0,
        "rtl" | "right-to-left" => 1,
        other => other.parse::<i32>().map_err(|_| format!("未知方向：{other}"))?,
    });
}
if let Some(c) = opts.underline_color { cp.underline_color = Some(color_of(c)); cp.underline_color_null = Some(false); }
if let Some(v) = opts.underline_width { cp.underline_width = Some(v); }
if let Some(c) = opts.strike_color { cp.strikethru_color = Some(color_of(c)); cp.strikethru_color_null = Some(false); }
if let Some(e) = &opts.emphasis {
    cp.emphasis_marks = if e == "none" { None } else { Some(e.clone()) };
    cp.emphasis_marks_null = Some(e == "none");
}
if opts.shadow.is_some() || opts.shadow_color.is_some() || opts.shadow_offset.is_some() || opts.shadow_radius.is_some() || opts.shadow_opacity.is_some() {
    let mut sh = cp.shadow.unwrap_or_default();
    if let Some(v) = opts.shadow { sh.is_enabled = Some(v); }
    if let Some(c) = opts.shadow_color { sh.color = Some(color_of(c)); }
    if let Some(v) = opts.shadow_offset { sh.offset = Some(v); }
    if let Some(v) = opts.shadow_radius { sh.radius = Some(v); }
    if let Some(v) = opts.shadow_opacity { sh.opacity = Some(v); }
    if sh.is_enabled.is_none() { sh.is_enabled = Some(true); }
    cp.shadow = Some(sh);
    cp.shadow_null = Some(false);
}
if let Some(v) = opts.outline { cp.outline = Some(v); }
if let Some(v) = opts.baseline { cp.baseline_shift = Some(v); }
if let Some(v) = opts.tracking { cp.tracking = Some(v); }
if let Some(v) = &opts.underline {
    cp.underline = Some(match v.as_str() {
        "none" | "kNoUnderline" => 0,
        "single" | "kSingleUnderline" => 1,
        "double" | "kDoubleUnderline" => 2,
        "wavy" | "kWavyUnderline" => 3,
        other => other.parse::<i32>().map_err(|_| format!("未知下划线类型：{other}"))?,
    });
}
if let Some(v) = &opts.strikethru {
    cp.strikethru = Some(match v.as_str() {
        "none" | "kNoStrikethru" => 0,
        "single" | "kSingleStrikethru" => 1,
        "double" | "kDoubleStrikethru" => 2,
        "triple" | "kTripleStrikethru" => 3,
        other => other.parse::<i32>().map_err(|_| format!("未知删除线类型：{other}"))?,
    });
}
if let Some(v) = &opts.caps {
    cp.capitalization = Some(match v.as_str() {
        "none" | "kNoCaps" => 0,
        "all" | "kAllCaps" => 1,
        "small" | "kSmallCaps" => 2,
        "title" | "kTitled" => 3,
        other => other.parse::<i32>().map_err(|_| format!("未知大小写类型：{other}（可用 none/all/small/title 或 0..3）"))?,
    });
}
    Ok(())
}

pub fn style_text(
    src: &str,
    dst: &str,
    ref_str: &str,
    opts: &CharOpts,
    substr: Option<&str>,
) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let sid = storage_of(&map, ident)?;
    let (di, si, oi, mut st) = load_storage(&docs, sid)?;

    // 现有字符样式：优先取 range 表第一项的样式
    let style_id = st
        .table_char_style
        .as_ref()
        .and_then(|t| t.entries.first())
        .and_then(|e| e.object.as_ref())
        .map(|r| r.identifier);
    let mut cp = match style_id {
        Some(id) => merged_char_props(&map, id),
        None => tswp::CharacterStylePropertiesArchive::default(),
    };

    apply_char_opts(&mut cp, opts)?;

    let stylesheet = style_sheet_of_storage(&map, sid).or_else(|| style_id.and_then(|id| stylesheet_of(&map, id)));
    let base = base_char_style(&map);
    let new_id = max_ident(&docs) + 1;
    let cs = make_char_style(cp, base, stylesheet, &format!("kn 自定义字符 {new_id}"));
    let blob = cs.encode_to_vec();

    let full = st.text.join("");
    let text_len = full.chars().count();
    let (start, end) = match substr {
        Some(sub) => {
            let pos = full.find(sub).ok_or_else(|| format!("文字里找不到「{sub}」"))?;
            (full[..pos].chars().count(), full[..pos + sub.len()].chars().count())
        }
        None => (0, text_len),
    };
    let tbl = st.table_char_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
    apply_range(tbl, start, end, new_id, text_len);

    // 标题等占位符的文字样式实际在 table_para_style 里；Keynote 的做法是「新建段落样式 + 改引用」
    // 这里同步做一次：复制现有段落样式、改字号、改 storage 的引用
    // 若 storage 没有段落样式引用（如 insert-text 的新文本框），下面走 else 补建一个；
    // 否则 shape 的 style 会被写成字符样式，Keynote 判定无效、打不开（-609）
    let mut para_for_shape: Option<u64> = None;
    if let Some(para_ref) = st
        .table_para_style
        .as_ref()
        .and_then(|t| t.entries.first())
        .and_then(|e| e.object.as_ref())
        .map(|r| r.identifier)
    {
        if let Ok((ptype, base_msg)) = reflect::decode_ident(&map, para_ref) {
            if ptype == "TSWP.ParagraphStyleArchive" {
                let new_para_id = max_ident(&docs) + 2;
                let mut new_para = base_msg.clone();
                for (k, v) in [("char_properties.font_size", opts.size.map(|x| x.to_string())),
                               ("char_properties.font_name", opts.font.clone()),
                               ("char_properties.bold", opts.bold.map(|x| x.to_string())),
                               ("char_properties.outline", opts.outline.map(|x| x.to_string()))] {
                    if let Some(val) = v {
                        let _ = reflect::set_path(&mut new_para, k, &val);
                    }
                }
                let para_type_id = schema::type_id("TSWP.ParagraphStyleArchive").unwrap_or(0);
                if para_type_id != 0 {
                    let mut para_blob = new_para.encode_to_vec();
                    // 颜色：节点级写 f11.f7（font_color）+ f11.f46（同色副本）——reflect 无法直接写 Color message
                    if let Some((r0, g0, b0)) = opts.color {
                        if let Ok(mut pnodes) = crate::iwa::pb_parse_nodes(&para_blob) {
                            for n in pnodes.iter_mut() {
                                if n.field != 11 { continue }
                                let crate::iwa::NodeValue::Bytes(v) = &n.value else { continue };
                                let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
                                let color_block = vec![
                                    crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Varint(1) },
                                    crate::iwa::Node { field: 3, value: crate::iwa::NodeValue::F32(r0.to_le_bytes()) },
                                    crate::iwa::Node { field: 4, value: crate::iwa::NodeValue::F32(g0.to_le_bytes()) },
                                    crate::iwa::Node { field: 5, value: crate::iwa::NodeValue::F32(b0.to_le_bytes()) },
                                    crate::iwa::Node { field: 6, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                                    crate::iwa::Node { field: 12, value: crate::iwa::NodeValue::Varint(1) },
                                    crate::iwa::Node { field: 13, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                                ];
                                sub.retain(|x| x.field != 7);
                                sub.push(crate::iwa::Node { field: 7, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color_block)) });
                                sub.retain(|x| x.field != 46);
                                let f46 = vec![crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color_block)) }];
                                sub.push(crate::iwa::Node { field: 46, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&f46)) });
                                n.value = crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                                break;
                            }
                            para_blob = crate::iwa::pb_serialize_nodes(&pnodes);
                        }
                    }
                    let tpl2 = write::find_object(&docs, para_ref, "").map(|(d2, s2, _)| (d2, s2));
                    let tpl_obj = tpl2.and_then(|(d2, s2)| docs.get(d2).and_then(|d| d.segs.get(s2)).cloned());
                    append_object(&mut docs, di, para_type_id, para_blob, new_para_id, tpl_obj.as_ref());
                    // 改 storage 的 para_style 引用
                    if let Some(tbl2) = st.table_para_style.as_mut() {
                        if let Some(first) = tbl2.entries.first_mut() {
                            first.object = Some(tsp::Reference { identifier: new_para_id, ..Default::default() });
                        }
                    }
                    // 文本框：shape 的 shape_properties.paragraph_style 也指向新样式（渲染入口，2026-12-05 定位）
                    if let Some((shdi, shsi, shoi)) = locate_like_map(&docs, ident) {
                        if schema::type_name(docs[shdi].segs[shsi].meta[shoi].0) == Some("TSWP.ShapeInfoArchive") {
                            if let Ok(sinfo) = <tswp::ShapeInfoArchive as Message>::decode(docs[shdi].segs[shsi].objs[shoi].as_slice()) {
                                if let Some(style_ref) = &sinfo.super_.style {
                                    let sid2 = style_ref.identifier;
                                    if let Some((stdi, stsi, stoi)) = locate_like_map(&docs, sid2) {
                                        if let Ok(mut sstyle) = <tswp::ShapeStyleArchive as Message>::decode(docs[stdi].segs[stsi].objs[stoi].as_slice()) {
                                            if let Some(sp) = sstyle.shape_properties.as_mut() {
                                                if sp.paragraph_style.as_ref().map(|r| r.identifier) == Some(para_ref) {
                                                    sp.paragraph_style = Some(tsp::Reference { identifier: new_para_id, ..Default::default() });
                                                    docs[stdi].segs[stsi].objs[stoi] = sstyle.encode_to_vec();
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        // ① 文本框路径（2026-12-05 定位）：insert-text 的 shape，渲染走
        //    ShapeStylePropertiesArchive.paragraph_style（f11.f10），不是 storage.table_para_style。
        //    做法：新建段落样式（parent=原样式，只放改动属性）+ 改 shape 的引用。
        let mut handled_shape = false;
        if let Some((shdi, shsi, shoi)) = locate_like_map(&docs, ident) {
            let is_shape = schema::type_name(docs[shdi].segs[shsi].meta[shoi].0) == Some("TSWP.ShapeInfoArchive");
            if is_shape {
                if let Ok(sinfo) = <tswp::ShapeInfoArchive as Message>::decode(docs[shdi].segs[shsi].objs[shoi].as_slice()) {
                    if let Some(style_ref) = &sinfo.super_.style {
                        let style_id = style_ref.identifier;
                        if let Some((stdi, stsi, stoi)) = write::find_object(&docs, style_id, "") {
                            if let Ok(mut sstyle) = <tswp::ShapeStyleArchive as Message>::decode(docs[stdi].segs[stsi].objs[stoi].as_slice()) {
                                let old_para = sstyle.shape_properties.as_ref()
                                    .and_then(|p| p.paragraph_style.as_ref()).map(|r| r.identifier);
                                if let Some(old_para) = old_para {
                                    let pid = max_ident(&docs) + 2;
                                    let old_stylesheet = map.get(&old_para)
                                        .and_then(|(_t, b)| <tswp::ParagraphStyleArchive as Message>::decode(b.as_slice()).ok())
                                        .and_then(|p| p.super_.stylesheet.as_ref().map(|r| r.identifier));
                                    let mut sup = tss::StyleArchive::default();
                                    sup.parent = Some(tsp::Reference { identifier: old_para, ..Default::default() });
                                    sup.is_variation = Some(true);
                                    sup.stylesheet = old_stylesheet.map(|id| tsp::Reference { identifier: id, ..Default::default() });
                                    let mut pstyle = tswp::ParagraphStyleArchive { super_: sup, override_count: Some(1), ..Default::default() };
                                    let mut cp_min = tswp::CharacterStylePropertiesArchive::default();
                                    if let Some((r, g, b)) = opts.color { cp_min.font_color = Some(color_of((r, g, b))); }
                                    if let Some(v) = opts.size { cp_min.font_size = Some(v); }
                                    if let Some(v) = opts.bold { cp_min.bold = Some(v); }
                                    if let Some(v) = opts.italic { cp_min.italic = Some(v); }
                                    pstyle.char_properties = Some(cp_min);
                                    let mut ps_blob = pstyle.encode_to_vec();
                                    if let Some((r0, g0, b0)) = opts.color {
                                        if let Ok(mut nodes) = crate::iwa::pb_parse_nodes(&ps_blob) {
                                            for n in nodes.iter_mut() {
                                                if n.field != 11 { continue }
                                                let crate::iwa::NodeValue::Bytes(v) = &n.value else { continue };
                                                let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
                                                if sub.iter().any(|x| x.field == 46) { break }
                                                let color_block = vec![
                                                    crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Varint(1) },
                                                    crate::iwa::Node { field: 3, value: crate::iwa::NodeValue::F32(r0.to_le_bytes()) },
                                                    crate::iwa::Node { field: 4, value: crate::iwa::NodeValue::F32(g0.to_le_bytes()) },
                                                    crate::iwa::Node { field: 5, value: crate::iwa::NodeValue::F32(b0.to_le_bytes()) },
                                                    crate::iwa::Node { field: 6, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                                                    crate::iwa::Node { field: 12, value: crate::iwa::NodeValue::Varint(1) },
                                                    crate::iwa::Node { field: 13, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                                                ];
                                                let f46 = vec![crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color_block)) }];
                                                sub.push(crate::iwa::Node { field: 46, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&f46)) });
                                                n.value = crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                                                break;
                                            }
                                            ps_blob = crate::iwa::pb_serialize_nodes(&nodes);
                                        }
                                    }
                                    if let Some(tid) = schema::type_id("TSWP.ParagraphStyleArchive") {
                                        append_object(&mut docs, shdi, tid, ps_blob, pid, None);
                                        if let Some(sp) = sstyle.shape_properties.as_mut() {
                                            sp.paragraph_style = Some(tsp::Reference { identifier: pid, ..Default::default() });
                                        }
                                        docs[stdi].segs[stsi].objs[stoi] = sstyle.encode_to_vec();
                                        let tbl2 = st.table_para_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
                                        tbl2.entries.push(tswp::object_attribute_table::ObjectAttribute {
                                            character_index: 0,
                                            object: Some(tsp::Reference { identifier: pid, ..Default::default() }),
                                        });
                                        para_for_shape = Some(pid);
                                        handled_shape = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // ② 原逻辑（非文本框 / 文本框路径未命中）：补建 storage 段落样式
        if !handled_shape {
        // 没有段落样式：补建「最小改动」段落样式（-609 修复 + 渲染修复）。
        // 2026-12-05 从 textstyle::apply（body 生效路径）移植：
        //   ① 不设名字、is_variation=true
        //   ② char_properties 只放改动属性（塞入合并后的全部属性 Keynote 拒绝渲染）
        //   ③ f11.f46 补一份与 f7 相同的颜色块（对照样本实测：缺了不认）
        let pid = max_ident(&docs) + 2;
        let mut sup = tss::StyleArchive::default();
        sup.is_variation = Some(true);
        sup.stylesheet = stylesheet.map(|id| tsp::Reference { identifier: id, ..Default::default() });
        let mut pstyle = tswp::ParagraphStyleArchive { super_: sup, override_count: Some(1), ..Default::default() };
        let mut cp_min = tswp::CharacterStylePropertiesArchive::default();
        if let Some((r, g, b)) = opts.color { cp_min.font_color = Some(color_of((r, g, b))); }
        if let Some(v) = opts.size { cp_min.font_size = Some(v); }
        if let Some(v) = opts.bold { cp_min.bold = Some(v); }
        if let Some(v) = opts.italic { cp_min.italic = Some(v); }
        pstyle.char_properties = Some(cp_min);
        let mut ps_blob = pstyle.encode_to_vec();
        if let Some((r0, g0, b0)) = opts.color {
            if let Ok(mut nodes) = crate::iwa::pb_parse_nodes(&ps_blob) {
                for n in nodes.iter_mut() {
                    if n.field != 11 { continue }
                    let crate::iwa::NodeValue::Bytes(v) = &n.value else { continue };
                    let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
                    if sub.iter().any(|x| x.field == 46) { break }
                    let color_block = vec![
                        crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Varint(1) },
                        crate::iwa::Node { field: 3, value: crate::iwa::NodeValue::F32(r0.to_le_bytes()) },
                        crate::iwa::Node { field: 4, value: crate::iwa::NodeValue::F32(g0.to_le_bytes()) },
                        crate::iwa::Node { field: 5, value: crate::iwa::NodeValue::F32(b0.to_le_bytes()) },
                        crate::iwa::Node { field: 6, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                        crate::iwa::Node { field: 12, value: crate::iwa::NodeValue::Varint(1) },
                        crate::iwa::Node { field: 13, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                    ];
                    let f46 = vec![crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color_block)) }];
                    sub.push(crate::iwa::Node { field: 46, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&f46)) });
                    n.value = crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                    break;
                }
                ps_blob = crate::iwa::pb_serialize_nodes(&nodes);
            }
        }
        if let Some(tid) = schema::type_id("TSWP.ParagraphStyleArchive") {
            append_object(&mut docs, di, tid, ps_blob, pid, None);
            let tbl2 = st.table_para_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
            tbl2.entries.push(tswp::object_attribute_table::ObjectAttribute {
                character_index: 0,
                object: Some(tsp::Reference { identifier: pid, ..Default::default() }),
            });
            para_for_shape = Some(pid);
        }
        }
    }
    docs[di].segs[si].objs[oi] = st.encode_to_vec();

    let type_id = schema::type_id("TSWP.CharacterStyleArchive").ok_or("registry 缺 CharacterStyleArchive")?;
    let template = style_id.and_then(|sid| write::find_object(&docs, sid, "").map(|(d2, s2, _)| (d2, s2)));
    let tpl = template.and_then(|(d2, s2)| docs.get(d2).and_then(|d| d.segs.get(s2)).cloned());
    append_object(&mut docs, di, type_id, blob, new_id, tpl.as_ref());
    write::save_docs(src, dst, &docs)?;
    // 有补建的段落样式时返回它（shape 的 style 必须指向段落/形状样式，-609 修复）
    Ok(para_for_shape.unwrap_or(new_id))
}

/// 段落属性选项。
#[derive(Default)]
pub struct ParaOpts {
    pub align: Option<String>,
    pub line_spacing: Option<f32>,
    pub line_spacing_mode: Option<String>,
    pub space_before: Option<f32>,
    pub space_after: Option<f32>,
    pub left_indent: Option<f32>,
    pub right_indent: Option<f32>,
    pub first_line_indent: Option<f32>,
    pub keep_together: Option<bool>,
    pub keep_with_next: Option<bool>,
    pub page_break_before: Option<bool>,
    pub widow_control: Option<bool>,
    pub hyphenate: Option<bool>,
    /// 段落背景色（#RRGGBB）——写 para_properties.fill
    pub fill: Option<String>,
}

/// 把 ParaOpts 应用到段落属性上（从 `style_para` 抽出，供单页/批量共用）。
fn apply_para_opts(pp: &mut tswp::ParagraphStylePropertiesArchive, opts: &ParaOpts) -> Result<(), String> {
if let Some(v) = &opts.align {
    pp.alignment = Some(match v.as_str() {
        "left" | "TATvalue0" | "0" => 0,
        "right" | "TATvalue1" | "1" => 1,
        "center" | "TATvalue2" | "2" => 2,
        "justify" | "TATvalue3" | "3" => 3,
        other => other.parse::<i32>().map_err(|_| format!("未知对齐：{other}"))?,
    });
}
if let Some(v) = opts.line_spacing {
    let mut ls = pp.line_spacing.unwrap_or_default();
    ls.amount = Some(v);
    if let Some(m) = &opts.line_spacing_mode {
        ls.mode = Some(match m.as_str() {
            "relative" | "kRelativeLineSpacing" => 0,
            "minimum" | "kMinimumLineSpacing" => 1,
            "exact" | "kExactLineSpacing" => 2,
            "maximum" | "kMaximumLineSpacing" => 3,
            "between" | "kSpaceBetweenLineSpacing" => 4,
            other => other.parse::<i32>().map_err(|_| format!("未知行距模式：{other}"))?,
        });
    }
    pp.line_spacing = Some(ls);
    pp.line_spacing_null = Some(false);
}
if let Some(v) = opts.space_before { pp.space_before = Some(v); }
if let Some(v) = opts.space_after { pp.space_after = Some(v); }
if let Some(v) = opts.left_indent { pp.left_indent = Some(v); }
if let Some(v) = opts.right_indent { pp.right_indent = Some(v); }
if let Some(v) = opts.first_line_indent { pp.first_line_indent = Some(v); }
if let Some(v) = opts.keep_together { pp.keep_lines_together = Some(v); }
if let Some(v) = opts.keep_with_next { pp.keep_with_next = Some(v); }
if let Some(v) = opts.page_break_before { pp.page_break_before = Some(v); }
if let Some(v) = opts.widow_control { pp.widow_control = Some(v); }
if let Some(v) = opts.hyphenate { pp.hyphenate = Some(v); }
if let Some(v) = &opts.fill {
    let (r, g, b) = rgb(v)?;
    pp.fill = Some(crate::tsp::Color {
        model: 1,
        r: Some(r), g: Some(g), b: Some(b),
        a: Some(1.0),
        rgbspace: Some(1),
        ..Default::default()
    });
    pp.fill_null = Some(false);
}
    Ok(())
}

pub fn style_para(
    src: &str,
    dst: &str,
    ref_str: &str,
    opts: &ParaOpts,
    substr: Option<&str>,
) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let sid = storage_of(&map, ident)?;
    let (di, si, oi, mut st) = load_storage(&docs, sid)?;

    let style_id = st
        .table_para_style
        .as_ref()
        .and_then(|t| t.entries.first())
        .and_then(|e| e.object.as_ref())
        .map(|r| r.identifier);
    let mut pp = match style_id {
        Some(id) => merged_para_props(&map, id),
        None => tswp::ParagraphStylePropertiesArchive::default(),
    };

    apply_para_opts(&mut pp, opts)?;

    let stylesheet = style_sheet_of_storage(&map, sid).or_else(|| style_id.and_then(|id| stylesheet_of(&map, id)));
    // 2026-12-07 修复：parent 必须指向**原样式**而不是文档的「无」基础样式。
    // 否则新样式只带段落属性（对齐/行距），字符属性（字号/字体/颜色）全部丢失——
    // 用户改行距时字号会莫名变小。parent 指向原样式后，字符属性从它继承。
    let base = style_id.or_else(|| base_para_style(&map));
    let new_id = max_ident(&docs) + 1;
    let ps = make_para_style(pp, base, stylesheet, &format!("kn 自定义段落 {new_id}"));
    let blob = ps.encode_to_vec();

    let full = st.text.join("");
    let text_len = full.chars().count();
    let (start, end) = match substr {
        Some(sub) => {
            let pos = full.find(sub).ok_or_else(|| format!("文字里找不到「{sub}」"))?;
            (full[..pos].chars().count(), full[..pos + sub.len()].chars().count())
        }
        None => (0, text_len),
    };
    let tbl = st.table_para_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
    apply_range(tbl, start, end, new_id, text_len);
    docs[di].segs[si].objs[oi] = st.encode_to_vec();

    let type_id = schema::type_id("TSWP.ParagraphStyleArchive").ok_or("registry 缺 ParagraphStyleArchive")?;
    let template = style_id.and_then(|sid| write::find_object(&docs, sid, "").map(|(d2, s2, _)| (d2, s2)));
    let tpl = template.and_then(|(d2, s2)| docs.get(d2).and_then(|d| d.segs.get(s2)).cloned());
    append_object(&mut docs, di, type_id, blob, new_id, tpl.as_ref());
    write::save_docs(src, dst, &docs)?;
    Ok(new_id)
}

/// 批量对多页的正文应用同一组**字符**选项：一次读、一次写（2026-12-07，同 `para_pages` 思路）。
pub fn char_pages(
    src: &str,
    dst: &str,
    pages: &[usize],
    opts: &CharOpts,
) -> Result<usize, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let type_id = schema::type_id("TSWP.CharacterStyleArchive").ok_or("registry 缺 CharacterStyleArchive")?;
    let mut next_id = max_ident(&docs) + 1;
    let mut done = 0usize;
    for &pg in pages {
        if pg == 0 || pg > slides.len() { return Err(format!("页码越界：{pg}（1..{}）", slides.len())) }
        let sa = &slides[pg - 1];
        let Some(body_id) = sa.body_placeholder.as_ref().map(|r| r.identifier) else { continue };
        let Ok(sid) = storage_of(&map, body_id) else { continue };
        let Ok((di, si, oi, mut st)) = load_storage(&docs, sid) else { continue };

        let style_id = st.table_char_style.as_ref()
            .and_then(|t| t.entries.first())
            .and_then(|e| e.object.as_ref())
            .map(|r| r.identifier);
        let mut cp = match style_id { Some(id) => merged_char_props(&map, id), None => tswp::CharacterStylePropertiesArchive::default() };
        apply_char_opts(&mut cp, opts)?;
        let stylesheet = style_sheet_of_storage(&map, sid).or_else(|| style_id.and_then(|id| stylesheet_of(&map, id)));
        let base = base_char_style(&map);
        let new_id = next_id;
        next_id += 1;
        let cs = make_char_style(cp, base, stylesheet, &format!("kn 批量字符 {new_id}"));
        let blob = cs.encode_to_vec();

        let text_len = st.text.iter().map(|t| t.chars().count()).sum::<usize>();
        let tbl = st.table_char_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
        apply_range(tbl, 0, text_len, new_id, text_len);
        docs[di].segs[si].objs[oi] = st.encode_to_vec();

        let template = style_id.and_then(|sid| write::find_object(&docs, sid, "").map(|(d2, s2, _)| (d2, s2)));
        let tpl = template.and_then(|(d2, s2)| docs.get(d2).and_then(|d| d.segs.get(s2)).cloned());
        append_object(&mut docs, di, type_id, blob, new_id, tpl.as_ref());
        done += 1;
    }
    write::save_docs(src, dst, &docs)?;
    Ok(done)
}

/// 批量对多页的正文应用同一组段落选项：**一次读、一次写**（2026-12-07 性能优化）。
///
/// `kn para` 每改一页都要读+写整个文档（0.64 秒/页）；本函数对 N 页只做一次，
/// 理论上快 50 倍（实测见 docs/verification-status 的性能记录）。
pub fn para_pages(
    src: &str,
    dst: &str,
    pages: &[usize],
    opts: &ParaOpts,
) -> Result<usize, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let type_id = schema::type_id("TSWP.ParagraphStyleArchive").ok_or("registry 缺 ParagraphStyleArchive")?;
    let mut next_id = max_ident(&docs) + 1;
    let mut done = 0usize;
    for &pg in pages {
        if pg == 0 || pg > slides.len() { return Err(format!("页码越界：{pg}（1..{}）", slides.len())) }
        let sa = &slides[pg - 1];
        // 取该页 body 占位符的存储
        let Some(body_id) = sa.body_placeholder.as_ref().map(|r| r.identifier) else { continue };
        let Ok(sid) = storage_of(&map, body_id) else { continue };
        let Ok((di, si, oi, mut st)) = load_storage(&docs, sid) else { continue };

        let style_id = st.table_para_style.as_ref()
            .and_then(|t| t.entries.first())
            .and_then(|e| e.object.as_ref())
            .map(|r| r.identifier);
        let mut pp = match style_id { Some(id) => merged_para_props(&map, id), None => tswp::ParagraphStylePropertiesArchive::default() };
        apply_para_opts(&mut pp, opts)?;
        let stylesheet = style_sheet_of_storage(&map, sid).or_else(|| style_id.and_then(|id| stylesheet_of(&map, id)));
        let base = style_id.or_else(|| base_para_style(&map));
        let new_id = next_id;
        next_id += 1;
        let ps = make_para_style(pp, base, stylesheet, &format!("kn 批量段落 {new_id}"));
        let blob = ps.encode_to_vec();

        let text_len = st.text.iter().map(|t| t.chars().count()).sum::<usize>();
        let tbl = st.table_para_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
        apply_range(tbl, 0, text_len, new_id, text_len);
        docs[di].segs[si].objs[oi] = st.encode_to_vec();

        let template = style_id.and_then(|sid| write::find_object(&docs, sid, "").map(|(d2, s2, _)| (d2, s2)));
        let tpl = template.and_then(|(d2, s2)| docs.get(d2).and_then(|d| d.segs.get(s2)).cloned());
        append_object(&mut docs, di, type_id, blob, new_id, tpl.as_ref());
        done += 1;
    }
    write::save_docs(src, dst, &docs)?;
    Ok(done)
}

/// 一次读写同时改多页的**段落 + 字符**样式（2026-12-07，批量能力的最终形态）。
///
/// `para_pages` + `char_pages` 各要读+写一次；本函数合成一次，再省一半 I/O。
pub fn restyle_pages(
    src: &str,
    dst: &str,
    pages: &[usize],
    para_opts: &ParaOpts,
    char_opts: &CharOpts,
    dry_run: bool,
) -> Result<(usize, usize), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    let para_tid = schema::type_id("TSWP.ParagraphStyleArchive").ok_or("registry 缺 ParagraphStyleArchive")?;
    let char_tid = schema::type_id("TSWP.CharacterStyleArchive").ok_or("registry 缺 CharacterStyleArchive")?;
    let mut next_id = max_ident(&docs) + 1;
    let (mut n_para, mut n_char) = (0usize, 0usize);
    for &pg in pages {
        if pg == 0 || pg > slides.len() { return Err(format!("页码越界：{pg}（1..{}）", slides.len())) }
        let sa = &slides[pg - 1];
        let Some(body_id) = sa.body_placeholder.as_ref().map(|r| r.identifier) else { continue };
        let Ok(sid) = storage_of(&map, body_id) else { continue };
        let Ok((di, si, oi, mut st)) = load_storage(&docs, sid) else { continue };
        let text_len = st.text.iter().map(|t| t.chars().count()).sum::<usize>();

        // --- 段落样式 ---
        let pstyle = st.table_para_style.as_ref().and_then(|t| t.entries.first()).and_then(|e| e.object.as_ref()).map(|r| r.identifier);
        if pstyle.is_some() || para_opts.align.is_some() || para_opts.first_line_indent.is_some() || para_opts.line_spacing.is_some() {
            let mut pp = match pstyle { Some(id) => merged_para_props(&map, id), None => tswp::ParagraphStylePropertiesArchive::default() };
            apply_para_opts(&mut pp, para_opts)?;
            let ss = style_sheet_of_storage(&map, sid).or_else(|| pstyle.and_then(|id| stylesheet_of(&map, id)));
            let base = pstyle.or_else(|| base_para_style(&map));
            let nid = next_id; next_id += 1;
            let mut blob = make_para_style(pp, base, ss, &format!("kn 批量段落 {nid}")).encode_to_vec();
            // 2026-12-07 修复：占位符的**字符属性**（尤其颜色）在段落样式的 char_properties 上，
            // 只写 table_char_style 对 title/body 不生效（详见 round 95 的验证记录）。
            // 字号/字体/粗体走 reflect；颜色 reflect 写不了 Color message，走字节级 f11.f7 + f11.f46。
            if char_opts.size.is_some() || char_opts.font.is_some() || char_opts.bold.is_some() {
                if let Ok(mut pnodes) = crate::iwa::pb_parse_nodes(&blob) {
                    for n in pnodes.iter_mut() {
                        if n.field != 11 { continue }
                        let crate::iwa::NodeValue::Bytes(v) = &n.value else { continue };
                        let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
                        let seti = |sub: &mut Vec<crate::iwa::Node>, f: u64, val: crate::iwa::NodeValue| {
                            match sub.iter_mut().find(|x| x.field == f) {
                                Some(x) => x.value = val,
                                None => sub.push(crate::iwa::Node { field: f, value: val }),
                            }
                        };
                        if let Some(sz) = char_opts.size {
                            seti(&mut sub, 1, crate::iwa::NodeValue::F32(sz.to_le_bytes()));
                        }
                        if let Some(b) = char_opts.bold {
                            seti(&mut sub, 8, crate::iwa::NodeValue::Varint(if b { 1 } else { 0 }));
                        }
                        n.value = crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                        break;
                    }
                    blob = crate::iwa::pb_serialize_nodes(&pnodes);
                }
            }
            if let Some((r0, g0, b0)) = char_opts.color {
                if let Ok(mut pnodes) = crate::iwa::pb_parse_nodes(&blob) {
                    for n in pnodes.iter_mut() {
                        if n.field != 11 { continue }
                        let crate::iwa::NodeValue::Bytes(v) = &n.value else { continue };
                        let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
                        let color_block = vec![
                            crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Varint(1) },
                            crate::iwa::Node { field: 3, value: crate::iwa::NodeValue::F32(r0.to_le_bytes()) },
                            crate::iwa::Node { field: 4, value: crate::iwa::NodeValue::F32(g0.to_le_bytes()) },
                            crate::iwa::Node { field: 5, value: crate::iwa::NodeValue::F32(b0.to_le_bytes()) },
                            crate::iwa::Node { field: 6, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                            crate::iwa::Node { field: 12, value: crate::iwa::NodeValue::Varint(1) },
                            crate::iwa::Node { field: 13, value: crate::iwa::NodeValue::F32(1.0f32.to_le_bytes()) },
                        ];
                        sub.retain(|x| x.field != 7);
                        sub.push(crate::iwa::Node { field: 7, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color_block)) });
                        sub.retain(|x| x.field != 46);
                        let f46 = vec![crate::iwa::Node { field: 1, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color_block)) }];
                        sub.push(crate::iwa::Node { field: 46, value: crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&f46)) });
                        n.value = crate::iwa::NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                        break;
                    }
                    blob = crate::iwa::pb_serialize_nodes(&pnodes);
                }
            }
            let tbl = st.table_para_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
            apply_range(tbl, 0, text_len, nid, text_len);
            let tpl = pstyle.and_then(|id| write::find_object(&docs, id, "").map(|(d2, s2, _)| (d2, s2)))
                .and_then(|(d2, s2)| docs.get(d2).and_then(|d| d.segs.get(s2)).cloned());
            append_object(&mut docs, di, para_tid, blob, nid, tpl.as_ref());
            // 第 3 步：shape 的 shape_properties.paragraph_style 也要改指向新样式（这才是渲染入口，
            // 2026-12-05 定位；round 95 验证发现只做前两步时颜色/字号对占位符不生效）
            if let Some(old_pid) = pstyle {
                if let Some((shdi, shsi, shoi)) = locate_like_map(&docs, body_id) {
                    if schema::type_name(docs[shdi].segs[shsi].meta[shoi].0) == Some("TSWP.ShapeInfoArchive") {
                        if let Ok(sinfo) = <tswp::ShapeInfoArchive as Message>::decode(docs[shdi].segs[shsi].objs[shoi].as_slice()) {
                            if let Some(style_ref) = &sinfo.super_.style {
                                let sid2 = style_ref.identifier;
                                if let Some((stdi, stsi, stoi)) = locate_like_map(&docs, sid2) {
                                    if let Ok(mut sstyle) = <tswp::ShapeStyleArchive as Message>::decode(docs[stdi].segs[stsi].objs[stoi].as_slice()) {
                                        if let Some(sp) = sstyle.shape_properties.as_mut() {
                                            if sp.paragraph_style.as_ref().map(|r| r.identifier) == Some(old_pid) {
                                                sp.paragraph_style = Some(tsp::Reference { identifier: nid, ..Default::default() });
                                                docs[stdi].segs[stsi].objs[stoi] = sstyle.encode_to_vec();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            n_para += 1;
        }

        // --- 字符样式 ---
        let cstyle = st.table_char_style.as_ref().and_then(|t| t.entries.first()).and_then(|e| e.object.as_ref()).map(|r| r.identifier);
        if cstyle.is_some() || char_opts.size.is_some() || char_opts.color.is_some() {
            let mut cp = match cstyle { Some(id) => merged_char_props(&map, id), None => tswp::CharacterStylePropertiesArchive::default() };
            apply_char_opts(&mut cp, char_opts)?;
            let ss = style_sheet_of_storage(&map, sid).or_else(|| cstyle.and_then(|id| stylesheet_of(&map, id)));
            let base = base_char_style(&map);
            let nid = next_id; next_id += 1;
            let blob = make_char_style(cp, base, ss, &format!("kn 批量字符 {nid}")).encode_to_vec();
            let tbl = st.table_char_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
            apply_range(tbl, 0, text_len, nid, text_len);
            let tpl = cstyle.and_then(|id| write::find_object(&docs, id, "").map(|(d2, s2, _)| (d2, s2)))
                .and_then(|(d2, s2)| docs.get(d2).and_then(|d| d.segs.get(s2)).cloned());
            append_object(&mut docs, di, char_tid, blob, nid, tpl.as_ref());
            n_char += 1;
        }
        docs[di].segs[si].objs[oi] = st.encode_to_vec();
    }
    // 2026-12-08：--dry-run 时只统计不写盘
    if dry_run {
        return Ok((n_para, n_char));
    }
    write::save_docs(src, dst, &docs)?;
    Ok((n_para, n_char))
}

/// 文本所在形状对象（占位符取其 ShapeInfoArchive）。
pub fn shape_of(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    ident: u64,
) -> Result<u64, String> {
    let (t, b) = map.get(&ident).ok_or("对象不存在")?;
    match schema::type_name(*t) {
        Some("TSWP.ShapeInfoArchive") => Ok(ident),
        Some("KN.PlaceholderArchive") => {
            let ph = <crate::kn::PlaceholderArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
            let _ = &ph;
            // PlaceholderArchive 的 super 是内嵌 ShapeInfoArchive，不是引用；
            // 占位符本身即 drawable，样式在 slide 级。用自身 ident 兜底。
            Ok(ident)
        }
        other => Err(format!("{other:?} 不是文本形状")),
    }
}

/// 文本分栏：设置所属形状样式的 columns。
pub fn set_columns(src: &str, dst: &str, ref_str: &str, count: u32, gap: Option<f32>, widths: Option<&[f32]>) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let shape_id = shape_of(&map, ident)?;
    let (shape_type, shape_msg) = reflect::decode_ident(&map, shape_id)?;

    // 取样式引用（形状或占位符的父级链）
    let style_id = style_ref_of(&shape_msg, &shape_type)?;
    let (style_type, mut style_msg) = reflect::decode_ident(&map, style_id)?;
    if !style_type.starts_with("TSWP.ShapeStyle") {
        return Err(format!("{style_type} 不支持分栏"));
    }
    reflect::set_path(&mut style_msg, "shape_properties.columns_null", "false")?;
    if let Some(ws) = widths {
        // 不等宽分栏：首个宽度 + 后续 (gap,width)
        if ws.is_empty() { return Err("widths 不能为空".into()) }
        let g = gap.unwrap_or(0.2);
        reflect::set_path(&mut style_msg, "shape_properties.columns.non_equal_columns.first", &ws[0].to_string())?;
        let col_field = style_msg
            .descriptor()
            .get_field_by_name("shape_properties")
            .ok_or("缺 shape_properties")?;
        let sp_md = match col_field.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("shape_properties 不是结构体".into()),
        };
        let mut sp = match style_msg.get_field(&col_field).as_ref() {
            prost_reflect::Value::Message(m) => m.clone(),
            _ => prost_reflect::DynamicMessage::new(sp_md),
        };
        let cols_field = sp.descriptor().get_field_by_name("columns").ok_or("缺 columns")?;
        let cols_md = match cols_field.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("columns 不是结构体".into()),
        };
        let mut cols = match sp.get_field(&cols_field).as_ref() {
            prost_reflect::Value::Message(m) => m.clone(),
            _ => prost_reflect::DynamicMessage::new(cols_md),
        };
        let ne_field = cols.descriptor().get_field_by_name("non_equal_columns").ok_or("缺 non_equal_columns")?;
        let ne_md = match ne_field.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("non_equal_columns 不是结构体".into()),
        };
        let mut ne = prost_reflect::DynamicMessage::new(ne_md);
        ne.set_field_by_name("first", prost_reflect::Value::F32(ws[0]));
        let follow_field = ne.descriptor().get_field_by_name("following").ok_or("缺 following")?;
        let fw_md = match follow_field.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("following 不是结构体".into()),
        };
        let mut items = Vec::new();
        for w in &ws[1..] {
            let mut it = prost_reflect::DynamicMessage::new(fw_md.clone());
            it.set_field_by_name("gap", prost_reflect::Value::F32(g));
            it.set_field_by_name("width", prost_reflect::Value::F32(*w));
            items.push(prost_reflect::Value::Message(it));
        }
        ne.set_field(&follow_field, prost_reflect::Value::List(items));
        cols.set_field(&ne_field, prost_reflect::Value::Message(ne));
        sp.set_field(&cols_field, prost_reflect::Value::Message(cols));
        style_msg.set_field(&col_field, prost_reflect::Value::Message(sp));
        let new_id = max_ident(&docs) + 1;
        let type_id = schema::type_id(&style_type).ok_or("registry 缺形状样式")?;
        let blob = style_msg.encode_to_vec();
        let (sdi, ssi, _soi) = write::find_object(&docs, style_id, "").ok_or("找不到形状样式")?;
        let tpl = docs[sdi].segs[ssi].clone();
        append_object(&mut docs, sdi, type_id, blob, new_id, Some(&tpl));
        if let Some(ss) = reflect::get_path(&style_msg, "super.stylesheet.identifier").ok().and_then(|v| v.as_u64()) {
            let (d2, s2, o2) = write::find_object(&docs, ss, "").ok_or("找不到样式表")?;
            let mut sheet = <crate::tss::StylesheetArchive as Message>::decode(docs[d2].segs[s2].objs[o2].as_slice())
                .map_err(|e| e.to_string())?;
            if !sheet.styles.iter().any(|r| r.identifier == new_id) {
                sheet.styles.push(tsp::Reference { identifier: new_id, ..Default::default() });
            }
            docs[d2].segs[s2].objs[o2] = sheet.encode_to_vec();
        }
        let mut shape2 = shape_msg.clone();
        let path = if shape_type == "TSWP.ShapeInfoArchive" { "super.style.identifier" } else { "style.identifier" };
        reflect::set_path(&mut shape2, path, &new_id.to_string())?;
        let (di, si, oi) = write::find_object(&docs, shape_id, "").ok_or("找不到形状")?;
        docs[di].segs[si].objs[oi] = shape2.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        return Ok(new_id);
    }
    reflect::set_path(&mut style_msg, "shape_properties.columns.equal_columns.count", &count.to_string())?;
    if let Some(g) = gap {
        reflect::set_path(&mut style_msg, "shape_properties.columns.equal_columns.gap", &g.to_string())?;
    }

    let new_id = max_ident(&docs) + 1;
    let type_id = schema::type_id(&style_type).ok_or("registry 缺形状样式")?;
    let blob = style_msg.encode_to_vec();
    let (sdi, ssi, _soi) = write::find_object(&docs, style_id, "").ok_or("找不到形状样式")?;
    let tpl = docs[sdi].segs[ssi].clone();
    append_object(&mut docs, sdi, type_id, blob, new_id, Some(&tpl));
    if let Some(ss) = reflect::get_path(&style_msg, "super.stylesheet.identifier").ok().and_then(|v| v.as_u64()) {
        let (d2, s2, o2) = write::find_object(&docs, ss, "").ok_or("找不到样式表")?;
        let mut sheet = <crate::tss::StylesheetArchive as Message>::decode(docs[d2].segs[s2].objs[o2].as_slice())
            .map_err(|e| e.to_string())?;
        if !sheet.styles.iter().any(|r| r.identifier == new_id) {
            sheet.styles.push(tsp::Reference { identifier: new_id, ..Default::default() });
        }
        docs[d2].segs[s2].objs[o2] = sheet.encode_to_vec();
    }
    // 写回形状的样式引用
    let path = match shape_type.as_str() {
        "TSWP.ShapeInfoArchive" => "super.style.identifier",
        // 占位符没有自己的 style 字段：Placeholder.super[ShapeInfo].super[Shape].style
        "KN.PlaceholderArchive" => "super.super.style.identifier",
        _ => "style.identifier",
    };
    let mut shape2 = shape_msg.clone();
    reflect::set_path(&mut shape2, path, &new_id.to_string())?;
    let (di, si, oi) = write::find_object(&docs, shape_id, "").ok_or("找不到形状")?;
    docs[di].segs[si].objs[oi] = shape2.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(new_id)
}

fn style_ref_of(msg: &prost_reflect::DynamicMessage, type_name: &str) -> Result<u64, String> {
    let candidates = match type_name {
        "TSWP.ShapeInfoArchive" => vec!["super.style.identifier"],
        // PlaceholderArchive.super 是 TSWP.ShapeInfoArchive，样式再往下一层在
        // TSD.ShapeArchive 上：super.super.style.identifier（2026-12-04 用 schema 确认）。
        "KN.PlaceholderArchive" => vec![
            "super.super.style.identifier",
            "super.style.identifier",
            "style.identifier",
        ],
        _ => vec!["style.identifier"],
    };
    for p in candidates {
        if let Ok(v) = reflect::get_path(msg, p) {
            if let Some(id) = v.as_u64() {
                return Ok(id);
            }
        }
    }
    Err(format!(
        "该对象没有样式引用（{type_name}）。若是占位符（placeholder），请改用它内部的文本对象 ref，\
         例如 `kn refs <deck>` 找到对应的 shape/text ident 后用 `object:<ident>`"
    ))
}

/// 给文本段落套用已有列表样式。
pub fn set_list(src: &str, dst: &str, ref_str: &str, list_style_id: u64) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let sid = storage_of(&map, ident)?;
    let (di, si, oi, mut st) = load_storage(&docs, sid)?;

    let para_id = st
        .table_para_style
        .as_ref()
        .and_then(|t| t.entries.first())
        .and_then(|e| e.object.as_ref())
        .map(|r| r.identifier)
        .ok_or("该文本没有段落样式记录")?;
    let (_pt, mut para_msg) = reflect::decode_ident(&map, para_id)?;
    reflect::set_path(&mut para_msg, "para_properties.list_style_null", "false")?;
    reflect::set_path(&mut para_msg, "para_properties.list_style.identifier", &list_style_id.to_string())?;

    let new_id = max_ident(&docs) + 1;
    let blob = para_msg.encode_to_vec();
    let type_id = schema::type_id("TSWP.ParagraphStyleArchive").ok_or("registry 缺段落样式")?;
    let (pdi, psi, _poi) = write::find_object(&docs, para_id, "").ok_or("找不到段落样式")?;
    let tpl = docs[pdi].segs[psi].clone();
    append_object(&mut docs, pdi, type_id, blob, new_id, Some(&tpl));

    let full = st.text.join("");
    let text_len = full.chars().count();
    let tbl = st.table_para_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
    apply_range(tbl, 0, text_len, new_id, text_len);
    docs[di].segs[si].objs[oi] = st.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(new_id)
}

/// 设置段落制表位。spec 形如 "1.0:left,2.5:right:dot"（位置:对齐[:前导符]）。
pub fn set_tabs(src: &str, dst: &str, ref_str: &str, spec: &str) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let sid = storage_of(&map, ident)?;
    let (di, si, oi, mut st) = load_storage(&docs, sid)?;

    let para_id = st
        .table_para_style
        .as_ref()
        .and_then(|t| t.entries.first())
        .and_then(|e| e.object.as_ref())
        .map(|r| r.identifier)
        .ok_or("该文本没有段落样式记录")?;
    let (_pt, mut para_msg) = reflect::decode_ident(&map, para_id)?;

    // 构造 tabs 列表
    let tabs_field = para_msg
        .descriptor()
        .get_field_by_name("para_properties")
        .ok_or("缺 para_properties")?;
    let pp_md = match tabs_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("para_properties 不是结构体".into()),
    };
    let mut pp = match para_msg.get_field(&tabs_field).as_ref() {
        prost_reflect::Value::Message(m) => m.clone(),
        _ => prost_reflect::DynamicMessage::new(pp_md),
    };
    let tabs_outer = pp.descriptor().get_field_by_name("tabs").ok_or("缺 tabs")?;
    let tabs_md = match tabs_outer.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("tabs 不是结构体".into()),
    };
    let mut tabs = prost_reflect::DynamicMessage::new(tabs_md);
    let list_field = tabs.descriptor().get_field_by_name("tabs").ok_or("缺 tabs 列表")?;
    let tab_md = match list_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("tab 不是结构体".into()),
    };
    let mut items = Vec::new();
    for part in spec.split(',').filter(|s| !s.trim().is_empty()) {
        let segs: Vec<&str> = part.trim().split(':').collect();
        let pos: f32 = segs[0].parse().map_err(|_| format!("制表位位置不是数字：{}", segs[0]))?;
        let align = match segs.get(1).copied().unwrap_or("left") {
            "left" => 0,
            "center" => 1,
            "right" => 2,
            "decimal" => 3,
            other => return Err(format!("未知对齐：{other}")),
        };
        let mut tab = prost_reflect::DynamicMessage::new(tab_md.clone());
        tab.set_field_by_name("position", prost_reflect::Value::F32(pos));
        tab.set_field_by_name("alignment", prost_reflect::Value::EnumNumber(align));
        if let Some(leader) = segs.get(2) {
            tab.set_field_by_name("leader", prost_reflect::Value::String(leader.to_string()));
        }
        items.push(prost_reflect::Value::Message(tab));
    }
    tabs.set_field(&list_field, prost_reflect::Value::List(items));
    pp.set_field(&tabs_outer, prost_reflect::Value::Message(tabs));
    para_msg.set_field(&tabs_field, prost_reflect::Value::Message(pp));

    let new_id = max_ident(&docs) + 1;
    let blob = para_msg.encode_to_vec();
    let type_id = schema::type_id("TSWP.ParagraphStyleArchive").ok_or("registry 缺段落样式")?;
    let (pdi, psi, _poi) = write::find_object(&docs, para_id, "").ok_or("找不到段落样式")?;
    let tpl = docs[pdi].segs[psi].clone();
    append_object(&mut docs, pdi, type_id, blob, new_id, Some(&tpl));

    let full = st.text.join("");
    let text_len = full.chars().count();
    let tbl = st.table_para_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
    apply_range(tbl, 0, text_len, new_id, text_len);
    docs[di].segs[si].objs[oi] = st.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(new_id)
}

/// 首字下沉：在文本开头挂一个 DropCapStyleArchive。
pub fn set_dropcap(src: &str, dst: &str, ref_str: &str, on: bool, lines: u32) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let sid = storage_of(&map, ident)?;
    let (di, si, oi, mut st) = load_storage(&docs, sid)?;

    let new_id = max_ident(&docs) + 1;
    let type_id = schema::type_id("TSWP.DropCapStyleArchive").ok_or("registry 缺 DropCapStyleArchive")?;
    let md = crate::reflect::pool()
        .get_message_by_name("TSWP.DropCapStyleArchive")
        .ok_or("descriptor 缺 DropCapStyleArchive")?;
    let mut dc = prost_reflect::DynamicMessage::new(md);
    reflect::set_path(&mut dc, "super.name", &format!("kn 首字下沉 {new_id}"))?;
    reflect::set_path(&mut dc, "super.is_variation", "true")?;
    if on {
        reflect::set_path(&mut dc, "drop_cap_properties.drop_cap.type", "0")?;
        reflect::set_path(&mut dc, "drop_cap_properties.drop_cap.number_of_lines", &lines.max(2).to_string())?;
        reflect::set_path(&mut dc, "drop_cap_properties.drop_cap.number_of_characters", "1")?;
        reflect::set_path(&mut dc, "drop_cap_properties.drop_cap.shape_enabled", "false")?;
        reflect::set_path(&mut dc, "drop_cap_properties.drop_cap.wrap_type", "0")?;
    }
    append_object(&mut docs, di, type_id, dc.encode_to_vec(), new_id, None);

    let tbl = st.table_drop_cap_style.get_or_insert_with(tswp::ObjectAttributeTable::default);
    let text_len = st.text.join("").chars().count();
    if on && text_len > 0 {
        apply_range(tbl, 0, 1, new_id, text_len);
    } else {
        tbl.entries.clear();
    }
    docs[di].segs[si].objs[oi] = st.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(new_id)
}
