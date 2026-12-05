//! 反射内核：把编译期嵌入的 FileDescriptorSet 变成可查询的 schema。
//!
//! 这是 kn 4.0「任意属性可读写」的地基：后续 `props` / `get` / `set` 都从这里
//! 取字段定义（字段号、类型、基数、枚举取值），再对 DynamicMessage 操作。
use prost_reflect::{DescriptorPool, FieldDescriptor, Kind};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// 编译期嵌入的 descriptor 池（build.rs 生成）。
pub fn pool() -> &'static DescriptorPool {
    static POOL: OnceLock<DescriptorPool> = OnceLock::new();
    POOL.get_or_init(|| {
        DescriptorPool::decode(
            include_bytes!(concat!(env!("OUT_DIR"), "/kn_descriptor.bin")).as_ref(),
        )
        .expect("嵌入的 descriptor 无法解析")
    })
}

fn kind_name(kind: &Kind) -> String {
    match kind {
        Kind::Double => "double".into(),
        Kind::Float => "float".into(),
        Kind::Int32 => "int32".into(),
        Kind::Int64 => "int64".into(),
        Kind::Uint32 => "uint32".into(),
        Kind::Uint64 => "uint64".into(),
        Kind::Sint32 => "sint32".into(),
        Kind::Sint64 => "sint64".into(),
        Kind::Fixed32 => "fixed32".into(),
        Kind::Fixed64 => "fixed64".into(),
        Kind::Sfixed32 => "sfixed32".into(),
        Kind::Sfixed64 => "sfixed64".into(),
        Kind::Bool => "bool".into(),
        Kind::String => "string".into(),
        Kind::Bytes => "bytes".into(),
        Kind::Message(m) => m.full_name().to_string(),
        Kind::Enum(e) => e.full_name().to_string(),
    }
}

fn field_line(f: &FieldDescriptor) -> String {
    let mut ty = kind_name(&f.kind());
    if f.is_list() {
        ty = format!("[]{ty}");
    }
    let card = match f.cardinality() {
        prost_reflect::Cardinality::Required => "required",
        prost_reflect::Cardinality::Optional => "optional",
        prost_reflect::Cardinality::Repeated => "repeated",
    };
    format!("{:>5}  {:<44} {:<44} {card}", f.number(), f.name(), ty)
}

