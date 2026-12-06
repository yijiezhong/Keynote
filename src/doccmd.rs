//! 文档对象：幻灯片尺寸、页码显示、循环/自动播放、语言。
use prost::Message;
use prost_reflect::DynamicMessage;

use crate::{reflect, schema, write};

fn doc_ident(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>) -> Result<u64, String> {
    for (id, (t, _)) in map {
        if schema::type_name(*t) == Some("KN.DocumentArchive") {
            return Ok(*id);
        }
    }
    Err("找不到文档对象".into())
}

fn show_ident(msg: &DynamicMessage) -> Result<u64, String> {
    reflect::get_path(msg, "show.identifier")
        .ok()
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "文档没有 show 引用".to_string())
}

/// 把所有 drawable 的几何按比例缩放（文档改尺寸时保持布局）。
fn scale_drawables(docs: &mut [write::Doc], sx: f32, sy: f32) -> Result<usize, String> {
    let map = write::ident_map(docs);
    let objs = crate::object::index(&map);
    let mut n = 0usize;
    for o in &objs {
        if o.kind == "note" {
            continue;
        }
        let Ok((_t, mut msg)) = reflect::decode_ident(&map, o.ident) else { continue };
        // 探测 geometry 所在的 super 层级（占位符 3 层、形状 2 层、图像 1 层）
        let prefix = ["super.geometry", "super.super.geometry", "super.super.super.geometry"]
            .into_iter()
            .find(|p| reflect::get_path(&msg, &format!("{p}.size.width")).is_ok())
            .unwrap_or("super.geometry");
        let mut any = false;
        for (field, factor) in [
            ("position.x", sx),
            ("position.y", sy),
            ("size.width", sx),
            ("size.height", sy),
        ] {
            let path = format!("{prefix}.{field}");
            if let Ok(v) = reflect::get_path(&msg, &path) {
                if let Some(cur) = v.as_f64() {
                    let _ = reflect::set_path(&mut msg, &path, &format!("{}", cur as f32 * factor));
                    any = true;
                }
            }
        }
        if any {
            if let Some((di, si, oi)) = write::find_object(docs, o.ident, "") {
                docs[di].segs[si].objs[oi] = msg.encode_to_vec();
                n += 1;
            }
        }
    }
    Ok(n)
}

/// 等比缩放所有文本样式字号。
fn scale_fonts(docs: &mut [write::Doc], factor: f32) -> usize {
    let mut n = 0usize;
    for d in docs.iter_mut() {
        for seg in d.segs.iter_mut() {
            if seg.objs.is_empty() { continue }
            let Some(t) = seg.meta.first().map(|(t, _)| *t) else { continue };
            let name = schema::type_name(t).unwrap_or("");
            if name != "TSWP.CharacterStyleArchive" && name != "TSWP.ParagraphStyleArchive" {
                continue;
            }
            let Ok(mut msg) = reflect::decode_bytes(name, &seg.objs[0]) else { continue };
            if let Ok(v) = reflect::get_path(&msg, "char_properties.font_size") {
                if let Some(cur) = v.as_f64() {
                    if reflect::set_path(&mut msg, "char_properties.font_size", &format!("{}", cur as f32 * factor)).is_ok() {
                        seg.objs[0] = msg.encode_to_vec();
                        n += 1;
                    }
                }
            }
        }
    }
    n
}

