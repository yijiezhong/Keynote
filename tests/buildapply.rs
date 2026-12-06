//! kn build（k=v 形式）：与 set-build 行为统一，且扩展了 6 个动画参数。
mod common;

const S: &str = "tests/samples/对照-动画.key";
const B: &str = "2653222";

#[test]
fn build_writes_delivery_repeat_scale() {
    let dir = common::temp_dir("buildapply");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["build", S, dst.to_str().unwrap(), B, "delivery=2", "repeat=3", "scale=1.5"]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [("custom_textDelivery", "kTextDeliveryByWord"), ("custom_action_repeatCount", "3"), ("custom_action_scale", "1.5")] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), &format!("attributes.{field}")]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}

#[test]
fn build_rejects_unknown_key() {
    let dir = common::temp_dir("buildapply-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["build", S, dst.to_str().unwrap(), B, "bogus=1"]);
    assert_ne!(code, 0);
    assert!(err.contains("未知构建属性"), "{err}");
}

/// 动画增强四件套：缓动 / 曲线样式 / 闪光 / 弹跳（布尔要接受 on/off）。
#[test]
fn build_writes_acceleration_curve_shine_bounce() {
    let dir = common::temp_dir("buildapply-ext");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "build", S, dst.to_str().unwrap(), B,
        "acceleration=3", "curve-style=1", "shine=on", "bounce=on",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [
        ("action_acceleration", "kEaseBoth"),
        ("curveStyle", "kCurved"),
        ("custom_shine", "true"),
        ("custom_bounce", "true"),
    ] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), &format!("attributes.{field}")]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}

/// 布尔参数接受 on/off（2026-12-06 修：reflect 只认 true/false）。
#[test]
fn build_accepts_on_off_for_bool() {
    let dir = common::temp_dir("buildapply-bool");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["build", S, dst.to_str().unwrap(), B, "shine=off", "automatic=yes"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c, o, _e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), "attributes.custom_shine"]);
    assert_eq!(c, 0);
    assert!(o.contains("false"), "shine=off 应写 false：{o}");
}

/// 运动路径与动作参数：motion-path / rotation-* / scale-size / color-alpha。
#[test]
fn build_writes_motion_and_action_params() {
    let dir = common::temp_dir("buildapply-motion");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "build", S, dst.to_str().unwrap(), B,
        "motion-path=M 0 0 L 100 100", "rotation-angle=180", "rotation-direction=31",
        "scale-size=2", "color-alpha=0.5",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [
        ("motionPathString", "M 0 0 L 100 100"),
        ("action_rotationAngle", "180"),
        ("action_rotationDirection", "kClockwise"),
        ("action_scaleSize", "2"),
        ("action_colorAlpha", "0.5"),
    ] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), &format!("attributes.{field}")]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}

/// 剩余字段：decay / include-endpoints / start-offset / end-offset。
#[test]
fn build_writes_remaining_fields() {
    let dir = common::temp_dir("buildapply-rest");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "build", S, dst.to_str().unwrap(), B,
        "decay=on", "include-endpoints=off", "start-offset=0", "end-offset=30",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [
        ("custom_action_decay", "true"),
        ("custom_include_endpoints", "false"),
        ("startOffset", "0"),
        ("endOffset", "30"),
    ] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{B}"), &format!("attributes.{field}")]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}
