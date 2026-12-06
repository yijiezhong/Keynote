//! 对象索引与寻址：把 `.key` 里的 drawable 变成稳定的 `<ref>`。
//!
//! ref 语法（供 `props` / `get` / `set` 使用）：
//!
//! ```text
//! doc
//! slide:N                    第 N 页（1 基）
//! slide:N/title              标题占位符
//! slide:N/body              正文占位符
//! slide:N/shape:P            形状/文本框，P 是 0 基路径（组内用 2/1）
//! slide:N/image:P
//! slide:N/group:P
//! table:IDENT  chart:IDENT  image:IDENT  movie:IDENT
//! ```
use std::collections::HashMap;

use prost::Message;

use crate::{kn, schema, tsd, tswp, write};

/// 一个可寻址对象。
#[derive(Debug, Clone)]
pub struct ObjRef {
    pub ident: u64,
    pub kind: &'static str,
    /// 1 基页码；0 表示文档级（doc / table / chart 直寻址）。
    pub page: usize,
    /// 组内 0 基路径；顶层为空。
    pub path: Vec<usize>,
    /// 可读摘要（文本前若干字）。
    pub label: String,
}

impl ObjRef {
    /// 稳定 ref 字符串。
    pub fn as_ref(&self) -> String {
        if self.page == 0 {
            return format!("{}:{}", self.kind, self.ident);
        }
        if self.kind == "placeholder" && self.path.is_empty() && !self.label.is_empty() {
            return format!("slide:{}/{}", self.page, self.label);
        }
        if self.path.is_empty() {
            format!("slide:{}/{}", self.page, self.kind)
        } else {
            let p: Vec<String> = self.path.iter().map(|i| i.to_string()).collect();
            format!("slide:{}/{}/{}", self.page, self.kind, p.join("/"))
        }
    }
}

/// protobuf 类型名 → 用户可见对象类别。
pub fn kind_of(type_name: &str) -> Option<&'static str> {
    Some(match type_name {
        "TSWP.ShapeInfoArchive" => "shape",
        "TSD.ShapeArchive" => "shape",
        "TSD.ConnectionLineArchive" => "shape",
        "TSD.ImageArchive" => "image",
        "TSD.MovieArchive" => "movie",
        "TSD.GroupArchive" => "group",
        "TST.TableInfoArchive" | "TST.WPTableInfoArchive" | "TST.TableModelArchive" => "table",
        "TSCH.ChartDrawableArchive" => "chart",
        "KN.PlaceholderArchive" => "placeholder",
        "KN.NoteArchive" => "note",
        _ => return None,
    })
}

#[allow(dead_code)]
fn short(s: &str, n: usize) -> String {
    let t: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        format!("{t}…")
    } else {
        t
    }
}

/// 取形状/文本框里的纯文本摘要。
fn text_label(map: &HashMap<u64, (u64, Vec<u8>)>, ident: u64) -> String {
    let Some((t, b)) = map.get(&ident) else { return String::new() };
    if schema::type_name(*t) != Some("TSWP.ShapeInfoArchive") {
        return String::new();
    }
    let Ok(si) = <tswp::ShapeInfoArchive as Message>::decode(b.as_slice()) else { return String::new() };
    // deprecated_storage 是旧版 Keynote 的字段，仍需回退读取（2026-12-08）
    #[allow(deprecated)]
    let Some(st) = si.owned_storage.as_ref().or(si.deprecated_storage.as_ref()) else { return String::new() };
    let Some((_, sb)) = map.get(&st.identifier) else { return String::new() };
    let Ok(storage) = <tswp::StorageArchive as Message>::decode(sb.as_slice()) else { return String::new() };
    short(&storage.text.join(""), 24)
}

