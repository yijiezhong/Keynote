//! 文档对象：尺寸、页码、循环、语言。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck()
}

#[test]
fn slide_size_and_show_flags() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("doc");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "doc", k.to_str().unwrap(), dst.to_str().unwrap(),
        "width=1920", "height=1080", "slide-numbers=off", "loop=off",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, props, _e) = common::run_kn(&["doc-props", dst.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(props.contains("1920"), "宽度未生效：{props}");
    assert!(props.contains("\"slideNumbersVisible\": false"), "页码开关未生效");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn language_and_reject_unknown() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("doc-lang");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "doc", k.to_str().unwrap(), dst.to_str().unwrap(), "language=zh-CN",
    ]);
    assert_eq!(code, 0, "{err}");

    let dst2 = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "doc", k.to_str().unwrap(), dst2.to_str().unwrap(), "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知文档属性"), "{err}");
    assert!(!dst2.exists());
}

#[test]
fn idle_timer_settings() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("doc-idle");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "doc", k.to_str().unwrap(), dst.to_str().unwrap(), "idle-timer=on", "idle-delay=120",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, props, _e) = common::run_kn(&["doc-props", dst.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(props.contains("\"idle_timer_active\": true"), "{props}");
}

#[test]
fn resize_with_scale() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("doc-scale");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "doc", k.to_str().unwrap(), dst.to_str().unwrap(), "width=960", "height=540", "--scale",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("已按比例缩放"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
    let (code, props, _e) = common::run_kn(&["doc-props", dst.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(props.contains("960"), "{props}");
}
