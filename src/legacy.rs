//! 早期从零解析 .key 的只读实现（D3 spike 遗留）。
//!
//! `verify` / `list` / `text` / `texts` / `types` / `outline` 仍走这里；
//! 4.0 的反射内核见 `reflect` 与 `object`。
#![allow(deprecated)]
use std::fs::File;
use std::io::Read;

use crate::iwa;
use crate::kn;
use crate::tsp;
use crate::tswp;
use crate::write;

pub fn snappy_decompress(src: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut i = 0usize;
    // raw Snappy block = varint(uncompressed_length) | tag 流
    let mut declared = 0u64;
    let mut shift = 0;
    loop {
        let b = *src.get(i).ok_or("snappy varint 越界")?;
        i += 1;
        declared |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            break;
        }
        shift += 7;
    }
    let n = src.len();
    while i < n {
        let tag = src[i];
        i += 1;
        let kind = tag & 0x03;
        let (len, off) = if kind == 0 {
            let mut ln = (tag >> 2) as usize;
            if ln < 60 {
                ln += 1;
            } else {
                let extra = ln - 59;
                let mut v = 0usize;
                for k in 0..extra {
                    v |= (src[i + k] as usize) << (8 * k);
                }
                i += extra;
                ln = v + 1;
            }
            out.extend_from_slice(&src[i..i + ln]);
            i += ln;
            continue;
        } else if kind == 1 {
            let ln = (((tag >> 2) & 0x07) + 4) as usize;
            let off = (((tag >> 5) as usize) << 8) | src[i] as usize;
            i += 1;
            (ln, off)
        } else if kind == 2 {
            let ln = ((tag >> 2) + 1) as usize;
            let off = (src[i] as usize) | ((src[i + 1] as usize) << 8);
            i += 2;
            (ln, off)
        } else {
            let ln = ((tag >> 2) + 1) as usize;
            let off = (src[i] as usize)
                | ((src[i + 1] as usize) << 8)
                | ((src[i + 2] as usize) << 16)
                | ((src[i + 3] as usize) << 24);
            i += 4;
            (ln, off)
        };
        if off == 0 || off > out.len() {
            return Err(format!("snappy copy offset 越界 off={off} out={}", out.len()));
        }
        for _ in 0..len {
            let b = out[out.len() - off];
            out.push(b);
        }
    }
    if declared as usize != out.len() {
        return Err(format!("snappy 长度不符：声明 {declared} 实际 {}", out.len()));
    }
    Ok(out)
}

pub fn unwrap_iwa(blob: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < blob.len() {
        if blob[i] != 0x00 {
            return Err(format!("非预期 IWA 头标记 0x{:02x} @{i}", blob[i]));
        }
        if i + 4 > blob.len() {
            return Err(format!("chunk 头被截断 @{i}"));
        }
        let clen = (blob[i + 1] as usize) | ((blob[i + 2] as usize) << 8) | ((blob[i + 3] as usize) << 16);
        if i + 4 + clen > blob.len() {
            return Err(format!("chunk @{i} 声明 {clen} 字节超出文件末尾"));
        }
        out.extend_from_slice(&snappy_decompress(&blob[i + 4..i + 4 + clen])?);
        i += 4 + clen;
    }
    Ok(out)
}

/// 段解析：返回 (ident, [(type, length)])，并保留每段的 (对象起始偏移, 长度)
enum Val {
    Varint(u64),
    Bytes(Vec<u8>),
}

pub fn read_varint(buf: &[u8], mut i: usize) -> Result<(u64, usize), String> {
    let mut v = 0u64;
    let mut shift = 0;
    loop {
        if i >= buf.len() {
            return Err("varint 越界".into());
        }
        let b = buf[i];
        i += 1;
        v |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            return Ok((v, i));
        }
        shift += 7;
    }
}

fn parse_fields(buf: &[u8]) -> Result<Vec<(u64, u8, Val)>, String> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < buf.len() {
        let (tag, ni) = read_varint(buf, i)?;
        i = ni;
        let fn_ = tag >> 3;
        let wt = (tag & 0x07) as u8;
        match wt {
            0 => {
                let (v, ni) = read_varint(buf, i)?;
                i = ni;
                out.push((fn_, wt, Val::Varint(v)));
            }
            2 => {
                let (ln, ni) = read_varint(buf, i)?;
                i = ni;
                let ln = ln as usize;
                if i + ln > buf.len() {
                    return Err("length 越界".into());
                }
                out.push((fn_, wt, Val::Bytes(buf[i..i + ln].to_vec())));
                i += ln;
            }
            5 => {
                out.push((fn_, wt, Val::Bytes(buf[i..i + 4].to_vec())));
                i += 4;
            }
            1 => {
                out.push((fn_, wt, Val::Bytes(buf[i..i + 8].to_vec())));
                i += 8;
            }
            other => return Err(format!("未知 wire type {other}")),
        }
    }
    Ok(out)
}

struct ObjRef {
    type_: u64,
    start: usize,
    len: usize,
}

struct Seg {
    ident: u64,
    objs: Vec<ObjRef>,
}

