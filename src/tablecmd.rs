//! 表格属性：结构（表头表尾/冻结/行高列宽/名称）与交替行色。
use prost::Message;
use prost_reflect::DynamicMessage;

use crate::{object, reflect, schema, tst, write};

/// ref → TableModelArchive ident（接受 table:模型 ident 或 table:信息对象 ident）。
pub fn resolve_model(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    ref_str: &str,
) -> Result<u64, String> {
    let ident = object::resolve(map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("对象不存在")?;
    match schema::type_name(*t) {
        Some("TST.TableModelArchive") => Ok(ident),
        Some("TST.TableInfoArchive") => {
            let info = <tst::TableInfoArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
            Ok(info.table_model.identifier)
        }
        other => Err(format!("{other:?} 不是表格")),
    }
}

fn table_msg(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>, model: u64) -> Result<DynamicMessage, String> {
    reflect::decode_ident(map, model).map(|(_, m)| m)
}

/// `kn table-props`
pub fn props(path: &str, ref_str: &str) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let model = resolve_model(&map, ref_str)?;
    let (t, m) = reflect::decode_ident(&map, model)?;
    println!("表格模型 #{model}（{t}）");
    println!("{}", serde_json::to_string_pretty(&reflect::message_to_json(&m, false)).map_err(|e| e.to_string())?);
    Ok(())
}

/// 复制表格样式并注册。
fn copy_table_style(
    docs: &mut [write::Doc],
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    model: &mut DynamicMessage,
    mutate: impl FnOnce(&mut DynamicMessage) -> Result<(), String>,
) -> Result<u64, String> {
    let style_id = reflect::get_path(model, "table_style.identifier")
        .ok()
        .and_then(|v| v.as_u64())
        .ok_or("表格没有样式引用")?;
    let (style_type, mut style_msg) = reflect::decode_ident(map, style_id)?;
    mutate(&mut style_msg)?;
    let new_id = crate::textcmd::max_ident(docs) + 1;
    let type_id = schema::type_id(&style_type).ok_or("registry 缺表格样式")?;
    let blob = style_msg.encode_to_vec();
    let (di, si, _oi) = write::find_object(docs, style_id, "").ok_or("找不到表格样式")?;
    let tpl = docs[di].segs[si].clone();
    crate::textcmd::append_object(docs, di, type_id, blob, new_id, Some(&tpl));
    if let Some(ss) = reflect::get_path(&style_msg, "super.stylesheet.identifier").ok().and_then(|v| v.as_u64()) {
        let (sdi, ssi, soi) = write::find_object(docs, ss, "").ok_or("找不到样式表")?;
        let mut sheet = <crate::tss::StylesheetArchive as Message>::decode(docs[sdi].segs[ssi].objs[soi].as_slice())
            .map_err(|e| e.to_string())?;
        if !sheet.styles.iter().any(|r| r.identifier == new_id) {
            sheet.styles.push(crate::tsp::Reference { identifier: new_id, ..Default::default() });
        }
        docs[sdi].segs[ssi].objs[soi] = sheet.encode_to_vec();
    }
    reflect::set_path(model, "table_style.identifier", &new_id.to_string())?;
    Ok(new_id)
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let mut model = table_msg(&map, model_id)?;
    let mut style_changed = false;
    let mut style_ops: Vec<(String, String)> = Vec::new();

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        let path = match key {
            "header-rows" => "number_of_header_rows",
            "header-cols" => "number_of_header_columns",
            "footer-rows" => "number_of_footer_rows",
            "header-rows-frozen" => "header_rows_frozen",
            "header-cols-frozen" => "header_columns_frozen",
            "row-height" => "default_row_height",
            "col-width" => "default_column_width",
            "name" => "table_name",
            "name-visible" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                reflect::set_path(&mut model, "table_name_enabled", v)?;
                continue;
            }
            "name-height" => "table_name_height",
            "hidden-rows" => "number_of_hidden_rows",
            "hidden-cols" => "number_of_hidden_columns",
            "banded-rows" | "banded-fill" => {
                style_changed = true;
                style_ops.push((key.to_string(), value.to_string()));
                continue;
            }
            other => return Err(format!("未知表格属性：{other}")),
        };
        reflect::set_path(&mut model, path, value)?;
    }

    if style_changed {
        let ops = style_ops.clone();
        copy_table_style(&mut docs, &map, &mut model, |style_msg| {
            for (key, value) in &ops {
                match key.as_str() {
                    "banded-rows" => {
                        let v = match value.as_str() { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                        reflect::set_path(style_msg, "table_properties.banded_rows", v)?;
                    }
                    "banded-fill" => {
                        reflect::set_path(style_msg, "table_properties.banded_fill.color", value)?;
                    }
                    _ => {}
                }
            }
            Ok(())
        })?;
    }

    let (di, si, oi) = write::find_object(&docs, model_id, "").ok_or("找不到表格模型")?;
    docs[di].segs[si].objs[oi] = model.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(model_id)
}

