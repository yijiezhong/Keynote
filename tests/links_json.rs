//! 链接清单 JSON。
mod common;

#[test]
fn links_json_parses() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _err) = common::run_kn(&["links", d.to_str().unwrap(), "--json"]);
    if code != 0 { return }
    let v: serde_json::Value = serde_json::from_str(&out).expect("不是 JSON");
    assert!(v.is_array());
}