fn parse_segments(payload: &[u8]) -> Result<Vec<Seg>, String> {
    let mut segs = Vec::new();
    let mut i = 0usize;
    while i < payload.len() {
        let (alen, after_len) = read_varint(payload, i)?;
        let aend = after_len + alen as usize;
        if aend > payload.len() {
            return Err("ArchiveInfo 越界".into());
        }
        let ainfo = &payload[after_len..aend];
        let mut ident = 0u64;
        let mut infos = Vec::new();
        for (fn_, wt, val) in parse_fields(ainfo)? {
            match (fn_, wt, val) {
                (1, 0, Val::Varint(v)) => ident = v,
                (2, 2, Val::Bytes(mi)) => {
                    let mut mtype = 0u64;
                    let mut length = 0usize;
                    for (mfn, mwt, mv) in parse_fields(&mi)? {
                        if let Val::Varint(v) = mv {
                            if mfn == 1 && mwt == 0 {
                                mtype = v;
                            } else if mfn == 3 && mwt == 0 {
                                length = v as usize;
                            }
                        }
                    }
                    infos.push((mtype, length));
                }
                _ => {}
            }
        }
        let mut cursor = aend;
        let mut objs = Vec::new();
        for (t, ln) in infos {
            if cursor + ln > payload.len() {
                return Err("object 越界".into());
            }
            objs.push(ObjRef { type_: t, start: cursor, len: ln });
            cursor += ln;
        }
        segs.push(Seg { ident, objs });
        i = cursor;
    }
    Ok(segs)
}

/// M6.x：slideTree 是树（root_slide_node + children），DFS 数「带 slide 的 node」
pub fn count_tree(idents: &std::collections::HashMap<u64, (u64, Vec<u8>)>, root: u64) -> usize {
    use prost::Message;
    let mut n = 0usize;
    let mut stack = vec![root];
    let mut seen = std::collections::HashSet::new();
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        let Some((t, data)) = idents.get(&id) else { continue };
        if *t != 4 {
            continue; // 4 = KN.SlideNodeArchive
        }
        if let Ok(node) = <kn::SlideNodeArchive as Message>::decode(&data[..]) {
            if node.slide.is_some() {
                n += 1;
            }
            for c in &node.children {
                stack.push(c.identifier);
            }
        }
    }
    n
}

pub fn verify_json(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    verify_impl(path, true)
}

pub fn verify(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    verify_impl(path, false)
}

