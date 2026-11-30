//! 动画与转场：构建块属性、幻灯片转场全部参数。
use prost::Message;


use crate::{object, reflect, schema, write};

/// `kn build <src> <dst> <build-ident> k=v...`
pub fn build_apply(src: &str, dst: &str, build_id: u64, pairs: &[String]) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let (t, b) = map.get(&build_id).ok_or("找不到构建块")?;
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
            "direction" => reflect::set_path(&mut build, "attributes.database_direction", value)?,
            "delivery" => reflect::set_path(&mut build, "delivery", value)?,
            other => return Err(format!("未知构建属性：{other}")),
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
            other => return Err(format!("未知转场属性：{other}")),
        };
        reflect::set_path(&mut slide, &path, value)?;
    }
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到幻灯片")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &slide.encode_to_vec())?;
    Ok(())
}
