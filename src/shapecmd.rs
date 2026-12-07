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
        "stroke-miter-limit" => "stroke.miter_limit",
        "shadow" => "shadow.is_enabled",
        "shadow-color" => "shadow.color",
        "shadow-offset" => "shadow.offset",
        "shadow-angle" => "shadow.angle",
        "shadow-radius" => "shadow.radius",
        "shadow-opacity" => "shadow.opacity",
        "shadow-type" => "shadow.type",
        "reflection" => "reflection.opacity",
        "fill-gradient" => "fill.gradient",
        "stroke-dash" => "stroke.pattern",
        other => return Err(format!("未知形状属性：{other}（支持 fill/opacity/stroke/stroke-width/stroke-cap/stroke-join/shadow/shadow-color/shadow-offset/shadow-angle/shadow-radius/shadow-opacity/shadow-type/reflection/fill-gradient/stroke-dash，另有 x/y/w/h/angle 几何属性）")),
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

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String], inplace: bool) -> Result<u64, String> {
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

    // shadow=on 时需要 offset/radius/opacity，否则阴影完全覆盖形状（2026-12-06 实测）
    let mut pairs: Vec<String> = pairs.to_vec();
    if pairs.iter().any(|p| p == "shadow=on" || p == "shadow=yes") {
        let has_offset = pairs.iter().any(|p| p.starts_with("shadow-offset="));
        let has_radius = pairs.iter().any(|p| p.starts_with("shadow-radius="));
        let has_opacity = pairs.iter().any(|p| p.starts_with("shadow-opacity="));
        if !has_offset { pairs.push("shadow-offset=5".into()); }
        if !has_radius { pairs.push("shadow-radius=10".into()); }
        if !has_opacity { pairs.push("shadow-opacity=0.5".into()); }
    }
    let mut style_changed = false;
    for pair in &pairs {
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
        // shadow=on 时补 Keynote 必需的 angle/color/type：缺了它们 Keynote 渲染异常（2026-12-07 对照实测）
        if key == "shadow" && value == "true" {
            let sl = format!("{prefix}.shadow");
            if !pairs.iter().any(|p| p.starts_with("shadow-angle=")) {
                let _ = reflect::set_path(&mut style_msg, &format!("{sl}.angle"), "315");
            }
            if !pairs.iter().any(|p| p.starts_with("shadow-color=")) {
                let _ = reflect::set_path(&mut style_msg, &format!("{sl}.color"), "#000000");
            }
            let _ = reflect::set_path(&mut style_msg, &format!("{sl}.type"), "0");
        }
        if let Some(img_ref) = key.strip_prefix("fill-image=").or_else(|| if key == "fill-image" { Some(value) } else { None }) {
            let spec = if key == "fill-image" { value } else { img_ref };
            let img_id = crate::object::resolve(&map, spec)?.ident;
            let (_it, img_msg) = reflect::decode_ident(&map, img_id)?;
            let data_id = reflect::get_path(&img_msg, "data.identifier")
                .ok()
                .and_then(|v| v.as_u64())
                .ok_or_else(|| format!("{spec} 没有图片数据"))?;
            reflect::set_path(&mut style_msg, &format!("{prefix}.fill.image.imagedata.identifier"), &data_id.to_string())?;
            // 节点级清空 fill.color——写白色会盖住图片填充（2026-12-05 修复）
            let blob = style_msg.encode_to_vec();
            let cleaned = clear_fill_color(&blob);
            style_msg = prost_reflect::DynamicMessage::decode(style_msg.descriptor().clone(), cleaned.as_slice())
                .map_err(|e| e.to_string())?;
            style_changed = true;
            continue;
        }
        if key == "head-arrow" || key == "tail-arrow" {
            let field = if key == "head-arrow" { "head_line_end" } else { "tail_line_end" };
            let mut props = child_msg(&style_msg, "super.shape_properties")?;
            let f = props.descriptor().get_field_by_name(field).ok_or("缺端点字段")?;
            if value == "none" || value.is_empty() {
                props.clear_field(&f);
            } else {
                // 用另一端的几何当模板（end_point/path/is_filled），只换 identifier
                let other = if key == "head-arrow" { "tail_line_end" } else { "head_line_end" };
                let of = props.descriptor().get_field_by_name(other).ok_or("缺另一端字段")?;
                let tmpl = match props.get_field(&of).as_message() {
                    Some(m) => m.clone(),
                    None => return Err("另一端没有箭头模板".into()),
                };
                let mut new_end = tmpl;
                new_end.set_field_by_name("identifier", prost_reflect::Value::String(value.to_string()));
                props.set_field(&f, prost_reflect::Value::Message(new_end));
            }
            set_child_msg(&mut style_msg, "super.shape_properties", props)?;
            style_changed = true;
            continue;
        }
        if key == "stroke-dash" {
            set_dash(&mut style_msg, &format!("{prefix}.stroke"), value)?;
            style_changed = true;
            continue;
        }
        if key == "fill-gradient" {
            set_gradient_on(&mut style_msg, &format!("{prefix}.fill"), value)?;
            style_changed = true;
            continue;
        }
        let sub = map_key(key)?;
        // fill 的颜色写在 fill.color 上（TSP.Color 简写只对 message 字段生效）
        let sub = if key == "fill" && value != "none" { "fill.color" } else { sub };
        let path = format!("{prefix}.{sub}");
        let none = value == "none";
        if none && matches!(key, "fill" | "stroke") {
            clear_message_field(&mut style_msg, &path)?;
        } else if none {
            return Err(format!("{key} 不接受 none"));
        } else if key == "stroke-width" {
            // 描边宽度在节点树 f1.f11.f2.f2（descriptor 的 stroke.width 路径不可靠）
            let w: f32 = value.parse().map_err(|_| "stroke-width 不是数字")?;
            set_stroke_width_nodes(&mut style_msg, w)?;
        } else if key == "shadow-color" {
            // shadow 的 color 用 set_path 直接写（TSP.Color 简写，含完整 model）——
            // 多数样本没有 shadow 颜色块，节点级改法找不到目标
            reflect::set_path(&mut style_msg, &path, value)?;
        } else if matches!(key, "fill" | "stroke") {
            // 节点级写颜色：set_path 会把 TSP.Color 的层压平（丢 f13 等子节点），
            // 导致 Keynote 判定「无填充」（形状消失）。这里只在原节点上换 RGB 三个 f32。
            let (r, g, b) = parse_hex_rgb(value)?;
            set_color_nodes(&mut style_msg, key, r, g, b)?;
        } else {
            reflect::set_path(&mut style_msg, &path, value)?;
        }
        style_changed = true;
    }

    if style_changed {
        // 描边的虚线标志必须是 1，否则 Keynote 不渲染（对照样本实测）
        fix_stroke_dash_flag(&mut style_msg)?;
    }
    if style_changed && inplace {
        // 原地改原样式（对线条形状等 Keynote 不认可复制样式的情况）
        let (sdi, ssi, soi) = write::find_object(&docs, style_ident, "").ok_or("找不到样式对象")?;
        docs[sdi].segs[ssi].objs[soi] = style_msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        return Ok(style_ident);
    }
    if style_changed {
        let new_style_id = crate::textcmd::max_ident(&docs) + 1;
        let type_id = schema::type_id(&style_type).ok_or("registry 缺样式类型")?;
        // 对齐 Keynote 原生结构：对象级样式是「共享样式的变体」（is_variation + parent 指向原样式）
        // 对照样本实测（2026-12-07）：缺这两项时渲染一致，但「还原到样式」等 UI 行为不同
        if let Err(e) = reflect::set_path(&mut style_msg, "super.super.is_variation", "true") {
            return Err(format!("设置样式变体标记失败：{e}"));
        }
        if let Err(e) = reflect::set_path(&mut style_msg, "super.super.parent.identifier", &style_ident.to_string()) {
            return Err(format!("设置样式父引用失败：{e}"));
        }
        let blob = style_msg.encode_to_vec();
        let (sdi, ssi, _soi) = write::find_object(&docs, style_ident, "").ok_or("找不到样式对象")?;
        let tpl = docs[sdi].segs[ssi].clone();
        crate::textcmd::append_object(&mut docs, sdi, type_id, blob, new_style_id, Some(&tpl));
        // 注册到样式表，否则 Keynote 打开时找不到该样式（样式表的引用层级不固定，直接取文档级样式表）
        let ss_id = reflect::get_path(&style_msg, "super.stylesheet.identifier")
            .ok()
            .and_then(|v| v.as_u64())
            .or_else(|| {
                // 退路：找文档里唯一的 StylesheetArchive
                map.iter().find(|(_, (t, _))| schema::type_name(*t) == Some("TSS.StylesheetArchive")).map(|(id, _)| *id)
            });
        if let Some(ss) = ss_id {
            register_in_stylesheet(&mut docs, ss, new_style_id, &orig_style_name(&style_msg))?;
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

pub fn list_props(path: &str, ref_str: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let shape_ident = object::resolve(&map, ref_str)?.ident;
    let (shape_type, shape_msg) = reflect::decode_ident(&map, shape_ident)?;
    let style_ident = reflect::get_path(&shape_msg, style_ref_path(&shape_type))
        .ok()
        .and_then(|v| v.as_u64())
        .ok_or("该形状没有样式引用")?;
    let (style_type, style_msg) = reflect::decode_ident(&map, style_ident)?;
    let archive = reflect::message_to_json(&style_msg, false);
    if json {
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({
            "ref": ref_str, "shape_type": shape_type, "shape_ident": shape_ident,
            "style_type": style_type, "style_ident": style_ident, "archive": archive
        })).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("形状 {ref_str}（{shape_type}）样式 {style_type}#{style_ident}");
    println!("{}", serde_json::to_string_pretty(&archive).map_err(|e| e.to_string())?);
    Ok(())
}

/// 把新样式 ident 追加到 StylesheetArchive.styles。
fn register_in_stylesheet(docs: &mut [write::Doc], stylesheet_id: u64, new_id: u64, style_name: &str) -> Result<(), String> {
    let (di, si, oi) = write::find_object(docs, stylesheet_id, "").ok_or("找不到样式表")?;
    let mut ss = <crate::tss::StylesheetArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    if !ss.styles.iter().any(|r| r.identifier == new_id) {
        ss.styles.push(crate::tsp::Reference { identifier: new_id, ..Default::default() });
    }
    // Keynote 还按「名称 → 样式」查表；只进 styles 列表会找不到样式，渲染成「无填充」
    if !ss.identifier_to_style_map.iter().any(|e| e.style.identifier == new_id) {
        ss.identifier_to_style_map.push(crate::tss::stylesheet_archive::IdentifiedStyleEntry {
            identifier: style_name.to_string(),
            style: crate::tsp::Reference { identifier: new_id, ..Default::default() },
        });
    }
    docs[di].segs[si].objs[oi] = ss.encode_to_vec();
    Ok(())
}

/// 逐段取嵌套 message（只读克隆）。
fn child_msg(msg: &DynamicMessage, path: &str) -> Result<DynamicMessage, String> {
    let mut cur = msg.clone();
    for part in path.split('.').filter(|p| !p.is_empty()) {
        let f = cur.descriptor().get_field_by_name(part).ok_or_else(|| format!("父路径不存在：{part}"))?;
        let md = match f.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err(format!("{part} 不是结构体")),
        };
        cur = match cur.get_field(&f).as_ref() {
            prost_reflect::Value::Message(m) => m.clone(),
            _ => DynamicMessage::new(md),
        };
    }
    Ok(cur)
}

/// 把 message 写回多级路径的父级。
fn set_child_msg(msg: &mut DynamicMessage, path: &str, child: DynamicMessage) -> Result<(), String> {
    let parts: Vec<&str> = path.split('.').filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        *msg = child;
        return Ok(());
    }
    if parts.len() == 1 {
        let f = msg.descriptor().get_field_by_name(parts[0]).ok_or("父路径不存在")?;
        msg.set_field(&f, prost_reflect::Value::Message(child));
        return Ok(());
    }
    let head = parts[0];
    let rest = parts[1..].join(".");
    let f = msg.descriptor().get_field_by_name(head).ok_or("父路径不存在")?;
    let md = match f.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("父路径不是结构体".into()),
    };
    let mut inner = match msg.get_field(&f).as_ref() {
        prost_reflect::Value::Message(m) => m.clone(),
        _ => DynamicMessage::new(md),
    };
    set_child_msg(&mut inner, &rest, child)?;
    msg.set_field(&f, prost_reflect::Value::Message(inner));
    Ok(())
}