fn verify_impl(path: &str, json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let f = File::open(path).map_err(|e| format!("读取 {path} 失败：{e}"))?;
    let mut zip = zip::ZipArchive::new(f).map_err(|e| {
        // 2026-12-08：目录 / 非 zip 文件的报错更直白
        if std::path::Path::new(path).is_dir() {
            format!("{path} 是一个目录，请传具体的 .key 文件（如 {path}/xxx.key）")
        } else if e.to_string().contains("EOCD") || e.to_string().contains("Invalid Zip") {
            format!("{path} 不是 Keynote 文件（不是 zip 格式）——文件可能损坏，或后缀是 .key 但内容不是 .key")
        } else {
            format!("{path} 读取失败：{e}")
        }
    })?;
    let mut names = Vec::new();
    for i in 0..zip.len() {
        names.push(zip.by_index(i)?.name()?.to_string());
    }
    let iwa: Vec<String> = names.iter().filter(|n| n.ends_with(".iwa")).cloned().collect();
    if !json { println!("entries={} iwa={}", names.len(), iwa.len()); }

    // ident → (type, object bytes)；段内只有第一个对象有 ident（ArchiveInfo.identifier）
    let mut idents: std::collections::HashMap<u64, (u64, Vec<u8>)> = std::collections::HashMap::new();
    let mut segments = 0usize;
    let mut objects = 0usize;
    let mut doc_raw = 0usize;
    let mut doc_unwrapped = 0usize;
    for name in &iwa {
        let mut buf = Vec::new();
        zip.by_name(name)?.read_to_end(&mut buf)?;
        let payload = unwrap_iwa(&buf)?;
        let segs = parse_segments(&payload)?;
        segments += segs.len();
        objects += segs.iter().map(|s| s.objs.len()).sum::<usize>();
        if name == "Index/Document.iwa" {
            doc_raw = buf.len();
            doc_unwrapped = payload.len();
        }
        for seg in &segs {
            for (idx, obj) in seg.objs.iter().enumerate() {
                if idx != 0 {
                    continue; // 段内非首对象没有 ident，跳过
                }
                idents.insert(
                    seg.ident,
                    (obj.type_, payload[obj.start..obj.start + obj.len].to_vec()),
                );
            }
        }
    }
    if !json {
        println!("segments={segments} objects={objects}");
        println!("document.iwa raw={doc_raw} unwrapped={doc_unwrapped}");
    }

    // 页序：优先 slideTree.slides（扁平），否则 root_slide_node（M6.x 树形）
    use prost::Message;
    let mut slides = 0usize;
    for (t, data) in idents.values() {
        if *t != 2 {
            continue; // 2 = KN.ShowArchive
        }
        if let Ok(show) = <kn::ShowArchive as Message>::decode(&data[..]) {
            let tree = &show.slide_tree;
            if !tree.slides.is_empty() {
                slides += tree.slides.len();
            } else if let Some(root) = &tree.root_slide_node {
                slides += count_tree(&idents, root.identifier);
            }
        }
    }
    if json {
        let out = serde_json::json!({
            "entries": names.len(), "iwa": iwa.len(),
            "segments": segments, "objects": objects,
            "document_raw": doc_raw, "document_unwrapped": doc_unwrapped,
            "slides": slides,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("show_slides={slides}");
    }
    Ok(())
}


pub fn list(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    list_json(path, false)
}

pub fn list_json(path: &str, json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let f = File::open(path)?;
    let mut zip = zip::ZipArchive::new(f)?;
    if json {
        let mut files = Vec::new();
        for i in 0..zip.len() {
            let e = zip.by_index(i)?;
            files.push(serde_json::json!({"name": e.name()?, "size": e.size()}));
        }
        println!("{}", serde_json::json!({"entries": zip.len(), "files": files}));
        return Ok(());
    }
    println!("entries\t{}", zip.len());
    for i in 0..zip.len() {
        let e = zip.by_index(i)?;
        let name = e.name()?;
        println!("{}\t{}", name, e.size());
    }
    Ok(())
}

pub fn is_cjk(text: &str) -> bool {
    text.chars().any(|c| {
        let u = c as u32;
        (0x4e00..=0x9fff).contains(&u)
    })
}

pub fn text(path: &str, keyword: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let f = File::open(path)?;
    let mut zip = zip::ZipArchive::new(f)?;
    for i in 0..zip.len() {
        let name = zip.by_index(i)?.name()?.to_string();
        if !name.ends_with(".iwa") {
            continue;
        }
        let mut buf = Vec::new();
        zip.by_name(&name)?.read_to_end(&mut buf)?;
        let payload = match iwa::iwa_unwrap(&buf) {
            Ok(v) => v,
            Err(e) => {
                println!("--- {name} 解压失败: {e}");
                continue;
            }
        };
        let segs = match iwa::parse_segments(&payload) {
            Ok(v) => v,
            Err(e) => {
                println!("--- {name} 段解析失败: {e}");
                continue;
            }
        };
        let mut hits: Vec<(usize, u64, String)> = Vec::new();
        for seg in &segs {
            for obj in &seg.objs {
                let _ = iwa::pb_deep_strings(obj, 0, &mut hits);
            }
        }
        let keep: Vec<_> = hits
            .into_iter()
            .filter(|(_, _, t)| {
                (is_cjk(t) || t.chars().count() >= 6)
                    && keyword.is_none_or(|k| t.contains(k))
            })
            .collect();
        if !keep.is_empty() {
            println!("\n--- {name} ({} 条) ---", keep.len());
            for (depth, field, t) in keep.iter().take(15) {
                let head: String = t.chars().take(80).collect();
                println!("    depth={depth} field={field} {head:?}");
            }
        }
    }
    Ok(())
}

/// 按 Slide 文件导出完整文字（不截断），Markdown 形式（`## 文件名` + 文本块）。
pub fn export_text(path: &str, json: bool, only_page: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
    use prost::Message;
    // 文件名 Slide-<ident>.iwa → 页码（按 slides 顺序）
    let page_of: std::collections::HashMap<u64, usize> = match ident_map(path) {
        Ok(map) => slides_with_ids(&map).into_iter().enumerate().map(|(i, (id, _))| (id, i + 1)).collect(),
        Err(_) => std::collections::HashMap::new(),
    };
    let f = File::open(path)?;
    let mut zip = zip::ZipArchive::new(f)?;
    let mut files: Vec<String> = (0..zip.len())
        .filter_map(|i| zip.by_index(i).ok().and_then(|e| e.name().ok().map(|s| s.to_string())))
        .filter(|n| n.contains("Slide-") && !n.contains("TemplateSlide-") && n.ends_with(".iwa"))
        .collect();
    files.sort();
    let mut total = 0usize;
    let mut pages: Vec<serde_json::Value> = Vec::new();
    for name in &files {
        let mut buf = Vec::new();
        zip.by_name(name)?.read_to_end(&mut buf)?;
        let Ok(payload) = iwa::iwa_unwrap(&buf) else { continue };
        let Ok(segs) = iwa::parse_segments(&payload) else { continue };
        let mut blocks: Vec<String> = Vec::new();
        for seg in &segs {
            for obj in &seg.objs {
                if let Ok(msg) = <tswp::StorageArchive as Message>::decode(obj.as_slice()) {
                    let t = msg.text.join("");
                    if !t.trim().is_empty() {
                        blocks.push(t);
                    }
                }
            }
        }
        if blocks.is_empty() { continue }
        let short = name.rsplit('/').next().unwrap_or(name);
        // 从 Slide-<ident>.iwa 提取 ident 查页码
        let page = short
            .strip_prefix("Slide-")
            .and_then(|s| s.strip_suffix(".iwa"))
            .and_then(|s| s.parse::<u64>().ok())
            .and_then(|id| page_of.get(&id).copied());
        if let Some(want) = only_page {
            if page != Some(want) { continue }
        }
        total += blocks.len();
        if json {
            pages.push(serde_json::json!({"file": short, "page": page, "blocks": blocks}));
            continue;
        }
        match page {
            Some(p) => println!("## 第 {p} 页（{short}）"),
            None => println!("## {short}"),
        }
        println!();
        for b in &blocks {
            println!("{}", b.trim());
            println!();
        }
    }
    if json {
        println!("{}", serde_json::json!({"pages": pages, "count": total}));
    } else {
        eprintln!("共导出 {total} 段文字（{} 个 Slide 文件）", files.len());
    }
    Ok(())
}

/// 批量搜索：遍历目录下所有 .key，逐个跑 search。
pub fn search_dir(dir: &str, keyword: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "key"))
        .collect();
    files.sort();
    let mut total = 0usize;
    for p in &files {
        println!("=== {} ===", p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        if search(p.to_str().unwrap_or_default(), keyword, false, None, false, None, false).is_ok() {
            total += 1;
        }
    }
    println!("共搜 {} 个文件", total);
    Ok(())
}

/// 跨对象搜索：在 StorageArchive 文字里找关键字，输出 ident + 类型 + 页码 + 片段（支持 --json）。
pub fn search(path: &str, keyword: &str, json: bool, page: Option<usize>, regex_mode: bool, kind: Option<&str>, count_only: bool) -> Result<(), Box<dyn std::error::Error>> {
    if keyword.trim().is_empty() {
        return Err("关键字不能为空".into());
    }
    let re = if regex_mode {
        Some(regex::Regex::new(keyword).map_err(|e| format!("正则无效：{e}"))?)
    } else {
        None
    };
    let hit = |s: &str| -> bool {
        match &re { Some(r) => r.is_match(s), None => s.contains(keyword) }
    };
    // --page N：只搜该页的标题/正文（用 outline 的页级读取逻辑）
    if let Some(p) = page {
        let map = ident_map(path)?;
        let slides = slides_of(&map);
        if p == 0 || p > slides.len() {
            return Err(format!("页码越界：1..{}", slides.len()).into());
        }
        let sa = &slides[p - 1];
        let mut rows: Vec<(String, String)> = Vec::new();
        let want = |k: &str| kind.is_none_or(|w| w == k);
        if let Some(t) = placeholder_text(&map, &sa.title_placeholder) {
            if hit(&t) && want("标题") {
                rows.push(("标题".into(), t.chars().take(120).collect()));
            }
        }
        if let Some(b) = placeholder_text(&map, &sa.body_placeholder) {
            if hit(&b) && want("正文") {
                rows.push(("正文".into(), b.chars().take(120).collect()));
            }
        }
        if count_only {
            println!("{}", rows.len());
        } else if json {
            let arr: Vec<_> = rows.iter().map(|(kind, snip)| serde_json::json!({
                "page": p, "kind": kind, "snippet": snip
            })).collect();
            println!("{}", serde_json::json!({"matches": arr, "count": rows.len()}));
        } else {
            for (kind, snip) in &rows {
                println!("第 {p} 页  {kind}  {snip:?}");
            }
            println!("匹配 {n} 处（第 {p} 页，关键字「{keyword}」）", n = rows.len());
        }
        return Ok(());
    }
    use prost::Message;
    // 第一遍：收集备注 storage id（NoteArchive.containedStorage），用于给匹配项标「正文/备注」
    let f0 = File::open(path)?;
    let mut z0 = zip::ZipArchive::new(f0)?;
    let mut note_storage: std::collections::HashSet<u64> = std::collections::HashSet::new();
    for i in 0..z0.len() {
        let name = z0.by_index(i)?.name()?.to_string();
        if !name.ends_with(".iwa") { continue }
        let mut buf = Vec::new();
        z0.by_name(&name)?.read_to_end(&mut buf)?;
        let Ok(payload) = iwa::iwa_unwrap(&buf) else { continue };
        let Ok(segs) = iwa::parse_segments(&payload) else { continue };
        for seg in &segs {
            for obj in &seg.objs {
                if let Ok(note) = <crate::kn::NoteArchive as Message>::decode(obj.as_slice()) {
                    note_storage.insert(note.contained_storage.identifier);
                }
            }
        }
    }
    // 收集所有页的标题 storage id，用于把「标题」与「正文」区分开（2026-12-06）
    let mut title_storage_ids: std::collections::HashSet<u64> = std::collections::HashSet::new();
    if let Ok(map) = ident_map(path) {
        for sa in slides_of(&map) {
            if let Some(r) = sa.title_placeholder.as_ref() {
                if let Some((_, pb)) = map.get(&r.identifier) {
                    if let Ok(ph) = <kn::PlaceholderArchive as Message>::decode(pb.as_slice()) {
                        if let Some(st) = ph.super_.owned_storage.as_ref().or(ph.super_.deprecated_storage.as_ref()) {
                            title_storage_ids.insert(st.identifier);
                        }
                    }
                }
            }
        }
    }
    // 文件名 Slide-<ident>.iwa → 页码
    let page_of: std::collections::HashMap<u64, usize> = match ident_map(path) {
        Ok(map) => slides_with_ids(&map).into_iter().enumerate().map(|(i, (id, _))| (id, i + 1)).collect(),
        Err(_) => std::collections::HashMap::new(),
    };
    let f = File::open(path)?;
    let mut zip = zip::ZipArchive::new(f)?;
    let mut rows: Vec<(u64, String, String, String, Option<usize>)> = Vec::new();
    for i in 0..zip.len() {
        let name = zip.by_index(i)?.name()?.to_string();
        if !name.ends_with(".iwa") { continue }
        let mut buf = Vec::new();
        zip.by_name(&name)?.read_to_end(&mut buf)?;
        let payload = match iwa::iwa_unwrap(&buf) { Ok(v) => v, Err(_) => continue };
        let segs = match iwa::parse_segments(&payload) { Ok(v) => v, Err(_) => continue };
        for seg in &segs {
            let seg_id = iwa::ident_of(seg).unwrap_or(0);
            for obj in &seg.objs {
                if let Ok(msg) = <tswp::StorageArchive as Message>::decode(obj.as_slice()) {
                    let text = msg.text.join("");
                    if hit(&text) {
                        let k = if note_storage.contains(&seg_id) {
                            "备注"
                        } else if title_storage_ids.contains(&seg_id) {
                            "标题"
                        } else {
                            "正文"
                        };
                        if kind.is_none_or(|w| w == k) {
                            let snippet: String = text.chars().take(120).collect();
                            let short = name.rsplit('/').next().unwrap_or(&name).to_string();
                            let page = short.strip_prefix("Slide-").and_then(|x| x.strip_suffix(".iwa"))
                                .and_then(|x| x.parse::<u64>().ok()).and_then(|id| page_of.get(&id).copied());
                            rows.push((seg_id, k.to_string(), short, snippet, page));
                        }
                    }
                }
                // 批注文本存在 TSD.CommentStorageArchive（不是 StorageArchive）
                if let Ok(cs) = <crate::tsd::CommentStorageArchive as Message>::decode(obj.as_slice()) {
                    let text = cs.text.clone().unwrap_or_default();
                    if !text.is_empty() && hit(&text) && kind.is_none_or(|w| w == "批注") {
                        let snippet: String = text.chars().take(120).collect();
                        let short = name.rsplit('/').next().unwrap_or(&name).to_string();
                        let page = short.strip_prefix("Slide-").and_then(|x| x.strip_suffix(".iwa"))
                            .and_then(|x| x.parse::<u64>().ok()).and_then(|id| page_of.get(&id).copied());
                        rows.push((seg_id, "批注".to_string(), short, snippet, page));
                    }
                }
            }
        }
    }
    if count_only {
        println!("{}", rows.len());
    } else if json {
        let arr: Vec<_> = rows.iter().map(|(id, kind, file, snip, page)| serde_json::json!({
            "ident": id, "kind": kind, "file": file, "page": page, "snippet": snip
        })).collect();
        println!("{}", serde_json::json!({"matches": arr, "count": rows.len()}));
    } else {
        for (id, kind, file, snip, page) in &rows {
            let p = page.map(|p| format!("第{p}页")).unwrap_or_default();
            println!("{id:>10}  {kind}  {p:5} {file:32} {snip:?}");
        }
        println!("匹配 {n} 个文本对象（关键字「{keyword}」）", n = rows.len());
    }
    Ok(())
}

pub fn texts(path: &str, keyword: Option<&str>, json: bool, only_page: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
    use prost::Message;
    // 收集所有页的标题 storage id，用于把「标题」与「正文」区分开（2026-12-06）
    // 文件名 Slide-<ident>.iwa → 页码
    let page_of: std::collections::HashMap<u64, usize> = match ident_map(path) {
        Ok(map) => slides_with_ids(&map).into_iter().enumerate().map(|(i, (id, _))| (id, i + 1)).collect(),
        Err(_) => std::collections::HashMap::new(),
    };
    // 收集所有页的标题 storage id，用于 kind 列（2026-12-06）
    let mut title_storage_ids: std::collections::HashSet<u64> = std::collections::HashSet::new();
    if let Ok(map) = ident_map(path) {
        for sa in slides_of(&map) {
            if let Some(r) = sa.title_placeholder.as_ref() {
                if let Some((_, pb)) = map.get(&r.identifier) {
                    if let Ok(ph) = <kn::PlaceholderArchive as Message>::decode(pb.as_slice()) {
                        if let Some(st) = ph.super_.owned_storage.as_ref().or(ph.super_.deprecated_storage.as_ref()) {
                            title_storage_ids.insert(st.identifier);
                        }
                    }
                }
            }
        }
    }
    let f = File::open(path)?;
    let mut zip = zip::ZipArchive::new(f)?;
    let mut rows = 0usize;
    let mut items: Vec<serde_json::Value> = Vec::new();
    for i in 0..zip.len() {
        let name = zip.by_index(i)?.name()?.to_string();
        if !name.ends_with(".iwa") {
            continue;
        }
        // 2026-12-07 修：跳过模板页（TemplateSlide-*.iwa）——这些是主题母版内容，
        // 用户在 Keynote 里看不到，之前会把「演示文稿标题 / 正文级别 1…」当成真实文字列出。
        if name.contains("TemplateSlide") {
            continue;
        }
        let mut buf = Vec::new();
        zip.by_name(&name)?.read_to_end(&mut buf)?;
        let payload = match iwa::iwa_unwrap(&buf) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let segs = match iwa::parse_segments(&payload) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for seg in &segs {
            let seg_id = iwa::ident_of(seg).unwrap_or(0);
            for obj in &seg.objs {
                if let Ok(msg) = <tswp::StorageArchive as Message>::decode(obj.as_slice()) {
                    let text = msg.text.join("");
                    if !text.trim().is_empty()
                        && keyword.is_none_or(|k| text.contains(k))
                    {
                        let head: String = text.split('\n').filter(|s| !s.trim().is_empty())
                            .collect::<Vec<_>>().join(" ⏎ ").chars().take(70).collect();
                        let short = name.rsplit('/').next().unwrap_or(&name);
                        let page = short.strip_prefix("Slide-").and_then(|x| x.strip_suffix(".iwa"))
                            .and_then(|x| x.parse::<u64>().ok()).and_then(|id| page_of.get(&id).copied());
                        // 2026-12-07 新增 --page N：按页过滤（修掉模板页后 page_of 已可用）
                        if let Some(want) = only_page {
                            if page != Some(want) { continue }
                        }
                        let p = page.map(|p| format!("第{p}页")).unwrap_or_default();
                        let kind = if title_storage_ids.contains(&seg_id) { "标题" } else { "正文" };
                        if json {
                            items.push(serde_json::json!({
                                "kind": kind, "page": page, "file": short, "text": head
                            }));
                        } else {
                            println!("  {kind:4} {p:5} {short:32} {head:?}");
                        }
                        rows += 1;
                    }
                }
            }
        }
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?);
    } else {
        println!("含文字的文本对象 {rows} 个");
    }
    Ok(())
}