/// `kn schema [filter] [--json]`
///
/// - 无参数：按 package 汇总 message / 字段数量
/// - `TSD`：列出该 package 的 message
/// - `TSD.ShapeArchive`：列出该 message 的全部字段（枚举附取值）
pub fn schema(filter: Option<&str>, json: bool) -> Result<(), String> {
    let pool = pool();
    match filter {
        None => {
            let mut by_pkg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for m in pool.all_messages() {
                if m.is_map_entry() {
                    continue;
                }
                let pkg = m.full_name().split('.').next().unwrap_or("?").to_string();
                let e = by_pkg.entry(pkg).or_default();
                e.0 += 1;
                e.1 += m.fields().count();
            }
            if json {
                let body: Vec<String> = by_pkg
                    .iter()
                    .map(|(k, (m, f))| format!("{{\"package\":\"{k}\",\"messages\":{m},\"fields\":{f}}}"))
                    .collect();
                println!("[{}]", body.join(","));
                return Ok(());
            }
            println!("descriptor：{} 个 package（用 `kn schema <Package>` 看类型，`kn schema <Package.Message>` 看字段）", by_pkg.len());
            println!("{:>10} {:>10}  package", "messages", "fields");
            for (pkg, (m, f)) in &by_pkg {
                println!("{m:>10} {f:>10}  {pkg}");
            }
            Ok(())
        }
        Some(sel) => {
            // 先当完整类型名找；找不到再当 package 前缀。
            if let Some(md) = pool.get_message_by_name(sel) {
                if json {
                    let fields: Vec<String> = md
                        .fields()
                        .map(|f| {
                            let mut ty = kind_name(&f.kind());
                            if f.is_list() {
                                ty = format!("[]{ty}");
                            }
                            let enums: Vec<String> = match f.kind() {
                                Kind::Enum(e) => e
                                    .values()
                                    .map(|v| format!("{}={}", v.name(), v.number()))
                                    .collect(),
                                _ => vec![],
                            };
                            format!(
                                "{{\"number\":{},\"name\":\"{}\",\"type\":\"{}\",\"repeated\":{},\"enum_values\":[{}]}}",
                                f.number(),
                                f.name(),
                                ty,
                                f.is_list(),
                                enums.iter().map(|e| format!("\"{e}\"")).collect::<Vec<_>>().join(",")
                            )
                        })
                        .collect();
                    println!(
                        "{{\"message\":\"{}\",\"fields\":[{}]}}",
                        md.full_name(),
                        fields.join(",")
                    );
                    return Ok(());
                }
                println!("{}  {} fields", md.full_name(), md.fields().count());
                for f in md.fields() {
                    println!("{}", field_line(&f));
                    if let Kind::Enum(e) = f.kind() {
                        let vals: Vec<String> =
                            e.values().map(|v| format!("{}={}", v.name(), v.number())).collect();
                        if !vals.is_empty() {
                            println!("       └─ {}", vals.join("  "));
                        }
                    }
                }
                return Ok(());
            }
            // package 前缀
            let names: Vec<String> = pool
                .all_messages()
                .filter(|m| !m.is_map_entry())
                .filter(|m| {
                    m.full_name() == sel || m.full_name().starts_with(&format!("{sel}."))
                })
                .map(|m| m.full_name().to_string())
                .collect();
            if names.is_empty() {
                return Err(format!(
                    "找不到类型或 package：{sel}\n用 `kn schema` 看有哪些 package"
                ));
            }
            if json {
                println!(
                    "[{}]",
                    names.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(",")
                );
                return Ok(());
            }
            println!("{sel}: {} 个类型", names.len());
            for n in names {
                println!("  {n}");
            }
            Ok(())
        }
    }
}

// ── 值转换与路径读写 ─────────────────────────────────────────────

use prost_reflect::{DynamicMessage, MapKey, ReflectMessage, Value};
use serde_json::{json, Map as JsonMap, Value as Json};

/// 按 ident 解码对象；返回 (类型名, DynamicMessage)。
pub fn decode_ident(
    map: &std::collections::HashMap<u64, (u64, Vec<u8>)>,
    ident: u64,
) -> Result<(String, DynamicMessage), String> {
    let (t, b) = map.get(&ident).ok_or_else(|| format!("对象不存在：{ident}"))?;
    let name = crate::schema::type_name(*t)
        .ok_or_else(|| format!("未知类型 id：{t}"))?
        .to_string();
    let md = pool()
        .get_message_by_name(&name)
        .ok_or_else(|| format!("descriptor 里没有 {name}"))?;
    let msg = DynamicMessage::decode(md, b.as_slice())
        .map_err(|e| format!("{name} 解码失败：{e}"))?;
    Ok((name, msg))
}

#[allow(dead_code)]
fn enum_name(v: &Value) -> Option<String> {
    match v {
        Value::EnumNumber(n) => Some(n.to_string()),
        _ => None,
    }
}

/// 按类型名解码原始字节。
pub fn decode_bytes(type_name: &str, bytes: &[u8]) -> Result<DynamicMessage, String> {
    let md = pool()
        .get_message_by_name(type_name)
        .ok_or_else(|| format!("descriptor 里没有 {type_name}"))?;
    DynamicMessage::decode(md, bytes).map_err(|e| format!("{type_name} 解码失败：{e}"))
}

/// DynamicMessage → JSON。`all=false` 时只输出有 presence 的字段。
pub fn message_to_json(m: &DynamicMessage, all: bool) -> Json {
    let mut out = JsonMap::new();
    let fields: Vec<_> = m.descriptor().fields().collect();
    for f in fields {
        if !all && !m.has_field(&f) {
            continue;
        }
        let v = m.get_field(&f);
        // 枚举尽量输出名字
        let jv = match (&f.kind(), v.as_ref()) {
            (Kind::Enum(e), Value::EnumNumber(n)) => e
                .get_value(*n)
                .map(|d| Json::String(d.name().to_string()))
                .unwrap_or_else(|| Json::Number((*n).into())),
            (_, val) => value_to_json(val),
        };
        out.insert(f.name().to_string(), jv);
    }
    Json::Object(out)
}