/// 在指定 fill 消息上构造两色线性渐变。
///
/// **2026-12-05 起禁用**：实测写入后 Keynote 报 -609（连接无效）打不开文件——
/// 渐变结构缺 Keynote 必需字段（大概率是 `advancedGradient`/`inflection` 或 stops 的完整结构）。
/// 需要一份「Keynote 里手工设了渐变填充的形状」对照样本才能实现；在那之前返回错误，避免写坏文件。
fn set_gradient_on(_style_msg: &mut DynamicMessage, _fill_path: &str, _hexes: &str) -> Result<(), String> {
    {
    let style_msg = _style_msg; let fill_path = _fill_path; let hexes = _hexes;
    let parts: Vec<&str> = hexes.split(',').collect();
    if parts.len() < 2 || parts.len() > 4 {
        return Err("fill-gradient 需要 #起,#止[,#中][,角度]（颜色以 # 开头，角度是数字）".into());
    }
    let mut colors: Vec<(f32, f32, f32)> = Vec::new();
    let mut angle: Option<f32> = None;
    let mut radial = false;
    for p in &parts {
        let t = p.trim();
        if t.starts_with('#') {
            colors.push(crate::textcmd::rgb(t)?);
        } else if t == "radial" {
            radial = true;
        } else {
            angle = Some(t.parse().map_err(|_| "角度需要数字（或 radial）")?);
        }
    }
    if radial && angle.is_some() {
        return Err("fill-gradient 的 radial 与角度不能同时给".into());
    }
    if radial {
        eprintln!("⚠️  radial 渐变在 Keynote 里渲染成纯色（形状不再消失，但径向颜色不生效），建议用 linear + 角度");
    }
    if colors.len() < 2 || colors.len() > 3 {
        return Err("fill-gradient 支持 2-3 个颜色".into());
    }
    let _ = &colors;

    // 逐级取到 fill 的父 message
    let (parent_path, field_name) = fill_path.rsplit_once('.').unwrap_or(("", fill_path));
    let mut parent = child_msg(style_msg, parent_path)?;
    let fill_field = parent.descriptor().get_field_by_name(field_name).ok_or("缺 fill 字段")?;
    let fill_md = match fill_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("fill 不是结构体".into()),
    };
    let mut fill = DynamicMessage::new(fill_md);
    let grad_field = fill.descriptor().get_field_by_name("gradient").ok_or("缺 gradient")?;
    let grad_md = match grad_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("gradient 不是结构体".into()),
    };
    let mut grad = DynamicMessage::new(grad_md);
    grad.set_field_by_name("type", prost_reflect::Value::EnumNumber(if radial { 1 } else { 0 }));
    grad.set_field_by_name("opacity", prost_reflect::Value::F32(1.0));
    grad.set_field_by_name("advancedGradient", prost_reflect::Value::Bool(false));
    if let Some(a) = angle {
        let af = grad.descriptor().get_field_by_name("anglegradient").ok_or("缺 anglegradient")?;
        let amd = match af.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("anglegradient 不是结构体".into()),
        };
        let mut ang = DynamicMessage::new(amd);
        ang.set_field_by_name("gradientangle", prost_reflect::Value::F32(a));
        grad.set_field(&af, prost_reflect::Value::Message(ang));
    }
    // radial 必须带 transformgradient（start/end 定义圆心与半径）；缺了 Keynote 渲染时卡死（2026-12-08 实测）
    if radial {
        let tf = grad.descriptor().get_field_by_name("transformgradient").ok_or("缺 transformgradient")?;
        let tmd = match tf.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("transformgradient 不是结构体".into()),
        };
        let mut tg = DynamicMessage::new(tmd);
        // start / end 都是 TSP.Point
        for (name, x, y) in [("start", 0.5f32, 0.5f32), ("end", 1.0f32, 1.0f32)] {
            let pf = tg.descriptor().get_field_by_name(name).ok_or(format!("缺 {name}"))?;
            let pmd = match pf.kind() {
                prost_reflect::Kind::Message(md) => md.clone(),
                _ => return Err(format!("{name} 不是结构体")),
            };
            let mut pt = DynamicMessage::new(pmd);
            pt.set_field_by_name("x", prost_reflect::Value::F32(x));
            pt.set_field_by_name("y", prost_reflect::Value::F32(y));
            tg.set_field(&pf, prost_reflect::Value::Message(pt));
        }
        // advancedGradient=true：radial 可能要求「高级渐变」模式（2026-12-06 试）
        if let Some(af) = grad.descriptor().get_field_by_name("advancedGradient") {
            grad.set_field(&af, prost_reflect::Value::Bool(true));
        }
        // baseNaturalSize（TSP.Size）：radial 的参考尺寸，缺了可能渲染异常（2026-12-06 补）
        if let Some(bf) = tg.descriptor().get_field_by_name("baseNaturalSize") {
            if let prost_reflect::Kind::Message(bmd) = bf.kind() {
                let mut sz = DynamicMessage::new(bmd.clone());
                sz.set_field_by_name("width", prost_reflect::Value::F32(100.0));
                sz.set_field_by_name("height", prost_reflect::Value::F32(100.0));
                tg.set_field(&bf, prost_reflect::Value::Message(sz));
            }
        }
        grad.set_field(&tf, prost_reflect::Value::Message(tg));
    }
    let stops_field = grad.descriptor().get_field_by_name("stops").ok_or("缺 stops")?;
    let stop_md = match stops_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("stops 不是结构体".into()),
    };
    let make_stop = |rgb: (f32, f32, f32), frac: f32| -> Result<DynamicMessage, String> {
        let mut s = DynamicMessage::new(stop_md.clone());
        let cf = s.descriptor().get_field_by_name("color").ok_or("缺 color")?;
        let cmd = match cf.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("color 不是结构体".into()),
        };
        let mut c = DynamicMessage::new(cmd);
        c.set_field_by_name("model", prost_reflect::Value::EnumNumber(1));
        c.set_field_by_name("r", prost_reflect::Value::F32(rgb.0));
        c.set_field_by_name("g", prost_reflect::Value::F32(rgb.1));
        c.set_field_by_name("b", prost_reflect::Value::F32(rgb.2));
        c.set_field_by_name("a", prost_reflect::Value::F32(1.0));
        if let Some(f) = c.descriptor().get_field_by_name("rgbspace") {
            c.set_field(&f, prost_reflect::Value::EnumNumber(1)); // srgb
        }
        s.set_field(&cf, prost_reflect::Value::Message(c));
        s.set_field_by_name("fraction", prost_reflect::Value::F32(frac));
        s.set_field_by_name("inflection", prost_reflect::Value::F32(0.5));
        Ok(s)
    };
    let n = colors.len();
    let mut stop_list: Vec<prost_reflect::Value> = Vec::new();
    for (i, c) in colors.iter().enumerate() {
        let frac = if n <= 1 { 0.0 } else { i as f32 / (n - 1) as f32 };
        stop_list.push(prost_reflect::Value::Message(make_stop(*c, frac)?));
    }
    grad.set_field(&stops_field, prost_reflect::Value::List(stop_list));
    fill.set_field(&grad_field, prost_reflect::Value::Message(grad));
    parent.set_field(&fill_field, prost_reflect::Value::Message(fill));
    set_child_msg(style_msg, parent_path, parent)?;
    Ok(())
    }
}

