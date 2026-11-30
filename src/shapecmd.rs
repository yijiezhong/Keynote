//! 形状对象：填充、描边、阴影、倒影、透明度、几何。
//!
//! 样式对象可能被多个形状共享，所以每次修改都复制一份新样式再改，
//! 避免污染其它形状。
use prost::Message;
use prost_reflect::{DynamicMessage, ReflectMessage};

use crate::{object, reflect, schema, write};

fn style_ref_path(type_name: &str) -> &'static str {
    match type_name {
        "TSWP.ShapeInfoArchive" => "super.style.identifier",
        _ => "style.identifier",
    }
}

fn props_prefix(style_type: &str) -> Result<&'static str, String> {
    match style_type {
        "TSWP.ShapeStyleArchive" => Ok("super.shape_properties"),
        "TSD.ShapeStyleArchive" => Ok("shape_properties"),
        other => Err(format!("{other} 不是形状样式")),
    }
}

fn map_key(key: &str) -> Result<&'static str, String> {
    Ok(match key {
        "fill" => "fill",
        "opacity" => "opacity",
        "stroke" => "stroke.color",
        "stroke-width" => "stroke.width",
        "stroke-cap" => "stroke.cap",
        "stroke-join" => "stroke.join",
        "shadow" => "shadow.is_enabled",
        "shadow-color" => "shadow.color",
        "shadow-offset" => "shadow.offset",
        "shadow-angle" => "shadow.angle",
        "shadow-radius" => "shadow.radius",
        "shadow-opacity" => "shadow.opacity",
        "shadow-type" => "shadow.type",
        "reflection" => "reflection.opacity",
        other => return Err(format!("未知形状属性：{other}")),
    })
}

fn geometry_path(key: &str) -> Option<&'static str> {
    Some(match key {
        "x" => "super.super.geometry.position.x",
        "y" => "super.super.geometry.position.y",
        "w" | "width" => "super.super.geometry.size.width",
        "h" | "height" => "super.super.geometry.size.height",
        "angle" | "rotation" => "super.super.geometry.angle",
        _ => return None,
    })
}

/// 清空某个 message 字段（填充/描边设为「无」）。
fn clear_message_field(msg: &mut DynamicMessage, path: &str) -> Result<(), String> {
    let (parent_path, field_name) = match path.rsplit_once('.') {
        Some((p, f)) => (Some(p), f),
        None => (None, path),
    };
    let empty = |msg: &mut DynamicMessage, name: &str| -> Result<(), String> {
        let f = msg.descriptor().get_field_by_name(name).ok_or_else(|| format!("字段不存在：{name}"))?;
        let prost_reflect::Kind::Message(md) = f.kind() else { return Err(format!("{name} 不是结构体")) };
        msg.set_field(&f, prost_reflect::Value::Message(DynamicMessage::new(md.clone())));
        Ok(())
    };
    match parent_path {
        None => empty(msg, field_name),
        Some(parent) => {
            let f = msg.descriptor().get_field_by_name(parent).ok_or("父字段不存在")?;
            let mut child = match msg.get_field(&f).as_ref() {
                prost_reflect::Value::Message(m) => m.clone(),
                _ => return Err("父字段不是结构体".into()),
            };
            empty(&mut child, field_name)?;
            msg.set_field(&f, prost_reflect::Value::Message(child));
            Ok(())
        }
    }
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let shape_ident = object::resolve(&map, ref_str)?.ident;
    let (shape_type, mut shape_msg) = reflect::decode_ident(&map, shape_ident)?;

    let style_ident = {
        let v = reflect::get_path(&shape_msg, style_ref_path(&shape_type))
            .map_err(|e| format!("读取样式引用失败：{e}"))?;
        v.as_u64().ok_or_else(|| "该形状没有样式引用".to_string())?
    };
    let (style_type, mut style_msg) = reflect::decode_ident(&map, style_ident)?;
    let prefix = props_prefix(&style_type)?;

    let mut style_changed = false;
    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        let key = key.trim();
        if let Some(p) = geometry_path(key) {
            // 几何写在形状对象上（路径按 TSWP.ShapeInfoArchive 结构）
            reflect::set_path(&mut shape_msg, p, value)?;
            continue;
        }
        // 开关类属性接受 on/off
        let value = if key == "shadow" {
            match value {
                "on" | "yes" => "true",
                "off" | "no" => "false",
                other => other,
            }
        } else {
            value
        };
        let sub = map_key(key)?;
        // fill 的颜色写在 fill.color 上（TSP.Color 简写只对 message 字段生效）
        let sub = if key == "fill" && value != "none" { "fill.color" } else { sub };
        let path = format!("{prefix}.{sub}");
        let none = value == "none";
        if none && matches!(key, "fill" | "stroke") {
            clear_message_field(&mut style_msg, &path)?;
        } else if none {
            return Err(format!("{key} 不接受 none"));
        } else if matches!(key, "fill" | "stroke" | "shadow-color") {
            reflect::set_path(&mut style_msg, &path, value)?;
        } else {
            reflect::set_path(&mut style_msg, &path, value)?;
        }
        style_changed = true;
    }

    if style_changed {
        let new_style_id = crate::textcmd::max_ident(&docs) + 1;
        let type_id = schema::type_id(&style_type).ok_or("registry 缺样式类型")?;
        let blob = style_msg.encode_to_vec();
        let (sdi, ssi, _soi) = write::find_object(&docs, style_ident, "").ok_or("找不到样式对象")?;
        let tpl = docs[sdi].segs[ssi].clone();
        crate::textcmd::append_object(&mut docs, sdi, type_id, blob, new_style_id, Some(&tpl));
        // 注册到样式表，否则 Keynote 打开时找不到该样式
        if let Some(ss) = reflect::get_path(&style_msg, "super.stylesheet.identifier").ok().and_then(|v| v.as_u64()) {
            register_in_stylesheet(&mut docs, ss, new_style_id)?;
        }
        reflect::set_path(&mut shape_msg, style_ref_path(&shape_type), &new_style_id.to_string())?;

        let (di, si, oi) = write::find_object(&docs, shape_ident, "").ok_or("找不到形状对象")?;
        docs[di].segs[si].objs[oi] = shape_msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        Ok(new_style_id)
    } else {
        let (di, si, oi) = write::find_object(&docs, shape_ident, "").ok_or("找不到形状对象")?;
        docs[di].segs[si].objs[oi] = shape_msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        Ok(0)
    }
}

pub fn list_props(path: &str, ref_str: &str) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let shape_ident = object::resolve(&map, ref_str)?.ident;
    let (shape_type, shape_msg) = reflect::decode_ident(&map, shape_ident)?;
    let style_ident = reflect::get_path(&shape_msg, style_ref_path(&shape_type))
        .ok()
        .and_then(|v| v.as_u64())
        .ok_or("该形状没有样式引用")?;
    let (style_type, style_msg) = reflect::decode_ident(&map, style_ident)?;
    println!("形状 {ref_str}（{shape_type}）样式 {style_type}#{style_ident}");
    println!("{}", serde_json::to_string_pretty(&reflect::message_to_json(&style_msg, false)).map_err(|e| e.to_string())?);
    Ok(())
}

/// 把新样式 ident 追加到 StylesheetArchive.styles。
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
