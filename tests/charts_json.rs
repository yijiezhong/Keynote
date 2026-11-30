//! 图表清单 JSON。
mod common;

#[test]
fn charts_json() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, err) = common::run_kn(&["charts", d.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("不是 JSON");
    assert!(!v.as_array().unwrap().is_empty());
    assert!(v[0].get("ident").is_some());
    assert!(v[0].get("values").is_some());
}
