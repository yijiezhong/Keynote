//! set-transition：色彩效果 + 缓动曲线 + 文字出现方式。
mod common;

const S: &str = "tests/samples/对照-动画.key";

#[test]
fn transition_timing_and_delivery() {
    let dir = common::temp_dir("transition-extra");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "set-transition", S, dst.to_str().unwrap(), "1", "dissolve", "duration=1.5", "timing=4", "delivery=2",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("timing=4") && out.contains("delivery=2"), "{out}");

    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1", "transition.attributes.custom_timing_curve"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("EaseInEaseOut"), "缓动应为 EaseInEaseOut：{o2}");

    let (c3, o3, _e3) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1", "transition.attributes.custom_text_delivery_type"]);
    assert_eq!(c3, 0);
    assert!(o3.contains("ByWord"), "文字应逐词出现：{o3}");
}

#[test]
fn transition_rejects_out_of_range() {
    let dir = common::temp_dir("transition-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["set-transition", S, dst.to_str().unwrap(), "1", "dissolve", "timing=9"]);
    assert_ne!(code, 0);
    assert!(err.contains("timing 需 1..5"), "{err}");
}

/// transitions 应显示 timing/delivery（此前只显示 effect/duration）。
#[test]
fn transitions_shows_timing_and_delivery() {
    let dir = common::temp_dir("transition-show");
    let dst = dir.join("out.key");
    let (c1, _o1, e1) = common::run_kn(&["set-transition", S, dst.to_str().unwrap(), "1", "dissolve", "duration=1.5", "timing=4", "delivery=2"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, out, e2) = common::run_kn(&["transitions", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out.contains("timing=EaseInEaseOut"), "应显示 timing：{out}");
    assert!(out.contains("delivery=按词"), "应显示 delivery：{out}");
}

/// JSON 输出也应含 timing/delivery。
#[test]
fn transitions_json_has_timing_fields() {
    let dir = common::temp_dir("transition-json");
    let dst = dir.join("out.key");
    let (c1, _o1, _e1) = common::run_kn(&["set-transition", S, dst.to_str().unwrap(), "1", "dissolve", "timing=2", "delivery=3"]);
    assert_eq!(c1, 0);
    let (c2, out, _e2) = common::run_kn(&["transitions", dst.to_str().unwrap(), "--json"]);
    assert_eq!(c2, 0);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert_eq!(arr[0]["timing"].as_str(), Some("EaseIn"), "{out}");
    assert_eq!(arr[0]["delivery"].as_str(), Some("按字"), "{out}");
}