pub fn apply(src: &str, dst: &str, pairs: &[String], scale: bool) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let doc_id = doc_ident(&map)?;
    let (_t, mut doc_msg) = reflect::decode_ident(&map, doc_id)?;
    let show_id = show_ident(&doc_msg)?;
    let (_st, mut show_msg) = reflect::decode_ident(&map, show_id)?;

    // 记录修改前尺寸，供 --scale 使用
    let old_w = reflect::get_path(&show_msg, "size.width")
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as f32;
    let old_h = reflect::get_path(&show_msg, "size.height")
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as f32;

    let mut doc_changed = false;
    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        match key.trim() {
            "width" => reflect::set_path(&mut show_msg, "size.width", value)?,
            "height" => reflect::set_path(&mut show_msg, "size.height", value)?,
            "slide-numbers" | "loop" | "autoplay" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                match key.trim() {
                    "slide-numbers" => reflect::set_path(&mut show_msg, "slideNumbersVisible", v)?,
                    "loop" => reflect::set_path(&mut show_msg, "loop_presentation", v)?,
                    _ => reflect::set_path(&mut show_msg, "autoplay_build_delay", v)?,
                }
            }
            "autoplay-delay" => reflect::set_path(&mut show_msg, "autoplay_transition_delay", value)?,
            "idle-timer" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                reflect::set_path(&mut show_msg, "idle_timer_active", v)?;
            }
            "idle-delay" => reflect::set_path(&mut show_msg, "idle_timer_delay", value)?,
            "mode" => {
                let m = match value {
                    "normal" => 0,
                    "autoplay" => 1,
                    "hyperlinks" => 2,
                    other => other.parse::<i32>().map_err(|_| format!("未知模式：{other}（可用 normal/autoplay/hyperlinks 或 0..2）"))?,
                };
                reflect::set_path(&mut show_msg, "mode", &m.to_string())?;
            }
            "language" => {
                reflect::set_path(&mut doc_msg, "super.document_language", value)?;
                doc_changed = true;
            }
            // 区域格式符号（TSK.FormattingSymbolsArchive，48 字段；这里只暴露最常用的 4 个）
            "currency-code" => {
                reflect::set_path(&mut doc_msg, "super.super.formatting_symbols.currency_code", value)?;
                doc_changed = true;
            }
            "decimal-separator" => {
                reflect::set_path(&mut doc_msg, "super.super.formatting_symbols.decimal_separator", value)?;
                doc_changed = true;
            }
            "grouping-separator" => {
                reflect::set_path(&mut doc_msg, "super.super.formatting_symbols.grouping_separator", value)?;
                doc_changed = true;
            }
            "date-pattern" => {
                // 同时设 short/medium/long/full 四个日期模式
                for k in ["short_date_pattern", "medium_date_pattern", "long_date_pattern", "full_date_pattern"] {
                    reflect::set_path(&mut doc_msg, &format!("super.super.formatting_symbols.{k}"), value)?;
                }
                doc_changed = true;
            }
            // 区域标识（影响日期/数字/货币格式），TSK.DocumentArchive.locale_identifier
            "locale" => {
                // locale_identifier 在 TSK.DocumentArchive 上；doc 对象的类型决定路径前缀
                // 层级：KN.DocumentArchive → super(TSA.DocumentArchive) → super(TSK.DocumentArchive)
                let ok = reflect::set_path(&mut doc_msg, "super.super.locale_identifier", value).is_ok()
                    || reflect::set_path(&mut doc_msg, "super.locale_identifier", value).is_ok()
                    || reflect::set_path(&mut doc_msg, "locale_identifier", value).is_ok();
                if !ok { return Err(format!("该文档没有 locale_identifier 字段（无法设 locale={value}）")) }
                doc_changed = true;
            }
            other => return Err(format!("未知文档属性：{other}（支持 width/height/slide-numbers/loop/autoplay/autoplay-delay/idle-timer/idle-delay/mode/language/locale/currency-code/decimal-separator/grouping-separator/date-pattern）")),
        }
    }

    if scale {
        let new_w = reflect::get_path(&show_msg, "size.width")
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as f32;
        let new_h = reflect::get_path(&show_msg, "size.height")
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as f32;
        if old_w > 0.0 && old_h > 0.0 && new_w > 0.0 && new_h > 0.0 {
            let factor = new_w / old_w;
            let n = scale_drawables(&mut docs, factor, new_h / old_h)?;
            let f = scale_fonts(&mut docs, factor);
            println!("已按比例缩放 {n} 个对象、{f} 个文本样式（{old_w:.0}×{old_h:.0} → {new_w:.0}×{new_h:.0}）");
        } else {
            println!("警告：无法读取原尺寸，未缩放对象");
        }
    }

    let (sdi, ssi, soi) = write::find_object(&docs, show_id, "").ok_or("找不到 show")?;
    docs[sdi].segs[ssi].objs[soi] = show_msg.encode_to_vec();
    if doc_changed {
        let (ddi, dsi, doi) = write::find_object(&docs, doc_id, "").ok_or("找不到文档")?;
        docs[ddi].segs[dsi].objs[doi] = doc_msg.encode_to_vec();
    }
    write::save_docs(src, dst, &docs)?;
    Ok(())
}

pub fn props(path: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let doc_id = doc_ident(&map)?;
    let (_t, doc_msg) = reflect::decode_ident(&map, doc_id)?;
    let show_id = show_ident(&doc_msg)?;
    let (_st, show_msg) = reflect::decode_ident(&map, show_id)?;
    let archive = reflect::message_to_json(&show_msg, false);
    if json {
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({
            "doc_ident": doc_id, "show_ident": show_id, "archive": archive
        })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("文档 #{doc_id}，show #{show_id}");
    println!("{}", serde_json::to_string_pretty(&archive).map_err(|e| e.to_string())?);
    Ok(())
}