/// 修改形状路径某一点的坐标（点序号为带 points 元素的序号，0 基）。
pub fn set_path_point(
    src: &str,
    dst: &str,
    ref_str: &str,
    index: usize,
    x: Option<f32>,
    y: Option<f32>,
) -> Result<(f32, f32), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (_t, mut shape) = reflect::decode_ident(&map, ident)?;

    // 找到第 index 个带点的元素
    let src_path = "super.pathsource.bezier_path_source.path.elements";
    let elems = reflect::get_path(&shape, src_path).map_err(|e| format!("该形状没有路径：{e}"))?;
    let arr = elems.as_array().ok_or("路径元素不是数组")?;
    let mut seen = 0usize;
    let mut target = None;
    for (i, e) in arr.iter().enumerate() {
        if e.get("points").and_then(|p| p.as_array()).map(|p| !p.is_empty()).unwrap_or(false) {
            if seen == index {
                target = Some(i);
                break;
            }
            seen += 1;
        }
    }
    let idx = target.ok_or_else(|| format!("点序号越界（共 {seen} 个点）"))?;

    let (mut old_x, mut old_y) = (0.0f32, 0.0f32);
    if let Some(p) = arr[idx].get("points").and_then(|p| p.as_array()).and_then(|p| p.first()) {
        old_x = p.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        old_y = p.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    }
    let nx = x.unwrap_or(old_x);
    let ny = y.unwrap_or(old_y);
    reflect::set_path(&mut shape, &format!("{src_path}[{idx}].points[0].x"), &nx.to_string())?;
    reflect::set_path(&mut shape, &format!("{src_path}[{idx}].points[0].y"), &ny.to_string())?;

    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到形状")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &shape.encode_to_vec())?;
    Ok((old_x, old_y))
}

