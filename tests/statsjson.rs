//! `kn stats --json`。

mod common;

#[test]
fn stats_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["stats", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "stats --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    for k in ["pages", "total_chars", "avg_per_page", "per_page"] {
        assert!(v.get(k).is_some(), "缺字段 {k}");
    }
}
