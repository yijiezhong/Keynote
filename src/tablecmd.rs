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
pub fn props(path: &str, ref_str: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let model = resolve_model(&map, ref_str)?;
    let (t, m) = reflect::decode_ident(&map, model)?;
    let archive = reflect::message_to_json(&m, false);
    if json {
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({
            "ref": ref_str, "type": t, "ident": model, "archive": archive
        })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("表格模型 #{model}（{t}）");
    println!("{}", serde_json::to_string_pretty(&archive).map_err(|e| e.to_string())?);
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
    let (_style_type, mut style_msg) = reflect::decode_ident(map, style_id)?;
    mutate(&mut style_msg)?;
    // 原地改原样式：复制样式（新 ident）Keynote 不认，斑马纹/表头样式改不动
    // （与 shape fill / slide bg 同类问题，2026-12-04 实测确认）
    let blob = style_msg.encode_to_vec();
    let (di, si, oi) = write::find_object(docs, style_id, "").ok_or("找不到表格样式")?;
    docs[di].segs[si].objs[oi] = blob;
    let _ = model;
    Ok(style_id)
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let mut model = table_msg(&map, model_id)?;
    let mut style_changed = false;
    let mut style_ops: Vec<(String, String)> = Vec::new();
    // 单行行高 / 单列列宽（写 HeaderStorageBucket.Header.size，2026-12-06 A 档确认）
    let mut row_sizes: Vec<(usize, f32)> = Vec::new();
    let mut col_sizes: Vec<(usize, f32)> = Vec::new();
    // 合并单元格（写 merge_region_map，格式 行,列,行数,列数，1-based）
    let mut merges: Vec<(u32, u32, u32, u32)> = Vec::new();

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        let path = match key {
            "header-rows" => "number_of_header_rows",
            "header-cols" => "number_of_header_columns",
            "footer-rows" => "number_of_footer_rows",
            "header-rows-frozen" => "header_rows_frozen",
            "header-cols-frozen" => "header_columns_frozen",
            "row-size" => {
                let (n, sz) = value.split_once(':').ok_or_else(|| format!("row-size 格式应为 行:高，如 2:80：{value}"))?;
                row_sizes.push((n.trim().parse::<usize>().map_err(|_| "行号不是整数")?, sz.trim().parse::<f32>().map_err(|_| "行高不是数字")?));
                continue;
            }
            "merge" => {
                let parts: Vec<&str> = value.split(',').map(|t| t.trim()).collect();
                if parts.len() != 4 { return Err(format!("merge 格式应为 行,列,行数,列数（如 1,1,2,2）：{value}")) }
                let n = |i: usize, what: &str| -> Result<u32, String> {
                    parts[i].parse::<u32>().map_err(|_| format!("{what}不是整数"))
                };
                merges.push((n(0, "行号")?, n(1, "列号")?, n(2, "行数")?, n(3, "列数")?));
                continue;
            }
            "col-size" => {
                let (n, sz) = value.split_once(':').ok_or_else(|| format!("col-size 格式应为 列:宽，如 3:120：{value}"))?;
                col_sizes.push((n.trim().parse::<usize>().map_err(|_| "列号不是整数")?, sz.trim().parse::<f32>().map_err(|_| "列宽不是数字")?));
                continue;
            }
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

    // 应用单行行高 / 单列列宽：改 HeaderStorageBucket.headers[n].size
    if !row_sizes.is_empty() || !col_sizes.is_empty() {
        use prost::Message;
        let (_, tb) = map.get(&model_id).ok_or("找不到表格模型")?;
        let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
        let buckets: Vec<Option<u64>> = vec![
            tm.base_data_store.row_headers.buckets.first().map(|r| r.identifier),
            Some(tm.base_data_store.column_headers.identifier),
        ];
        for (bi, want) in [(0usize, &row_sizes), (1usize, &col_sizes)] {
            if want.is_empty() { continue }
            let Some(bid) = buckets[bi] else { continue };
            let Some((bdi, bsi, boi)) = write::find_object(&docs, bid, "") else { continue };
            let mut hb = <tst::HeaderStorageBucket as Message>::decode(docs[bdi].segs[bsi].objs[boi].as_slice()).map_err(|e| e.to_string())?;
            let total = hb.headers.len();
            for (n, sz) in want {
                // 用户用 1-based（第 2 行 => n=2）
                if *n == 0 || *n > total {
                    return Err(format!("{} 越界：1..{}", if bi == 0 { "行号" } else { "列号" }, total));
                }
                hb.headers[*n - 1].size = *sz;
            }
            docs[bdi].segs[bsi].objs[boi] = hb.encode_to_vec();
        }
    }

    // 合并单元格：往 merge_region_map 里加 cell_range
    if !merges.is_empty() {
        use prost::Message;
        let (_, tb) = map.get(&model_id).ok_or("找不到表格模型")?;
        let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
        let mrm = tm.base_data_store.merge_region_map.as_ref().map(|r| r.identifier);
        let (mut mr, loc) = match mrm {
            Some(id) => {
                let (mdi, msi, moi) = write::find_object(&docs, id, "").ok_or("找不到合并区域表")?;
                let blob = docs[mdi].segs[msi].objs[moi].clone();
                let dec = <tst::MergeRegionMapArchive as Message>::decode(blob.as_slice()).map_err(|e| e.to_string())?;
                (dec, Some((mdi, msi, moi)))
            }
            None => return Err("该表格没有 merge_region_map（无法加合并区域）".into()),
        };
        for (row, col, nrows, ncols) in &merges {
            if *row == 0 || *col == 0 || *nrows == 0 || *ncols == 0 {
                return Err("merge 的行/列/行数/列数都必须 >= 1（1-based）".into());
            }
            mr.cell_range.push(tst::CellRange {
                origin: tst::CellId {
                    packed_data: ((row - 1) << 16) | (col - 1),
                    expanded_coord: None,
                },
                size: tst::TableSize {
                    packed_data: ((nrows - 1) << 16) | (ncols - 1),
                    num_columns: Some(*ncols),
                    num_rows: Some(*nrows),
                },
            });
        }
        if let Some((mdi, msi, moi)) = loc {
            docs[mdi].segs[msi].objs[moi] = mr.encode_to_vec();
        }
    }

    write::save_docs(src, dst, &docs)?;
    Ok(model_id)
}

/// 表格整体文字样式与单元格填充（正文/表头）。
/// 构造一个「逐格用的 variation 样式」字节（`is_variation=true` + parent + stylesheet）。
/// 2026-12-06 由样本 `对照-同格红.key` 逆向确认：逐格颜色就是这种变体样式。
#[allow(dead_code)] // 下一步接进 set_cell_style（新建 variation 样式路径）
fn variation_style_bytes(
    parent_id: u64,
    stylesheet: Option<u64>,
    pairs: &[String],
) -> Result<Vec<u8>, String> {
    use prost::Message;
    let mut ps = reflect::decode_bytes("TSWP.ParagraphStyleArchive", &[])?;
    for p in pairs {
        let (k, v) = p.split_once('=').ok_or_else(|| format!("参数应为 key=value：{p}"))?;
        match k.trim() {
            "color" => {
                reflect::set_path(&mut ps, "char_properties.font_color", v)?;
                reflect::set_path(&mut ps, "char_properties.tsd_fill.color", v)?;
            }
            "size" => { reflect::set_path(&mut ps, "char_properties.font_size", v)?; }
            "bold" => { reflect::set_path(&mut ps, "char_properties.bold", v)?; }
            "italic" => { reflect::set_path(&mut ps, "char_properties.italic", v)?; }
            "font" => { reflect::set_path(&mut ps, "char_properties.font_name", v)?; }
            other => return Err(format!("未知属性：{other}（支持 color/size/bold/italic/font）")),
        }
    }
    reflect::set_path(&mut ps, "super.is_variation", "true")?;
    reflect::set_path(&mut ps, "super.parent.identifier", &parent_id.to_string())?;
    if let Some(ss) = stylesheet {
        reflect::set_path(&mut ps, "super.stylesheet.identifier", &ss.to_string())?;
    }
    Ok(ps.encode_to_vec())
}

/// 查看某个单元格当前的文字样式（与 `set_cell_style` 配套）。
pub fn cell_info(path: &str, ref_str: &str, row: u32, col: u32, json: bool) -> Result<(), String> {
    use prost::Message;
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    let st_ref = &tm.base_data_store.style_table;
    let (_, stb) = map.get(&st_ref.identifier).ok_or("找不到 styleTable")?;
    let st = <tst::TableDataList as Message>::decode(stb.as_slice()).map_err(|e| e.to_string())?;
    let key_to_style: std::collections::HashMap<u32, u64> = st.entries.iter()
        .filter_map(|e| Some((e.key, e.reference.as_ref()?.identifier)))
        .collect();
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (_, tileb) = map.get(&tile_id).ok_or("找不到 tile")?;
    let tile = <tst::Tile as Message>::decode(tileb.as_slice()).map_err(|e| e.to_string())?;
    let ri = tile.row_infos.get((row - 1) as usize).ok_or(format!("行越界：1..{}", tile.row_infos.len()))?;
    let buf = ri.cell_storage_buffer.as_ref().unwrap_or(&ri.cell_storage_buffer_pre_bnc);
    let offs = ri.cell_offsets.as_ref().unwrap_or(&ri.cell_offsets_pre_bnc);
    let i = (col - 1) as usize;
    if i >= ri.cell_count as usize || offs.len() < (i + 1) * 2 { return Err(format!("列越界：1..{}", ri.cell_count)) }
    let s = u16::from_le_bytes([offs[i * 2], offs[i * 2 + 1]]) as usize;
    let key_byte = buf.get(s + 8).copied().unwrap_or(1);
    // 只有 0x40 位表示「本格使用 styleTable 的样式」；否则用默认样式（key=0，不在表里）
    let key: u32 = if key_byte & 0x40 != 0 { (key_byte & 0x3F) as u32 } else { 0 };
    let style_id = key_to_style.get(&key).copied();
    let cp = match style_id {
        Some(id) => {
            let (di, si, oi) = write::find_object(&docs, id, "").ok_or("找不到样式对象")?;
            let ps = reflect::decode_bytes("TSWP.ParagraphStyleArchive", docs[di].segs[si].objs[oi].as_slice())?;
            let color = reflect::get_path(&ps, "char_properties.font_color").ok();
            let size = reflect::get_path(&ps, "char_properties.font_size").ok().and_then(|v| v.as_f64());
            let bold = reflect::get_path(&ps, "char_properties.bold").ok().and_then(|v| v.as_bool());
            (color, size, bold)
        }
        None => (None, None, None),
    };
    if json {
        let out = serde_json::json!({
            "row": row, "col": col, "style_key": key,
            "style_ident": style_id,
            "font_color": cp.0.map(|v| v.to_string()),
            "font_size": cp.1,
            "bold": cp.2,
        });
        println!("{}", serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("第 {row} 行第 {col} 列：样式键 {key}{}", match style_id {
        Some(id) => format!("（样式 #{id}）"),
        None => "（该键不在 styleTable 里）".into(),
    });
    if let Some(c) = cp.0 { println!("  文字颜色：{c}"); }
    if let Some(s) = cp.1 { println!("  字号：{s}"); }
    if let Some(b) = cp.2 { println!("  加粗：{b}"); }
    Ok(())
}

/// 改单个单元格的文字颜色（2026-12-06 逆向确认的机制）：
/// `styleTable`（STYLE 列表）→ `ListEntry { key, reference: ParagraphStyleArchive }`，
/// 单元格 buffer 第 9 字节 = `0x40 | key`（0x40 表示「本格有样式」）。
pub fn set_cell_style(src: &str, dst: &str, ref_str: &str, row: u32, col: u32, pairs: &[String]) -> Result<(), String> {
    use prost::Message;
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    let st_ref = &tm.base_data_store.style_table;
    let (_, stb) = map.get(&st_ref.identifier).ok_or("找不到 styleTable")?;
    let st = <tst::TableDataList as Message>::decode(stb.as_slice()).map_err(|e| e.to_string())?;
    let key_to_style: std::collections::HashMap<u32, u64> = st.entries.iter()
        .filter_map(|e| Some((e.key, e.reference.as_ref()?.identifier)))
        .collect();
    if key_to_style.is_empty() { return Err("styleTable 没有样式条目（该表格可能没有逐格样式）".into()) }
    // 定位目标格在 buffer 里的样式键
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (_, tileb) = map.get(&tile_id).ok_or("找不到 tile")?;
    let tile = <tst::Tile as Message>::decode(tileb.as_slice()).map_err(|e| e.to_string())?;
    let ri = tile.row_infos.get((row - 1) as usize).ok_or(format!("行越界：1..{}", tile.row_infos.len()))?;
    let buf = ri.cell_storage_buffer.as_ref().unwrap_or(&ri.cell_storage_buffer_pre_bnc);
    let offs = ri.cell_offsets.as_ref().unwrap_or(&ri.cell_offsets_pre_bnc);
    let i = (col - 1) as usize;
    if i >= ri.cell_count as usize || offs.len() < (i + 1) * 2 { return Err(format!("列越界：1..{}", ri.cell_count)) }
    let s = u16::from_le_bytes([offs[i * 2], offs[i * 2 + 1]]) as usize;
    let key_byte = buf.get(s + 8).copied().unwrap_or(1);
    // 只有 0x40 位表示「本格使用 styleTable 的样式」；否则用默认样式（key=0，不在表里）
    let key: u32 = if key_byte & 0x40 != 0 { (key_byte & 0x3F) as u32 } else { 0 };
    let style_id = *key_to_style.get(&key).ok_or(format!("样式键 {key} 不在 styleTable 里（现有键：{:?}）", key_to_style.keys().collect::<Vec<_>>()))?;
    // 改该样式的字符属性（color 要同时写 font_color + tsd_fill.color）
    let mut docs2 = write::load_docs(src)?;
    let (di, si, oi) = write::find_object(&docs2, style_id, "").ok_or("找不到样式对象")?;
    let mut ps = reflect::decode_bytes("TSWP.ParagraphStyleArchive", docs2[di].segs[si].objs[oi].as_slice())?;
    let mut applied: Vec<String> = Vec::new();
    for p in pairs {
        let (k, v) = p.split_once('=').ok_or_else(|| format!("参数应为 key=value：{p}"))?;
        match k.trim() {
            "color" => {
                reflect::set_path(&mut ps, "char_properties.font_color", v)?;
                reflect::set_path(&mut ps, "char_properties.tsd_fill.color", v)?;
                applied.push(format!("color={v}"));
            }
            "size" => { reflect::set_path(&mut ps, "char_properties.font_size", v)?; applied.push(format!("size={v}")); }
            "bold" => { reflect::set_path(&mut ps, "char_properties.bold", v)?; applied.push(format!("bold={v}")); }
            "italic" => { reflect::set_path(&mut ps, "char_properties.italic", v)?; applied.push(format!("italic={v}")); }
            "font" => { reflect::set_path(&mut ps, "char_properties.font_name", v)?; applied.push(format!("font={v}")); }
            other => return Err(format!("未知属性：{other}（支持 color/size/bold/italic/font）")),
        }
    }
    if applied.is_empty() { return Err("没有可设置的属性".into()) }
    docs2[di].segs[si].objs[oi] = ps.encode_to_vec();
    write::save_docs(src, dst, &docs2)?;
    println!("表格 {ref_str} 第 {row} 行第 {col} 列：{}（样式 #{style_id}，样式键 {key}）", applied.join(" "));
    Ok(())
}

pub fn apply_style(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_t, model) = reflect::decode_ident(&map, model_id)?;

    // 分组参数
    let mut body_text: Vec<(String, String)> = Vec::new();
    let mut header_text: Vec<(String, String)> = Vec::new();
    let mut body_fill: Option<String> = None;
    let mut header_fill: Option<String> = None;
    let mut header_col_text: Vec<(String, String)> = Vec::new();
    let mut footer_text: Vec<(String, String)> = Vec::new();
    let mut header_col_fill: Option<String> = None;
    let mut footer_fill: Option<String> = None;
    let mut body_align: Option<String> = None;    let mut body_halign: Option<String> = None;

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
            "h-align" => body_halign = Some(v.to_string()),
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
    if let Some(a) = body_halign.clone() {
        // 水平对齐在文字样式的段落属性上（与 kn para 的 alignment 同字段）
        apply_ref_style(&mut docs, &map, "body_text_style", &|m| {
            reflect::set_path(m, "para_properties.alignment", match a.as_str() {
                "left" | "0" => "0", "center" | "1" => "2", "right" | "2" => "1",
                other => other,
            })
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
        // 支持单值（四边同值）或四值 `上,右,下,左`（CSS 顺序）
        let parts: Vec<String> = p.split(',').map(|t| t.trim().to_string()).collect();
        let (top, right, bottom, left) = match parts.len() {
            1 => (parts[0].clone(), parts[0].clone(), parts[0].clone(), parts[0].clone()),
            4 => (parts[0].clone(), parts[1].clone(), parts[2].clone(), parts[3].clone()),
            _ => return Err(format!("padding 需要 1 个值（四边同值）或 4 个值（上,右,下,左）：{p}")),
        };
        apply_ref_style(&mut docs, &map, "body_cell_style", &|m| {
            for (k, v) in [("top", &top), ("right", &right), ("bottom", &bottom), ("left", &left)] {
                reflect::set_path(m, &format!("cell_properties.padding.{k}"), v)?;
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

/// 设置单元格数字格式（货币/数字/百分比/文本）。
pub fn set_cell_format(
    src: &str,
    dst: &str,
    ref_str: &str,
    row: u32,
    col: u32,
    fmt: &str,
    currency: Option<&str>,
    decimals: Option<u32>,
    thousands: bool,
    date_format: Option<&str>,
) -> Result<u32, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    if row == 0 || row > tm.number_of_rows { return Err(format!("行越界：1..{}", tm.number_of_rows)) }
    if col == 0 || col > tm.number_of_columns { return Err(format!("列越界：1..{}", tm.number_of_columns)) }
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;

    // 1) 找 FORMAT 数据表（list_type=2）
    // 表格里有多张 list_type=2 的数据表（部分为空）；Keynote 读哪张不确定，
    // 因此在每张里都登记同一个格式条目（key 取全局最大 +1），确保 cell 尾部引用能解析。
    let mut fmt_tables: Vec<(u64, tst::TableDataList)> = Vec::new();
    let mut max_key = 0u32;
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("TST.TableDataList") { continue }
        let Ok(tdl) = <tst::TableDataList as Message>::decode(b.as_slice()) else { continue };
        if tdl.list_type != 2 { continue }
        for e in &tdl.entries { if e.key >= max_key { max_key = e.key + 1 } }
        fmt_tables.push((*id, tdl));
    }
    if fmt_tables.is_empty() { return Err("表格没有格式表".into()) }

    let format_type = match fmt {
        "currency" => 257u32,
        "number" => 256,
        "percent" => 258,
        "date" => 261,
        "text" => 0,
        other => return Err(format!("未知格式：{other}（currency|number|percent|date|text）")),
    };
    let dec = decimals.unwrap_or(if fmt == "currency" || fmt == "number" { 2 } else { 0 });
    let cur = currency.map(|s| s.to_string());

    // 复用已有同参数条目，否则用全局新的 key
    let mut key = None;
    for (_id, tdl) in &fmt_tables {
        for e in &tdl.entries {
            let Some(f) = &e.format else { continue };
            let date_matches = format_type != 261
                || f.date_time_format.as_deref() == Some(date_format.unwrap_or("y/M/d HH:mm"));
            if f.format_type == Some(format_type)
                && f.decimal_places == Some(dec)
                && f.currency_code.clone() == cur
                && date_matches
            {
                key = Some(e.key);
                break;
            }
        }
        if key.is_some() { break }
    }
    let key = key.unwrap_or(max_key);
    for (_id, tdl) in fmt_tables.iter_mut() {
        let exists = tdl.entries.iter().any(|e| e.key == key && e.format.is_some());
        if exists { continue }
        let mut f = crate::tsk::FormatStructArchive::default();
        f.format_type = Some(format_type);
        if format_type == 261 {
            f.date_time_format = Some(date_format.unwrap_or("y/M/d HH:mm").to_string());
        } else {
            f.decimal_places = Some(dec);
            f.currency_code = cur.clone();
        }
        f.show_thousands_separator = Some(thousands);
        tdl.entries.push(tst::table_data_list::ListEntry { key, refcount: 1, format: Some(f), ..Default::default() });
        if tdl.next_list_id <= key { tdl.next_list_id = key + 1; }
    }

    // 3) 改 cell 尾部 4 字节为格式 key
    let (ti, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let mut tile = <tst::Tile as Message>::decode(docs[ti].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let row_info = tile.row_infos.get_mut((row - 1) as usize).ok_or("行不存在")?;
    let offs = row_info.cell_offsets.clone().unwrap_or(row_info.cell_offsets_pre_bnc.clone());
    let mut buf = row_info.cell_storage_buffer.clone().unwrap_or(row_info.cell_storage_buffer_pre_bnc.clone());
    let c = (col - 1) as usize;
    if c * 2 + 1 >= offs.len() { return Err("列偏移缺失".into()) }
    let s = u16::from_le_bytes([offs[c * 2], offs[c * 2 + 1]]) as usize;
    let e = if (c + 1) * 2 + 1 < offs.len() {
        u16::from_le_bytes([offs[(c + 1) * 2], offs[(c + 1) * 2 + 1]]) as usize
    } else { buf.len() };
    if e <= s || e - s < 16 || e > buf.len() {
        return Err("该单元格太小，无法设置格式".into());
    }
    // 24 字节文本格（含日期文本）：尾部 4 字节是格式 key，直接改
    if e - s == 24 {
        // 先把新格式条目写回 DataFrameList（否则只改了 cell 的 key，条目不存在）
        for (dl_id, tdl) in &fmt_tables {
            if let Some((di2, si2, oi2)) = write::find_object(&docs, *dl_id, "") {
                docs[di2].segs[si2].objs[oi2] = tdl.encode_to_vec();
            }
        }
        let mut cells = crate::table::split_cells(&buf, &offs, row_info.cell_count);
        if c >= cells.len() { return Err("列超出该行单元格数".into()) }
        if let Some(Some(cell)) = cells.get_mut(c) {
            let n = cell.len();
            cell[n - 4..].copy_from_slice(&key.to_le_bytes());
        }
        let (nb, no, nc) = crate::table::rebuild_cells(&cells);
        row_info.cell_storage_buffer = Some(nb);
        row_info.cell_offsets = Some(no);
        row_info.cell_count = nc;
        row_info.cell_storage_buffer_pre_bnc = Vec::new();
        row_info.cell_offsets_pre_bnc = Vec::new();
        docs[ti].segs[si].objs[oi] = tile.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        return Ok(key);
    }

    // 日期格是 28 字节：头（05 05 / 08 00 / 04 90）+ double（2001 起秒数）+ 类型 3 + 格式 key
    if fmt == "date" {
        let seconds = decimals.unwrap_or(0) as f64;
        let mut cells = crate::table::split_cells(&buf, &offs, row_info.cell_count);
        if c >= cells.len() { return Err("列超出该行单元格数".into()) }
        let mut cell = Vec::with_capacity(28);
        cell.extend_from_slice(&[0x05, 0x05, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x04, 0x90, 0x00, 0x00]);
        cell.extend_from_slice(&seconds.to_le_bytes());
        cell.extend_from_slice(&[0x03, 0x00, 0x00, 0x00]);
        cell.extend_from_slice(&key.to_le_bytes());
        cells[c] = Some(cell);
        let (nb, no, nc) = crate::table::rebuild_cells(&cells);
        row_info.cell_storage_buffer = Some(nb);
        row_info.cell_offsets = Some(no);
        row_info.cell_count = nc;
        row_info.cell_storage_buffer_pre_bnc = Vec::new();
        row_info.cell_offsets_pre_bnc = Vec::new();
        docs[ti].segs[si].objs[oi] = tile.encode_to_vec();
        for (dl_id, tdl) in &fmt_tables {
            if let Some((di, si2, oi2)) = write::find_object(&docs, *dl_id, "") {
                docs[di].segs[si2].objs[oi2] = tdl.encode_to_vec();
            }
        }
        write::save_docs(src, dst, &docs)?;
        return Ok(key);
    }
    // 货币格式需要同时改头部标记；百分比/数字只改尾部 key（对照样本得出）
    if fmt == "currency" {
        let val = [buf[s + 12], buf[s + 13], buf[s + 14], buf[s + 15]];
        let pat: [u8; 36] = [
            0x05, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x02, 0x08, 0x01, 0x50, 0x00, 0x00,
            val[0], val[1], val[2], val[3],
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x30,
            0x02, 0x00, 0x00, 0x00,
            (key & 0xFF) as u8, ((key >> 8) & 0xFF) as u8, ((key >> 16) & 0xFF) as u8, ((key >> 24) & 0xFF) as u8,
        ];
        buf[s..s + 36].copy_from_slice(&pat);
    } else {
        for (i, b) in key.to_le_bytes().iter().enumerate() {
            buf[s + 32 + i] = *b;
        }
    }
    row_info.cell_storage_buffer = Some(buf);
    row_info.cell_storage_buffer_pre_bnc = Vec::new();
    docs[ti].segs[si].objs[oi] = tile.encode_to_vec();

    for (dl_id, tdl) in &fmt_tables {
        if let Some((di, si2, oi2)) = write::find_object(&docs, *dl_id, "") {
            docs[di].segs[si2].objs[oi2] = tdl.encode_to_vec();
        }
    }
    write::save_docs(src, dst, &docs)?;
    Ok(key)
}

/// 设置单元格条件高亮标记：on = 44 字节（有标记），off = 36 字节（无标记）。
/// 单元格值（偏移 12–15）保持不变。
/// 条件高亮的「单元格标记」——**已废弃**（2026-12-05）。
/// 真实机制是 `TST.ConditionalStyleSetArchive` 里的「条件→样式」规则，
/// 不是给单元格加二进制标记。用 `table-cond-rule` 加规则，`table-cond-rules` 读规则。
pub fn set_cond_flag(src: &str, dst: &str, ref_str: &str, row: u32, col: u32, on: bool) -> Result<(), String> {
    let _ = (src, dst, ref_str, row, col, on);
    return Err("table-cond 已废弃（2026-12-05）：条件高亮是「条件规则 + 样式」，\
请改用 `kn table-cond-rule <src> <dst> <阈值> [运算符]` 加规则，\
用 `kn table-cond-rules <deck> <ref>` 查看规则".into());
    #[allow(unreachable_code)]
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    if row == 0 || row > tm.number_of_rows { return Err(format!("行越界：1..{}", tm.number_of_rows)) }
    if col == 0 || col > tm.number_of_columns { return Err(format!("列越界：1..{}", tm.number_of_columns)) }
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (ti, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let mut tile = <tst::Tile as Message>::decode(docs[ti].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let row_info = tile.row_infos.get_mut((row - 1) as usize).ok_or("行不存在")?;
    let offs = row_info.cell_offsets.clone().unwrap_or(row_info.cell_offsets_pre_bnc.clone());
    let buf = row_info.cell_storage_buffer.clone().unwrap_or(row_info.cell_storage_buffer_pre_bnc.clone());
    let mut cells = crate::table::split_cells(&buf, &offs, row_info.cell_count);
    let c = (col - 1) as usize;
    let Some(Some(cell)) = cells.get_mut(c) else { return Err("该单元格为空".into()) };
    if cell.len() < 36 { return Err("该单元格不支持条件高亮（需要数字格）".into()) }
    let val = [cell[12], cell[13], cell[14], cell[15]];
    let newc: Vec<u8> = if on {
        let mut v = vec![0x05, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x81, 0x31, 0x00, 0x00];
        v.extend_from_slice(&val);
        v.extend_from_slice(&[0u8; 10]);
        v.extend_from_slice(&[0x40, 0x30, 0x02, 0x00, 0x00, 0x00, 0x0f, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00]);
        v
    } else {
        let mut v = vec![0x05, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x30, 0x00, 0x00];
        v.extend_from_slice(&val);
        v.extend_from_slice(&[0u8; 10]);
        v.extend_from_slice(&[0x40, 0x30, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00]);
        v
    };
    if newc.len() != if on { 44 } else { 36 } { return Err("内部错误：结构长度不对".into()) }
    *cell = newc;
    let (nb, no, nc) = crate::table::rebuild_cells(&cells);
    row_info.cell_storage_buffer = Some(nb);
    row_info.cell_offsets = Some(no);
    row_info.cell_count = nc;
    row_info.cell_storage_buffer_pre_bnc = Vec::new();
    row_info.cell_offsets_pre_bnc = Vec::new();
    docs[ti].segs[si].objs[oi] = tile.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(())
}

/// 列出表格里的公式（TableDataList 条目中带 formula 的）。
pub fn list_formulas(path: &str, ref_str: &str, json_out: bool) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    let mut n = 0usize;
    for (t, b) in map.values() {
        if schema::type_name(*t) != Some("TST.TableDataList") { continue }
        let Ok(tdl) = <tst::TableDataList as Message>::decode(b.as_slice()) else { continue };
        if tdl.list_type != 3 { continue }  // FORMULA=3
        for e in &tdl.entries {
            let Some(f) = &e.formula else { continue };
            // 2026-12-05：输出每个节点的类型和函数索引（用于查 SUM 的 function_index）
            let nodes_desc: Vec<String> = f.ast_node_array.ast_node.iter().map(|nd| {
                let ty = nd.ast_node_type;
                if ty == 16 { format!("fn{}", nd.ast_function_node_index.unwrap_or(0)) }
                else { format!("t{}", ty) }
            }).collect();
            if json_out {
                println!("{{\"key\":{},\"nodes\":{},\"host_row\":{:?},\"host_column\":{:?},\"node_types\":[{}]}}",
                    e.key, f.ast_node_array.ast_node.len(), f.host_row, f.host_column,
                    nodes_desc.iter().map(|x| format!("\"{}\"", x)).collect::<Vec<_>>().join(","));
                n += 1;
                continue;
            }
            println!(
                "公式 key={} 节点数={} host=({:?},{:?}) 节点=[{}]",
                e.key,
                f.ast_node_array.ast_node.len(),
                f.host_row,
                f.host_column,
                nodes_desc.join(", ")
            );
            n += 1;
        }
    }
    if n == 0 {
        println!("表格 {ref_str}（{} 行 × {} 列）里没有公式", tm.number_of_rows, tm.number_of_columns);
    } else {
        println!("共 {n} 条公式");
    }
    Ok(n)
}


/// 给单元格设置 SUM 公式：=SUM(范围)。
pub fn set_sum_formula(
    src: &str, dst: &str, ref_str: &str,
    row: u32, col: u32, calc: &str,
    r1: u32, c1: u32, r2: u32, c2: u32,
) -> Result<u32, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    if row == 0 || row > tm.number_of_rows { return Err(format!("行越界：1..{}", tm.number_of_rows)) }
    if col == 0 || col > tm.number_of_columns { return Err(format!("列越界：1..{}", tm.number_of_columns)) }
    let table_id = tm.table_id.clone();

    // 1) 找 DataList（list_type=2），造一条带公式的 entry
    let mut fmt_tables: Vec<(u64, tst::TableDataList)> = Vec::new();
    let mut new_key: Option<u32> = None;
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("TST.TableDataList") { continue }
        let Ok(tdl) = <tst::TableDataList as Message>::decode(b.as_slice()) else { continue };
        if tdl.list_type != 3 { continue }  // FORMULA=3
        fmt_tables.push((*id, tdl));
    }
    if fmt_tables.is_empty() { return Err("找不到表格数据表（list_type=2）".into()) }
    let mut formula = crate::table::sum_formula(&table_id, r1, c1, r2, c2);
    formula.host_row = Some(row - 1);
    formula.host_column = Some(col - 1);
    for (_id, tdl) in fmt_tables.iter_mut() {
        let next = tdl.next_list_id.max(1);
        tdl.entries.push(tst::table_data_list::ListEntry {
            key: next,
            refcount: 1,
            formula: Some(formula.clone()),
            ..Default::default()
        });
        tdl.next_list_id = next + 1;
        new_key = Some(next);
    }
    let key = new_key.ok_or("构造公式条目失败")?;

    // 2) 写回所有计算表
    for (dl_id, tdl) in &fmt_tables {
        if let Some((di, si, oi)) = write::find_object(&docs, *dl_id, "") {
            docs[di].segs[si].objs[oi] = tdl.encode_to_vec();
        }
    }

    // 3) 更新计算引擎的 number_of_formulas
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("TSCE.CalculationEngineArchive") { continue }
        if let Ok(mut ce) = <crate::tsce::CalculationEngineArchive as Message>::decode(b.as_slice()) {
            {
                let cur = ce.dependency_tracker.number_of_formulas.unwrap_or(0);
                ce.dependency_tracker.number_of_formulas = Some(cur + 1);
                if let Some((di, si, oi)) = write::find_object(&docs, *id, "") {
                    docs[di].segs[si].objs[oi] = ce.encode_to_vec();
                }
            }
        }
    }

    // 4) 目标单元格尾部 key 指向新条目
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (ti, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let mut tile = <tst::Tile as Message>::decode(docs[ti].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    // Keynote 打开静态文件时**不跑计算引擎**（实测：改 B1 为 999，公式结果仍是旧缓存值），
    // 所以 kn 必须自己算好结果写进目标格的值。
    let mut nums: Vec<i64> = Vec::new();
    for rr in r1..=r2 {
        for cc in c1..=c2 {
            let Some(ri2) = tile.row_infos.get((rr - 1) as usize) else { continue };
            let offs2 = ri2.cell_offsets.as_ref().unwrap_or(&ri2.cell_offsets_pre_bnc);
            let buf2 = ri2.cell_storage_buffer.as_ref().unwrap_or(&ri2.cell_storage_buffer_pre_bnc);
            let ci = (cc - 1) as usize;
            if ci * 2 + 1 >= offs2.len() { continue }
            let st = u16::from_le_bytes([offs2[ci * 2], offs2[ci * 2 + 1]]) as usize;
            if st == 0xFFFF || st + 16 > buf2.len() { continue }
            if buf2[st + 1] != 0x02 { continue }
            nums.push(i32::from_le_bytes([buf2[st + 12], buf2[st + 13], buf2[st + 14], buf2[st + 15]]) as i64);
        }
    }
    let sum: i64 = match calc {
        "sum" => nums.iter().sum(),
        "avg" => if nums.is_empty() { 0 } else { (nums.iter().sum::<i64>() as f64 / nums.len() as f64).round() as i64 },
        "max" => nums.iter().copied().max().unwrap_or(0),
        "min" => nums.iter().copied().min().unwrap_or(0),
        "count" => nums.len() as i64,
        other => return Err(format!("不支持的算法：{other}")),
    };


    let row_info = tile.row_infos.get_mut((row - 1) as usize).ok_or("行不存在")?;
    let offs = row_info.cell_offsets.clone().unwrap_or(row_info.cell_offsets_pre_bnc.clone());
    let buf = row_info.cell_storage_buffer.clone().unwrap_or(row_info.cell_storage_buffer_pre_bnc.clone());
    let mut cells = crate::table::split_cells(&buf, &offs, row_info.cell_count);
    let c = (col - 1) as usize;
    let Some(Some(cell)) = cells.get_mut(c) else { return Err("该单元格为空".into()) };
    if cell.len() < 36 { return Err("该单元格不支持公式（需数字格）".into()) }
    // 公式格 = 原格 + 4 字节 key（36 → 40）
    if cell.len() == 36 {
        cell.extend_from_slice(&[0, 0, 0, 0]);
    }
    let n = cell.len();
    cell[n - 4..].copy_from_slice(&key.to_le_bytes());
    // 把算好的结果写进值（KEYNOTE 不会自己算）
    cell[12..16].copy_from_slice(&(sum as i32).to_le_bytes());
    let (nb, no, nc) = crate::table::rebuild_cells(&cells);
    row_info.cell_storage_buffer = Some(nb);
    row_info.cell_offsets = Some(no);
    row_info.cell_count = nc;
    row_info.cell_storage_buffer_pre_bnc = Vec::new();
    row_info.cell_offsets_pre_bnc = Vec::new();
    docs[ti].segs[si].objs[oi] = tile.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(key)
}

/// 列出表格里公式的依赖记录（CellRecordTileArchive：哪些格参与了计算）。
/// 依赖记录是文档级的（不归属单个表），所以 ref 参数无意义。
/// 2026-12-07：此前 ref 被静默忽略，用户传了以为按表过滤；现在传了就明确报错。
pub fn list_dependencies(path: &str, ref_str: &str, json_out: bool) -> Result<usize, String> {
    if !ref_str.is_empty() {
        return Err("table-deps 列出**全文档**的公式依赖记录，不支持按 ref 过滤（去掉第二个参数即可）".into());
    }
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut n = 0usize;
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("TSCE.CellRecordTileArchive") { continue }
        let Ok(tile) = <crate::tsce::CellRecordTileArchive as Message>::decode(b.as_slice()) else { continue };
        if tile.cell_records.is_empty() { continue }
        if json_out {
            for r in &tile.cell_records {
                println!("{{\"tile\":{},\"row\":{},\"column\":{},\"cycle\":{},\"has_precedents\":{}}}",
                    id, r.row, r.column, r.is_in_a_cycle.unwrap_or(false), r.has_calculated_precedents.unwrap_or(false));
            }
            n += 1;
            continue;
        }
        println!(
            "依赖块 #{id}：row_begin={} col_begin={} 记录 {} 条",
            tile.tile_row_begin, tile.tile_column_begin, tile.cell_records.len()
        );
        for r in tile.cell_records.iter().take(12) {
            let cyc = r.is_in_a_cycle.unwrap_or(false);
            let npre = r.has_calculated_precedents.unwrap_or(false);
            println!(
                "  R{}C{}  脏计数={:?} 循环={} 有前驱={}",
                r.row + 1, r.column + 1, r.dirty_self_plus_precedents_count, cyc, npre
            );
        }
        if tile.cell_records.len() > 12 { println!("  …（其余 {} 条省略）", tile.cell_records.len() - 12); }
        n += 1;
    }
    if n == 0 { println!("文档里没有公式依赖记录"); } else { println!("共 {n} 个依赖块"); }
    Ok(n)
}

/// 列出条件高亮规则（TST.ConditionalStyleSetArchive）。
/// 条件规则同样是文档级的。2026-12-07：ref 不再被静默忽略。
pub fn list_cond_rules(path: &str, ref_str: &str, json_out: bool) -> Result<usize, String> {
    if !ref_str.is_empty() {
        return Err("table-cond-rules 列出**全文档**的条件高亮规则，不支持按 ref 过滤（去掉第二个参数即可）".into());
    }
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut total = 0usize;
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("TST.ConditionalStyleSetArchive") { continue }
        let Ok(set) = <crate::tst::ConditionalStyleSetArchive as Message>::decode(b.as_slice()) else { continue };
        let rules = set.rules.as_ref().map(|r| r.rule.len()).unwrap_or(0);
        if json_out {
            if let Some(rs) = &set.rules {
                for (i, r) in rs.rule.iter().enumerate() {
                    let style = r.cell_style.identifier;
                    let nodes = r.predicate.as_ref().map(|p| p.formula.as_ref().map(|f| f.ast_node_array.ast_node.len()).unwrap_or(0)).unwrap_or(0);
                    println!("{{\"set\":{},\"index\":{},\"style\":{},\"predicate_nodes\":{}}}", id, i, style, nodes);
                }
            }
            total += 1;
            continue;
        }
        println!("条件高亮 #{id}：ruleCount={} rules={}", set.rule_count, rules);
        if let Some(rs) = &set.rules {
            for (i, r) in rs.rule.iter().enumerate() {
                let style = r.cell_style.identifier;
                let nodes = r.predicate.as_ref().map(|p| p.formula.as_ref().map(|f| f.ast_node_array.ast_node.len()).unwrap_or(0)).unwrap_or(0);
                println!("  [{i}] 样式 #{style}，谓词节点 {nodes} 个");
            }
        }
        total += 1;
    }
    if total == 0 { println!("文档里没有条件高亮规则"); } else { println!("共 {total} 组规则"); }
    Ok(total)
}

/// 给表格添加一条「等于某值」的条件高亮规则（复制现有规则结构，只改阈值）。
pub fn add_cond_rule(src: &str, dst: &str, threshold: f64, op: &str) -> Result<usize, String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let mut docs2 = write::load_docs(src)?;
    let mut done = 0usize;
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("TST.ConditionalStyleSetArchive") { continue }
        let Ok(mut set) = <crate::tst::ConditionalStyleSetArchive as Message>::decode(b.as_slice()) else { continue };
        let Some(rules) = set.rules.as_mut() else { continue };
        let Some(first) = rules.rule.first().cloned() else { continue };
        let mut r = first;
        // 比较运算符 → AST 节点类型
        let cmp = match op {
            "=" | "==" | "eq" => crate::tsce::ast_node_array_archive::AstNodeType::EqualToNode,
            ">" | "gt" => crate::tsce::ast_node_array_archive::AstNodeType::GreaterThanNode,
            ">=" | "ge" => crate::tsce::ast_node_array_archive::AstNodeType::GreaterThanOrEqualToNode,
            "<" | "lt" => crate::tsce::ast_node_array_archive::AstNodeType::LessThanNode,
            "<=" | "le" => crate::tsce::ast_node_array_archive::AstNodeType::LessThanOrEqualToNode,
            "!=" | "ne" => crate::tsce::ast_node_array_archive::AstNodeType::NotEqualToNode,
            other => return Err(format!("未知运算符：{other}（支持 = > >= < <= !=）")),
        } as i32;
        // 改谓词里的 NUMBER 与比较节点
        if let Some(p) = r.predicate.as_mut() {
            if let Some(f) = p.formula.as_mut() {
                for n in f.ast_node_array.ast_node.iter_mut() {
                    if n.ast_node_type == crate::tsce::ast_node_array_archive::AstNodeType::NumberNode as i32 {
                        n.ast_number_node_number = Some(threshold);
                    }
                    // 把旧的等于节点换成目标比较节点
                    let is_cmp = n.ast_node_type >= 7 && n.ast_node_type <= 12;
                    if is_cmp {
                        n.ast_node_type = cmp;
                    }
                }
            }
        }
        rules.rule.push(r);
        set.rule_count = rules.rule.len() as u32;
        if let Some((di, si, oi)) = write::find_object(&docs2, *id, "") {
            docs2[di].segs[si].objs[oi] = set.encode_to_vec();
            done += 1;
        }
    }
    if done == 0 { return Err("找不到条件高亮规则（样本里没有 ConditionalStyleSetArchive）".into()) }
    write::save_docs(src, dst, &docs2)?;
    Ok(done)
}

/// 读取表格的单元格值（数字格取 int32 / 文本格取字符串引用）。
/// 表格导出 CSV：每行一句，逗号分隔；含逗号/引号/换行的字段加引号转义。
pub fn table_csv(path: &str, ref_str: &str, range: Option<(u32, u32, u32, u32)>, headers: bool, json: bool) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (ti, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let tile = <tst::Tile as Message>::decode(docs[ti].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let mut text_map: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
    for (t, b) in map.values() {
        if schema::type_name(*t) != Some("TST.TableDataList") { continue }
        let Ok(tdl) = <tst::TableDataList as Message>::decode(b.as_slice()) else { continue };
        for e in &tdl.entries {
            if let Some(sv) = &e.string { text_map.insert(e.key, sv.clone()); }
        }
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut max_cols = 0usize;
    for row in tile.row_infos.iter() {
        let offs = row.cell_offsets.as_ref().unwrap_or(&row.cell_offsets_pre_bnc);
        let buf = row.cell_storage_buffer.as_ref().unwrap_or(&row.cell_storage_buffer_pre_bnc);
        let mut cols: Vec<String> = Vec::new();
        for c in 0..row.cell_count as usize {
            if c * 2 + 1 >= offs.len() { break }
            let s = u16::from_le_bytes([offs[c * 2], offs[c * 2 + 1]]) as usize;
            if s == 0xFFFF { cols.push(String::new()); continue }
            let e = if (c + 1) * 2 + 1 < offs.len() {
                u16::from_le_bytes([offs[(c + 1) * 2], offs[(c + 1) * 2 + 1]]) as usize
            } else { buf.len() };
            if s >= e { cols.push(String::new()); continue }
            let end = e.min(buf.len()).min(s + 512);
            let cell = &buf[s..end];
            if cell.len() < 16 { cols.push(String::new()); continue }
            let val = i32::from_le_bytes([cell[12], cell[13], cell[14], cell[15]]);
            let is_text = cell[1] == 0x03 || matches!(cell.len(), 20 | 24 | 28) && cell[0] == 0x05;
            let text = if is_text { text_map.get(&(val as u32)).cloned().unwrap_or_default() } else { String::new() };
            cols.push(if is_text { text } else { val.to_string() });
        }
        max_cols = max_cols.max(cols.len());
        rows.push(cols);
    }
    for r in rows.iter_mut() { while r.len() < max_cols { r.push(String::new()); } }
    let (r1, c1, r2, c2) = range.unwrap_or((1, 1, rows.len() as u32, max_cols as u32));
    if r1 == 0 || c1 == 0 || r2 < r1 || c2 < c1 {
        return Err(format!("range 无效：{r1}:{c1}-{r2}:{c2}"));
    }
    if json {
        let mut out_rows: Vec<Vec<String>> = Vec::new();
        for r in rows.iter().skip(r1 as usize - 1).take((r2 - r1 + 1) as usize) {
            out_rows.push(r.iter().skip(c1 as usize - 1).take((c2 - c1 + 1) as usize).cloned().collect());
        }
        println!("{}", serde_json::json!({
            "rows": out_rows, "count": out_rows.len(),
            "header_rows": tm.number_of_header_rows.unwrap_or(0),
            "header_columns": tm.number_of_header_columns.unwrap_or(0)
        }));
        return Ok(out_rows.len());
    }
    if headers {
        println!("# header_rows={} header_columns={}", tm.number_of_header_rows.unwrap_or(0), tm.number_of_header_columns.unwrap_or(0));
    }
    let mut n = 0usize;
    for r in rows.iter().skip(r1 as usize - 1).take((r2 - r1 + 1) as usize) {
        let slice: Vec<String> = r.iter().skip(c1 as usize - 1).take((c2 - c1 + 1) as usize).cloned().collect();
        let line: Vec<String> = slice.iter().map(|s| csv_escape(s)).collect();
        println!("{}", line.join(","));
        n += 1;
    }
    Ok(n)
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// CSV 导入表格：逐格调用 set_cell（链式 dst），只改数字格；文本格跳过并计数。
pub fn import_csv(src: &str, dst: &str, ident: u64, csv_path: &str, range: Option<(u32, u32, u32, u32)>) -> Result<(usize, usize), String> {
    let csv = std::fs::read_to_string(csv_path).map_err(|e| format!("读 CSV 失败：{e}"))?;
    let mut cur = src.to_string();
    let mut written = 0usize;
    let mut skipped = 0usize;
    let mut idx = 0usize;
    let (r1, c1, r2, c2) = range.unwrap_or((1, 1, u32::MAX, u32::MAX));
    for (ri, line) in csv.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let r = ri as u32 + 1;
        if r < r1 || r > r2 { continue }
        for (ci, val) in line.split(',').enumerate() {
            let c = ci as u32 + 1;
            if c < c1 || c > c2 { continue }
            let v = val.trim().trim_matches('"');
            if v.is_empty() { continue }
            idx += 1;
            let tmp = format!("{dst}.tmp{idx}");
            match crate::table::set_cell(&cur, &tmp, ident, ri as u32 + 1, ci as u32 + 1, v) {
                Ok(()) => {
                    cur = tmp;
                    written += 1;
                }
                Err(e) => {
                    skipped += 1;
                    eprintln!("⚠️  第 {} 行第 {} 列「{}」跳过：{}", ri + 1, ci + 1, v, e);
                }
            }
        }
    }
    if written == 0 {
        return Err("CSV 没有可导入的数字格".into());
    }
    std::fs::rename(&cur, dst).map_err(|e| format!("重命名 {cur} → {dst} 失败：{e}"))?;
    Ok((written, skipped))
}

pub fn list_cells(path: &str, ref_str: &str, json_out: bool, range: Option<(u32, u32, u32, u32)>) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (ti, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let tile = <tst::Tile as Message>::decode(docs[ti].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    // 文本格的字符串存在 TableDataList（list_type=3）的 string 字段里，用 Cell 头的值当 key
    let mut text_map: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
    for (t, b) in map.values() {
        if schema::type_name(*t) != Some("TST.TableDataList") { continue }
        let Ok(tdl) = <tst::TableDataList as Message>::decode(b.as_slice()) else { continue };
        for e in &tdl.entries {
            if let Some(sv) = &e.string { text_map.insert(e.key, sv.clone()); }
        }
    }
    let (r1, c1, r2, c2) = range.unwrap_or((1, 1, u32::MAX, u32::MAX));
    let mut n = 0usize;
    for (ri, row) in tile.row_infos.iter().enumerate() {
        let r = ri as u32 + 1;
        if r < r1 || r > r2 { continue }
        let offs = row.cell_offsets.as_ref().unwrap_or(&row.cell_offsets_pre_bnc);
        let buf = row.cell_storage_buffer.as_ref().unwrap_or(&row.cell_storage_buffer_pre_bnc);
        for c in 0..row.cell_count as usize {
            let cnum = c as u32 + 1;
            if cnum < c1 || cnum > c2 { continue }
            if c * 2 + 1 >= offs.len() { break }
            let s = u16::from_le_bytes([offs[c * 2], offs[c * 2 + 1]]) as usize;
            if s == 0xFFFF { continue }
            let e = if (c + 1) * 2 + 1 < offs.len() {
                u16::from_le_bytes([offs[(c + 1) * 2], offs[(c + 1) * 2 + 1]]) as usize
            } else { buf.len() };
            if s >= e { continue }
            // offs 末尾可能没有边界，限制单格最多 512 字节
            let end = e.min(buf.len()).min(s + 512);
            let cell = &buf[s..end];
            if cell.len() < 16 { continue }
            let val = i32::from_le_bytes([cell[12], cell[13], cell[14], cell[15]]);
            // 05 03 = textCellType；也可能落在其它字节布局，用长度兜底（20/24/28 字节为文本格）
            let is_text = cell[1] == 0x03 || matches!(cell.len(), 20 | 24 | 28) && cell[0] == 0x05;
            let text = if is_text { text_map.get(&(val as u32)).cloned().unwrap_or_default() } else { String::new() };
            if json_out {
                if is_text {
                    println!("{{\"row\":{},\"column\":{},\"text\":{},\"bytes\":{}}}", ri + 1, c + 1, serde_json::to_string(&text).unwrap_or_default(), cell.len());
                } else {
                    println!("{{\"row\":{},\"column\":{},\"int\":{},\"bytes\":{}}}", ri + 1, c + 1, val, cell.len());
                }
            } else if is_text {
                if text.is_empty() {
                    println!("R{}C{} = <文本 key={}>（{} 字节）", ri + 1, c + 1, val, cell.len());
                } else {
                    println!("R{}C{} = {:?}（{} 字节，文本）", ri + 1, c + 1, text, cell.len());
                }
            } else {
                println!("R{}C{} = {}（{} 字节）", ri + 1, c + 1, val, cell.len());
            }
            n += 1;
        }
    }
    println!("共 {n} 个非空单元格");
    Ok(n)
}

/// 列出表格里的所有文字（TableDataList 的 string 条目）。
pub fn list_texts(path: &str, json_out: bool) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut n = 0usize;
    for (t, b) in map.values() {
        if schema::type_name(*t) != Some("TST.TableDataList") { continue }
        let Ok(tdl) = <tst::TableDataList as Message>::decode(b.as_slice()) else { continue };
        for e in &tdl.entries {
            let Some(s) = &e.string else { continue };
            if s.is_empty() { continue }
            if json_out {
                println!("{{\"list_type\":{},\"key\":{},\"text\":{}}}", tdl.list_type, e.key, serde_json::to_string(s).unwrap_or_default());
            } else {
                println!("[type {} key {}] {}", tdl.list_type, e.key, s);
            }
            n += 1;
        }
    }
    if n == 0 { println!("文档里没有表格文字"); } else { println!("共 {n} 条表格文字"); }
    Ok(n)
}

/// 读取单个单元格的值（行/列从 1 开始）。
pub fn get_cell(path: &str, ref_str: &str, row: u32, col: u32, json_out: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let model_id = resolve_model(&map, ref_str)?;
    let (_, tb) = map.get(&model_id).ok_or("找不到表格")?;
    let tm = <tst::TableModelArchive as Message>::decode(tb.as_slice()).map_err(|e| e.to_string())?;
    if row == 0 || row > tm.number_of_rows { return Err(format!("行越界：1..{}", tm.number_of_rows)) }
    if col == 0 || col > tm.number_of_columns { return Err(format!("列越界：1..{}", tm.number_of_columns)) }
    let tile_id = tm.base_data_store.tiles.tiles.first().ok_or("表格没有数据块")?.tile.identifier;
    let (ti, si, oi) = write::find_object(&docs, tile_id, "tile").ok_or("未定位 Tile")?;
    let tile = <tst::Tile as Message>::decode(docs[ti].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let row_info = tile.row_infos.get((row - 1) as usize).ok_or("行不存在")?;
    let offs = row_info.cell_offsets.as_ref().unwrap_or(&row_info.cell_offsets_pre_bnc);
    let buf = row_info.cell_storage_buffer.as_ref().unwrap_or(&row_info.cell_storage_buffer_pre_bnc);
    let c = (col - 1) as usize;
    if c * 2 + 1 >= offs.len() { return Err("该格不存在".into()) }
    let s = u16::from_le_bytes([offs[c * 2], offs[c * 2 + 1]]) as usize;
    if s == 0xFFFF { return Err("该格为空".into()) }
    let e = if (c + 1) * 2 + 1 < offs.len() {
        u16::from_le_bytes([offs[(c + 1) * 2], offs[(c + 1) * 2 + 1]]) as usize
    } else { buf.len() };
    if s >= e { return Err("该格为空".into()) }
    let cell = &buf[s..e.min(buf.len()).min(s + 512)];
    if cell.len() < 16 { return Err("单元格太短".into()) }
    let val = i32::from_le_bytes([cell[12], cell[13], cell[14], cell[15]]);
    let is_text = cell[1] == 0x03 || matches!(cell.len(), 20 | 24 | 28) && cell[0] == 0x05;
    if json_out {
        if is_text {
            println!("{{\"row\":{row},\"column\":{col},\"text_key\":{val},\"bytes\":{}}}", cell.len());
        } else {
            println!("{{\"row\":{row},\"column\":{col},\"int\":{val},\"bytes\":{}}}", cell.len());
        }
    } else if is_text {
        println!("R{row}C{col} = <文本 key={val}>（{} 字节）", cell.len());
    } else {
        println!("R{row}C{col} = {val}（{} 字节）", cell.len());
    }
    Ok(())
}

/// 从指定页删除一个表格（按 ident）。
pub fn delete_table(src: &str, dst: &str, page: usize, ident: u64) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    // 若传的是 TableModelArchive 的 ident，自动换成引用它的 TableInfoArchive
    let ident = if schema::type_name(*map.get(&ident).map(|(t, _)| t).unwrap_or(&0)) == Some("TST.TableModelArchive") {
        let mut enc = Vec::new();
        crate::iwa::uvarint_encode(&mut enc, ident);
        let mut found = None;
        for (id, (t, b)) in &map {
            if schema::type_name(*t) == Some("TST.TableInfoArchive") && b.windows(enc.len()).any(|w| w == enc.as_slice()) {
                found = Some(*id);
                break;
            }
        }
        found.ok_or_else(|| format!("找不到引用表格模型 {ident} 的 TableInfoArchive"))?
    } else { ident };
    let slides = write::slides(&map);
    if page == 0 || page > slides.len() { return Err(format!("页码越界：1..{}", slides.len())) }
    let ids = write::slide_node_ids(&map);
    let node = <crate::kn::SlideNodeArchive as prost::Message>::decode(map.get(&ids[page - 1]).ok_or("节点不存在")?.1.as_slice()).map_err(|e| e.to_string())?;
    let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
    let (di, si, oi) = write::find_object(&docs, slide_id, "slidearchive").ok_or("找不到 SlideArchive")?;
    let mut sa = <crate::kn::SlideArchive as prost::Message>::decode(docs[di].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let before = sa.owned_drawables.len();
    sa.owned_drawables.retain(|r| r.identifier != ident);
    sa.drawables_z_order.retain(|r| r.identifier != ident);
    if sa.owned_drawables.len() == before { return Err(format!("第 {page} 页没有 ident={ident} 的对象")) }
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &prost::Message::encode_to_vec(&sa))?;
    println!("第 {page} 页已移除表格 {ident}");
    Ok(())
}