/// 表格整体文字样式与单元格填充（正文/表头）。
pub fn apply_style(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_t, mut model) = reflect::decode_ident(&map, model_id)?;

    // 分组参数
    let mut body_text: Vec<(String, String)> = Vec::new();
    let mut header_text: Vec<(String, String)> = Vec::new();
    let mut body_fill: Option<String> = None;
    let mut header_fill: Option<String> = None;
    let mut header_col_text: Vec<(String, String)> = Vec::new();
    let mut footer_text: Vec<(String, String)> = Vec::new();
    let mut header_col_fill: Option<String> = None;
    let mut footer_fill: Option<String> = None;
    let mut body_align: Option<String> = None;
    let mut body_wrap: Option<String> = None;
    let mut body_padding: Option<String> = None;
    for pair in pairs {
        let (k, v) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        match k.trim() {
            "text-size" | "text-color" | "text-bold" | "text-font" => body_text.push((k.trim().into(), v.into())),
            "header-text-size" | "header-text-color" | "header-text-bold" => header_text.push((k.trim().into(), v.into())),
            "header-col-text-size" | "header-col-text-color" => header_col_text.push((k.trim().into(), v.into())),
            "footer-text-size" | "footer-text-color" => footer_text.push((k.trim().into(), v.into())),
            "header-col-fill" => header_col_fill = Some(v.to_string()),
            "footer-fill" => footer_fill = Some(v.to_string()),
            "fill" => body_fill = Some(v.to_string()),
            "v-align" => body_align = Some(v.to_string()),
            "wrap" => body_wrap = Some(v.to_string()),
            "padding" => body_padding = Some(v.to_string()),
            "header-fill" => header_fill = Some(v.to_string()),
            other => return Err(format!("未知表格样式属性：{other}")),
        }
    }

    // 直接改原样式对象（表格样式通常由本表独占；复制+注册路径会导致 Keynote 崩溃）
    let apply_ref_style = |docs: &mut Vec<write::Doc>,
                           map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
                           ref_field: &str,
                           mutate: &dyn Fn(&mut prost_reflect::DynamicMessage) -> Result<(), String>|
     -> Result<(), String> {
        let id = reflect::get_path(&model, &format!("{ref_field}.identifier"))
            .ok()
            .and_then(|v| v.as_u64())
            .filter(|i| *i > 0)
            .ok_or_else(|| format!("表格缺少 {ref_field}"))?;
        let (_stype, mut smsg) = reflect::decode_ident(map, id)?;
        mutate(&mut smsg)?;
        let blob = smsg.encode_to_vec();
        let (di, si, oi) = write::find_object(docs, id, "").ok_or("找不到样式")?;
        docs[di].segs[si].objs[oi] = blob;
        Ok(())
    };

    let apply_text = |smsg: &mut prost_reflect::DynamicMessage, key: &str, v: &str| -> Result<(), String> {
        let (prop, val) = match key {
            "text-size" | "header-text-size" | "header-col-text-size" | "footer-text-size" => ("font_size", v.to_string()),
            "text-color" | "header-text-color" | "header-col-text-color" | "footer-text-color" => ("font_color", v.to_string()),
            "text-bold" | "header-text-bold" => ("bold", match v { "on" | "yes" | "true" => "true".into(), "off" | "no" | "false" => "false".into(), o => o.into() }),
            "text-font" => ("font_name", v.to_string()),
            _ => return Ok(()),
        };
        reflect::set_path(smsg, &format!("char_properties.{prop}"), &val)
    };

    if !body_text.is_empty() {
        let ops = body_text.clone();
        apply_ref_style(&mut docs, &map, "body_text_style", &|m| {
            for (k, v) in &ops { apply_text(m, k, v)?; }
            Ok(())
        })?;
    }
    if !header_text.is_empty() {
        let ops = header_text.clone();
        apply_ref_style(&mut docs, &map, "header_row_text_style", &|m| {
            for (k, v) in &ops { apply_text(m, k, v)?; }
            Ok(())
        })?;
    }
    if let Some(c) = body_fill.clone() {
        apply_ref_style(&mut docs, &map, "body_cell_style", &|m| {
            reflect::set_path(m, "cell_properties.cell_fill.color", &c)
        })?;
    }
    if let Some(a) = body_align.clone() {
        apply_ref_style(&mut docs, &map, "body_cell_style", &|m| {
            reflect::set_path(m, "cell_properties.vertical_alignment", match a.as_str() {
                "top" => "0", "middle" | "center" => "1", "bottom" => "2", other => other,
            })
        })?;
    }
    if let Some(w) = body_wrap.clone() {
        apply_ref_style(&mut docs, &map, "body_cell_style", &|m| {
            reflect::set_path(m, "cell_properties.text_wrap", match w.as_str() {
                "on" | "yes" | "true" => "true", "off" | "no" | "false" => "false", other => other,
            })
        })?;
    }
    if let Some(p) = body_padding.clone() {
        apply_ref_style(&mut docs, &map, "body_cell_style", &|m| {
            for k in ["left", "top", "right", "bottom"] {
                reflect::set_path(m, &format!("cell_properties.padding.{k}"), &p)?;
            }
            Ok(())
        })?;
    }
    if !header_col_text.is_empty() {
        let ops = header_col_text.clone();
        apply_ref_style(&mut docs, &map, "header_column_text_style", &|m| {
            for (k, v) in &ops { apply_text(m, k, v)?; }
            Ok(())
        })?;
    }
    if !footer_text.is_empty() {
        let ops = footer_text.clone();
        apply_ref_style(&mut docs, &map, "footer_row_text_style", &|m| {
            for (k, v) in &ops { apply_text(m, k, v)?; }
            Ok(())
        })?;
    }
    if let Some(c) = header_col_fill.clone() {
        apply_ref_style(&mut docs, &map, "header_column_style", &|m| {
            reflect::set_path(m, "cell_properties.cell_fill.color", &c)
        })?;
    }
    if let Some(c) = footer_fill.clone() {
        apply_ref_style(&mut docs, &map, "footer_row_style", &|m| {
            reflect::set_path(m, "cell_properties.cell_fill.color", &c)
        })?;
    }
    if let Some(c) = header_fill.clone() {
        apply_ref_style(&mut docs, &map, "header_row_style", &|m| {
            reflect::set_path(m, "cell_properties.cell_fill.color", &c)
        })?;
    }

    let (di, si, oi) = write::find_object(&docs, model_id, "").ok_or("找不到表格模型")?;
    docs[di].segs[si].objs[oi] = model.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(())
}

