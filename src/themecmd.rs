//! 主题：颜色板读取与修改。

use crate::{reflect, schema, write};

fn theme_ident(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>) -> Result<u64, String> {
    for (id, (t, _)) in map {
        if schema::type_name(*t) == Some("KN.ThemeArchive") {
            return Ok(*id);
        }
    }
    Err("找不到主题对象".into())
}

pub fn list(path: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let id = theme_ident(&map)?;
    let (_, msg) = reflect::decode_ident(&map, id)?;
    let colors = reflect::get_path(&msg, "super.color_presets").map_err(|e| e.to_string())?;
    let arr = colors.as_array().ok_or("主题色不是数组")?;
    if json {
        let rows: Vec<_> = arr.iter().enumerate().map(|(i, c)| {
            let f = |k: &str| c.get(k).and_then(|v| v.as_f64()).map(|v| (v * 255.0).round() as u8).unwrap_or(0);
            serde_json::json!({"index": i, "hex": format!("#{:02X}{:02X}{:02X}", f("r"), f("g"), f("b"))})
        }).collect();
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
        return Ok(());
    }
    for (i, c) in arr.iter().enumerate() {
        let f = |k: &str| c.get(k).and_then(|v| v.as_f64()).map(|v| (v * 255.0).round() as u8).unwrap_or(0);
        println!("{i:>2}  #{:02X}{:02X}{:02X}", f("r"), f("g"), f("b"));
    }
    println!("共 {} 个主题色", arr.len());
    Ok(())
}
