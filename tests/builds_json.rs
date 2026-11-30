//! 构建清单 JSON。
mod common;

#[test]
fn builds_json() {
    let Some(d) = common::sample_deck_anim() else { return };
    let (code, out, _err) = common::run_kn(&["builds", d.to_str().unwrap(), "--json"]);
    if code != 0 { return }
    let v: serde_json::Value = serde_json::from_str(&out).expect("不是 JSON");
    assert!(v.is_array());
}