pub fn types_json(path: &str, limit: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
    types_impl(path, limit, true)
}

pub fn types(path: &str, limit: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
    types_impl(path, limit, false)
}

fn types_impl(path: &str, limit: Option<usize>, json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let f = File::open(path).map_err(|e| format!("读取 {path} 失败：{e}"))?;
    let mut zip = zip::ZipArchive::new(f).map_err(|e| {
        // 2026-12-08：目录 / 非 zip 文件的报错更直白
        if std::path::Path::new(path).is_dir() {
            format!("{path} 是一个目录，请传具体的 .key 文件（如 {path}/xxx.key）")
        } else if e.to_string().contains("EOCD") || e.to_string().contains("Invalid Zip") {
            format!("{path} 不是 Keynote 文件（不是 zip 格式）——文件可能损坏，或后缀是 .key 但内容不是 .key")
        } else {
            format!("{path} 读取失败：{e}")
        }
    })?;
    let mut counts = std::collections::BTreeMap::new();
    let mut total = 0usize;
    for i in 0..zip.len() {
        let name = zip.by_index(i)?.name()?.to_string();
        if !name.ends_with(".iwa") {
            continue;
        }
        let mut buf = Vec::new();
        zip.by_name(&name)?.read_to_end(&mut buf)?;
        let payload = match iwa::iwa_unwrap(&buf) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let segs = match iwa::parse_segments(&payload) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for (t, _) in segs.iter().flat_map(|s| s.meta.iter()) {
            *counts.entry(*t).or_insert(0usize) += 1;
            total += 1;
        }
    }
    let mut rows: Vec<(&u64, &usize)> = counts.iter().collect();
    rows.sort_by(|a, b| b.1.cmp(a.1));
    let n = limit.unwrap_or(rows.len());
    if json {
        let arr: Vec<serde_json::Value> = rows.iter().take(n).map(|(t, c)| {
            let name = crate::schema::type_name(**t).unwrap_or("(未登记类型)");
            serde_json::json!({"type_id": **t, "name": name, "count": **c})
        }).collect();
        let out = serde_json::json!({"total": total, "types": arr});
        println!("{}", serde_json::to_string_pretty(&out)?);
        return Ok(());
    }
    println!("对象总数 {total}");
    for (t, c) in rows.iter().take(n) {
        let name = crate::schema::type_name(**t).unwrap_or("(未登记类型)");
        println!("  {c:5}  {name}");
    }
    Ok(())
}


