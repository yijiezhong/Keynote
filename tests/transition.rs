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
