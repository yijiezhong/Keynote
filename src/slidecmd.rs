//! 幻灯片对象：背景（纯色/渐变/无）、占位符显隐。
//!
//! 背景写在 `KN.SlideStyleArchive.slide_properties.fill`；样式可能共享，
//! 修改前先复制并注册。
use prost::Message;
use prost_reflect::{DynamicMessage, ReflectMessage};

use crate::{object, reflect, schema, write};

fn register(docs: &mut [write::Doc], stylesheet_id: u64, new_id: u64) -> Result<(), String> {
    let (di, si, oi) = write::find_object(docs, stylesheet_id, "").ok_or("找不到样式表")?;
    let mut sheet = <crate::tss::StylesheetArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    if !sheet.styles.iter().any(|r| r.identifier == new_id) {
        sheet.styles.push(crate::tsp::Reference { identifier: new_id, ..Default::default() });
    }
    docs[di].segs[si].objs[oi] = sheet.encode_to_vec();
    Ok(())
}

fn set_gradient(msg: &mut DynamicMessage, hexes: &str, angle: Option<f32>) -> Result<(), String> {
    let parts: Vec<&str> = hexes.split(',').collect();
    if parts.len() != 2 {
        return Err("bg-gradient 需要两个颜色，如 #FFFFFF,#F5F5F7".into());
    }
    let (c1, c2) = (crate::textcmd::rgb(parts[0])?, crate::textcmd::rgb(parts[1])?);

    let sp_field = msg.descriptor().get_field_by_name("slide_properties").ok_or("缺 slide_properties")?;
    let sp_md = match sp_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("slide_properties 不是结构体".into()),
    };
    let mut props = match msg.get_field(&sp_field).as_ref() {
        prost_reflect::Value::Message(m) => m.clone(),
        _ => DynamicMessage::new(sp_md),
    };
    let fill_field = props.descriptor().get_field_by_name("fill").ok_or("缺 fill")?;
    let fill_md = match fill_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("fill 不是结构体".into()),
    };
    let mut fill = DynamicMessage::new(fill_md.clone());
    let grad_field = fill.descriptor().get_field_by_name("gradient").ok_or("缺 gradient")?;
    let grad_md = match grad_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("gradient 不是结构体".into()),
    };
    let mut grad = DynamicMessage::new(grad_md);
    grad.set_field_by_name("type", prost_reflect::Value::EnumNumber(0));
    grad.set_field_by_name("opacity", prost_reflect::Value::F32(1.0));
    grad.set_field_by_name("advancedGradient", prost_reflect::Value::Bool(false));
    // Keynote 的渐变一定有 anglegradient（默认 270°），缺了它不渲染
    let angle_val = angle.unwrap_or(4.712_389);
    {
        let ang_field = grad.descriptor().get_field_by_name("anglegradient").ok_or("缺 anglegradient")?;
        let ang_md = match ang_field.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("anglegradient 不是结构体".into()),
        };
        let mut ang = DynamicMessage::new(ang_md);
        ang.set_field_by_name("gradientangle", prost_reflect::Value::F32(angle_val));
        grad.set_field(&ang_field, prost_reflect::Value::Message(ang));
    }
    if let Some(a) = angle {
        let ang_field = grad.descriptor().get_field_by_name("anglegradient").ok_or("缺 anglegradient")?;
        let ang_md = match ang_field.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("anglegradient 不是结构体".into()),
        };
        let mut ang = DynamicMessage::new(ang_md);
        ang.set_field_by_name("gradientangle", prost_reflect::Value::F32(a));
        grad.set_field(&ang_field, prost_reflect::Value::Message(ang));
    }
    let stops_field = grad.descriptor().get_field_by_name("stops").ok_or("缺 stops")?;
    let stop_md = match stops_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("stops 不是结构体".into()),
    };
    let make_stop = |rgb: (f32, f32, f32), frac: f32| -> Result<DynamicMessage, String> {
        let mut s = DynamicMessage::new(stop_md.clone());
        let color_field = s.descriptor().get_field_by_name("color").ok_or("缺 color")?;
        let color_md = match color_field.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("color 不是结构体".into()),
        };
        let mut c = DynamicMessage::new(color_md);
        c.set_field_by_name("model", prost_reflect::Value::EnumNumber(1));
        c.set_field_by_name("r", prost_reflect::Value::F32(rgb.0));
        c.set_field_by_name("g", prost_reflect::Value::F32(rgb.1));
        c.set_field_by_name("b", prost_reflect::Value::F32(rgb.2));
        c.set_field_by_name("a", prost_reflect::Value::F32(1.0));
        c.set_field_by_name("rgbspace", prost_reflect::Value::EnumNumber(1));  // srgb=1
        s.set_field(&color_field, prost_reflect::Value::Message(c));
        s.set_field_by_name("fraction", prost_reflect::Value::F32(frac));
        // inflection 也必须有值，缺它会让 Keynote 打开时卡死
        s.set_field_by_name("inflection", prost_reflect::Value::F32(0.5));
        Ok(s)
    };
    let s1 = make_stop(c1, 0.0)?;
    let s2 = make_stop(c2, 1.0)?;
    grad.set_field(&stops_field, prost_reflect::Value::List(vec![
        prost_reflect::Value::Message(s1),
        prost_reflect::Value::Message(s2),
    ]));
    fill.set_field(&grad_field, prost_reflect::Value::Message(grad));
    props.set_field(&fill_field, prost_reflect::Value::Message(fill));
    msg.set_field(&sp_field, prost_reflect::Value::Message(props));
    Ok(())
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String], inplace: bool) -> Result<u64, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slide_ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, mut slide_msg) = reflect::decode_ident(&map, slide_ident)?;
    if type_name != "KN.SlideArchive" {
        return Err(format!("{ref_str} 不是幻灯片（{type_name}）"));
    }
    let style_ident = reflect::get_path(&slide_msg, "style.identifier")
        .ok()
        .and_then(|v| v.as_u64())
        .ok_or("幻灯片没有样式引用")?;
    let (style_type, mut style_msg) = reflect::decode_ident(&map, style_ident)?;

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        match key.trim() {
            "bg" => {
                if value == "none" {
                    clear_fill(&mut style_msg)?;
                } else {
                    reflect::set_path(&mut style_msg, "slide_properties.fill.color", value)?;
                }
            }
            "bg-gradient" => set_gradient(&mut style_msg, value, None)?,
            "bg-image" => {
                let img_id = object::resolve(&map, value)?.ident;
                let (_it, img_msg) = reflect::decode_ident(&map, img_id)?;
                let data_id = reflect::get_path(&img_msg, "data.identifier")
                    .ok()
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| format!("{value} 没有图片数据"))?;
                set_image_fill(&mut style_msg, data_id)?;
            }
            "title-visible" => reflect::set_path(&mut style_msg, "slide_properties.titlePlaceholderVisibility", boolv(value))?,
            "body-visible" => reflect::set_path(&mut style_msg, "slide_properties.bodyPlaceholderVisibility", boolv(value))?,
            "number-visible" => reflect::set_path(&mut style_msg, "slide_properties.slideNumberPlaceholderVisibility", boolv(value))?,
            "object-visible" => reflect::set_path(&mut style_msg, "slide_properties.objectPlaceholderVisibility", boolv(value))?,
            "page-number-x" => reflect::set_path(&mut slide_msg, "slideNumberPlaceholderGeometry.position.x", value)?,
            "page-number-y" => reflect::set_path(&mut slide_msg, "slideNumberPlaceholderGeometry.position.y", value)?,
            "page-number-w" => reflect::set_path(&mut slide_msg, "slideNumberPlaceholderGeometry.size.width", value)?,
            "page-number-h" => reflect::set_path(&mut slide_msg, "slideNumberPlaceholderGeometry.size.height", value)?,
            "name" => reflect::set_path(&mut slide_msg, "name", value)?,
            other => return Err(format!("未知幻灯片属性：{other}（支持 bg/bg-gradient/bg-image/title-visible/body-visible/number-visible/object-visible/page-number-x/page-number-y/page-number-w/page-number-h/name/hidden/transition）")),
        }
    }

    // Keynote 的幻灯片覆盖样式标记为 variation；缺了它渐变不渲染
    let _ = reflect::set_path(&mut style_msg, "super.is_variation", "true");
    if inplace {
        // 原地改原样式（复制出来的新样式 Keynote 不认，背景改不动——与 shape fill 同类问题）
        let blob0 = style_msg.encode_to_vec();
        let blob = crate::iwa::append_bytes_at_path(&blob0, &[11, 1, 2, 2, 1], &[0x6d, 0x00, 0x00, 0x80, 0x3f]);
        let (sdi, ssi, soi) = write::find_object(&docs, style_ident, "").ok_or("找不到幻灯片样式")?;
        docs[sdi].segs[ssi].objs[soi] = blob;
        // 幻灯片对象自身的改动（page-number-x/y 等）也必须保存，否则会静默丢失（2026-12-07 修）
        let (di, si, oi) = write::find_object(&docs, slide_ident, "").ok_or("找不到幻灯片")?;
        docs[di].segs[si].objs[oi] = slide_msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
        return Ok(style_ident);
    }
    let new_id = crate::textcmd::max_ident(&docs) + 1;
    let type_id = schema::type_id(&style_type).ok_or("registry 缺幻灯片样式")?;
    let blob0 = style_msg.encode_to_vec();
    // 在 TSP.Color 末尾补 Keynote 私有字段 13（float 1.0），递归重建保证长度前缀正确
    let blob = crate::iwa::append_bytes_at_path(&blob0, &[11, 1, 2, 2, 1], &[0x6d, 0x00, 0x00, 0x80, 0x3f]);
    let (sdi, ssi, _soi) = write::find_object(&docs, style_ident, "").ok_or("找不到幻灯片样式")?;
    let tpl = docs[sdi].segs[ssi].clone();
    crate::textcmd::append_object(&mut docs, sdi, type_id, blob, new_id, Some(&tpl));
    if let Some(ss) = reflect::get_path(&style_msg, "super.stylesheet.identifier").ok().and_then(|v| v.as_u64()) {
        register(&mut docs, ss, new_id)?;
    }
    reflect::set_path(&mut slide_msg, "style.identifier", &new_id.to_string())?;
    let (di, si, oi) = write::find_object(&docs, slide_ident, "").ok_or("找不到幻灯片")?;
    docs[di].segs[si].objs[oi] = slide_msg.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(new_id)
}