/// 设置描边虚线模式（值形如 "6,4"）。
fn set_dash(style_msg: &mut DynamicMessage, stroke_path: &str, spec: &str) -> Result<(), String> {
    let mut dash = Vec::new();
    for part in spec.split(',').filter(|s| !s.trim().is_empty()) {
        dash.push(part.trim().parse::<f32>().map_err(|_| format!(
            "虚线长度不是数字：{part}（格式为逗号分隔的长度列表，如实线 6 空白 4 写 stroke-dash=6,4）"
        ))?);
    }
    if dash.is_empty() {
        return Err("stroke-dash 需要至少一个长度，如 6,4".into());
    }
    let (parent_path, field_name) = stroke_path.rsplit_once('.').unwrap_or(("", stroke_path));
    let mut parent = child_msg(style_msg, parent_path)?;
    let stroke_field = parent.descriptor().get_field_by_name(field_name).ok_or("缺 stroke 字段")?;
    let stroke_md = match stroke_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("stroke 不是结构体".into()),
    };
    let mut stroke = match parent.get_field(&stroke_field).as_ref() {
        prost_reflect::Value::Message(m) => m.clone(),
        _ => DynamicMessage::new(stroke_md),
    };
    let pattern_field = stroke.descriptor().get_field_by_name("pattern").ok_or("缺 pattern")?;
    let pattern_md = match pattern_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("pattern 不是结构体".into()),
    };
    let pattern_has_type = pattern_md.get_field_by_name("type").is_some();
    let mut pattern = DynamicMessage::new(pattern_md);
    pattern.set_field_by_name("type", prost_reflect::Value::EnumNumber(0)); // TSDPattern
    pattern.set_field_by_name("count", prost_reflect::Value::U32(dash.len() as u32));
    // 2026-12-08：phase 也要显式写（0 = 从实线开始），否则 Keynote 可能不认虚线
    pattern.set_field_by_name("phase", prost_reflect::Value::F32(0.0));
    pattern.set_field_by_name(
        "pattern",
        prost_reflect::Value::List(dash.iter().map(|v| prost_reflect::Value::F32(*v)).collect()),
    );
    if std::env::var("KN_DEBUG_DASH").is_ok() {
        eprintln!("[dash] 全部 set 后: type={:?} count={:?} pattern={:?}",
            pattern.get_field_by_name("type"), pattern.get_field_by_name("count"), pattern.get_field_by_name("pattern"));
    }
    stroke.set_field(&pattern_field, prost_reflect::Value::Message(pattern));
    parent.set_field(&stroke_field, prost_reflect::Value::Message(stroke));
    set_child_msg(style_msg, parent_path, parent)?;
    Ok(())
}

/// 读形状路径的顶点列表（每条 element 取第一个点）。
/// 计算点集的包围盒（min_x, min_y, max_x, max_y）。
fn bbox(pts: &[(f64, f64)]) -> (f64, f64, f64, f64) {
    let mut x0 = f64::INFINITY; let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY; let mut y1 = f64::NEG_INFINITY;
    for (x, y) in pts {
        x0 = x0.min(*x); y0 = y0.min(*y);
        x1 = x1.max(*x); y1 = y1.max(*y);
    }
    (x0, y0, x1, y1)
}

fn read_points(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>, ident: u64) -> Result<(String, Vec<(f64, f64)>), String> {
    let (t, _) = map.get(&ident).ok_or("对象不存在")?;
    let name = schema::type_name(*t).ok_or("类型未登记")?;
    let (_t2, raw) = map.get(&ident).ok_or("对象不存在")?;
    let msg = reflect::decode_bytes(name, raw.as_slice())?;
    for prefix in ["super.pathsource.bezier_path_source.path", "pathsource.bezier_path_source.path"] {
        if let Ok(v) = reflect::get_path(&msg, &format!("{prefix}.elements")) {
            let Some(arr) = v.as_array() else { continue };
            let mut pts = Vec::new();
            for e in arr {
                if let Some(p) = e.get("points").and_then(|p| p.as_array()).and_then(|p| p.first()) {
                    let x = p.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0);
                    let y = p.get("y").and_then(|y| y.as_f64()).unwrap_or(0.0);
                    pts.push((x, y));
                }
            }
            // 路径是归一化局部坐标，必须加上形状的页面位置才能做布尔运算（2026-12-08 定位）
            let (ox, oy) = reflect::get_path(&msg, "super.super.geometry.position.x")
                .ok().and_then(|v| v.as_f64())
                .zip(reflect::get_path(&msg, "super.super.geometry.position.y").ok().and_then(|v| v.as_f64()))
                .unwrap_or((0.0, 0.0));
            for p in pts.iter_mut() {
                p.0 += ox;
                p.1 += oy;
            }
            // Keynote 路径常以「回到起点」闭合（5 点），布尔算法期望不闭合（4 点）——去掉末尾重复点（2026-12-08 修）
            if pts.len() > 1 {
                let (fx, fy) = pts[0];
                let (lx, ly) = pts[pts.len() - 1];
                if (fx - lx).abs() < 1e-6 && (fy - ly).abs() < 1e-6 {
                    pts.pop();
                }
            }
            if !pts.is_empty() {
                return Ok((format!("{prefix}.elements"), pts));
            }
        }
    }
    Err(format!("{ident} 不是带路径的形状"))
}

