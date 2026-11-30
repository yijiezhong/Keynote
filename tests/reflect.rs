//! 反射内核回归测试（不依赖 CLI 参数解析）。
//!
//! 覆盖：
//! 1. descriptor 可加载、字段可枚举、枚举值可读
//! 2. DynamicMessage 改写字段后未知字段保留（Keynote 新字段不被抹掉）
//! 3. 真实 deck 的 KN./TSD. 对象可被反射解码
mod common;

use kn::reflect;
use prost::Message;
use prost_reflect::{DynamicMessage, Value};

#[test]
fn descriptor_has_all_packages() {
    let pool = reflect::pool();
    let mut pkgs = std::collections::BTreeSet::new();
    let mut messages = 0usize;
    let mut fields = 0usize;
    for m in pool.all_messages() {
        if m.is_map_entry() {
            continue;
        }
        messages += 1;
        fields += m.fields().count();
        pkgs.insert(m.full_name().split('.').next().unwrap_or("?").to_string());
    }
    assert!(messages > 900, "message 数量异常：{messages}");
    assert!(fields > 5000, "字段数量异常：{fields}");
    for pkg in ["KN", "TSD", "TSWP", "TSCH", "TST", "TSP", "TSS"] {
        assert!(pkgs.contains(pkg), "缺 package {pkg}");
    }
    println!("{messages} messages / {fields} fields / {} packages", pkgs.len());
}

#[test]
fn core_messages_expose_fields() {
    let pool = reflect::pool();
    let expect = [
        ("KN.SlideArchive", 30),
        ("TSD.ShapeArchive", 5),
        ("TSWP.CharacterStylePropertiesArchive", 40),
        ("TSCH.ChartArchive", 20),
        ("TST.TableModelArchive", 20),
    ];
    for (name, min) in expect {
        let md = pool.get_message_by_name(name).unwrap_or_else(|| panic!("缺 {name}"));
        assert!(md.fields().count() >= min, "{name} 字段数不足");
    }
}

#[test]
fn enum_values_are_readable() {
    let pool = reflect::pool();
    let md = pool.get_message_by_name("TSWP.CharacterStylePropertiesArchive").unwrap();
    let f = md.get_field_by_name("underline").expect("underline 字段");
    let prost_reflect::Kind::Enum(e) = f.kind() else { panic!("underline 应为枚举") };
    let names: Vec<String> = e.values().map(|v| v.name().to_string()).collect();
    assert!(names.iter().any(|n| n == "kSingleUnderline"), "缺 kSingleUnderline：{names:?}");
}

#[test]
fn unknown_fields_survive_roundtrip() {
    let pool = reflect::pool();
    let md = pool.get_message_by_name("TSP.Reference").unwrap();
    // 未知字段 9999（wire type 0）。
    let mut raw = Vec::new();
    let mut v = 9999u64 << 3;
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            raw.push(b);
            break;
        }
        raw.push(b | 0x80);
    }
    raw.push(7);

    let mut msg = DynamicMessage::decode(md.clone(), raw.as_slice()).unwrap();
    assert_eq!(msg.unknown_fields().count(), 1);
    msg.set_field_by_name("identifier", Value::U64(42));
    let back = DynamicMessage::decode(md, msg.encode_to_vec().as_slice()).unwrap();
    assert_eq!(back.get_field_by_name("identifier").and_then(|v| v.as_u64()), Some(42));
    assert_eq!(back.unknown_fields().count(), 1, "未知字段必须保留");
}

#[test]
fn real_deck_objects_decode() {
    let Some(deck) = common::sample_deck() else {
        eprintln!("没有样例 deck，跳过");
        return;
    };
    let pool = reflect::pool();
    let docs = kn::write::load_docs(deck.to_str().unwrap()).unwrap();
    let map = kn::write::ident_map(&docs);
    let (mut decoded, mut slides) = (0usize, 0usize);
    for (t, b) in map.values() {
        let Some(name) = kn::schema::type_name(*t) else { continue };
        if !(name.starts_with("KN.") || name.starts_with("TSD.")) {
            continue;
        }
        let Some(md) = pool.get_message_by_name(name) else { continue };
        if DynamicMessage::decode(md, b.as_slice()).is_ok() {
            decoded += 1;
            if name == "KN.SlideArchive" {
                slides += 1;
            }
        }
    }
    assert!(decoded > 20, "解码对象太少：{decoded}");
    assert!(slides > 0, "应至少有一页 SlideArchive");
    println!("{decoded} objects / {slides} slides");
}

#[test]
fn set_path_handles_color_and_enum() {
    use kn::reflect::pool;
    let pool = pool();
    // 颜色简写：#FF8000 → TSP.Color(r=1, g≈0.5, b=0)
    let shadow_md = pool.get_message_by_name("TSD.ShadowArchive").unwrap();
    let mut shadow = DynamicMessage::new(shadow_md);
    kn::reflect::set_path(&mut shadow, "color", "#FF8000").unwrap();
    let c = kn::reflect::get_path(&shadow, "color").unwrap();
    assert!((c["r"].as_f64().unwrap() - 1.0).abs() < 1e-6);
    assert!((c["g"].as_f64().unwrap() - 0.502).abs() < 0.01);
    assert!(c["b"].as_f64().unwrap() < 1e-6);

    // 枚举名写入
    let cp_md = pool.get_message_by_name("TSWP.CharacterStylePropertiesArchive").unwrap();
    let mut cp = DynamicMessage::new(cp_md);
    kn::reflect::set_path(&mut cp, "underline", "kDoubleUnderline").unwrap();
    let got = kn::reflect::get_path(&cp, "underline").unwrap();
    assert_eq!(got.as_str().unwrap(), "kDoubleUnderline");
}

#[test]
fn set_path_creates_nested_message() {
    use kn::reflect::pool;
    let pool = pool();
    let md = pool.get_message_by_name("TSD.ShadowArchive").unwrap();
    let mut msg = DynamicMessage::new(md);
    kn::reflect::set_path(&mut msg, "color.r", "1").unwrap();
    kn::reflect::set_path(&mut msg, "color.g", "0.25").unwrap();
    let v = kn::reflect::get_path(&mut msg, "color.g").unwrap();
    assert_eq!(v.as_f64().unwrap(), 0.25);
}