fn value_to_json(v: &Value) -> Json {
    match v {
        Value::Bool(b) => Json::Bool(*b),
        Value::I32(n) => json!(n),
        Value::I64(n) => json!(n),
        Value::U32(n) => json!(n),
        Value::U64(n) => json!(n),
        Value::F32(n) => json!(n),
        Value::F64(n) => json!(n),
        Value::String(s) => Json::String(s.clone()),
        Value::Bytes(b) => Json::String(b.iter().map(|x| format!("{x:02x}")).collect()),
        Value::EnumNumber(n) => json!(n),
        Value::Message(m) => message_to_json(m, false),
        Value::List(l) => Json::Array(l.iter().map(value_to_json).collect()),
        Value::Map(m) => {
            let mut o = JsonMap::new();
            for (k, v) in m.iter() {
                let key = match k {
                    MapKey::String(s) => s.clone(),
                    MapKey::Bool(b) => b.to_string(),
                    MapKey::I32(n) => n.to_string(),
                    MapKey::I64(n) => n.to_string(),
                    MapKey::U32(n) => n.to_string(),
                    MapKey::U64(n) => n.to_string(),
                };
                o.insert(key, value_to_json(v));
            }
            Json::Object(o)
        }
    }
}

#[derive(Debug)]
struct Seg {
    field: String,
    index: Option<usize>,
}

fn parse_path(path: &str) -> Result<Vec<Seg>, String> {
    let mut segs = Vec::new();
    for raw in path.split('.') {
        if raw.is_empty() {
            return Err(format!("路径含空段：{path}"));
        }
        let (name, idx) = match raw.split_once('[') {
            Some((n, rest)) => {
                let i: usize = rest.trim_end_matches(']').parse().map_err(|_| format!("下标非法：{raw}"))?;
                (n.to_string(), Some(i))
            }
            None => (raw.to_string(), None),
        };
        if name.is_empty() {
            return Err(format!("字段名为空：{raw}"));
        }
        segs.push(Seg { field: name, index: idx });
    }
    Ok(segs)
}

fn field_of(m: &DynamicMessage, name: &str) -> Option<prost_reflect::FieldDescriptor> {
    m.descriptor()
        .get_field_by_name(name)
        .or_else(|| m.descriptor().get_field_by_json_name(name))
}

/// 读取路径；返回 JSON。
pub fn get_path(m: &DynamicMessage, path: &str) -> Result<Json, String> {
    let segs = parse_path(path)?;
    let mut cur: Option<DynamicMessage> = None;
    let mut value: Option<Json> = None;

    let mut msg = m.clone();
    for (i, seg) in segs.iter().enumerate() {
        let f = field_of(&msg, &seg.field).ok_or_else(|| format!("字段不存在：{}", seg.field))?;
        let last = i + 1 == segs.len();
        if f.is_list() {
            let v = msg.get_field(&f);
            let Value::List(l) = v.as_ref() else { return Err("字段不是列表".into()) };
            if last && seg.index.is_none() {
                return Ok(value_to_json(v.as_ref()));
            }
            let idx = seg.index.ok_or_else(|| format!("{} 是列表，需要下标", seg.field))?;
            let item = l.get(idx).ok_or_else(|| format!("下标越界：{}[{idx}]", seg.field))?.clone();
            if last {
                value = Some(match &f.kind() {
                    Kind::Enum(e) => match &item {
                        Value::EnumNumber(n) => e.get_value(*n).map(|d| Json::String(d.name().into())).unwrap_or(json!(n)),
                        _ => value_to_json(&item),
                    },
                    _ => value_to_json(&item),
                });
                break;
            }
            let Value::Message(m2) = item else { return Err("列表元素不是结构体".into()) };
            msg = m2;
        } else {
            let v = msg.get_field(&f);
            if last {
                value = Some(match (&f.kind(), v.as_ref()) {
                    (Kind::Enum(e), Value::EnumNumber(n)) => e.get_value(*n).map(|d| Json::String(d.name().into())).unwrap_or(json!(n)),
                    (_, val) => value_to_json(val),
                });
                break;
            }
            let Value::Message(m2) = v.as_ref() else {
                return Err(format!("{} 不是结构体，无法继续深入", seg.field));
            };
            msg = m2.clone();
        }
        let _ = cur.take();
    }
    value.ok_or_else(|| "路径为空".to_string())
}

