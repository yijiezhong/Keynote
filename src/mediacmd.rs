//! 影片/音频对象：播放区间、海报帧、循环、音量、自动播放、跨页播放。
use prost::Message;
use prost_reflect::DynamicMessage;

use crate::{object, reflect, schema, tsd, write};

fn movie_msg(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    ident: u64,
) -> Result<DynamicMessage, String> {
    let (t, b) = map.get(&ident).ok_or("对象不存在")?;
    if schema::type_name(*t) != Some("TSD.MovieArchive") {
        return Err("不是影片/音频对象".into());
    }
    let _ = b;
    reflect::decode_ident(map, ident).map(|(_, m)| m)
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let mut msg = movie_msg(&map, ident)?;
    let mut style_updates: Vec<(String, String)> = Vec::new();

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        match key.trim() {
            // 2026-12-06 补齐：在线视频 URL / 流式 / 版权署名（MovieArchive 有这些字段）
            "movie-url" => reflect::set_path(&mut msg, "movieRemoteURL", value)?,
            "streaming" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                reflect::set_path(&mut msg, "streaming", v)?;
            }
            "attribution-title" => reflect::set_path(&mut msg, "attribution.title", value)?,
            "attribution-author" => reflect::set_path(&mut msg, "attribution.author_name", value)?,
            "attribution-url" => reflect::set_path(&mut msg, "attribution.external_url", value)?,
            "start-time" => reflect::set_path(&mut msg, "startTime", value)?,
            "end-time" => reflect::set_path(&mut msg, "endTime", value)?,
            "poster-time" => reflect::set_path(&mut msg, "posterTime", value)?,
            "volume" => reflect::set_path(&mut msg, "volume", value)?,
            "autoplay" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                reflect::set_path(&mut msg, "autoPlay", v)?;
            }
            "plays-across-slides" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                reflect::set_path(&mut msg, "playsAcrossSlides", v)?;
            }
            "audio-only" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                reflect::set_path(&mut msg, "audioOnly", v)?;
            }
            "opacity" => {
                let v: f32 = value.parse().map_err(|_| "opacity 需要数字（0..1）")?;
                style_updates.push(("media_properties.opacity".into(), v.to_string()));
            }
            "shadow" => {
                let v = match value { "on" | "yes" => "true", "off" | "no" => "false", o => o };
                style_updates.push(("media_properties.shadow.is_enabled".into(), v.to_string()));
                // 与 shape 同一坑：只开 is_enabled 时 Keynote 渲染异常，需补 angle/color/type（2026-12-07 实测）
                if v == "true" {
                    let has = |k: &str| pairs.iter().any(|p| p.starts_with(&format!("shadow-{k}=")));
                    if !has("angle") { style_updates.push(("media_properties.shadow.angle".into(), "315".into())); }
                    if !has("color") { style_updates.push(("media_properties.shadow.color".into(), "#000000".into())); }
                    style_updates.push(("media_properties.shadow.type".into(), "0".into()));
                }
            }
            "shadow-color" => style_updates.push(("media_properties.shadow.color".into(), value.to_string())),
            "shadow-offset" => {
                let v: f32 = value.parse().map_err(|_| "shadow-offset 需要数字")?;
                style_updates.push(("media_properties.shadow.offset".into(), v.to_string()));
            }
            "shadow-radius" => {
                let v: f32 = value.parse().map_err(|_| "shadow-radius 需要数字")?;
                style_updates.push(("media_properties.shadow.radius".into(), v.to_string()));
            }
            "shadow-angle" => {
                let v: f32 = value.parse().map_err(|_| "shadow-angle 需要数字")?;
                style_updates.push(("media_properties.shadow.angle".into(), v.to_string()));
            }
            "shadow-opacity" => {
                let v: f32 = value.parse().map_err(|_| "shadow-opacity 需要数字（0..1）")?;
                style_updates.push(("media_properties.shadow.opacity".into(), v.to_string()));
            }
            "reflection" => {
                let v: f32 = value.parse().map_err(|_| "reflection 需要数字（0..1）")?;
                style_updates.push(("media_properties.reflection.opacity".into(), v.to_string()));
            }
            "loop" => {
                let n = match value {
                    "none" => 0,
                    "repeat" => 1,
                    "back-and-forth" | "backforth" => 2,
                    other => other.parse::<i32>().map_err(|_| format!("未知循环方式：{other}（可用 none/repeat/back-and-forth 或 0..2）"))?,
                };
                reflect::set_path(&mut msg, "loop_option", &n.to_string())?;
            }
            other => return Err(format!("未知媒体属性：{other}（支持 start/end/poster-time/loop/volume/auto-play/soundtrack/media-replace/movie-url/streaming/attribution-title/attribution-author/attribution-url/shadow-angle/shadow-opacity/reflection）")),
        }
    }
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到媒体对象")?;
    if !style_updates.is_empty() {
        // 媒体样式属性在 MediaStyleArchive.media_properties（opacity/shadow/reflection）
        let style_id = crate::reflect::get_path(&msg, "style.identifier")
            .ok().and_then(|v| v.as_u64())
            .ok_or("该媒体没有样式引用")?;
        let (_t, mut style_msg) = crate::reflect::decode_ident(&map, style_id)?;
        for (path, val) in &style_updates {
            crate::reflect::set_path(&mut style_msg, path, val)?;
        }
        let (sdi, ssi, soi) = write::find_object(&docs, style_id, "").ok_or("找不到媒体样式")?;
        docs[sdi].segs[ssi].objs[soi] = style_msg.encode_to_vec();
        docs[di].segs[si].objs[oi] = msg.encode_to_vec();
        write::save_docs(src, dst, &docs)?;
    } else {
        write::save_rewrite(src, dst, &docs[di].name, si, oi, &msg.encode_to_vec())?;
    }
    Ok(())
}

pub fn props(path: &str, ref_str: &str) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("对象不存在")?;
    if schema::type_name(*t) != Some("TSD.MovieArchive") {
        return Err("不是影片/音频对象".into());
    }
    let m = <tsd::MovieArchive as Message>::decode(b.as_slice()).map_err(|e| e.to_string())?;
    // autoPlay 是现役字段，auto_play 在 schema 里已标 deprecated（2026-12-08）
    let (_, auto_play) = reflect::decode_ident(&map, ident)?;
    let auto_play_v = reflect::get_path(&auto_play, "autoPlay").ok().and_then(|v| v.as_bool());
    let auto_play_v = auto_play_v.map(|b| if b { "是" } else { "否" }).unwrap_or("未设置");
    println!("媒体 #{ident}");
    println!("起止：{:?} → {:?}，海报帧 {:?}", m.start_time, m.end_time, m.poster_time);
    println!("循环：{:?}，音量：{:?}，自动播放：{}", m.loop_option, m.volume, auto_play_v);
    println!("跨页播放：{:?}，纯音频：{:?}", m.plays_across_slides, m.audio_only);
    Ok(())
}
