//! 动画与转场：构建块属性、幻灯片转场全部参数。
use prost::Message;


use crate::{object, reflect, schema, write};

/// `kn build <src> <dst> <build-ident> k=v...`
/// 把 on/off/yes/no/1/0 统一成 true/false（reflect::set_path 对 bool 只认字面量）。
fn bool_str(v: &str) -> &str {
    match v.trim() {
        "on" | "yes" | "1" | "true" => "true",
        "off" | "no" | "0" | "false" => "false",
        other => other,
    }
}

pub fn build_apply(src: &str, dst: &str, build_id: u64, pairs: &[String]) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let (t, _b) = map.get(&build_id).ok_or("找不到构建块")?;
    if schema::type_name(*t) != Some("KN.BuildArchive") {
        return Err("该 ident 不是构建块".into());
    }
    let (_n, mut build) = reflect::decode_ident(&map, build_id)?;
    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        match key.trim() {
            "effect" => reflect::set_path(&mut build, "attributes.animationAttributes.effect", value)?,
            "animation-type" => reflect::set_path(&mut build, "attributes.animationAttributes.animation_type", value)?,
            "duration" => {
                reflect::set_path(&mut build, "duration", value)?;
                reflect::set_path(&mut build, "attributes.animationAttributes.duration", value)?;
            }
            "delay" => reflect::set_path(&mut build, "attributes.animationAttributes.delay", value)?,
            // 2026-12-06 统一：与 set-build 一致，direction/delivery 走 animationAttributes
            // （此前 direction 写旧的 attributes.database_direction、delivery 写顶层字段，与 set-build 行为不同）
            "direction" => reflect::set_path(&mut build, "attributes.animationAttributes.direction", value)?,
            // delivery 在 BuildAttributesArchive 上是独立枚举 custom_textDelivery（1=对象 2=词 3=字 4=行）
            "delivery" => reflect::set_path(&mut build, "attributes.custom_textDelivery", value)?,
            "delivery-option" => reflect::set_path(&mut build, "attributes.custom_deliveryOption", value)?,
            "repeat" => reflect::set_path(&mut build, "attributes.custom_action_repeatCount", value)?,
            "scale" => reflect::set_path(&mut build, "attributes.custom_action_scale", value)?,
            "jiggle" => reflect::set_path(&mut build, "attributes.custom_action_jiggleIntensity", value)?,
            "motion-blur" => reflect::set_path(&mut build, "attributes.custom_motion_blur", bool_str(value))?,
            "travel" => reflect::set_path(&mut build, "attributes.custom_travel_distance", value)?,
            // 以下 4 个是 BuildAttributesArchive 的动画增强字段（2026-12-06 逆向）
            "acceleration" => reflect::set_path(&mut build, "attributes.action_acceleration", value)?,
            "curve-style" => reflect::set_path(&mut build, "attributes.curveStyle", value)?,
            "shine" => reflect::set_path(&mut build, "attributes.custom_shine", bool_str(value))?,
            "bounce" => reflect::set_path(&mut build, "attributes.custom_bounce", bool_str(value))?,
            // 自定义运动路径（字符串，格式由 Keynote 决定；原样写入）
            "motion-path" => reflect::set_path(&mut build, "attributes.motionPathString", value)?,
            // 动作参数
            "rotation-angle" => reflect::set_path(&mut build, "attributes.action_rotationAngle", value)?,
            "rotation-direction" => reflect::set_path(&mut build, "attributes.action_rotationDirection", value)?,
            "scale-size" => reflect::set_path(&mut build, "attributes.action_scaleSize", value)?,
            "color-alpha" => reflect::set_path(&mut build, "attributes.action_colorAlpha", value)?,
            // 剩余可写字段（2026-12-06 逆向）
            "decay" => reflect::set_path(&mut build, "attributes.custom_action_decay", bool_str(value))?,
            "include-endpoints" => reflect::set_path(&mut build, "attributes.custom_include_endpoints", bool_str(value))?,
            "start-offset" => reflect::set_path(&mut build, "attributes.startOffset", value)?,
            "end-offset" => reflect::set_path(&mut build, "attributes.endOffset", value)?,
            "event-trigger" => reflect::set_path(&mut build, "attributes.eventTrigger", value)?,
            "random-seed" => reflect::set_path(&mut build, "attributes.animationAttributes.random_number_seed", value)?,
            "automatic" => reflect::set_path(&mut build, "attributes.animationAttributes.is_automatic", bool_str(value))?,
            other => return Err(format!("未知构建属性：{other}（支持 effect/animation-type/duration/delay/direction/delivery/delivery-option/repeat/scale/jiggle/motion-blur/travel/acceleration/curve-style/shine/bounce/motion-path/rotation-angle/rotation-direction/scale-size/color-alpha/decay/include-endpoints/start-offset/end-offset/event-trigger/random-seed/automatic）")),
        }
    }
    let blob = build.encode_to_vec();
    let (di, si, oi) = write::find_object(&docs, build_id, "").ok_or("找不到构建块")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &blob)?;
    Ok(())
}

/// `kn transition <src> <dst> <slide:N> k=v...`
pub fn transition_apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (type_name, mut slide) = reflect::decode_ident(&map, ident)?;
    if type_name != "KN.SlideArchive" {
        return Err(format!("{ref_str} 不是幻灯片"));
    }
    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        let path = match key.trim() {
            "effect" => "transition.attributes.animationAttributes.effect".to_string(),
            "duration" => "transition.attributes.animationAttributes.duration".to_string(),
            "delay" => "transition.attributes.animationAttributes.delay".to_string(),
            "direction" => "transition.attributes.animationAttributes.direction".to_string(),
            "automatic" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                reflect::set_path(&mut slide, "transition.attributes.database_is_automatic", v)?;
                continue;
            }
            other => return Err(format!("未知转场属性：{other}（支持 effect/duration/delay/direction/automatic）")),
        };
        reflect::set_path(&mut slide, &path, value)?;
    }
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到幻灯片")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &slide.encode_to_vec())?;
    Ok(())
}

/// 设置构建块的顺序号（index）。
pub fn set_build_order(src: &str, dst: &str, build_id: u64, index: u32) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let mut found = 0usize;
    for (id, (t, b)) in &map {
        if schema::type_name(*t) != Some("KN.BuildChunkArchive") { continue }
        let Ok(mut chunk) = <crate::kn::BuildChunkArchive as prost::Message>::decode(b.as_slice()) else { continue };
        if chunk.build.as_ref().map(|r| r.identifier) != Some(build_id) { continue }
        // index 在 schema 里标了 deprecated，但构建顺序仍需它（2026-12-08）
        #[allow(deprecated)]
        {
            chunk.index = Some(index);
        }
        let (di, si, oi) = write::find_object(&docs, *id, "").ok_or("找不到构建块")?;
        write::save_rewrite(src, dst, &docs[di].name, si, oi, &chunk.encode_to_vec())?;
        found += 1;
        break;
    }
    if found == 0 {
        return Err(format!("找不到 build {build_id} 对应的构建块"));
    }
    Ok(())
}
