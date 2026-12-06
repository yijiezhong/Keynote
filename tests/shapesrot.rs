//! kn shapes 显示形状旋转角（2026-12-07 新增；角度在 super.super.geometry.angle）。
mod common;

#[test]
fn shapes_shows_rotation() {
    let dir = common::temp_dir("shapesrot");
    let dst = dir.join("out.key");
    let (c1, _o1, e1) = common::run_kn(&["shape", "tests/samples/对照-形状阴影.key", dst.to_str().unwrap(), "slide:1/shape/0", "angle=30"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, out, e2) = common::run_kn(&["shapes", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out.contains("rot=30°"), "应显示旋转角：{out}");
}

#[test]
fn shapes_json_has_angle() {
    let dir = common::temp_dir("shapesrot-json");
    let dst = dir.join("out.key");
    let (c1, _o1, _e1) = common::run_kn(&["shape", "tests/samples/对照-形状阴影.key", dst.to_str().unwrap(), "slide:1/shape/0", "angle=30"]);
    assert_eq!(c1, 0);
    let (c2, out, _e2) = common::run_kn(&["shapes", dst.to_str().unwrap(), "--json"]);
    assert_eq!(c2, 0);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(arr.iter().any(|x| x["angle"].as_f64().map(|a| a.abs() > 29.0).unwrap_or(false)), "应有一个 30° 的形状：{out}");
}

/// 未旋转的形状不应显示 rot（避免噪声）。
#[test]
fn shapes_omits_zero_rotation() {
    let (code, out, err) = common::run_kn(&["shapes", "tests/samples/对照-形状阴影.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("rot="), "无旋转时不应有 rot=：{out}");
}

/// shapes 输出应含页码（2026-12-07 新增）。
#[test]
fn shapes_shows_page_number() {
    let (code, out, err) = common::run_kn(&["shapes", "tests/samples/对照-形状阴影.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第1页"), "应显示页码：{out}");
}

#[test]
fn shapes_json_has_page_field() {
    let (code, out, err) = common::run_kn(&["shapes", "tests/samples/对照-形状阴影.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(arr[0].get("page").is_some(), "应有 page 字段：{out}");
}
