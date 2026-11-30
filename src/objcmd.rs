//! 对象通用属性：锁定、纵横比锁定、无障碍描述、题注显隐、翻转。
use prost::Message;

use crate::{object, reflect, schema, write};

/// 对象 drawable 层前缀（不同对象嵌套层数不同）。
fn drawable_prefix(type_name: &str) -> Result<&'static str, String> {
    Ok(match type_name {
        "KN.PlaceholderArchive" => "super.super.super",
        "TSWP.ShapeInfoArchive" => "super.super",
        "TSD.ImageArchive" | "TSD.MovieArchive" | "TSD.GroupArchive"
        | "TSCH.ChartDrawableArchive" | "TST.TableInfoArchive" => "super",
        "TSD.ConnectionLineArchive" => "super",
        other => return Err(format!("{other} 不支持对象通用属性")),
    })
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, mut msg) = reflect::decode_ident(&map, ident)?;
    let prefix = drawable_prefix(&type_name)?;

    let mut flip_keys = Vec::new();
    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        let v = match value {
            "on" | "yes" => "true",
            "off" | "no" => "false",
            other => other,
        };
        match key.trim() {
            "lock" => reflect::set_path(&mut msg, &format!("{prefix}.locked"), v)?,
            "aspect-locked" => reflect::set_path(&mut msg, &format!("{prefix}.aspect_ratio_locked"), v)?,
            "accessibility" => reflect::set_path(&mut msg, &format!("{prefix}.accessibility_description"), value)?,
            "title-hidden" => reflect::set_path(&mut msg, &format!("{prefix}.title_hidden"), v)?,
            "caption-hidden" => reflect::set_path(&mut msg, &format!("{prefix}.caption_hidden"), v)?,
            "flip-h" | "flip-v" => flip_keys.push((key.trim().to_string(), v.to_string())),
            other => return Err(format!("未知对象属性：{other}")),
        }
    }
    // 翻转在 pathsource 上（形状类）
    for (k, v) in flip_keys {
        let path = if k == "flip-h" { "super.pathsource.horizontalFlip" } else { "super.pathsource.verticalFlip" };
        reflect::set_path(&mut msg, path, &v)?;
    }

    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到对象")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &msg.encode_to_vec())?;
    Ok(())
}

pub fn props(path: &str, ref_str: &str) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, msg) = reflect::decode_ident(&map, ident)?;
    let prefix = drawable_prefix(&type_name)?;
    println!("{ref_str}（{type_name}）");
    for key in ["locked", "aspect_ratio_locked", "accessibility_description", "title_hidden", "caption_hidden"] {
        let v = reflect::get_path(&msg, &format!("{prefix}.{key}")).unwrap_or(serde_json::Value::Null);
        println!("  {key} = {v}");
    }
    Ok(())
}