/// 调 tools/bin/shape_bool 计算布尔结果。
fn run_bool_tool(op: &str, a: &[(f64, f64)], b: &[(f64, f64)]) -> Result<Vec<(f64, f64)>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // 从可执行文件位置向上找 tools/bin/shape_bool（target/release/kn → 项目根）
    let mut tool = None;
    let mut dir = exe.parent();
    while let Some(d) = dir {
        let candidate = d.join("tools/bin/shape_bool");
        if candidate.exists() { tool = Some(candidate); break }
        dir = d.parent();
    }
    let tool = tool.ok_or_else(|| "找不到 tools/bin/shape_bool（先编译：swiftc -O tools/shape_bool.swift -o tools/bin/shape_bool）".to_string())?;
    if !tool.exists() {
        return Err(format!("缺少 {}（先跑 swiftc -O tools/shape_bool.swift -o tools/bin/shape_bool）", tool.display()));
    }
    let a_json: Vec<String> = a.iter().map(|(x, y)| format!("[{x},{y}]")).collect();
    let b_json: Vec<String> = b.iter().map(|(x, y)| format!("[{x},{y}]")).collect();
    let input = format!(r#"{{"op":"{op}","a":[{}],"b":[{}]}}"#, a_json.join(","), b_json.join(","));
    let mut child = std::process::Command::new(&tool)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    use std::io::Write;
    child.stdin.as_mut().ok_or("无法写工具输入")?.write_all(input.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("工具输出不是 JSON：{text}（{e}）"))?;
    if let Some(err) = v.get("error").and_then(|e| e.as_str()) {
        return Err(err.to_string());
    }
    let pts = v.get("points").and_then(|p| p.as_array()).ok_or("工具没有返回 points")?;
    let mut result = Vec::new();
    for p in pts {
        let arr = p.as_array().ok_or("点格式异常")?;
        if arr.len() < 2 { continue }
        result.push((
            arr[0].as_f64().unwrap_or(0.0),
            arr[1].as_f64().unwrap_or(0.0),
        ));
    }
    if result.len() < 3 { return Err("布尔结果为空（两个形状没有重叠）".into()) }
    Ok(result)
}

/// 构造一个路径元素（type：1=moveTo 2=lineTo 5=closeSubpath）。
fn make_element(md: prost_reflect::MessageDescriptor, ty: i32, p: (f64, f64)) -> prost_reflect::Value {
    use prost_reflect::Value;
    let mut e = DynamicMessage::new(md);
    e.set_field_by_name("type", Value::EnumNumber(ty));
    if ty != 5 {
        if let Some(pf) = e.descriptor().get_field_by_name("points") {
            if let prost_reflect::Kind::Message(pmd) = pf.kind() {
                let mut pt = DynamicMessage::new(pmd.clone());
                pt.set_field_by_name("x", Value::F32(p.0 as f32));
                pt.set_field_by_name("y", Value::F32(p.1 as f32));
                e.set_field(&pf, Value::List(vec![Value::Message(pt)]));
            }
        }
    }
    Value::Message(e)
}

/// 形状布尔：union/intersect/subtract/subtract_reverse。
pub fn boolean(src: &str, dst: &str, ref1: &str, ref2: &str, op: &str) -> Result<usize, String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let o1 = object::resolve(&map, ref1)?;
    let o2 = object::resolve(&map, ref2)?;
    if o1.ident == o2.ident { return Err("两个对象是同一个".into()) }
    let (path1, a) = read_points(&map, o1.ident)?;
    let (_path2, b) = read_points(&map, o2.ident)?;

    if std::env::var("KN_DEBUG_BOOL").is_ok() {
        eprintln!("DEBUG bool: a={} 点 {:?}, b={} 点 {:?}", a.len(), a, b.len(), b);
    }
    // 不重叠的两个形状无法用「单一路径」表达布尔并集（会渲染成怪异多边形）——提前报错（2026-12-08）
    if op == "union" {
        let (ax0, ay0, ax1, ay1) = bbox(&a);
        let (bx0, by0, bx1, by1) = bbox(&b);
        let disjoint = ax1 < bx0 || bx1 < ax0 || ay1 < by0 || by1 < ay0;
        if disjoint {
            return Err("两个形状不重叠，union 结果无法用单一路径表达（请用相交/包含的形状）".into());
        }
    }
    let mut pts = run_bool_tool(op, &a, &b)?;
    if std::env::var("KN_DEBUG_BOOL").is_ok() {
        eprintln!("DEBUG bool: 工具返回 {} 点", pts.len());
    }
    if pts.len() > 1 {
        let (fx, fy) = pts[0];
        let (lx, ly) = pts[pts.len() - 1];
        if (fx - lx).abs() < 1e-6 && (fy - ly).abs() < 1e-6 { pts.pop(); }
    }
    if pts.len() < 3 { return Err("布尔结果的顶点不足 3 个".into()) }

    let (t, raw) = map.get(&o1.ident).ok_or("对象不存在")?;
    let name = schema::type_name(*t).ok_or("类型未登记")?;
    let mut msg = reflect::decode_bytes(name, raw.as_slice())?;
    let container_path = path1.strip_suffix(".elements").ok_or("路径格式异常")?;
    let mut container = child_msg(&msg, container_path)?;
    let field = container.descriptor().get_field_by_name("elements").ok_or("缺 elements")?;
    let elem_md = match field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("elements 不是结构体".into()),
    };
    let mut list = Vec::new();
    list.push(make_element(elem_md.clone(), 1, pts[0]));
    for p in &pts[1..] {
        list.push(make_element(elem_md.clone(), 2, *p));
    }
    list.push(make_element(elem_md.clone(), 5, (0.0, 0.0)));
    // 与原生路径一致：closeSubpath 之后再来一个 moveTo（2026-12-08 对照实测）
    list.push(make_element(elem_md.clone(), 1, pts[0]));
    container.set_field(&field, prost_reflect::Value::List(list));
    set_child_msg(&mut msg, container_path, container)?;

    // 同步几何：布尔结果换成新包围盒，否则 Keynote 仍按旧尺寸裁剪（2026-12-08）
    let (x0, y0, x1, y1) = bbox(&pts);
    let (w, h) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    if std::env::var("KN_DEBUG_BOOL").is_ok() {
        eprintln!("DEBUG bool: 包围盒 x0={x0:.1} y0={y0:.1} w={w:.1} h={h:.1}");
    }
    let _ = reflect::set_path(&mut msg, "super.super.geometry.position.x", &x0.to_string());
    let _ = reflect::set_path(&mut msg, "super.super.geometry.position.y", &y0.to_string());
    let _ = reflect::set_path(&mut msg, "super.super.geometry.size.width", &w.to_string());
    let _ = reflect::set_path(&mut msg, "super.super.geometry.size.height", &h.to_string());
    // 路径的 naturalSize 也要同步
    if let Some(cp) = container_path.strip_suffix(".path") {
        let _ = reflect::set_path(&mut msg, &format!("{cp}.naturalSize.width"), &w.to_string());
        let _ = reflect::set_path(&mut msg, &format!("{cp}.naturalSize.height"), &h.to_string());
    }

    let (di, si, oi) = write::find_object(&docs, o1.ident, "").ok_or("找不到对象")?;
    let mut docs = docs;
    docs[di].segs[si].objs[oi] = msg.encode_to_vec();

    // 从页面移除第二个对象
    let page = o2.page;
    if page > 0 {
        let ids = write::slide_node_ids(&map);
        if let Some((_, nb)) = ids.get(page - 1).and_then(|id| map.get(id)) {
            let node = <crate::kn::SlideNodeArchive as prost::Message>::decode(nb.as_slice()).map_err(|e| e.to_string())?;
            if let Some(sr) = node.slide.as_ref() {
                let (sd, ss, so) = write::find_object(&docs, sr.identifier, "").ok_or("找不到 SlideArchive")?;
                let mut sa = <crate::kn::SlideArchive as prost::Message>::decode(docs[sd].segs[ss].objs[so].as_slice())
                    .map_err(|e| e.to_string())?;
                sa.owned_drawables.retain(|r| r.identifier != o2.ident);
                docs[sd].segs[ss].objs[so] = sa.encode_to_vec();
            }
        }
    }
    write::save_docs(src, dst, &docs)?;
    Ok(pts.len())
}

