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
