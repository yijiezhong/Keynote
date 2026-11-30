//! 链接与批注：对象超链接、批注文字读取/修改。
use prost::Message;
use prost_reflect::DynamicMessage;

use crate::{object, reflect, schema, tsd, tswp, write};

fn link_path(type_name: &str) -> &'static str {
    match type_name {
        // Placeholder → ShapeInfo → Shape → Drawable
        "KN.PlaceholderArchive" => "super.super.super.hyperlink_url",
        // ShapeInfoArchive → ShapeArchive → DrawableArchive
        "TSWP.ShapeInfoArchive" => "super.super.hyperlink_url",
        "TSD.ImageArchive" | "TSD.MovieArchive" | "TSD.GroupArchive" | "TSCH.ChartDrawableArchive" | "TST.TableInfoArchive" => {
            "super.hyperlink_url"
        }
        _ => "hyperlink_url",
    }
}

/// 规范链接值：url / slide:N / mailto: / exit。
pub fn normalize_link(v: &str) -> Result<String, String> {
    if v == "exit" || v == "none" {
        return Ok(if v == "none" { String::new() } else { "exit".into() });
    }
    if let Some(rest) = v.strip_prefix("slide:") {
        rest.parse::<usize>().map_err(|_| "slide 链接需要页码".to_string())?;
        return Ok(v.to_string());
    }
    if v.starts_with("http://") || v.starts_with("https://") || v.starts_with("mailto:") {
        return Ok(v.to_string());
    }
    Err(format!("链接需为 http(s)://…、slide:N、mailto:… 或 exit：{v}"))
}

pub fn link_get(path: &str, ref_str: &str) -> Result<String, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, msg) = reflect::decode_ident(&map, ident)?;
    let v = reflect::get_path(&msg, link_path(&type_name)).unwrap_or(serde_json::Value::Null);
    Ok(match v {
        serde_json::Value::String(s) => s,
        other => other.to_string(),
    })
}

pub fn link_set(src: &str, dst: &str, ref_str: &str, target: &str) -> Result<(), String> {
    let target = normalize_link(target)?;
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, mut msg) = reflect::decode_ident(&map, ident)?;
    reflect::set_path(&mut msg, link_path(&type_name), &target)?;
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到对象")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &msg.encode_to_vec())?;
    Ok(())
}

/// 对象上的批注存储 ident（若存在）。
fn comment_storage_of(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    ident: u64,
) -> Result<Option<u64>, String> {
    let (t, b) = map.get(&ident).ok_or("对象不存在")?;
    let type_name = schema::type_name(*t).ok_or("未知类型")?;
    // DrawableArchive.comment → TSWP.CommentInfoArchive
    let comment_ref = if type_name == "KN.PlaceholderArchive" {
        let ph = <crate::kn::PlaceholderArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
        ph.super_.super_.super_.comment
    } else if type_name == "TSWP.ShapeInfoArchive" {
        let si = <tswp::ShapeInfoArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
        si.super_.super_.comment
    } else if type_name == "TSD.ImageArchive" {
        let im = <tsd::ImageArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
        im.super_.comment
    } else {
        None
    };
    let Some(c) = comment_ref.as_ref() else { return Ok(None) };
    let Some((ct, cb)) = map.get(&c.identifier) else { return Ok(None) };
    if schema::type_name(*ct) != Some("TSWP.CommentInfoArchive") { return Ok(None) }
    let ci = <tswp::CommentInfoArchive as Message>::decode(cb.as_slice()).map_err(|e| e.to_string())?;
    Ok(ci.comment_storage.as_ref().map(|r| r.identifier))
}

pub fn comment_get(path: &str, ref_str: &str) -> Result<Option<String>, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let Some(sid) = comment_storage_of(&map, ident)? else { return Ok(None) };
    let (_, b) = map.get(&sid).ok_or("批注存储不存在")?;
    let cs = <tsd::CommentStorageArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
    Ok(cs.text)
}

pub fn comment_set(src: &str, dst: &str, ref_str: &str, text: &str) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let Some(sid) = comment_storage_of(&map, ident)? else {
        return Err("该对象没有批注（暂只支持修改已有批注）".into());
    };
    let (di, si, oi) = write::find_object(&docs, sid, "").ok_or("找不到批注存储")?;
    let mut cs = <tsd::CommentStorageArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    cs.text = Some(text.to_string());
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &cs.encode_to_vec())?;
    Ok(())
}