#[allow(clippy::type_complexity)]
pub fn ident_map(path: &str) -> Result<std::collections::HashMap<u64, (u64, Vec<u8>)>, Box<dyn std::error::Error>> {
    let mut map = std::collections::HashMap::new();
    let f = File::open(path).map_err(|e| format!("读取 {path} 失败：{e}"))?;
    let mut zip = zip::ZipArchive::new(f).map_err(|e| {
        // 2026-12-08：目录 / 非 zip 文件的报错更直白
        if std::path::Path::new(path).is_dir() {
            format!("{path} 是一个目录，请传具体的 .key 文件（如 {path}/xxx.key）")
        } else if e.to_string().contains("EOCD") || e.to_string().contains("Invalid Zip") {
            format!("{path} 不是 Keynote 文件（不是 zip 格式）——文件可能损坏，或后缀是 .key 但内容不是 .key")
        } else {
            format!("{path} 读取失败：{e}")
        }
    })?;
    for i in 0..zip.len() {
        let name = zip.by_index(i)?.name()?.to_string();
        if !name.ends_with(".iwa") {
            continue;
        }
        let mut buf = Vec::new();
        zip.by_name(&name)?.read_to_end(&mut buf)?;
        let payload = match iwa::iwa_unwrap(&buf) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let segs = match iwa::parse_segments(&payload) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for seg in &segs {
            if let Some(id) = iwa::ident_of(seg) {
                if let Some(obj) = seg.objs.first() {
                    let t = seg.meta.first().map(|(t, _)| *t).unwrap_or(0);
                    map.insert(id, (t, obj.clone()));
                }
            }
        }
    }
    Ok(map)
}

