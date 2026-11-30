//! 表格清单 JSON。
mod common;

#[test]
fn tables_json() {
    let Some(d) = common::sample_deck_table() else { return };
    let (code, out, err) = common::run_kn(&["tables", d.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("不是 JSON");
    assert!(!v.as_array().unwrap().is_empty());
    assert!(v[0].get("ident").is_some());
    assert!(v[0].get("rows").is_some());
}