fn walk_drawable(
    map: &HashMap<u64, (u64, Vec<u8>)>,
    ident: u64,
    page: usize,
    path: Vec<usize>,
    out: &mut Vec<ObjRef>,
    seen: &mut std::collections::HashSet<u64>,
) {
    if !seen.insert(ident) {
        return;
    }
    let Some((t, b)) = map.get(&ident) else { return };
    let Some(name) = schema::type_name(*t) else { return };
    let Some(kind) = kind_of(name) else { return };
    let label = if kind == "shape" { text_label(map, ident) } else { String::new() };
    out.push(ObjRef { ident, kind, page, path: path.clone(), label });

    // 组：递归 children，路径追加序号。
    if name == "TSD.GroupArchive" {
        if let Ok(g) = <tsd::GroupArchive as Message>::decode(b.as_slice()) {
            for (i, c) in g.children.iter().enumerate() {
                let mut p = path.clone();
                p.push(i);
                walk_drawable(map, c.identifier, page, p, out, seen);
            }
        }
    }
}

/// 建立整份文档的对象索引（按页、按绘制顺序）。
pub fn index(map: &HashMap<u64, (u64, Vec<u8>)>) -> Vec<ObjRef> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (pi, node_id) in write::slide_node_ids(map).iter().enumerate() {
        let page = pi + 1;
        let Some((_, nb)) = map.get(node_id) else { continue };
        let Ok(node) = <kn::SlideNodeArchive as Message>::decode(nb.as_slice()) else { continue };
        let Some(slide_ref) = &node.slide else { continue };
        let Some((_, sb)) = map.get(&slide_ref.identifier) else { continue };
        let Ok(slide) = <kn::SlideArchive as Message>::decode(sb.as_slice()) else { continue };

        // 占位符：标题 / 正文
        if let Some(r) = &slide.title_placeholder {
            if let Some((t, _)) = map.get(&r.identifier) {
                if schema::type_name(*t) == Some("KN.PlaceholderArchive") {
                    out.push(ObjRef {
                        ident: r.identifier,
                        kind: "placeholder",
                        page,
                        path: vec![],
                        label: "title".into(),
                    });
                    seen.insert(r.identifier);
                }
            }
        }
        if let Some(r) = &slide.body_placeholder {
            if let Some((t, _)) = map.get(&r.identifier) {
                if schema::type_name(*t) == Some("KN.PlaceholderArchive") {
                    out.push(ObjRef {
                        ident: r.identifier,
                        kind: "placeholder",
                        page,
                        path: vec![],
                        label: "body".into(),
                    });
                    seen.insert(r.identifier);
                }
            }
        }

        for (i, r) in slide.owned_drawables.iter().enumerate() {
            walk_drawable(map, r.identifier, page, vec![i], &mut out, &mut seen);
        }
    }
    out
}