pub fn find_show(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
) -> Option<kn::ShowArchive> {
    use prost::Message;
    for (t, b) in map.values() {
        if *t == 2 {
            if let Ok(show) = <kn::ShowArchive as Message>::decode(b.as_slice()) {
                return Some(show);
            }
        }
    }
    None
}

pub fn walk_nodes(
    id: u64,
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    out: &mut Vec<u64>,
    seen: &mut std::collections::HashSet<u64>,
) {
    use prost::Message;
    if !seen.insert(id) {
        return;
    }
    let Some((_, b)) = map.get(&id) else { return };
    if let Ok(node) = <kn::SlideNodeArchive as Message>::decode(b.as_slice()) {
        if node.slide.is_some() {
            out.push(id);
        }
        for c in &node.children {
            walk_nodes(c.identifier, map, out, seen);
        }
    }
}

pub fn slides_of(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
) -> Vec<kn::SlideArchive> {
    use prost::Message;
    let Some(show) = find_show(map) else { return Vec::new() };
    let mut node_ids: Vec<u64> = show.slide_tree.slides.iter().map(|r| r.identifier).collect();
    if node_ids.is_empty() {
        if let Some(root) = &show.slide_tree.root_slide_node {
            let mut seen = std::collections::HashSet::new();
            walk_nodes(root.identifier, map, &mut node_ids, &mut seen);
        }
    }
    let mut out = Vec::new();
    for id in node_ids {
        let Some((_, nb)) = map.get(&id) else { continue };
        let Ok(node) = <kn::SlideNodeArchive as Message>::decode(nb.as_slice()) else { continue };
        let Some(slide) = &node.slide else { continue };
        let Some((_, sb)) = map.get(&slide.identifier) else { continue };
        if let Ok(sa) = <kn::SlideArchive as Message>::decode(sb.as_slice()) {
            out.push(sa);
        }
    }
    out
}