/// 列出文档里所有形状（TSWP.ShapeInfoArchive 带文字的形状 + TSD.ShapeArchive 纯形状）。
pub fn list(path: &str, json_out: bool, only_page: Option<usize>, limit: Option<usize>) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    // --page N：只列该页 owned_drawables 里的形状
    let page_filter: Option<std::collections::HashSet<u64>> = match only_page {
        Some(pg) => {
            let slides = write::slides(&map);
            if pg == 0 || pg > slides.len() { return Err(format!("页码越界：1..{}", slides.len())) }
            let ids = write::slide_node_ids(&map);
            let node = <crate::kn::SlideNodeArchive as prost::Message>::decode(map.get(&ids[pg - 1]).ok_or("节点不存在")?.1.as_slice()).map_err(|e| e.to_string())?;
            let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
            let (_, sb) = map.get(&slide_id).ok_or("找不到 SlideArchive")?;
            let sa = <crate::kn::SlideArchive as prost::Message>::decode(sb.as_slice()).map_err(|e| e.to_string())?;
            Some(sa.owned_drawables.iter().map(|r| r.identifier).collect())
        }
        None => None,
    };
    #[allow(clippy::type_complexity)]
    // 2026-12-08 抽出为公共函数（原三处各写一份）
    let page_of = write::page_map(&map);
    #[allow(clippy::type_complexity)]
    let mut rows: Vec<(u64, String, Option<(f32, f32)>, Option<(f32, f32)>, f32, Option<usize>)> = Vec::new();
    for (id, (t, b)) in &map {
        let name = schema::type_name(*t).unwrap_or("");
        if name != "TSWP.ShapeInfoArchive" && name != "TSD.ShapeArchive" { continue }
        if let Some(f) = &page_filter { if !f.contains(id) { continue } }
        // 位置/尺寸：在 super.super（DrawableArchive）里
        let mut pos = None;
        let mut size = None;
        // geometry 路径：shape.f1(DrawableArchive).f1(geometry).f1(pos)/f2(size)
#[allow(dead_code)]
        fn read_pt(buf: &[u8]) -> (f32, f32) {
            let mut x = 0.0; let mut y = 0.0;
            if let Ok(ns) = crate::iwa::pb_parse_nodes(buf) {
                for n in ns.iter() {
                    if let crate::iwa::NodeValue::F32(z) = &n.value {
                        if n.field == 1 { x = f32::from_le_bytes(*z); }
                        if n.field == 2 { y = f32::from_le_bytes(*z); }
                    }
                }
            }
            (x, y)
        }
        // 递归找「10 字节且 f1/f2 都是 f32」的消息：前两个当 position/size
        fn scan(buf: &[u8], depth: usize, out: &mut Vec<(f32, f32)>) {
            if depth > 5 || out.len() >= 2 { return }
            let Ok(ns) = crate::iwa::pb_parse_nodes(buf) else { return };
            for n in ns.iter() {
                if let crate::iwa::NodeValue::Bytes(v) = &n.value {
                    if v.len() == 10 {
                        let Ok(inner) = crate::iwa::pb_parse_nodes(v.as_slice()) else { continue };
                        let mut a = None; let mut b = None;
                        for x in inner.iter() {
                            if let crate::iwa::NodeValue::F32(z) = &x.value {
                                if x.field == 1 { a = Some(f32::from_le_bytes(*z)); }
                                if x.field == 2 { b = Some(f32::from_le_bytes(*z)); }
                            }
                        }
                        if let (Some(a), Some(b)) = (a, b) { out.push((a, b)); }
                    } else if v.len() > 10 {
                        scan(v, depth + 1, out);
                    }
                }
            }
        }
        let mut pts: Vec<(f32, f32)> = Vec::new();
        scan(b, 0, &mut pts);
        if pts.len() >= 2 { pos = Some(pts[0]); size = Some(pts[1]); }
        // 2026-12-07：角度在形状对象的 `super.super.geometry.angle`（不是 `geometry.angle`，
        // 也不是样式对象里——这点踩过坑，见 docs/verification-status 的「字段存储位置」表）
        let angle = crate::reflect::decode_ident(&map, *id)
            .ok()
            .and_then(|(_n, m)| crate::reflect::get_path(&m, "super.super.geometry.angle").ok())
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as f32;
        rows.push((*id, name.to_string(), pos, size, angle, page_of.get(id).copied()));
    }
    if rows.is_empty() { return Err("文档中没有形状".into()) }
    let cap = limit.unwrap_or(usize::MAX);
    if json_out {
        let arr: Vec<serde_json::Value> = rows.iter().take(cap).map(|(id, t, p, s, a, pg)| serde_json::json!({
            "ident": id, "type": t,
            "x": p.map(|x| x.0), "y": p.map(|x| x.1),
            "w": s.map(|x| x.0), "h": s.map(|x| x.1),
            "angle": a, "page": pg,
        })).collect();
        println!("{}", serde_json::to_string_pretty(&arr).map_err(|e| e.to_string())?);
        return Ok(rows.len());
    }
    println!("共 {} 个形状：", rows.len());
    for (id, t, p, s, a, pg) in rows.iter().take(cap) {
        let pos = p.map(|(x, y)| format!("({x:.0},{y:.0})")).unwrap_or_default();
        let sz = s.map(|(w, h)| format!("{w:.0}x{h:.0}")).unwrap_or_default();
        let ang = if a.abs() > 0.01 { format!(" rot={a:.0}°") } else { String::new() };
        let pgt = pg.map(|p| format!(" 第{p}页")).unwrap_or_default();
        println!("  {id:<10} {t:<28} pos={pos} {sz}{ang}{pgt}");
    }
    Ok(rows.len())
}

