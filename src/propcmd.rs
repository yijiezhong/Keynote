//! `props` / `get` / `set`：反射式属性读写命令。
//!
//! 这三个命令是「任意属性可改」的入口：
//! - `props` 看对象全部字段现值（JSON）
//! - `get` 取单个字段
//! - `set` 按 `path=value` 批量写回
use prost::Message;
use serde_json::json;

use crate::{object, reflect, write};

#[allow(clippy::type_complexity)]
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

/// `kn raw <deck> <ref>`：打印对象原始 protobuf 节点树。
///
/// descriptor 只覆盖部分字段（现代 Keynote 把大量属性放在 f10000 等扩展里），
/// 逆向时靠它看真实字段号与取值。
pub fn raw(path: &str, ref_str: &str) -> Result<(), String> {
    let (_docs, map) = open(path)?;
    let ident = resolve_ident(&map, ref_str)?;
    let (t, b) = map.get(&ident).ok_or("对象不存在")?;
    println!(
        "{}  ident={}  bytes={}",
        crate::schema::type_name(*t).unwrap_or("?"),
        ident,
        b.len()
    );
    dump_nodes(b, 0);
    Ok(())
}

fn dump_nodes(buf: &[u8], depth: usize) {
    let pad = "  ".repeat(depth);
    let Ok(nodes) = crate::iwa::pb_parse_nodes(buf) else {
        println!("{pad}<{} 字节，无法按节点解析>", buf.len());
        return;
    };
    for n in nodes {
        match &n.value {
            crate::iwa::NodeValue::Varint(v) => println!("{pad}f{} = {}", n.field, v),
            crate::iwa::NodeValue::F32(x) => {
                println!("{pad}f{} = f32 {}", n.field, f32::from_le_bytes(*x))
            }
            crate::iwa::NodeValue::F64(x) => {
                println!("{pad}f{} = f64 {}", n.field, f64::from_le_bytes(*x))
            }
            crate::iwa::NodeValue::Bytes(z) => {
                let printable = z.iter().all(|c| (32..127).contains(c) || *c == 9);
                match crate::iwa::pb_parse_nodes(z) {
                    Ok(inner) if !inner.is_empty() && depth < 6 && !printable => {
                        println!("{pad}f{} = <{} 字节，子节点 {}>", n.field, z.len(), inner.len());
                        dump_nodes(z, depth + 1);
                    }
                    _ => {
                        let s: String = z
                            .iter()
                            .map(|c| if (32..127).contains(c) { *c as char } else { '.' })
                            .collect();
                        println!("{pad}f{} = bytes[{}] \"{}\"", n.field, z.len(), s);
                    }
                }
            }
        }
    }
}

/// `kn set-raw <src> <dst> <ref> <字段路径>=值...`
///
/// 按原始节点树写任意字段（如 `10000.39=0`），descriptor 未覆盖的 f10000
/// 扩展字段也能改——这是逆向时做单字段实验的入口。
pub fn set_raw(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let (docs, map) = open(src)?;
    let ident = resolve_ident(&map, ref_str)?;
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到对象")?;
    let mut bytes = docs[di].segs[si].objs[oi].clone();
    let mut all = false;
    for pair in pairs {
        if pair.trim() == "--all" {
            all = true;
            continue;
        }
        let (path, value) = pair
            .split_once('=')
            .ok_or_else(|| format!("参数应为 路径=值：{pair}"))?;
        // 路径段支持 `3[2]`：字段号 3 的第 2 个匹配（0 基）。用于区分同号兄弟节点。
        let fields: Vec<(u64, Option<usize>)> = path
            .split('.')
            .map(|s| {
                let s = s.trim();
                if let Some((f, i)) = s.split_once('[') {
                    let nth = i
                        .trim_end_matches(']')
                        .parse::<usize>()
                        .map_err(|_| format!("序号不合法：{s}"))?;
                    Ok((f.parse::<u64>().map_err(|_| format!("路径段不是字段号：{s}"))?, Some(nth)))
                } else {
                    Ok((s.parse::<u64>().map_err(|_| format!("路径段不是字段号：{s}"))?, None))
                }
            })
            .collect::<Result<_, String>>()?;
        if fields.is_empty() {
            return Err("字段路径为空".into());
        }
        bytes = set_node_path(&bytes, &fields, value.trim(), all)?;
    }
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &bytes)?;
    println!("已写出 {dst}（{ref_str} 的原始字段已更新）");
    Ok(())
}

fn set_node_path(
    buf: &[u8],
    path: &[(u64, Option<usize>)],
    value: &str,
    all: bool,
) -> Result<Vec<u8>, String> {
    let nodes = crate::iwa::pb_parse_nodes(buf)?;
    let (want, nth) = path[0];
    let mut out = Vec::with_capacity(nodes.len());
    let mut hit = 0usize;
    let mut seen = 0usize;
    for mut n in nodes {
        let is_target = if n.field == want {
            let ok = nth.map(|k| seen == k).unwrap_or(true);
            seen += 1;
            ok
        } else {
            false
        };
        if is_target && (all || hit == 0) {
            if path.len() == 1 {
                if value.contains('.') || value.contains('e') || value.contains('E') {
                    // 小数视为 f32（颜色分量、透明度等），只改写已存在的 f32 字段
                    let f: f32 = value.parse().map_err(|_| format!("值不是数字：{value}"))?;
                    n.value = crate::iwa::NodeValue::F32(f.to_le_bytes());
                } else {
                    let v: u64 = match value {
                        "true" => 1,
                        "false" => 0,
                        other => other.parse().map_err(|_| format!("值不是数字：{other}"))?,
                    };
                    n.value = crate::iwa::NodeValue::Varint(v);
                }
                hit += 1;
            } else if let crate::iwa::NodeValue::Bytes(z) = &n.value {
                if let Ok(inner) = set_node_path(z, &path[1..], value, all) {
                    n.value = crate::iwa::NodeValue::Bytes(inner);
                    hit += 1;
                }
            }
        }
        out.push(n);
    }
    if hit == 0 {
        return Err(format!("字段路径不存在：f{}", path[0].0));
    }
    Ok(crate::iwa::pb_serialize_nodes(&out))
}
