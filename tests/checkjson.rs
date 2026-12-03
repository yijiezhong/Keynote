//! `kn check --json`。

mod common;

#[test]
fn check_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["check", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "check --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    assert!(v.get("objects").is_some());
    assert!(v.get("decoded").is_some());
    assert!(v.get("ok").is_some());
    assert!(v.get("decode_failures").is_some());
    assert!(v.get("dangling_refs").is_some());
}
