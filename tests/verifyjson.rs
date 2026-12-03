//! `kn verify --json`。

mod common;

#[test]
fn verify_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["verify", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "verify --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    for k in ["entries", "iwa", "segments", "objects", "document_raw", "document_unwrapped", "slides"] {
        assert!(v.get(k).is_some(), "缺字段 {k}");
    }
}
