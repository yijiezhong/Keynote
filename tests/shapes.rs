//! `kn shapes` 命令：列出所有形状。

mod common;

#[test]
fn shapes_lists_all() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["shapes", deck.to_str().unwrap()]);
    assert_eq!(code, 0, "shapes 失败：{err}");
    assert!(out.contains("个形状"), "{out}");
    assert!(out.contains("TSWP.ShapeInfoArchive"), "{out}");
}

#[test]
fn shapes_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["shapes", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "shapes --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    let arr = v.as_array().expect("应为数组");
    assert!(!arr.is_empty(), "应有形状");
    let first = &arr[0];
    assert!(first.get("ident").is_some(), "缺 ident");
    assert!(first.get("type").is_some(), "缺 type");
    assert!(first.get("x").is_some(), "缺 x");
}

#[test]
fn shapes_rejects_missing_file() {
    let (code, _o, err) = common::run_kn(&["shapes", "/tmp/不存在-xyz.key"]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}
