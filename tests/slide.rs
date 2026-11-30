//! 幻灯片对象：背景、渐变、占位符显隐。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck()
}

#[test]
fn solid_background_and_visibility() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("slide");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "slide", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:2",
        "bg=#F5F5F7", "number-visible=off",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");

    let (code, props, _e) = common::run_kn(&["slide-props", dst.to_str().unwrap(), "slide:2"]);
    assert_eq!(code, 0);
    assert!(props.contains("fill"), "背景未写入：{props}");
}

#[test]
fn gradient_background() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("slide-grad");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "slide", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:3",
        "bg-gradient=#FFFFFF,#F5F5F7",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, props, _e) = common::run_kn(&["slide-props", dst.to_str().unwrap(), "slide:3"]);
    assert_eq!(code, 0);
    assert!(props.contains("gradient"), "渐变未写入：{props}");
}

#[test]
fn clear_background_and_bad_input() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("slide-none");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "slide", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1", "bg=none",
    ]);
    assert_eq!(code, 0, "{err}");

    let dst2 = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "slide", k.to_str().unwrap(), dst2.to_str().unwrap(), "slide:1", "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知幻灯片属性"), "{err}");
    assert!(!dst2.exists());
}

#[test]
fn page_number_position() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("slide-pn");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "slide", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:2",
        "page-number-x=900", "page-number-y=520",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, v, _e) = common::run_kn(&[
        "get", dst.to_str().unwrap(), "slide:2", "slideNumberPlaceholderGeometry.position.x",
    ]);
    assert_eq!(code, 0);
    assert_eq!(v.trim(), "900.0");
}

#[test]
fn background_image() {
    let Some(d) = common::sample_deck_rich() else { return };
    let dir = common::temp_dir("slide-bgimg");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "slide", d.to_str().unwrap(), dst.to_str().unwrap(), "slide:2", "bg-image=slide:1/image/0",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, props, _e) = common::run_kn(&["slide-props", dst.to_str().unwrap(), "slide:2"]);
    assert_eq!(code, 0);
    assert!(props.contains("image"), "背景图片未写入：{props}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}