/// 与 slides_of 相同，但保留每个 SlideArchive 的 ident（用于文件名→页码映射）。
pub fn slides_with_ids(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
) -> Vec<(u64, kn::SlideArchive)> {
    use prost::Message;
    let Some(show) = find_show(map) else { return Vec::new() };
    let mut node_ids: Vec<u64> = show.slide_tree.slides.iter().map(|r| r.identifier).collect();
    if node_ids.is_empty() {
        if let Some(root) = &show.slide_tree.root_slide_node {
            let mut seen = std::collections::HashSet::new();
            walk_nodes(root.identifier, map, &mut node_ids, &mut seen);
        }
    }
    let mut out = Vec::new();
    for id in node_ids {
        let Some((_, nb)) = map.get(&id) else { continue };
        let Ok(node) = <kn::SlideNodeArchive as Message>::decode(nb.as_slice()) else { continue };
        let Some(slide) = &node.slide else { continue };
        let slide_id = slide.identifier;
        let Some((_, sb)) = map.get(&slide_id) else { continue };
        if let Ok(sa) = <kn::SlideArchive as Message>::decode(sb.as_slice()) {
            out.push((slide_id, sa));
        }
    }
    out
}

pub fn placeholder_text(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    r: &Option<tsp::Reference>,
) -> Option<String> {
    use prost::Message;
    let r = r.as_ref()?;
    let (_, pb) = map.get(&r.identifier)?;
    let ph = <kn::PlaceholderArchive as Message>::decode(pb.as_slice()).ok()?;
    let st_ref = ph.super_.owned_storage.as_ref().or(ph.super_.deprecated_storage.as_ref())?;
    let (_, sb) = map.get(&st_ref.identifier)?;
    let st = <tswp::StorageArchive as Message>::decode(sb.as_slice()).ok()?;
    Some(st.text.join(""))
}

/// 列出所有幻灯片（页号 / 标题 / 对象数 / 备注有无）。
pub fn slides(path: &str, json: bool, only_page: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
    let map = ident_map(path)?;
    let slides = slides_of(&map);
    if slides.is_empty() {
        println!("未找到幻灯片树（可能不是 Keynote 演示文稿）。");
        return Ok(());
    }
    if json {
        let rows: Vec<serde_json::Value> = slides.iter().enumerate().map(|(i, sa)| {
            let title = placeholder_text(&map, &sa.title_placeholder).unwrap_or_default();
            serde_json::json!({
                "page": i + 1,
                "title": title,
                "objects": sa.owned_drawables.len(),
                "has_notes": write::note_text(&map, sa).map(|n| !n.trim().is_empty()).unwrap_or(false),
                "notes": write::note_text(&map, sa).unwrap_or_default(),
            })
        }).collect();
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }
    if let Some(pg) = only_page {
        if pg == 0 || pg > slides.len() { return Err(format!("页码越界：1..{}", slides.len()).into()) }
        let sa = &slides[pg - 1];
        let title = placeholder_text(&map, &sa.title_placeholder)
            .map(|t| { let h: String = t.trim().replace('\n', " ").chars().take(60).collect(); h.trim().to_string() })
            .unwrap_or_default();
        let notes = write::note_text(&map, sa).map(|n| n.trim().to_string()).unwrap_or_default();
        println!("第 {pg} 页：{} 个对象", sa.owned_drawables.len());
        if !title.is_empty() { println!("  标题：{title}"); }
        if notes.is_empty() {
            println!("  备注：无");
        } else {
            println!("  备注（{} 字）：{}", notes.chars().count(), notes.lines().take(3).collect::<Vec<_>>().join(" / "));
        }
        return Ok(());
    }
    println!("共 {} 页：", slides.len());
    for (i, sa) in slides.iter().enumerate() {
        let title = placeholder_text(&map, &sa.title_placeholder)
            .map(|t| {
                let h: String = t.trim().replace('\n', " ").chars().take(40).collect();
                format!("「{}」", h.trim())
            })
            .unwrap_or_default();
        let notes = write::note_text(&map, sa).map(|n| !n.trim().is_empty()).unwrap_or(false);
        println!("  第 {:>2} 页  {} 个对象  {} 备注{}",
            i + 1, sa.owned_drawables.len(), if notes { "有" } else { "无" }, title);
    }
    Ok(())
}

