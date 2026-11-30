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

pub fn apply(src: &str, dst: &str, pairs: &[String]) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let doc_id = doc_ident(&map)?;
    let (_t, mut doc_msg) = reflect::decode_ident(&map, doc_id)?;
    let show_id = show_ident(&doc_msg)?;
    let (_st, mut show_msg) = reflect::decode_ident(&map, show_id)?;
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
                    other => other.parse::<i32>().map_err(|_| format!("未知模式：{other}"))?,
                };
                reflect::set_path(&mut show_msg, "mode", &m.to_string())?;
            }
            "language" => {
                reflect::set_path(&mut doc_msg, "super.document_language", value)?;
                doc_changed = true;
            }
            other => return Err(format!("未知文档属性：{other}")),
        }
    }

    // 写回 show
    let (sdi, ssi, soi) = write::find_object(&docs, show_id, "").ok_or("找不到 show")?;
    docs[sdi].segs[ssi].objs[soi] = show_msg.encode_to_vec();
    if doc_changed {
        let (ddi, dsi, doi) = write::find_object(&docs, doc_id, "").ok_or("找不到文档")?;
        docs[ddi].segs[dsi].objs[doi] = doc_msg.encode_to_vec();
    }
    write::save_docs(src, dst, &docs)?;
    Ok(())
}

pub fn props(path: &str) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let doc_id = doc_ident(&map)?;
    let (_t, doc_msg) = reflect::decode_ident(&map, doc_id)?;
    let show_id = show_ident(&doc_msg)?;
    let (_st, show_msg) = reflect::decode_ident(&map, show_id)?;
    println!("文档 #{doc_id}，show #{show_id}");
    println!("{}", serde_json::to_string_pretty(&reflect::message_to_json(&show_msg, false)).map_err(|e| e.to_string())?);
    Ok(())
}
