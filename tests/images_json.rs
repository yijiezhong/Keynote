//! 图片清单 JSON。
mod common;

#[test]
fn images_json() {
    let Some(d) = common::sample_deck_rich() else { return };
    let (code, out, _err) = common::run_kn(&["images", d.to_str().unwrap(), "--json"]);
    if code != 0 { return }
    let v: serde_json::Value = serde_json::from_str(&out).expect("不是 JSON");
    let arr = v.as_array().unwrap();
    assert!(!arr.is_empty());
    assert!(arr[0].get("data").is_some());
}
