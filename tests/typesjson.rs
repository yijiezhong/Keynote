//! `kn types --json`。

mod common;

#[test]
fn types_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["types", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "types --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    assert!(v.get("total").is_some());
    let arr = v.get("types").and_then(|x| x.as_array()).expect("types 应为数组");
    assert!(!arr.is_empty());
    assert!(arr[0].get("type_id").is_some());
    assert!(arr[0].get("name").is_some());
    assert!(arr[0].get("count").is_some());
}