/// 解析 `#RRGGBB` 为 0..1 的 f32 三元组。
fn parse_hex_rgb(v: &str) -> Result<(f32, f32, f32), String> {
    let h = v.trim_start_matches('#');
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("颜色需为 #RRGGBB：{v}"));
    }
    let n = u32::from_str_radix(h, 16).map_err(|_| format!("颜色需为 #RRGGBB：{v}"))?;
    Ok((
        ((n >> 16) & 0xFF) as f32 / 255.0,
        ((n >> 8) & 0xFF) as f32 / 255.0,
        (n & 0xFF) as f32 / 255.0,
    ))
}

/// 在样式消息里按节点树替换填充/描边颜色的 RGB（保留其余子节点）。
fn set_color_nodes(
    style_msg: &mut prost_reflect::DynamicMessage,
    key: &str,
    r: f32,
    g: f32,
    b: f32,
) -> Result<(), String> {
    // fill 改第 1 个颜色块（f11.f1.f1），stroke 改第 2 个（f11.f2.f1），
    // shadow-color 改第 3 个；否则两个块会被写成同一个颜色（整块变描边色）。
    let want_index: usize = match key {
        "fill" => 0,
        "stroke" => 1,
        "shadow-color" => 2,
        _ => 0,
    };
    let mut seen = 0usize;
    use crate::iwa::{Node, NodeValue};
    let blob = style_msg.encode_to_vec();
    let mut nodes = crate::iwa::pb_parse_nodes(&blob).map_err(|e| e.to_string())?;
    let mut changed = false;
    fn walk(nodes: &mut [Node], depth: usize, r: f32, g: f32, b: f32, changed: &mut bool, want: &usize, seen: &mut usize) {
        for n in nodes.iter_mut() {
            if let NodeValue::Bytes(v) = &n.value {
                if let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) {
                    // 颜色块特征：含 f3/f4/f5 三个 f32 且（f1 存在）——改 RGB
                    let has_rgb = sub.iter().any(|x| x.field == 3 && matches!(x.value, NodeValue::F32(_)))
                        && sub.iter().any(|x| x.field == 4 && matches!(x.value, NodeValue::F32(_)))
                        && sub.iter().any(|x| x.field == 5 && matches!(x.value, NodeValue::F32(_)));
                    if has_rgb && depth >= 2 {
                        if *seen == *want {
                            for x in sub.iter_mut() {
                                match x.field {
                                    3 => x.value = NodeValue::F32(r.to_le_bytes()),
                                    4 => x.value = NodeValue::F32(g.to_le_bytes()),
                                    5 => x.value = NodeValue::F32(b.to_le_bytes()),
                                    _ => {}
                                }
                            }
                            *changed = true;
                        }
                        *seen += 1;
                    }
                    walk(&mut sub, depth + 1, r, g, b, changed, want, seen);
                    n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                }
            }
        }
    }
    // 只对 fill/stroke/shadow-color 生效：深度从 0 起，颜色块通常在 3-4 层
    walk(&mut nodes, 0, r, g, b, &mut changed, &want_index, &mut seen);
    // 线条之类只有 1 个颜色块（就是描边）：**只对 stroke（index=1）**回退到 0。
    // shadow-color（index=2）不回退——否则会把 fill（index=0）覆盖成阴影色（2026-12-06 用户样本暴露）。
    if !changed && want_index == 1 {
        seen = 0;
        let zero = 0usize;
        walk(&mut nodes, 0, r, g, b, &mut changed, &zero, &mut seen);
    }
    if !changed && want_index == 1 {
        // 没有描边结构（新形状默认无描边）：在 f11（shape_properties）下新建 f2 = stroke
        // 对照样本实测结构：f11.f2 = { f1: 颜色块(f3=r,f4=g,f5=b,f6=a), f2: 宽度 }
        use crate::iwa::{Node, NodeValue};
        for n in nodes.iter_mut() {
            if n.field != 11 {
                continue;
            }
            let NodeValue::Bytes(v) = &n.value else { continue };
            let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) else { continue };
            if sub.iter().any(|x| x.field == 2) {
                break;
            }
            let color = vec![
                Node { field: 1, value: NodeValue::Varint(1) },
                Node { field: 3, value: NodeValue::F32(r.to_le_bytes()) },
                Node { field: 4, value: NodeValue::F32(g.to_le_bytes()) },
                Node { field: 5, value: NodeValue::F32(b.to_le_bytes()) },
                Node { field: 6, value: NodeValue::F32(1.0f32.to_le_bytes()) },
            ];
            // 对照样本实测：描边结构 f2 需要 f1(颜色)/f2(宽度)/f3/f4/f5(线型)/f6(虚线结构)
            let mut dash = vec![
                Node { field: 1, value: NodeValue::Varint(1) },
                Node { field: 2, value: NodeValue::F32(0.0f32.to_le_bytes()) },
                Node { field: 3, value: NodeValue::Varint(0) },
            ];
            for _ in 0..6 {
                dash.push(Node { field: 4, value: NodeValue::F32(0.0f32.to_le_bytes()) });
            }
            let stroke = vec![
                Node { field: 1, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&color)) },
                Node { field: 2, value: NodeValue::F32(1.0f32.to_le_bytes()) },
                Node { field: 3, value: NodeValue::Varint(0) },
                Node { field: 4, value: NodeValue::Varint(0) },
                Node { field: 5, value: NodeValue::F32(4.0f32.to_le_bytes()) },
                Node { field: 6, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&dash)) },
            ];
            sub.push(Node { field: 2, value: NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&stroke)) });
            n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
            changed = true;
            break;
        }
    }
    if !changed {
        // shadow-color（want=2）：形状没有阴影结构时忽略并警告（不报错，避免挡住 fill 等其他参数）
        if want_index == 2 {
            eprintln!("⚠️  该形状没有阴影颜色块，shadow-color 未写入（可先 shadow=on）");
            return Ok(());
        }
        return Err("样式里没找到颜色块".into());
    }
    let new_blob = crate::iwa::pb_serialize_nodes(&nodes);
    let mut new_msg = style_msg.clone();
    // 用 decode 回填：反射消息无法直接替换字节，走 encode 后 parse 的路径
    prost_reflect::DynamicMessage::decode(new_msg.descriptor().clone(), new_blob.as_slice())
        .map_err(|e| e.to_string())
        .map(|m| { new_msg = m; })?;
    *style_msg = new_msg;
    Ok(())
}

