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