fn parse_scalar(f: &prost_reflect::FieldDescriptor, raw: &str) -> Result<Value, String> {
    let kind = f.kind();
    Ok(match kind {
        Kind::Bool => Value::Bool(match raw {
            "true" | "1" | "yes" => true,
            "false" | "0" | "no" => false,
            _ => return Err(format!("{} 需要 true/false", f.name())),
        }),
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => Value::I32(raw.parse().map_err(|_| format!("{} 需要整数", f.name()))?),
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => Value::I64(raw.parse().map_err(|_| format!("{} 需要整数", f.name()))?),
        Kind::Uint32 | Kind::Fixed32 => Value::U32(raw.parse().map_err(|_| format!("{} 需要非负整数", f.name()))?),
        Kind::Uint64 | Kind::Fixed64 => Value::U64(raw.parse().map_err(|_| format!("{} 需要非负整数", f.name()))?),
        Kind::Float => Value::F32(raw.parse().map_err(|_| format!("{} 需要数字", f.name()))?),
        Kind::Double => Value::F64(raw.parse().map_err(|_| format!("{} 需要数字", f.name()))?),
        Kind::String => Value::String(raw.to_string()),
        Kind::Bytes => {
            let clean: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
            let mut bytes = Vec::new();
            let cs: Vec<char> = clean.chars().collect();
            if !cs.len().is_multiple_of(2) { return Err("bytes 需要偶数位十六进制".into()) }
            for pair in cs.chunks(2) {
                let s: String = pair.iter().collect();
                bytes.push(u8::from_str_radix(&s, 16).map_err(|_| "bytes 需要十六进制".to_string())?);
            }
            Value::Bytes(bytes.into())
        }
        Kind::Enum(e) => {
            let n = match raw.parse::<i32>() {
                Ok(n) => n,
                Err(_) => e
                    .get_value_by_name(raw)
                    .map(|d| d.number())
                    .ok_or_else(|| format!("{} 没有枚举值 {raw}", f.name()))?,
            };
            Value::EnumNumber(n)
        }
        Kind::Message(md) => {
            // 只支持颜色简写：message 名为 TSP.Color 时接受 #RRGGBB / #RRGGBBAA
            if md.full_name() == "TSP.Color" && raw.starts_with('#') {
                let hex = raw.trim_start_matches('#');
                let mut c = DynamicMessage::new(md.clone());
                let pick = |i: usize| -> Result<f32, String> {
                    u8::from_str_radix(&hex[i..i + 2], 16)
                        .map(|v| v as f32 / 255.0)
                        .map_err(|_| "颜色格式应为 #RRGGBB".to_string())
                };
                if hex.len() != 6 && hex.len() != 8 { return Err("颜色格式应为 #RRGGBB 或 #RRGGBBAA".into()) }
                // TSP.Color.model 是 required 枚举：rgb=1。缺了 Keynote 会判定文件损坏。
                if md.get_field_by_name("model").is_some() {
                    c.set_field_by_name("model", Value::EnumNumber(1));
                }
                c.set_field_by_name("r", Value::F32(pick(0)?));
                c.set_field_by_name("g", Value::F32(pick(2)?));
                c.set_field_by_name("b", Value::F32(pick(4)?));
                if hex.len() == 8 {
                    c.set_field_by_name("a", Value::F32(pick(6)?));
                } else if md.get_field_by_name("a").is_some() {
                    c.set_field_by_name("a", Value::F32(1.0));
                }
                // rgbspace 默认 srgb(1)：Keynote 的渲染需要它（shadow.color 缺它会不生效）
                if md.get_field_by_name("rgbspace").is_some() {
                    c.set_field_by_name("rgbspace", Value::EnumNumber(1));
                }
                Value::Message(c)
            } else {
                return Err(format!("{} 是结构体，请下沉到子字段（如 {}.x）", f.name(), f.name()));
            }
        }
    })
}

