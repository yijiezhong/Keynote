//! `kn diff --json`。

mod common;

#[test]
fn diff_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let other = common::sample_deck_image();
    let Some(other) = other else { return };
    let (code, out, err) = common::run_kn(&["diff", deck.to_str().unwrap(), other.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "diff --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    assert!(v.get("added").is_some());
    assert!(v.get("removed").is_some());
    assert!(v.get("changed").is_some());
    assert!(v.get("rows").is_some());
}