pub fn outline(path: &str, json: bool, md: bool, notes: bool, numbers: bool, limit: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
    let map = ident_map(path)?;
    let slides = slides_of(&map);
    if slides.is_empty() {
        println!("未找到幻灯片树（可能不是 Keynote 演示文稿）。");
        return Ok(());
    }
    if json {
        let rows: Vec<serde_json::Value> = slides.iter().take(limit.unwrap_or(usize::MAX)).enumerate().map(|(i, sa)| {
            let title = placeholder_text(&map, &sa.title_placeholder).unwrap_or_default();
            let body = placeholder_text(&map, &sa.body_placeholder).unwrap_or_default();
            serde_json::json!({ "page": i + 1, "title": title, "body": body })
        }).collect();
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }
    if md {
        // Markdown 大纲：`## 标题` + 正文段落；无标题的页用「第 N 页」
        for (i, sa) in slides.iter().take(limit.unwrap_or(usize::MAX)).enumerate() {
            let title = placeholder_text(&map, &sa.title_placeholder).unwrap_or_default();
            let body = placeholder_text(&map, &sa.body_placeholder).unwrap_or_default();
            let head = title.trim();
            if numbers {
                if head.is_empty() {
                    println!("## {} 第 {} 页", i + 1, i + 1);
                } else {
                    println!("## {}. {head}", i + 1);
                }
            } else if head.is_empty() {
                println!("## 第 {} 页", i + 1);
            } else {
                println!("## {head}");
            }
            println!();
            let b = body.trim();
            if !b.is_empty() {
                println!("{b}");
                println!();
            }
            if notes {
                if let Some(n) = write::note_text(&map, sa) {
                    let n = n.trim();
                    if !n.is_empty() {
                        println!("> 备注：{n}");
                        println!();
                    }
                }
            }
        }
        return Ok(());
    }
    println!("共 {} 页\n", slides.len());
    for (i, sa) in slides.iter().take(limit.unwrap_or(usize::MAX)).enumerate() {
        let title = placeholder_text(&map, &sa.title_placeholder);
        let body = placeholder_text(&map, &sa.body_placeholder);
        // 2026-12-07 改进：有页名时一并显示（`kn slide name=…` 设置的）
        match sa.name.as_deref().map(|n| n.trim()).filter(|n| !n.is_empty()) {
            Some(n) => println!("--- 第 {} 页 · {n} ---", i + 1),
            None => println!("--- 第 {} 页 ---", i + 1),
        }
        if let Some(t) = title.as_ref() {
            let head: String = t.trim().chars().take(80).collect();
            println!("  标题: {head}");
        }
        if let Some(b) = body.as_ref() {
            let lines: Vec<&str> = b.split('\n').filter(|s| !s.trim().is_empty()).collect();
            for line in lines.iter().take(3) {
                let head: String = line.chars().take(80).collect();
                println!("  正文: {head}");
            }
            if lines.len() > 3 {
                println!("        …（共 {} 行）", lines.len());
            }
        }
        match write::note_text(&map, sa) {
            Some(n) if !n.trim().is_empty() => println!("  备注: 有（{} 字）\n", n.chars().count()),
            _ => println!("  备注: 无\n"),
        }
    }
    println!("统计：{} 页", slides.len());
    Ok(())
}


/// 全局文字替换：遍历所有 TSWP.StorageArchive，把 text 里的 old 换成 new。
pub fn replace_text(src: &str, dst: &str, old: &str, new: &str, dry_run: bool) -> Result<usize, Box<dyn std::error::Error>> {
    replace_text_impl(src, dst, old, new, false, dry_run)
}

pub fn replace_text_regex(src: &str, dst: &str, pattern: &str, new: &str, dry_run: bool) -> Result<usize, Box<dyn std::error::Error>> {
    replace_text_impl(src, dst, pattern, new, true, dry_run)
}

fn replace_text_impl(src: &str, dst: &str, old: &str, new: &str, use_regex: bool, dry_run: bool) -> Result<usize, Box<dyn std::error::Error>> {
    use prost::Message;
    let re = if use_regex {
        Some(regex::Regex::new(old).map_err(|e| format!("正则无效：{e}"))?)
    } else { None };
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let mut hits = 0usize;
    let mut targets: Vec<(usize, usize, usize)> = Vec::new();
    for (id, (t, _b)) in &map {
        if crate::schema::type_name(*t) != Some("TSWP.StorageArchive") { continue }
        if let Some((di, si, oi)) = write::find_object(&docs, *id, "") {
            targets.push((di, si, oi));
        }
    }
    for (di, si, oi) in targets {
        let bytes = docs[di].segs[si].objs[oi].clone();
        let Ok(mut st) = <tswp::StorageArchive as Message>::decode(bytes.as_slice()) else { continue };
        let mut changed = false;
        for s in st.text.iter_mut() {
            match &re {
                Some(r) => {
                    if r.is_match(s) {
                        *s = r.replace_all(s, new).to_string();
                        changed = true;
                        hits += 1;
                    }
                }
                None => {
                    if s.contains(old) {
                        *s = s.replace(old, new);
                        changed = true;
                        hits += 1;
                    }
                }
            }
        }
        if changed {
            docs[di].segs[si].objs[oi] = st.encode_to_vec();
        }
    }
    if hits > 0 && !dry_run {
        write::save_docs(src, dst, &docs)?;
    }
    Ok(hits)
}
