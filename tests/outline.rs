//! 大纲导出。
mod common;

#[test]
fn outline_json() {
    let Some(d) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["outline", d.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("不是 JSON");
    let arr = v.as_array().unwrap();
    assert!(!arr.is_empty());
    assert!(arr[0].get("title").is_some());
    assert!(arr[0].get("page").is_some());
}
