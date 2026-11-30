//! 结构化导出与差异：`kn dump` / `kn diff`。
use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::{object, reflect, write};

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

pub fn diff(a: &str, b: &str) -> Result<(), String> {
    let da = write::load_docs(a)?;
    let db = write::load_docs(b)?;
    let ma = write::ident_map(&da);
    let mb = write::ident_map(&db);
    let oa = object::index(&ma);
    let ob = object::index(&mb);

    let key = |o: &object::ObjRef| format!("{}#{}", o.as_ref(), o.page);
    let mut left: BTreeMap<String, &object::ObjRef> = BTreeMap::new();
    let mut right: BTreeMap<String, &object::ObjRef> = BTreeMap::new();
    for o in &oa {
        left.insert(key(o), o);
    }
    for o in &ob {
        right.insert(key(o), o);
    }

    let mut added = 0usize;
    let mut removed = 0usize;
    let mut changed = 0usize;
    for (k, o) in &right {
        if !left.contains_key(k) {
            println!("+ {k}（新增 {}）", o.kind);
            added += 1;
        }
    }
    for (k, o) in &left {
        if !right.contains_key(k) {
            println!("- {k}（删除 {}）", o.kind);
            removed += 1;
            continue;
        }
        let (t1, m1) = match reflect::decode_ident(&ma, o.ident) { Ok(x) => x, Err(_) => continue };
        let (t2, m2) = match reflect::decode_ident(&mb, right[k].ident) { Ok(x) => x, Err(_) => continue };
        if t1 != t2 {
            println!("~ {k}（类型 {t1} → {t2}）");
            changed += 1;
            continue;
        }
        let j1 = reflect::message_to_json(&m1, false);
        let j2 = reflect::message_to_json(&m2, false);
        if j1 != j2 {
            println!("~ {k}");
            if let (Some(o1), Some(o2)) = (j1.as_object(), j2.as_object()) {
                for (f, v) in o1 {
                    if o2.get(f) != Some(v) {
                        println!("    {f}: {} → {}", short(v), short(o2.get(f).unwrap_or(&Value::Null)));
                    }
                }
                for f in o2.keys() {
                    if !o1.contains_key(f) {
                        println!("    {f}: (无) → {}", short(&o2[f]));
                    }
                }
            }
            changed += 1;
        }
    }
    println!("差异：新增 {added}，删除 {removed}，修改 {changed}");
    Ok(())
}

fn short(v: &Value) -> String {
    let s = serde_json::to_string(v).unwrap_or_default();
    if s.chars().count() > 80 {
        format!("{}…", s.chars().take(80).collect::<String>())
    } else {
        s
    }
}