fn clear_fill(msg: &mut DynamicMessage) -> Result<(), String> {
    let sp = msg
        .descriptor()
        .get_field_by_name("slide_properties")
        .ok_or("缺 slide_properties")?;
    let sp_md = match sp.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("slide_properties 不是结构体".into()),
    };
    let mut props = match msg.get_field(&sp).as_ref() {
        prost_reflect::Value::Message(m) => m.clone(),
        _ => DynamicMessage::new(sp_md),
    };
    let fill_field = props.descriptor().get_field_by_name("fill").ok_or("缺 fill")?;
    let fill_md = match fill_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("fill 不是结构体".into()),
    };
    props.set_field(&fill_field, prost_reflect::Value::Message(DynamicMessage::new(fill_md)));
    msg.set_field(&sp, prost_reflect::Value::Message(props));
    Ok(())
}

fn boolv(v: &str) -> &str {
    match v {
        "on" | "yes" => "true",
        "off" | "no" => "false",
        other => other,
    }
}

pub fn props(path: &str, ref_str: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (_, slide_msg) = reflect::decode_ident(&map, ident)?;
    let style_ident = reflect::get_path(&slide_msg, "style.identifier").ok().and_then(|v| v.as_u64());
    if let Some(sid) = style_ident {
        let (t, m) = reflect::decode_ident(&map, sid)?;
        let archive = reflect::message_to_json(&m, false);
        if json {
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                "ref": ref_str, "slide_ident": ident, "style_type": t, "style_ident": sid, "archive": archive
            })).map_err(|e| e.to_string())?);
        } else {
            println!("幻灯片 {ref_str} 样式 {t}#{sid}");
            println!("{}", serde_json::to_string_pretty(&archive).map_err(|e| e.to_string())?);
        }
    }
    Ok(())
}

