//! `kn check`：写后自检——对象可解码性 + 引用完整性。
use std::collections::BTreeMap;

use crate::{reflect, schema, write};

pub fn check(path: &str, verbose: bool, strict: bool) -> Result<(), String> {
    check_impl(path, verbose, strict, false)
}

pub fn check_json(path: &str, verbose: bool, strict: bool) -> Result<(), String> {
    check_impl(path, verbose, strict, true)
}

fn check_impl(path: &str, verbose: bool, strict: bool, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut decode_fail: Vec<String> = Vec::new();
    let mut dangling: Vec<(u64, String, u64)> = Vec::new();
    let mut checked = 0usize;

    let prefixes = ["KN.", "TSD.", "TST.", "TSCH.", "TSWP.", "TSS.", "TSK."];
    for (ident, (t, _b)) in &map {
        let Some(name) = schema::type_name(*t) else { continue };
        if !prefixes.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        match reflect::decode_ident(&map, *ident) {
            Ok((_n, msg)) => {
                checked += 1;
                let mut refs = Vec::new();
                reflect::collect_refs(&msg, "", &mut refs);
                for (p, id) in refs {
                    if !map.contains_key(&id) {
                        dangling.push((*ident, p, id));
                    }
                }
            }
            Err(e) => decode_fail.push(format!("{ident} {name}: {e}")),
        }
    }

    if json {
        let out = serde_json::json!({
            "objects": map.len(),
            "decoded": checked,
            "decode_failures": decode_fail,
            "dangling_refs": dangling.iter().map(|(s, p, id)| serde_json::json!({"source": s, "path": p, "target": id})).collect::<Vec<_>>(),
            "ok": decode_fail.is_empty() && (dangling.is_empty() || !strict),
        });
        println!("{}", serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?);
        return if decode_fail.is_empty() && (dangling.is_empty() || !strict) { Ok(()) } else { Err("自检未通过".into()) };
    }
    // 这里统计的是 segment 数（ident_map 一行对应一个 segment），不是对象总数；
    // 大文件里两者会差几个（实战项目管理V4：段 4660 / 对象 4670），别混用（2026-12-04）。
    println!("段 {} 个，可解码 {checked} 个", map.len());
    if !decode_fail.is_empty() {
        println!("解码失败 {} 个：", decode_fail.len());
        let lim = if verbose { decode_fail.len() } else { 20 };
        for line in decode_fail.iter().take(lim) {
            println!("  {line}");
        }
    }
    if dangling.is_empty() {
        println!("引用完整性：OK");
    } else {
        println!("悬空引用 {} 处：", dangling.len());
        let mut by_target: BTreeMap<u64, usize> = BTreeMap::new();
        for (_src, _p, id) in &dangling {
            *by_target.entry(*id).or_default() += 1;
        }
        for (id, n) in by_target.iter().take(20) {
            println!("  → {id}（被引用 {n} 次）");
        }
        if verbose {
            // --verbose 时列全部，不再截断
            for (src, p, id) in dangling.iter() {
                println!("  {src}.{p} → {id}");
            }
        }
    }
    if decode_fail.is_empty() && (dangling.is_empty() || !strict) {
        Ok(())
    } else {
        Err("自检未通过（--strict 下悬空引用视为失败）".into())
    }
}
