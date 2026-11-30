//! 图像对象属性。
mod common;

fn rich() -> Option<std::path::PathBuf> {
    common::sample_deck_rich()
}

#[test]
fn image_style_and_adjustments() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("image");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "image", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/image/0",
        "opacity=0.8", "shadow=on", "shadow-offset=4", "exposure=0.2", "contrast=0.1",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");

    let (code, props, _e) = common::run_kn(&["image-props", dst.to_str().unwrap(), "slide:1/image/0"]);
    assert_eq!(code, 0);
    assert!(props.contains("imageAdjustments"), "调整字段缺失：{props}");
    assert!(props.contains("0.2"), "曝光未生效");
}

#[test]
fn image_rejects_non_image() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("image-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "image", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "opacity=0.5",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("不是图像对象"), "{err}");
}

#[test]
fn image_geometry() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("image-geo");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "image", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/image/0", "x=100", "y=80",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, v, _e) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/image/0", "super.geometry.position.x"]);
    assert_eq!(code, 0);
    assert_eq!(v.trim(), "100.0");
}

#[test]
fn mask_create_and_update() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("image-mask");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "image-mask", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/image/0",
        "10", "20", "400", "300", "16",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");

    // 二次修改走「已有遮罩」分支
    let dst2 = dir.join("out2.key");
    let (code, _o, err) = common::run_kn(&[
        "image-mask", dst.to_str().unwrap(), dst2.to_str().unwrap(), "slide:1/image/0",
        "0", "0", "200", "150",
    ]);
    assert_eq!(code, 0, "{err}");
}