/// 把幻灯片背景设为引用已有图片。
fn set_image_fill(style_msg: &mut DynamicMessage, data_id: u64) -> Result<(), String> {
    let sp_field = style_msg.descriptor().get_field_by_name("slide_properties").ok_or("缺 slide_properties")?;
    let sp_md = match sp_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("slide_properties 不是结构体".into()),
    };
    let mut props = match style_msg.get_field(&sp_field).as_ref() {
        prost_reflect::Value::Message(m) => m.clone(),
        _ => DynamicMessage::new(sp_md),
    };
    let fill_field = props.descriptor().get_field_by_name("fill").ok_or("缺 fill")?;
    let fill_md = match fill_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("fill 不是结构体".into()),
    };
    let mut fill = DynamicMessage::new(fill_md);
    let img_field = fill.descriptor().get_field_by_name("image").ok_or("缺 image")?;
    let img_md = match img_field.kind() {
        prost_reflect::Kind::Message(md) => md.clone(),
        _ => return Err("image 不是结构体".into()),
    };
    let mut image = DynamicMessage::new(img_md);
    image.set_field_by_name("imagedata", {
        let f = image.descriptor().get_field_by_name("imagedata").ok_or("缺 imagedata")?;
        let md = match f.kind() {
            prost_reflect::Kind::Message(md) => md.clone(),
            _ => return Err("imagedata 不是结构体".into()),
        };
        let mut refm = DynamicMessage::new(md);
        refm.set_field_by_name("identifier", prost_reflect::Value::U64(data_id));
        prost_reflect::Value::Message(refm)
    });
    image.set_field_by_name("technique", prost_reflect::Value::EnumNumber(3)); // ScaleToFill
    fill.set_field(&img_field, prost_reflect::Value::Message(image));
    props.set_field(&fill_field, prost_reflect::Value::Message(fill));
    style_msg.set_field(&sp_field, prost_reflect::Value::Message(props));
    Ok(())
}

