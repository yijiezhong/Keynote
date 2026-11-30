//! 对象索引与寻址测试。
mod common;

use kn::object;

fn load(p: &std::path::Path) -> std::collections::HashMap<u64, (u64, Vec<u8>)> {
    let docs = kn::write::load_docs(p.to_str().unwrap()).unwrap();
    kn::write::ident_map(&docs)
}

#[test]
fn index_and_resolve_roundtrip() {
    let Some(deck) = common::sample_deck_rich() else {
        eprintln!("没有富样例，跳过");
        return;
    };
    let map = load(&deck);
    let objs = object::index(&map);
    assert!(objs.len() > 10, "对象太少：{}", objs.len());
    assert!(objs.iter().any(|o| o.kind == "shape"), "应有形状对象");
    assert!(objs.iter().any(|o| o.kind == "placeholder"), "应有占位符");

    // 每个 ref 都必须能解析回同一个 ident（占位符用语义 ref）。
    for o in objs.iter().filter(|o| o.kind == "shape").take(3) {
        let spec = o.as_ref();
        let got = object::resolve(&map, &spec).unwrap_or_else(|e| panic!("{spec} 解析失败：{e}"));
        assert_eq!(got.ident, o.ident, "{spec} ident 不一致");
    }
}

#[test]
fn slide_ref_points_to_slide_archive() {
    let Some(deck) = common::sample_deck() else { return };
    let map = load(&deck);
    let got = object::resolve(&map, "slide:1").unwrap();
    assert_eq!(got.kind, "slide");
    let (t, _) = map.get(&got.ident).unwrap();
    assert_eq!(kn::schema::type_name(*t), Some("KN.SlideArchive"));
}

#[test]
fn bad_refs_are_rejected() {
    let Some(deck) = common::sample_deck() else { return };
    let map = load(&deck);
    assert!(object::resolve(&map, "slide:9999").is_err());
    assert!(object::resolve(&map, "slide:1/shape/999").is_err());
    assert!(object::resolve(&map, "nonsense").is_err());
}

#[test]
fn refs_command_lists_objects() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["refs", deck.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("slide:1/title"), "输出缺少占位符：{out}");
    assert!(out.contains("共 "), "输出缺少统计：{out}");
}