/// 解析 ref 字符串到 ident。
pub fn resolve(map: &HashMap<u64, (u64, Vec<u8>)>, spec: &str) -> Result<ObjRef, String> {
    if let Some(name) = spec.strip_prefix("master:") {
        return resolve_master(map, name);
    }
    if spec == "doc" {
        for (id, (t, _)) in map {
            if schema::type_name(*t) == Some("KN.DocumentArchive") {
                return Ok(ObjRef { ident: *id, kind: "doc", page: 0, path: vec![], label: String::new() });
            }
        }
        return Err("找不到文档对象".into());
    }
    // 直接 ident 形式：kind:ident（slide: 留给页码语义）
    if !spec.starts_with("slide:") {
    if let Some((kind, rest)) = spec.split_once(':') {
        if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
            let ident: u64 = rest.parse().map_err(|_| format!("ident 非法：{rest}"))?;
            let (t, _) = map.get(&ident).ok_or_else(|| format!("对象不存在：{spec}"))?;
            let name = schema::type_name(*t).ok_or("未知类型")?;
            let k = kind_of(name).unwrap_or("object");
            let _ = kind;
            return Ok(ObjRef { ident, kind: k, page: 0, path: vec![], label: String::new() });
        }
    }
    }
    // slide:N[/kind[/path]]
    let parts: Vec<&str> = spec.split('/').collect();
    if parts.is_empty() || !parts[0].starts_with("slide:") {
        return Err(format!("无法解析 ref：{spec}（示例 slide:3/shape:0）"));
    }
    let page: usize = parts[0][6..].parse().map_err(|_| "页码非法")?;
    let all = index(map);
    if page == 0 {
        return Err("页码从 1 开始".into());
    }
    if parts.len() == 1 {
        // 整页：用 SlideNode 的 slide 对象
        let node_ids = write::slide_node_ids(map);
        let node_id = *node_ids.get(page - 1).ok_or_else(|| format!("页码越界：{page}（共 {} 页）", node_ids.len()))?;
        let (t, _) = map.get(&node_id).ok_or("页节点不存在")?;
        let _ = t;
        // slide 对象本身
        if let Some((_, nb)) = map.get(&node_id) {
            if let Ok(node) = <kn::SlideNodeArchive as Message>::decode(nb.as_slice()) {
                if let Some(sr) = node.slide {
                    return Ok(ObjRef { ident: sr.identifier, kind: "slide", page, path: vec![], label: String::new() });
                }
            }
        }
        return Err("该页没有 SlideArchive".into());
    }
    if parts.len() == 2 && (parts[1] == "title" || parts[1] == "body") {
        let hit = all.iter().find(|o| o.page == page && o.kind == "placeholder" && o.label == parts[1]);
        return hit.cloned().ok_or_else(|| format!("第 {page} 页没有 {} 占位符", parts[1]));
    }
    // slide:N/kind/path
    let kind = parts[1];
    let want: Vec<usize> = if parts.len() > 2 {
        parts[2..].iter().map(|s| s.parse::<usize>().map_err(|_| "路径段不是数字".to_string())).collect::<Result<_, String>>()?
    } else {
        // 不带路径：取该页该类型第一个顶层对象
        vec![]
    };
    let cands: Vec<&ObjRef> = all.iter().filter(|o| o.page == page && o.kind == kind).collect();
    if cands.is_empty() {
        return Err(format!("第 {page} 页没有 {kind} 对象"));
    }
    if want.is_empty() {
        return Ok(cands[0].clone());
    }
    // path 语义：顶层对象序号 + 组内序号
    if let Some(o) = cands.iter().find(|o| o.path == want) {
        return Ok((*o).clone());
    }
    // 兼容「只给顶层序号」：取 path 前缀匹配的第一个
    if let Some(o) = cands.iter().find(|o| o.path.len() >= want.len() && o.path[..want.len()] == want[..]) {
        return Ok((*o).clone());
    }
    Err(format!("第 {page} 页 {kind} 路径不存在：{}", want.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("/")))
}

/// `kn refs`：列出对象索引。
pub fn list(path: &str, kind_filter: Option<&str>, page_filter: Option<usize>, json: bool, limit: Option<usize>) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let mut objs = index(&map);

    // 兜底：影片/音频（TSD.MovieArchive）等对象不一定挂在 slide 的 owned_drawables 上，
    // 索引里看不到。按类型名扫全量对象，补出 `object:<ident>` 形式的 ref，
    // 否则 `kn media` 永远没有可用对象（2026-12-04）。
    if let Some(k) = kind_filter {
        let listed: std::collections::HashSet<u64> = objs.iter().map(|o| o.ident).collect();
        let mut extra: Vec<ObjRef> = Vec::new();
        for (id, (t, _)) in &map {
            if listed.contains(id) {
                continue;
            }
            if let Some(name) = schema::type_name(*t) {
                if let Some(kk) = kind_of(name) {
                    if kk == k {
                        extra.push(ObjRef { ident: *id, kind: kk, page: 0, path: vec![], label: String::new() });
                    }
                }
            }
        }
        extra.sort_by_key(|o| o.ident);
        objs.extend(extra);
    }

    // page=0 的是兜底对象，ref 用 `object:<ident>`（resolve 支持这个形式）
    let ref_of = |o: &ObjRef| {
        if o.page == 0 {
            format!("object:{}", o.ident)
        } else {
            o.as_ref()
        }
    };

    if json {
        let cap_json = limit.unwrap_or(usize::MAX);
        let rows: Vec<serde_json::Value> = objs
            .iter()
            .filter(|o| kind_filter.map(|k| o.kind == k).unwrap_or(true))
            .filter(|o| page_filter.map(|p| o.page == p).unwrap_or(true))
            .take(cap_json)
            .map(|o| serde_json::json!({
                "ref": ref_of(o),
                "ident": o.ident,
                "kind": o.kind,
                "page": o.page,
                "label": o.label,
            }))
            .collect();
        println!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let mut shown = 0usize;
    let cap = limit.unwrap_or(usize::MAX);
    for o in &objs {
        if shown >= cap { break }
        if let Some(k) = kind_filter {
            if o.kind != k { continue }
        }
        if let Some(p) = page_filter {
            if o.page != p { continue }
        }
        let label = if o.label.is_empty() { String::new() } else { format!("  {}", o.label) };
        println!("{:<24} ident={:<10} {:<10}{label}", ref_of(o), o.ident, o.kind);
        shown += 1;
    }
    if shown == 0 {
        println!("没有匹配的对象");
    } else if limit.is_some_and(|l| shown >= l) {
        println!("共 {shown} 个对象（已按 --limit 截断）");
    } else {
        println!("共 {shown} 个对象");
    }
    Ok(())
}

