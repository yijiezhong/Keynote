//! `props` / `get` / `set`：反射式属性读写命令。
//!
//! 这三个命令是「任意属性可改」的入口：
//! - `props` 看对象全部字段现值（JSON）
//! - `get` 取单个字段
//! - `set` 按 `path=value` 批量写回
use prost::Message;
use serde_json::json;

use crate::{object, reflect, write};

fn open(src: &str) -> Result<(Vec<write::Doc>, std::collections::HashMap<u64, (u64, Vec<u8>)>), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    Ok((docs, map))
}

fn resolve_ident(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>, ref_str: &str) -> Result<u64, String> {
    Ok(object::resolve(map, ref_str)?.ident)
}

/// `kn props <deck> <ref> [--all]`
pub fn props(path: &str, ref_str: &str, all: bool) -> Result<(), String> {
    let (_docs, map) = open(path)?;
    let ident = resolve_ident(&map, ref_str)?;
    let (type_name, msg) = reflect::decode_ident(&map, ident)?;
    let body = json!({
        "ref": ref_str,
        "ident": ident,
        "type": type_name,
        "fields": reflect::message_to_json(&msg, all),
    });
    println!("{}", serde_json::to_string_pretty(&body).map_err(|e| e.to_string())?);
    Ok(())
}

/// `kn get <deck> <ref> <path>`
pub fn get(path: &str, ref_str: &str, field_path: &str) -> Result<(), String> {
    let (_docs, map) = open(path)?;
    let ident = resolve_ident(&map, ref_str)?;
    let (_type_name, msg) = reflect::decode_ident(&map, ident)?;
    let v = reflect::get_path(&msg, field_path)?;
    match &v {
        serde_json::Value::String(s) => println!("{s}"),
        other => println!("{}", serde_json::to_string(other).map_err(|e| e.to_string())?),
    }
    Ok(())
}

/// `kn set <src> <dst> <ref> <path=value>...`
pub fn set(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    if pairs.is_empty() {
        return Err("至少给一个 path=value".into());
    }
    let (docs, map) = open(src)?;
    let ident = resolve_ident(&map, ref_str)?;
    let (di, si, oi) = write::find_object(&docs, ident, "")
        .ok_or_else(|| format!("找不到对象存储位置：{ident}"))?;
    let (type_name, mut msg) = reflect::decode_ident(&map, ident)?;

    let mut changed = 0usize;
    for pair in pairs {
        let (path, raw) = pair
            .split_once('=')
            .ok_or_else(|| format!("参数应为 path=value：{pair}"))?;
        reflect::set_path(&mut msg, path.trim(), raw)?;
        changed += 1;
    }
    let bytes = msg.encode_to_vec();
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &bytes)?;

    // 写后自检：重新解码目标文件，逐字段比对。
    let (docs2, map2) = open(dst)?;
    let _ = docs2;
    let (_n2, msg2) = reflect::decode_ident(&map2, ident)?;
    let mut mismatched = Vec::new();
    for pair in pairs {
        let (path, _) = pair.split_once('=').unwrap();
        let before = reflect::get_path(&msg, path.trim()).ok();
        let after = reflect::get_path(&msg2, path.trim()).ok();
        if before != after {
            mismatched.push(format!("{path}: 写入 {before:?}，读回 {after:?}"));
        }
    }
    println!("已写出 {dst}（{type_name}，{changed} 个字段）");
    if !mismatched.is_empty() {
        return Err(format!("写后校验不一致：\n{}", mismatched.join("\n")));
    }
    Ok(())
}