/// 调整页序：把第 `from` 页移到第 `to` 位（1-based）。
///
/// 页序存在 `KN.ShowArchive.f3` 的 `f2` 子节点序列里（每个 f2 是 `{f1: slideIdent}`）。
pub fn move_slide(src: &str, dst: &str, from: usize, to: usize) -> Result<usize, String> {
    use crate::iwa::NodeValue;
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    // 文档里唯一的 ShowArchive
    let show_id = map
        .iter()
        .find(|(_, (t, _))| schema::type_name(*t) == Some("KN.ShowArchive"))
        .map(|(id, _)| *id)
        .ok_or("找不到 ShowArchive")?;
    let (_, blob) = map.get(&show_id).ok_or("找不到 ShowArchive")?;
    let mut nodes = crate::iwa::pb_parse_nodes(blob.as_slice()).map_err(|e| e.to_string())?;

    let mut done = false;
    for n in nodes.iter_mut() {
        if n.field != 3 { continue }
        let NodeValue::Bytes(v) = &n.value else { continue };
        let mut tree = crate::iwa::pb_parse_nodes(v).map_err(|e| e.to_string())?;
        let mut pages: Vec<crate::iwa::Node> = tree.iter().filter(|x| x.field == 2).cloned().collect();
        let total = pages.len();
        if from == 0 || to == 0 || from > total || to > total {
            return Err(format!("页码越界：共 {total} 页（from={from}, to={to}）"));
        }
        if from != to {
            let item = pages.remove(from - 1);
            pages.insert(to - 1, item);
        }
        tree.retain(|x| x.field != 2);
        tree.extend(pages);
        n.value = NodeValue::Bytes(crate::iwa::pb_serialize_nodes(&tree));
        done = true;
        break;
    }
    if !done { return Err("ShowArchive 里没有页树（f3）".into()) }

    let new_blob = crate::iwa::pb_serialize_nodes(&nodes);
    let (di, si, oi) = write::find_object(&docs, show_id, "").ok_or("找不到 ShowArchive")?;
    docs[di].segs[si].objs[oi] = new_blob;
    write::save_docs(src, dst, &docs)?;
    Ok(from)
}


/// 给幻灯片加参考线/清空参考线（`KN.SlideArchive.static_guides`）。
/// 参数形如 `h:100`（水平线，offset=100）或 `v:200`（垂直线）。
/// 注意：参考线只影响编辑器对齐，不影响导出渲染。
pub fn set_guides(src: &str, dst: &str, ref_str: &str, guides: &[String], clear: bool) -> Result<usize, String> {
    use prost::Message;
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let r = crate::object::resolve(&map, ref_str)?;
    let (di, si, oi) = write::find_object(&docs, r.ident, "").ok_or("找不到幻灯片对象")?;
    let mut sa = <crate::kn::SlideArchive as Message>::decode(docs[di].segs[si].objs[oi].as_slice())
        .map_err(|e| e.to_string())?;
    if clear { sa.static_guides.clear(); }
    for g in guides {
        let (kind, val) = g.split_once(':').ok_or_else(|| format!("参考线格式应为 h:100 或 v:200：{g}"))?;
        let ty = match kind.trim() {
            "h" | "horizontal" => 0,
            "v" | "vertical" => 1,
            other => return Err(format!("参考线方向只能是 h 或 v：{other}")),
        };
        let off: f32 = val.trim().parse().map_err(|_| format!("参考线位置不是数字：{val}"))?;
        sa.static_guides.push(crate::tsd::GuideArchive {
            r#type: Some(ty),
            offset: Some(off),
            start: Some(0.0),
            end: Some(0.0),
            dynamic: Some(false),
            infinite: Some(true),
        });
    }
    let n = sa.static_guides.len();
    docs[di].segs[si].objs[oi] = sa.encode_to_vec();
    write::save_docs(src, dst, &docs)?;
    Ok(n)
}