/// 解析 `master:名字` 或 `master:序号`（1 基）到模板 SlideArchive。
pub fn resolve_master(
    map: &HashMap<u64, (u64, Vec<u8>)>,
    name: &str,
) -> Result<ObjRef, String> {
    let slides = master_slides(map);
    if slides.is_empty() {
        return Err("文档没有母版/版式".into());
    }
    if let Ok(n) = name.parse::<usize>() {
        let s = slides.get(n.saturating_sub(1)).ok_or_else(|| format!("母版序号越界：1..{}", slides.len()))?;
        return Ok(s.clone());
    }
    slides
        .into_iter()
        .find(|s| s.label == name)
        .ok_or_else(|| format!("找不到版式：{name}"))
}

/// 列出主题里的模板页（母版/版式）。
pub fn master_slides(map: &HashMap<u64, (u64, Vec<u8>)>) -> Vec<ObjRef> {
    let mut out = Vec::new();
    let Some((theme_id, theme_bytes)) = map
        .iter()
        .find(|(_, (t, _))| schema::type_name(*t) == Some("KN.ThemeArchive"))
    else {
        return out;
    };
    let _ = theme_id;
    let Ok(theme) = <kn::ThemeArchive as Message>::decode(theme_bytes.1.as_slice()) else { return out };
    for (i, r) in theme.templates.iter().enumerate() {
        let Some((t, b)) = map.get(&r.identifier) else { continue };
        let _ = t;
        let Ok(node) = <kn::SlideNodeArchive as Message>::decode(b.as_slice()) else { continue };
        let Some(sr) = node.slide else { continue };
        let Some((_, sb)) = map.get(&sr.identifier) else { continue };
        let name = <kn::SlideArchive as Message>::decode(sb.as_slice())
            .ok()
            .and_then(|sa| sa.name.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("版式{}", i + 1));
        out.push(ObjRef { ident: sr.identifier, kind: "master", page: 0, path: vec![], label: name });
    }
    out
}

pub fn list_masters(path: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let list = master_slides(&map);
    if json {
        let arr: Vec<_> = list.iter().enumerate().map(|(i, m)| serde_json::json!({
            "index": i + 1, "label": m.label, "ident": m.ident
        })).collect();
        println!("{}", serde_json::json!({"layouts": arr, "count": list.len()}));
        return Ok(());
    }
    for (i, m) in list.iter().enumerate() {
        println!("{:<3} master:{:<28} ident={}", i + 1, m.label, m.ident);
    }
    println!("共 {} 个版式", list.len());
    Ok(())
}