/// 写入路径。路径不存在时逐级创建结构体。
pub fn set_path(m: &mut DynamicMessage, path: &str, raw: &str) -> Result<(), String> {
    let segs = parse_path(path)?;
    set_inner(m, &segs, raw)
}

fn set_inner(m: &mut DynamicMessage, segs: &[Seg], raw: &str) -> Result<(), String> {
    let seg = &segs[0];
    let f = field_of(m, &seg.field).ok_or_else(|| format!("字段不存在：{}", seg.field))?;
    let last = segs.len() == 1;

    if f.is_list() {
        let idx = seg.index.ok_or_else(|| format!("{} 是列表，需要下标", seg.field))?;
        // 确保列表长度足够
        let len = match m.get_field(&f).as_ref() {
            Value::List(l) => l.len(),
            _ => 0,
        };
        if idx >= len {
            return Err(format!("下标越界：{}[{idx}]（当前 {len} 项）", seg.field));
        }
        if last {
            let v = parse_scalar(&f, raw)?;
            if let Value::List(l) = m.get_field_mut(&f) {
                l[idx] = v;
            }
            return Ok(());
        }
        let Kind::Message(md) = f.kind() else { return Err(format!("{} 不是结构体列表", seg.field)) };
        let mut item = match m.get_field(&f).as_ref() {
            Value::List(l) => match l.get(idx) {
                Some(Value::Message(mm)) => mm.clone(),
                _ => DynamicMessage::new(md.clone()),
            },
            _ => DynamicMessage::new(md.clone()),
        };
        set_inner(&mut item, &segs[1..], raw)?;
        if let Value::List(l) = m.get_field_mut(&f) {
            l[idx] = Value::Message(item);
        }
        return Ok(());
    }

    if last {
        let v = parse_scalar(&f, raw)?;
        m.set_field(&f, v);
        return Ok(());
    }

    let Kind::Message(md) = f.kind() else { return Err(format!("{} 不是结构体，无法继续深入", seg.field)) };
    let mut child = match m.get_field(&f).as_ref() {
        Value::Message(mm) => mm.clone(),
        _ => DynamicMessage::new(md.clone()),
    };
    set_inner(&mut child, &segs[1..], raw)?;
    m.set_field(&f, Value::Message(child));
    Ok(())
}

/// 递归收集 message 中的 TSP.Reference 指向（路径, ident）。
pub fn collect_refs(m: &DynamicMessage, prefix: &str, out: &mut Vec<(String, u64)>) {
    let fields: Vec<_> = m.descriptor().fields().collect();
    for f in fields {
        if !m.has_field(&f) {
            continue;
        }
        let name = if prefix.is_empty() {
            f.name().to_string()
        } else {
            format!("{prefix}.{}", f.name())
        };
        let v = m.get_field(&f);
        match v.as_ref() {
            Value::Message(child) => {
                if child.descriptor().full_name() == "TSP.Reference" {
                    if let Some(id) = child.get_field_by_name("identifier").and_then(|x| x.as_u64()) {
                        if id != 0 {
                            out.push((name, id));
                        }
                    }
                } else {
                    collect_refs(child, &name, out);
                }
            }
            Value::List(l) => {
                for (i, item) in l.iter().enumerate() {
                    if let Value::Message(child) = item {
                        if child.descriptor().full_name() == "TSP.Reference" {
                            if let Some(id) = child.get_field_by_name("identifier").and_then(|x| x.as_u64()) {
                                if id != 0 {
                                    out.push((format!("{name}[{i}]"), id));
                                }
                            }
                        } else {
                            collect_refs(child, &format!("{name}[{i}]"), out);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
