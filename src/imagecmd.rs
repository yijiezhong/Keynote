//! 图像对象：几何、透明度、边框、阴影、倒影、图像调整。
//!
//! 与形状一样复制样式对象后修改，避免污染共享样式。
use prost::Message;
use prost_reflect::{DynamicMessage, ReflectMessage};

use crate::{object, reflect, schema, write};

fn props_prefix(style_type: &str) -> Result<&'static str, String> {
    match style_type {
        "TSD.MediaStyleArchive" => Ok("media_properties"),
        other => Err(format!("{other} 不是媒体样式")),
    }
}

fn geometry_path(key: &str) -> Option<&'static str> {
    Some(match key {
        "x" => "super.geometry.position.x",
        "y" => "super.geometry.position.y",
        "w" | "width" => "super.geometry.size.width",
        "h" | "height" => "super.geometry.size.height",
        "angle" | "rotation" => "super.geometry.angle",
        _ => return None,
    })
}

fn style_key(key: &str) -> Option<&'static str> {
    Some(match key {
        "opacity" => "opacity",
        "border" => "stroke.color",
        "border-width" => "stroke.width",
        "shadow" => "shadow.is_enabled",
        "shadow-color" => "shadow.color",
        "shadow-offset" => "shadow.offset",
        "shadow-angle" => "shadow.angle",
        "shadow-radius" => "shadow.radius",
        "shadow-opacity" => "shadow.opacity",
        "reflection" => "reflection.opacity",
        _ => return None,
    })
}

fn adjust_key(key: &str) -> Option<&'static str> {
    Some(match key {
        "exposure" => "exposure",
        "saturation" => "saturation",
        "contrast" => "contrast",
        "highlights" => "highlights",
        "shadows" => "shadows",
        "sharpness" => "sharpness",
        "denoise" => "denoise",
        "temperature" => "temperature",
        "tint" => "tint",
        "enhance" => "enhance",
        _ => return None,
    })
}

fn register_in_stylesheet(docs: &mut [write::Doc], stylesheet_id: u64, new_id: u64) -> Result<(), String> {
    let (di, si, oi) = write::find_object(docs, stylesheet_id, "").ok_or("找不到样式表")?;
    let mut ss = <crate::tss::StylesheetArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    if !ss.styles.iter().any(|r| r.identifier == new_id) {
        ss.styles.push(crate::tsp::Reference { identifier: new_id, ..Default::default() });
    }
    docs[di].segs[si].objs[oi] = ss.encode_to_vec();
    Ok(())
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, mut img_msg) = reflect::decode_ident(&map, ident)?;
    if type_name != "TSD.ImageArchive" {
        return Err(format!("{ref_str} 不是图像对象（{type_name}）"));
    }

    let style_ident = reflect::get_path(&img_msg, "style.identifier")
        .ok()
        .and_then(|v| v.as_u64())
        .ok_or("图像没有样式引用")?;
    let (style_type, mut style_msg) = reflect::decode_ident(&map, style_ident)?;
    let prefix = props_prefix(&style_type)?;

    let mut style_changed = false;
    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        let key = key.trim();
        if let Some(p) = geometry_path(key) {
            reflect::set_path(&mut img_msg, p, value)?;
            continue;
        }
        if let Some(p) = adjust_key(key) {
            reflect::set_path(&mut img_msg, &format!("imageAdjustments.{p}"), value)?;
            continue;
        }
        if let Some(sub) = style_key(key) {
            let path = format!("{prefix}.{sub}");
            let value = if key == "shadow" {
                match value {
                    "on" | "yes" => "true",
                    "off" | "no" => "false",
                    other => other,
                }
            } else {
                value
            };
            reflect::set_path(&mut style_msg, &path, value)?;
            style_changed = true;
            continue;
        }
        return Err(format!("未知图像属性：{key}"));
    }

    if style_changed {
        let new_id = crate::textcmd::max_ident(&docs) + 1;
        let type_id = schema::type_id(&style_type).ok_or("registry 缺媒体样式")?;
        let blob = style_msg.encode_to_vec();
        let (sdi, ssi, _soi) = write::find_object(&docs, style_ident, "").ok_or("找不到媒体样式")?;
        let tpl = docs[sdi].segs[ssi].clone();
        crate::textcmd::append_object(&mut docs, sdi, type_id, blob, new_id, Some(&tpl));
        if let Some(ss) = reflect::get_path(&style_msg, "super.stylesheet.identifier").ok().and_then(|v| v.as_u64()) {
            register_in_stylesheet(&mut docs, ss, new_id)?;
        }
        reflect::set_path(&mut img_msg, "style.identifier", &new_id.to_string())?;
        let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图像对象")?;
        docs[di].segs[si].objs[oi] = img_msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        Ok(new_id)
    } else {
        let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图像对象")?;
        docs[di].segs[si].objs[oi] = img_msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        Ok(0)
    }
}

pub fn list_props(path: &str, ref_str: &str) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, msg) = reflect::decode_ident(&map, ident)?;
    println!("{ref_str}（{type_name}）");
    println!("{}", serde_json::to_string_pretty(&reflect::message_to_json(&msg, false)).map_err(|e| e.to_string())?);
    Ok(())
}
