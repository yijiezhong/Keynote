//! set-build：此前 help 声称支持 effect/direction/delay 但未实现（2026-12-06 修复）。
mod common;

const S: &str = "tests/samples/对照-动画.key";
const B: &str = "2653222";

#[test]
fn set_build_writes_effect_direction_delay() {
    let dir = common::temp_dir("setbuild");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "set-build", S, dst.to_str().unwrap(), B,
        "effect=apple:dissolve", "direction=2", "delay=0.5",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [("effect", "apple:dissolve"), ("direction", "2"), ("delay", "0.5")] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), &format!("attributes.animationAttributes.{field}")]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}

#[test]
fn set_build_still_handles_duration() {
    let dir = common::temp_dir("setbuild-dur");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["set-build", S, dst.to_str().unwrap(), B, "duration=2.5"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c, o, _e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), "duration"]);
    assert_eq!(c, 0);
    assert!(o.contains("2.5"), "时长应为 2.5：{o}");
}

/// random-seed：可复现的随机动画种子。
#[test]
fn set_build_writes_random_seed() {
    let dir = common::temp_dir("setbuild-seed");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["set-build", S, dst.to_str().unwrap(), B, "random-seed=42"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c, o, _e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), "attributes.animationAttributes.random_number_seed"]);
    assert_eq!(c, 0);
    assert!(o.trim().ends_with("42") || o.contains("42"), "种子应为 42：{o}");
}

/// builds-list 应显示 direction/delay/random_seed（此前是裸 JSON 且字段不全）。
#[test]
fn builds_list_shows_extra_fields() {
    let dir = common::temp_dir("buildslist");
    let dst = dir.join("out.key");
    let (c1, _o1, e1) = common::run_kn(&["set-build", S, dst.to_str().unwrap(), B, "direction=2", "delay=0.5", "random-seed=42"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, out, e2) = common::run_kn(&["builds-list", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out.contains("dir=2"), "应显示 direction：{out}");
    assert!(out.contains("delay=0.5"), "应显示 delay：{out}");
    assert!(out.contains("seed=42"), "应显示 random_seed：{out}");
    assert!(!out.contains("{\""), "不应再输出裸 JSON：{out}");
}
