//! 结构化导出与差异。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck()
}

#[test]
fn dump_outputs_json() {
    let Some(k) = deck() else { return };
    let (code, out, err) = common::run_kn(&["dump", k.to_str().unwrap(), "--page", "1"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("dump 不是 JSON");
    assert!(v["objects"].as_u64().unwrap() > 0);
    assert!(v["rows"].as_array().unwrap().iter().any(|r| r["kind"] == "placeholder"));
}

#[test]
fn diff_detects_change() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("dump");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "link", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title", "slide:2",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = common::run_kn(&["diff", k.to_str().unwrap(), dst.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("修改"), "{out}");
    assert!(!out.contains("修改 0"), "应检测到变化：{out}");
}

#[test]
fn diff_same_file_is_empty() {
    let Some(k) = deck() else { return };
    let (code, out, err) = common::run_kn(&["diff", k.to_str().unwrap(), k.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("修改 0"), "{out}");
}
