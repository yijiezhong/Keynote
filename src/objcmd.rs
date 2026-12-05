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

pub fn props(path: &str, ref_str: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, msg) = reflect::decode_ident(&map, ident)?;
    let prefix = drawable_prefix(&type_name)?;
    let mut out = serde_json::Map::new();
    for key in ["locked", "aspect_ratio_locked", "accessibility_description", "title_hidden", "caption_hidden"] {
        let v = reflect::get_path(&msg, &format!("{prefix}.{key}")).unwrap_or(serde_json::Value::Null);
        out.insert(key.to_string(), v);
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({
            "ref": ref_str, "type": type_name, "ident": ident, "props": out
        })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("{ref_str}（{type_name}）");
    for key in ["locked", "aspect_ratio_locked", "accessibility_description", "title_hidden", "caption_hidden"] {
        let v = out.get(key).cloned().unwrap_or(serde_json::Value::Null);
        println!("  {key} = {v}");
    }
    Ok(())
}

/// 多对象对齐：left/center/right/top/middle/bottom。
pub fn align(src: &str, dst: &str, slide_ref: &str, edge: &str, kind_filter: Option<&str>) -> Result<usize, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let page = crate::object::resolve(&map, slide_ref)?.page;
    let ids = write::slide_node_ids(&map);
    let node = <crate::kn::SlideNodeArchive as prost::Message>::decode(map.get(&ids[page - 1]).ok_or("页码越界")?.1.as_slice())
        .map_err(|e| e.to_string())?;
    let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
    let (_st, sb) = map.get(&slide_id).ok_or("找不到 SlideArchive")?;
    let sa = <crate::kn::SlideArchive as prost::Message>::decode(sb.as_slice()).map_err(|e| e.to_string())?;
    let mut items: Vec<(u64, String, f32, f32, f32, f32)> = Vec::new(); // id, prefix, x, y, w, h
    for r in &sa.owned_drawables {
        let Some((_t, b)) = map.get(&r.identifier) else { continue };
        let (t, _) = map.get(&r.identifier).unwrap();
        let Some(name) = schema::type_name(*t) else { continue };
        if let Some(k) = kind_filter {
            if !name.to_lowercase().contains(&k.to_lowercase()) { continue }
        }
        let Ok(msg) = reflect::decode_bytes(name, b.as_slice()) else { continue };
        let prefix = ["super.geometry", "super.super.geometry", "super.super.super.geometry"]
            .into_iter()
            .find(|p| reflect::get_path(&msg, &format!("{p}.size.width")).is_ok());
        let Some(prefix) = prefix else { continue };
        let get = |f: &str| reflect::get_path(&msg, &format!("{prefix}.{f}")).ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        items.push((r.identifier, prefix.to_string(), get("position.x"), get("position.y"), get("size.width"), get("size.height")));
    }
    if items.len() < 2 {
        return Err("该页可对齐的对象少于 2 个".into());
    }
    let min_x = items.iter().map(|i| i.2).fold(f32::MAX, f32::min);
    let max_x = items.iter().map(|i| i.2 + i.4).fold(f32::MIN, f32::max);
    let min_y = items.iter().map(|i| i.3).fold(f32::MAX, f32::min);
    let max_y = items.iter().map(|i| i.3 + i.5).fold(f32::MIN, f32::max);
    let mut n = 0usize;
    for (id, prefix, x, y, w, h) in &items {
        let (nx, ny) = match edge {
            "left" => (min_x, *y),
            "center" | "horizontal" => ((min_x + max_x - w) / 2.0, *y),
            "right" => (max_x - w, *y),
            "top" => (*x, min_y),
            "middle" | "vertical" => (*x, (min_y + max_y - h) / 2.0),
            "bottom" => (*x, max_y - h),
            other => return Err(format!("未知对齐方式：{other}（left|center|right|top|middle|bottom）")),
        };
        let (_t, b) = map.get(id).ok_or("对象消失")?;
        let (t, _) = map.get(id).unwrap();
        let name = schema::type_name(*t).ok_or("类型未登记")?;
        let mut msg = reflect::decode_bytes(name, b.as_slice())?;
        reflect::set_path(&mut msg, &format!("{prefix}.position.x"), &format!("{nx}"))?;
        reflect::set_path(&mut msg, &format!("{prefix}.position.y"), &format!("{ny}"))?;
        let (di, si, oi) = write::find_object(&docs, *id, "").ok_or("找不到对象")?;
        docs[di].segs[si].objs[oi] = msg.encode_to_vec();
        n += 1;
    }
    write::save_docs(src, dst, &docs)?;
    Ok(n)
}

/// 调整对象层级：front 置于最上，back 置于最下。
pub fn zorder(src: &str, dst: &str, ref_str: &str, to: &str) -> Result<usize, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let target = object::resolve(&map, ref_str)?.ident;
    let page = object::resolve(&map, ref_str)?.page;
    if page == 0 { return Err("需要页面对象（slide:N/...）".into()) }
    let ids = write::slide_node_ids(&map);
    let node = <crate::kn::SlideNodeArchive as prost::Message>::decode(map.get(&ids[page - 1]).ok_or("页码越界")?.1.as_slice())
        .map_err(|e| e.to_string())?;
    let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
    let (_st, sb) = map.get(&slide_id).ok_or("找不到 SlideArchive")?;
    let mut sa = <crate::kn::SlideArchive as prost::Message>::decode(sb.as_slice()).map_err(|e| e.to_string())?;
    let pos = sa.owned_drawables.iter().position(|r| r.identifier == target).ok_or("该对象不在本页")?;
    let item = sa.owned_drawables.remove(pos);
    match to {
        "front" => sa.owned_drawables.push(item),
        "back" => sa.owned_drawables.insert(0, item),
        other => return Err(format!("未知层级：{other}（front|back）")),
    }
    let (di, si, oi) = write::find_object(&docs, slide_id, "").ok_or("找不到 SlideArchive")?;
    docs[di].segs[si].objs[oi] = sa.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(page)
}
