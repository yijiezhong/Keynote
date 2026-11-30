//! props / get / set 端到端测试（含写回与读回）。
mod common;

use std::fs;

fn rich() -> Option<std::path::PathBuf> {
    common::sample_deck_rich()
}

#[test]
fn props_outputs_json() {
    let Some(deck) = rich() else { return };
    let (code, out, err) = common::run_kn(&["props", deck.to_str().unwrap(), "slide:1/shape/1"]);
    assert_eq!(code, 0, "stderr: {err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("props 输出不是 JSON");
    assert!(v["type"].as_str().unwrap().contains("Shape"));
    assert!(v["ident"].as_u64().unwrap() > 0);
}

#[test]
fn get_set_roundtrip() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("props");
    let src = dir.join("in.key");
    let dst = dir.join("out.key");
    fs::copy(&deck, &src).unwrap();

    let path = "super.super.geometry.size.width";
    let (code, before, err) = common::run_kn(&["get", src.to_str().unwrap(), "slide:1/shape/1", path]);
    assert_eq!(code, 0, "get 失败：{err}");
    assert!(!before.trim().is_empty());

    let (code, out, err) = common::run_kn(&[
        "set", src.to_str().unwrap(), dst.to_str().unwrap(),
        "slide:1/shape/1", &format!("{path}=640"),
    ]);
    assert_eq!(code, 0, "set 失败：{err}\n{out}");
    common::assert_file(&dst);

    let (code, after, err) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/shape/1", path]);
    assert_eq!(code, 0, "读回失败：{err}");
    assert_eq!(after.trim(), "640.0");
}

#[test]
fn unknown_field_is_rejected() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("props-bad");
    let dst = dir.join("out.key");
    let (code, _out, err) = common::run_kn(&[
        "set", deck.to_str().unwrap(), dst.to_str().unwrap(),
        "slide:1/shape/1", "no_such_field=1",
    ]);
    assert_ne!(code, 0, "未知字段不应成功");
    assert!(err.contains("字段不存在"), "错误信息不对：{err}");
    assert!(!dst.exists(), "失败时不应写出文件");
}

#[test]
fn get_rejects_bad_ref() {
    let Some(deck) = rich() else { return };
    let (code, _out, err) = common::run_kn(&["get", deck.to_str().unwrap(), "slide:999/shape/0", "x"]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}