/// 读 tile 某行某列的数字值（数字格）。
fn read_cell_number(tile: &tst::Tile, row: usize, col: usize) -> Option<f64> {
    let ri = tile.row_infos.get(row)?;
    let offs = ri.cell_offsets.as_ref().unwrap_or(&ri.cell_offsets_pre_bnc);
    let buf = ri.cell_storage_buffer.as_ref().unwrap_or(&ri.cell_storage_buffer_pre_bnc);
    if col * 2 + 1 >= offs.len() { return None }
    let s = u16::from_le_bytes([offs[col * 2], offs[col * 2 + 1]]) as usize;
    let e = if (col + 1) * 2 + 1 < offs.len() {
        u16::from_le_bytes([offs[(col + 1) * 2], offs[(col + 1) * 2 + 1]]) as usize
    } else { buf.len() };
    if e <= s || e - s < 36 || s + 16 > buf.len() { return None }
    let v = i32::from_le_bytes([buf[s + 12], buf[s + 13], buf[s + 14], buf[s + 15]]);
    Some(v as f64)
}

/// 按某列数字值排序表格行（同时写入 sort_order）。
pub fn sort_rows(src: &str, dst: &str, ref_str: &str, col: u32, desc: bool) -> Result<usize, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let mut tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    let n = tm.number_of_rows as usize;
    if col == 0 || col as usize > tm.number_of_columns as usize {
        return Err(format!("列越界：1..{}", tm.number_of_columns));
    }
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (di, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let mut tile = <tst::Tile as Message>::decode(docs[di].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;

    // 收集 (行号, 值)，非数字行保持原相对位置（值取 -inf 排后）
    let mut rows: Vec<(usize, f64)> = (0..n)
        .map(|i| (i, read_cell_number(&tile, i, (col - 1) as usize).unwrap_or(f64::NEG_INFINITY)))
        .collect();
    rows.sort_by(|a, b| if desc { b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal) } else { a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal) });
    let order: Vec<usize> = rows.into_iter().map(|(i, _)| i).collect();

    // 重排 row_infos
    let mut new_rows: Vec<tst::TileRowInfo> = Vec::with_capacity(n);
    for &i in &order {
        if let Some(ri) = tile.row_infos.get(i) { new_rows.push(ri.clone()) }
    }
    tile.row_infos = new_rows;
    for (i, ri) in tile.row_infos.iter_mut().enumerate() { ri.tile_row_index = i as u32; }
    tile.numrows = tile.row_infos.len() as u32;

    // 写入排序规则
    let mut sort = tst::TableSortOrderArchive::default();
    sort.r#type = 0; // entire_table
    sort.rules.push(tst::table_sort_order_archive::SortRuleArchive {
        index: col - 1,
        direction: if desc { 1 } else { 0 },
    });
    tm.sort_order = Some(sort);

    docs[di].segs[si].objs[oi] = tile.encode_to_vec();
    let (mdi, msi, moi) = write::find_object(&docs, model_id, "").ok_or("找不到表格模型")?;
    docs[mdi].segs[msi].objs[moi] = tm.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(n)
}

/// 移动表格行（1 基，from → to）。
pub fn move_row(src: &str, dst: &str, ref_str: &str, from: u32, to: u32) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    let n = tm.number_of_rows;
    if from == 0 || from > n { return Err(format!("源行越界：1..{n}")) }
    if to == 0 || to > n { return Err(format!("目标行越界：1..{n}")) }
    if from == to { return Ok(()) }
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (di, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let mut tile = <tst::Tile as Message>::decode(docs[di].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let ri = tile.row_infos.remove((from - 1) as usize);
    tile.row_infos.insert((to - 1) as usize, ri);
    for (i, r) in tile.row_infos.iter_mut().enumerate() { r.tile_row_index = i as u32; }
    docs[di].segs[si].objs[oi] = tile.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(())
}
