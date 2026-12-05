//! 图像对象：几何、透明度、边框、阴影、倒影、图像调整。
//!
//! 与形状一样复制样式对象后修改，避免污染共享样式。
use prost::Message;
use prost_reflect::ReflectMessage;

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
    let mut adjust_warned = false;
    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        let key = key.trim();
        if let Some(p) = geometry_path(key) {
            reflect::set_path(&mut img_msg, p, value)?;
            continue;
        }
        if let Some(p) = adjust_key(key) {
            reflect::set_path(&mut img_msg, &format!("imageAdjustments.{p}"), value)?;
            if !adjust_warned {
                eprintln!("⚠️  imageAdjustments（exposure/contrast/saturation 等）只写入属性，Keynote 不渲染；");
                eprintln!("    要真正改画面：先用图像工具调好，再 kn set-image 替换（已知限制见 verification-status）");
                adjust_warned = true;
            }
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
        // 原地改原样式：复制样式 + 改引用会让 Keynote 不认（图片直接消失，2026-12-05 shadow/reflection 验证）
        let mut blob = style_msg.encode_to_vec();
        // image 边框渲染标志：media_properties.stroke 的 f6.f1 必须是 1（类比 shape stroke 的 f6.f1=1）
        if pairs.iter().any(|p| p.starts_with("border")) {
            blob = fix_stroke_dash_flag(&blob);
        }
        let (sdi, ssi, soi) = write::find_object(&docs, style_ident, "").ok_or("找不到媒体样式")?;
        docs[sdi].segs[ssi].objs[soi] = blob;
        let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图像对象")?;
        docs[di].segs[si].objs[oi] = img_msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        Ok(0)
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

/// 矩形遮罩：有则改，无则建。参数是遮罩矩形（相对图像坐标）。
pub fn set_mask(
    src: &str,
    dst: &str,
    ref_str: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: Option<f32>,
) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, mut img) = reflect::decode_ident(&map, ident)?;
    if type_name != "TSD.ImageArchive" {
        return Err(format!("{ref_str} 不是图像对象"));
    }

    // 已有遮罩？
    let existing = reflect::get_path(&img, "mask.identifier")
        .ok()
        .and_then(|v| v.as_u64())
        .filter(|id| *id > 0 && map.contains_key(id));
    let mut mask_id = existing;
    if let Some(mid) = existing {
        // 改路径源尺寸与几何
        let (mtype, mut mask) = reflect::decode_ident(&map, mid)?;
        if mtype != "TSD.MaskArchive" {
            return Err("遮罩对象类型异常".into());
        }
        reflect::set_path(&mut mask, "pathsource.scalar_path_source.naturalSize.width", &w.to_string())?;
        reflect::set_path(&mut mask, "pathsource.scalar_path_source.naturalSize.height", &h.to_string())?;
        if let Some(r) = radius {
            reflect::set_path(&mut mask, "pathsource.scalar_path_source.scalar", &r.to_string())?;
        }
        reflect::set_path(&mut mask, "super.geometry.position.x", &x.to_string())?;
        reflect::set_path(&mut mask, "super.geometry.position.y", &y.to_string())?;
        reflect::set_path(&mut mask, "super.geometry.size.width", &w.to_string())?;
        reflect::set_path(&mut mask, "super.geometry.size.height", &h.to_string())?;
        let (di, si, oi) = write::find_object(&docs, mid, "").ok_or("找不到遮罩")?;
        docs[di].segs[si].objs[oi] = mask.encode_to_vec();
    } else {
        // 新建矩形遮罩
        let mask_id_new = crate::textcmd::max_ident(&docs) + 1;
        let mask_json = serde_json::json!({
            "pathsource": {
                "scalar_path_source": {
                    "type": 0,
                    "naturalSize": {"width": w, "height": h},
                    "scalar": radius.unwrap_or(0.0)
                }
            },
            "super": {
                "geometry": {
                    "position": {"x": x, "y": y},
                    "size": {"width": w, "height": h}
                }
            }
        });
        // 用反射从 JSON 构造
        let md = crate::reflect::pool()
            .get_message_by_name("TSD.MaskArchive")
            .ok_or("descriptor 缺 MaskArchive")?;
        let text = serde_json::to_string(&mask_json).map_err(|e| e.to_string())?;
        let mut msg = prost_reflect::DynamicMessage::new(md);
        apply_json(&mut msg, &text)?;
        let type_id = schema::type_id("TSD.MaskArchive").ok_or("registry 缺 MaskArchive")?;
        let blob = msg.encode_to_vec();
        let (di, _si, _oi) = write::find_object(&docs, ident, "").ok_or("找不到图像对象")?;
        crate::textcmd::append_object(&mut docs, di, type_id, blob, mask_id_new, None);
        reflect::set_path(&mut img, "mask.identifier", &mask_id_new.to_string())?;
        mask_id = Some(mask_id_new);
    }

    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图像对象")?;
    docs[di].segs[si].objs[oi] = img.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    let _ = mask_id;
    Ok(())
}