/// 设置/清除对象的无障碍描述（`TSD.DrawableArchive.accessibility_description`）。
/// 路径因类型层级不同：多数是 `super.super`，部分类型直接挂 `super`，所以两条都试。
pub fn set_alt_text(src: &str, dst: &str, ref_str: &str, text: &str) -> Result<(), String> {
    use prost::Message;
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let r = resolve(&map, ref_str)?;
    let (t, _) = map.get(&r.ident).ok_or(format!("找不到对象 {}", r.ident))?;
    let type_name = crate::schema::type_name(*t).ok_or("未知对象类型")?.to_string();
    let (di, si, oi) = write::find_object(&docs, r.ident, "").ok_or("找不到对象字节")?;
    let mut m = crate::reflect::decode_bytes(&type_name, docs[di].segs[si].objs[oi].as_slice())?;
    let mut done = false;
    for path in ["super.super.accessibility_description", "super.accessibility_description", "accessibility_description"] {
        if crate::reflect::set_path(&mut m, path, text).is_ok() { done = true; break }
    }
    if !done { return Err(format!("该类型（{type_name}）没有无障碍描述字段")) }
    let mut docs2 = write::load_docs(src)?;
    let (di2, si2, oi2) = write::find_object(&docs2, r.ident, "").ok_or("找不到对象字节")?;
    docs2[di2].segs[si2].objs[oi2] = m.encode_to_vec();
    write::save_docs(src, dst, &docs2)?;
    println!("对象 {}（{type_name}）：无障碍描述已设置", r.ident);
    Ok(())
}


/// 锁定/解锁对象（`TSD.DrawableArchive.locked`）。
pub fn set_locked(src: &str, dst: &str, ref_str: &str, locked: bool) -> Result<(), String> {
    use prost::Message;
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let r = resolve(&map, ref_str)?;
    let (t, _) = map.get(&r.ident).ok_or(format!("找不到对象 {}", r.ident))?;
    let type_name = crate::schema::type_name(*t).ok_or("未知对象类型")?.to_string();
    let (di, si, oi) = write::find_object(&docs, r.ident, "").ok_or("找不到对象字节")?;
    let mut m = crate::reflect::decode_bytes(&type_name, docs[di].segs[si].objs[oi].as_slice())?;
    let val = if locked { "true" } else { "false" };
    let mut done = false;
    for path in ["super.super.locked", "super.locked", "locked"] {
        if crate::reflect::set_path(&mut m, path, val).is_ok() { done = true; break }
    }
    if !done { return Err(format!("该类型（{type_name}）没有 locked 字段")) }
    let mut docs2 = write::load_docs(src)?;
    let (di2, si2, oi2) = write::find_object(&docs2, r.ident, "").ok_or("找不到对象字节")?;
    docs2[di2].segs[si2].objs[oi2] = m.encode_to_vec();
    write::save_docs(src, dst, &docs2)?;
    println!("对象 {}（{type_name}）：{}", r.ident, if locked { "已锁定" } else { "已解锁" });
    Ok(())
}


/// 设置图片的版权署名（`TSD.ImageArchive.attribution`，5 个字符串字段）。
pub fn set_attribution(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    use prost::Message;
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let r = resolve(&map, ref_str)?;
    let (t, _) = map.get(&r.ident).ok_or(format!("找不到对象 {}", r.ident))?;
    let type_name = crate::schema::type_name(*t).ok_or("未知对象类型")?.to_string();
    if type_name != "TSD.ImageArchive" { return Err(format!("该对象是 {type_name}，版权署名只对图片有效")) }
    let (di, si, oi) = write::find_object(&docs, r.ident, "").ok_or("找不到对象字节")?;
    let mut m = crate::reflect::decode_bytes(&type_name, docs[di].segs[si].objs[oi].as_slice())?;
    let mut applied: Vec<String> = Vec::new();
    for p in pairs {
        let (k, v) = p.split_once('=').ok_or_else(|| format!("参数应为 key=value：{p}"))?;
        let path = match k.trim() {
            "title" => "attribution.title",
            "description" => "attribution.description_text",
            "url" => "attribution.external_url",
            "author" => "attribution.author_name",
            "author-url" => "attribution.author_url",
            other => return Err(format!("未知属性：{other}（支持 title/description/url/author/author-url）")),
        };
        crate::reflect::set_path(&mut m, path, v)?;
        applied.push(format!("{k}={v}"));
    }
    if applied.is_empty() { return Err("没有可设置的属性".into()) }
    let mut docs2 = write::load_docs(src)?;
    let (di2, si2, oi2) = write::find_object(&docs2, r.ident, "").ok_or("找不到对象字节")?;
    docs2[di2].segs[si2].objs[oi2] = m.encode_to_vec();
    write::save_docs(src, dst, &docs2)?;
    println!("图片 {}：版权署名已设置（{}）", r.ident, applied.join(" "));
    Ok(())
}
