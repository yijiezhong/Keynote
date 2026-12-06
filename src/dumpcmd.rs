//! 结构化导出与差异：`kn dump` / `kn diff`。

use serde_json::{json, Value};

use crate::{schema, object, reflect, write};

fn obj_json(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    o: &object::ObjRef,
) -> Value {
    let mut v = json!({
        "ref": o.as_ref(),
        "ident": o.ident,
        "kind": o.kind,
        "page": o.page,
    });
    if let Ok((type_name, msg)) = reflect::decode_ident(map, o.ident) {
        v["type"] = json!(type_name);
        v["fields"] = reflect::message_to_json(&msg, false);
    }
    v
}

pub fn dump(path: &str, page: Option<usize>, all: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let objs = object::index(&map);
    let mut rows = Vec::new();
    for o in &objs {
        if let Some(p) = page {
            if o.page != p {
                continue;
            }
        }
        let mut v = obj_json(&map, o);
        if all {
            if let Ok((_t, msg)) = reflect::decode_ident(&map, o.ident) {
                v["fields"] = reflect::message_to_json(&msg, true);
            }
        }
        rows.push(v);
    }
    let out = json!({ "deck": path, "objects": rows.len(), "rows": rows });
    println!("{}", serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?);
    Ok(())
}

pub fn diff(a: &str, b: &str, type_filter: Option<&str>, page_filter: Option<usize>, summary: bool) -> Result<(), String> {
    diff_impl(a, b, type_filter, page_filter, false, summary)
}

#[allow(dead_code)]
pub fn diff_json_out(a: &str, b: &str, type_filter: Option<&str>, page_filter: Option<usize>, summary: bool) -> Result<(), String> {
    diff_impl(a, b, type_filter, page_filter, true, summary)
}

fn diff_impl(a: &str, b: &str, type_filter: Option<&str>, page_filter: Option<usize>, json: bool, summary: bool) -> Result<(), String> {
    let da = write::load_docs(a)?;
    let db = write::load_docs(b)?;
    let ma = write::ident_map(&da);
    let mb = write::ident_map(&db);

    let mut added = 0usize;
    let mut removed = 0usize;
    let mut changed = 0usize;
    let mut rows: Vec<serde_json::Value> = Vec::new();

    // 按 ident 匹配（同一次编辑保存的文件 ident 稳定）
    let keep = |name: &str| match type_filter {
        None => true,
        Some(f) => name.to_lowercase().contains(&f.to_lowercase()),
    };
    // 对象 → 页码（1 基；0 表示文档级，不受 --page 影响）
    let page_of = |maps: &std::collections::HashMap<u64, (u64, Vec<u8>)>| -> std::collections::HashMap<u64, usize> {
        let mut m = std::collections::HashMap::new();
        for o in object::index(maps) {
            m.insert(o.ident, o.page);
        }
        m
    };
    let pa = page_of(&ma);
    let pb2 = page_of(&mb);
    let page_ok = |id: u64| -> bool {
        match page_filter {
            None => true,
            Some(want) => {
                let p = pa.get(&id).or_else(|| pb2.get(&id)).copied().unwrap_or(0);
                p == 0 || p == want
            }
        }
    };
    for (id, (t1, b1)) in &ma {
        let n1 = schema::type_name(*t1).unwrap_or("?");
        if !keep(n1) || !page_ok(*id) { continue }
        match mb.get(id) {
            None => {
                let ty = schema::type_name(*t1).unwrap_or("?");
                if json { rows.push(serde_json::json!({"kind":"removed","ident":id,"type":ty})) } else if !summary { println!("- #{id} {ty}（仅左侧存在）"); }
                removed += 1;
            }
            Some((t2, b2)) => {
                let n2 = schema::type_name(*t2).unwrap_or("?");
                if t1 != t2 {
                    if json { rows.push(serde_json::json!({"kind":"type_changed","ident":id,"from":n1,"to":n2})) } else if !summary { println!("~ #{id}（类型 {n1} → {n2}）"); }
                    changed += 1;
                } else if b1 != b2 {
                    let common = b1.iter().zip(b2.iter()).take_while(|(x, y)| x == y).count();
                    if json { rows.push(serde_json::json!({"kind":"changed","ident":id,"type":n1,"bytes_from":b1.len(),"bytes_to":b2.len(),"common_prefix":common})) } else if !summary { println!("~ #{id} {n1}（字节 {} → {}，共同前缀 {}）", b1.len(), b2.len(), common); }
                    changed += 1;
                }
            }
        }
    }
    for (id, (t2, _)) in &mb {
        let n2 = schema::type_name(*t2).unwrap_or("?");
        if !keep(n2) || !page_ok(*id) { continue }
        if !ma.contains_key(id) {
            if json { rows.push(serde_json::json!({"kind":"added","ident":id,"type":n2})) } else if !summary { println!("+ #{id} {n2}（仅右侧存在）"); }
            added += 1;
        }
    }
    if json {
        let out = serde_json::json!({"added": added, "removed": removed, "changed": changed, "rows": rows});
        println!("{}", serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?);
    } else {
        println!("差异：新增 {added}，仅左侧 {removed}，修改 {changed}");
    }
    Ok(())
}

#[allow(dead_code)]
fn short(v: &Value) -> String {
    let s = serde_json::to_string(v).unwrap_or_default();
    if s.chars().count() > 80 {
        format!("{}…", s.chars().take(80).collect::<String>())
    } else {
        s
    }
}


/// 递归比较两个 JSON 值，打印变化路径（最多 3 层，避免刷屏）。
#[allow(dead_code)]
fn diff_json(path: &str, a: &Value, b: &Value, depth: usize) {
    if a == b || depth > 3 { return }
    match (a, b) {
        (Value::Object(o1), Value::Object(o2)) => {
            for (k, v1) in o1 {
                let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                match o2.get(k) {
                    Some(v2) => diff_json(&p, v1, v2, depth + 1),
                    None => println!("    {p}: {} → (无)", short(v1)),
                }
            }
            for (k, v2) in o2 {
                if !o1.contains_key(k) {
                    let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                    println!("    {p}: (无) → {}", short(v2));
                }
            }
        }
        (Value::Array(a1), Value::Array(a2)) => {
            if a1.len() != a2.len() {
                println!("    {path}: 长度 {} → {}", a1.len(), a2.len());
                return;
            }
            for (i, (v1, v2)) in a1.iter().zip(a2.iter()).enumerate() {
                let p = format!("{path}[{i}]");
                diff_json(&p, v1, v2, depth + 1);
            }
        }
        _ => println!("    {path}: {} → {}", short(a), short(b)),
    }
}