fn apply_json(msg: &mut prost_reflect::DynamicMessage, text: &str) -> Result<(), String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    fn walk(msg: &mut prost_reflect::DynamicMessage, v: &serde_json::Value) -> Result<(), String> {
        let obj = v.as_object().ok_or("JSON 应为对象")?;
        for (k, val) in obj {
            if val.is_null() { continue }
            if let Some(_o) = val.as_object() {
                let f = msg.descriptor().get_field_by_name(k).ok_or_else(|| format!("字段不存在：{k}"))?;
                let md = match f.kind() {
                    prost_reflect::Kind::Message(md) => md.clone(),
                    _ => return Err(format!("{k} 不是结构体")),
                };
                let mut child = match msg.get_field(&f).as_ref() {
                    prost_reflect::Value::Message(m) => m.clone(),
                    _ => prost_reflect::DynamicMessage::new(md),
                };
                walk(&mut child, val)?;
                msg.set_field(&f, prost_reflect::Value::Message(child));
            } else {
                let s = match val {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                reflect::set_path(msg, k, &s)?;
            }
        }
        Ok(())
    }
    walk(msg, &v)
}

/// 从指定页删除一个图片（按 ident）。从 SlideArchive 的 owned_drawables 移除。
pub fn delete_image(src: &str, dst: &str, page: usize, ident: u64) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    if page == 0 || page > slides.len() { return Err(format!("页码越界：1..{}", slides.len())) }
    let ids = write::slide_node_ids(&map);
    let node = <crate::kn::SlideNodeArchive as Message>::decode(map.get(&ids[page - 1]).ok_or("节点不存在")?.1.as_slice()).map_err(|e| e.to_string())?;
    let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
    let (di, si, oi) = write::find_object(&docs, slide_id, "slidearchive").ok_or("找不到 SlideArchive")?;
    let mut sa = <crate::kn::SlideArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let before = sa.owned_drawables.len();
    sa.owned_drawables.retain(|r| r.identifier != ident);
    sa.drawables_z_order.retain(|r| r.identifier != ident);
    if sa.owned_drawables.len() == before { return Err(format!("第 {page} 页没有 ident={ident} 的对象")) }
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &sa.encode_to_vec())?;
    println!("第 {page} 页已移除图片 {ident}");
    Ok(())
}

/// 把 MediaStyleArchive 里 stroke 的 f6.f1 修正为 1（image 边框渲染标志，类比 shape stroke）。
fn fix_stroke_dash_flag(blob: &[u8]) -> Vec<u8> {
    use crate::iwa::NodeValue;
    let Ok(mut nodes) = crate::iwa::pb_parse_nodes(blob) else { return blob.to_vec() };
    for n in nodes.iter_mut() {
        if n.field != 11 { continue }
        let NodeValue::Bytes(v) = &n.value else { continue };
        let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
        for m in sub.iter_mut() {
            if m.field != 1 { continue }
            let NodeValue::Bytes(sv) = &m.value else { continue };
            let Ok(mut svn) = crate::iwa::pb_parse_nodes(sv) else { continue };
            for k in svn.iter_mut() {
                if k.field != 6 { continue }
                let NodeValue::Bytes(kv) = &k.value else { continue };
                let Ok(mut kvn) = crate::iwa::pb_parse_nodes(kv) else { continue };
                let mut found = false;
                for f in kvn.iter_mut() {
                    if f.field == 1 { f.value = NodeValue::Varint(1); found = true; }
                }
                if !found {
                    kvn.push(crate::iwa::Node { field: 1, value: NodeValue::Varint(1) });
                }
                k.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&kvn));
            }
            m.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&svn));
        }
        n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
    }
    crate::iwa::pb_serialize_nodes(&nodes)
}