/// 从样式消息里取原样式名（节点树 `f1.f1.f2` 的字符串），找不到就用占位名。
fn orig_style_name(style_msg: &prost_reflect::DynamicMessage) -> String {
    use crate::iwa::NodeValue;
    let blob = style_msg.encode_to_vec();
    fn find_name(nodes: &[crate::iwa::Node], depth: usize) -> Option<String> {
        if depth > 3 { return None }
        for n in nodes {
            if let NodeValue::Bytes(v) = &n.value {
                if let Ok(sub) = crate::iwa::pb_parse_nodes(v) {
                    if let Some(s) = find_name(&sub, depth + 1) { return Some(s) }
                }
            } else if let NodeValue::Bytes(_) = &n.value {
            }
        }
        None
    }
    let _ = find_name(&[], 0);
    // 简化：直接找第一个 bytes 里含 "shapestyle" 的字符串
    fn scan(nodes: &[crate::iwa::Node], depth: usize, out: &mut Option<String>) {
        if depth > 4 || out.is_some() { return }
        for n in nodes {
            if let NodeValue::Bytes(v) = &n.value {
                if let Ok(s) = std::str::from_utf8(v) {
                    if s.contains("shapestyle") { *out = Some(s.to_string()); return }
                }
                if let Ok(sub) = crate::iwa::pb_parse_nodes(v) { scan(&sub, depth + 1, out) }
            }
        }
    }
    let mut out = None;
    if let Ok(nodes) = crate::iwa::pb_parse_nodes(&blob) { scan(&nodes, 0, &mut out) }
    out.unwrap_or_else(|| "shape-0-shapestyle".to_string())
}

/// 按节点树写描边宽度：`f1.f11.f2.f2`（描边消息的 width）。
/// 修正描边虚线结构的渲染标志：f11.f2.f6.f1 必须是 1。
/// 对照样本实测：值不为 1 时 Keynote 不渲染描边（宽度/颜色都对也不显示）。
fn fix_stroke_dash_flag(style_msg: &mut prost_reflect::DynamicMessage) -> Result<(), String> {
    use crate::iwa::NodeValue;
    let blob = style_msg.encode_to_vec();
    let mut nodes = crate::iwa::pb_parse_nodes(&blob).map_err(|e| e.to_string())?;
    fn walk(nodes: &mut [crate::iwa::Node], changed: &mut bool) {
        for n in nodes.iter_mut() {
            if let NodeValue::Bytes(v) = &n.value {
                if let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) {
                    // 描边结构的特征：同时有 f2(f32，宽度) 和 f6(嵌套，虚线)
                    let has_width = sub.iter().any(|x| x.field == 2 && matches!(x.value, NodeValue::F32(_)));
                    let has_dash = sub.iter().any(|x| x.field == 6);
                    if has_width && has_dash {
                        for s in sub.iter_mut() {
                            if s.field != 6 { continue }
                            let NodeValue::Bytes(v2) = &s.value else { continue };
                            if let Ok(mut d) = crate::iwa::pb_parse_nodes(v2) {
                                for x in d.iter_mut() {
                                    if x.field == 1 {
                                        x.value = NodeValue::Varint(1);
                                        *changed = true;
                                    }
                                }
                                s.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&d));
                            }
                        }
                    }
                    walk(&mut sub, changed);
                    n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
                }
            }
        }
    }
    let mut changed = false;
    walk(&mut nodes, &mut changed);
    if changed {
        let new_blob = crate::iwa::pb_serialize_nodes(&nodes);
        let m = prost_reflect::DynamicMessage::decode(style_msg.descriptor().clone(), new_blob.as_slice())
            .map_err(|e| e.to_string())?;
        *style_msg = m;
    }
    Ok(())
}

fn set_stroke_width_nodes(style_msg: &mut prost_reflect::DynamicMessage, w: f32) -> Result<(), String> {
    use crate::iwa::NodeValue;
    let blob = style_msg.encode_to_vec();
    let mut nodes = crate::iwa::pb_parse_nodes(&blob).map_err(|e| e.to_string())?;
    fn find_mut<'a>(nodes: &'a mut [crate::iwa::Node], path: &[u64]) -> Option<&'a mut crate::iwa::Node> {
        let (head, rest) = path.split_first()?;
        if rest.is_empty() {
            return nodes.iter_mut().find(|n| n.field == *head);
        }
        for n in nodes.iter_mut() {
            if n.field != *head { continue }
            if let NodeValue::Bytes(v) = &mut n.value {
                if let Ok(mut sub) = crate::iwa::pb_parse_nodes(v) {
                    if let Some(hit) = find_mut(&mut sub, rest) {
                        let _ = hit;
                        // 需要把 sub 写回才能返回引用，改用递归返回值 + 回写
                        let mut sub2 = sub.clone();
                        if find_mut(&mut sub2, rest).is_some() {
                            n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub2));
                            return None; // 由外层重新解析
                        }
                    }
                }
            }
        }
        None
    }
    // 简化路径：手动两层下钻
    let mut ok = false;
    for n1 in nodes.iter_mut() {
        if n1.field != 1 { continue }
        let NodeValue::Bytes(v1) = &n1.value else { continue };
        let mut l1 = match crate::iwa::pb_parse_nodes(v1) { Ok(x) => x, Err(_) => continue };
        for n2 in l1.iter_mut() {
            if n2.field != 11 { continue }
            let NodeValue::Bytes(v2) = &n2.value else { continue };
            let mut l2 = match crate::iwa::pb_parse_nodes(v2) { Ok(x) => x, Err(_) => continue };
            for n3 in l2.iter_mut() {
                if n3.field != 2 { continue }
                let NodeValue::Bytes(v3) = &n3.value else { continue };
                let mut l3 = match crate::iwa::pb_parse_nodes(v3) { Ok(x) => x, Err(_) => continue };
                for n4 in l3.iter_mut() {
                    if n4.field == 2 {
                        n4.value = NodeValue::F32(w.to_le_bytes());
                        ok = true;
                    }
                }
                n3.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&l3));
            }
            n2.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&l2));
        }
        n1.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&l1));
    }
    let _ = find_mut(&mut [], &[]);
    if !ok { return Err("样式里没找到描边宽度字段".into()) }
    let new_blob = crate::iwa::pb_serialize_nodes(&nodes);
    let new_msg = prost_reflect::DynamicMessage::decode(style_msg.descriptor().clone(), new_blob.as_slice())
        .map_err(|e| e.to_string())?;
    *style_msg = new_msg;
    Ok(())
}

/// 删除 ShapeStylePropertiesArchive.fill.color（f11.f1.f1）——图片填充时白色会遮住图片。
fn clear_fill_color(blob: &[u8]) -> Vec<u8> {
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
            svn.retain(|k| k.field != 1);
            m.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&svn));
        }
        n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&sub));
    }
    crate::iwa::pb_serialize_nodes(&nodes)
}
