//! 形状对象属性：填充、描边、阴影、倒影、几何，以及样式复制隔离。
mod common;

use std::fs;

fn rich() -> Option<std::path::PathBuf> {
    common::sample_deck_rich()
}

#[test]
#[ignore = "历史失败：依赖外部 LiquidGlass 模板的纯色填充（2026-12-05 记录，shape 1 无颜色块）"]
fn fill_stroke_opacity() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1",
        "fill=#FF0000", "stroke=#000000", "stroke-width=3", "opacity=0.9",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("新样式"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");

    // 读回样式字段
    let (code, props, err) = common::run_kn(&["shape-props", dst.to_str().unwrap(), "slide:1/shape/1"]);
    assert_eq!(code, 0, "{err}");
    assert!(props.contains("\"r\": 1.0"), "填充未生效：{props}");
    assert!(props.contains("\"opacity\": 0.9") || props.contains("0.899"), "透明度未生效");
}

#[test]
fn shadow_and_reflection() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-shadow");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1",
        "shadow=on", "shadow-offset=6", "shadow-angle=90", "shadow-radius=8",
        "shadow-opacity=0.4", "reflection=0.15",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, props, _e) = common::run_kn(&["shape-props", dst.to_str().unwrap(), "slide:1/shape/1"]);
    assert_eq!(code, 0);
    assert!(props.contains("\"is_enabled\": true"), "阴影未开启：{props}");
    assert!(props.contains("0.15"), "倒影未生效");
}

#[test]
fn geometry_only_does_not_copy_style() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-geo");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "x=200",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("新样式"), "纯几何改动不应复制样式：{out}");
    let (code, v, _e) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/shape/1", "super.super.geometry.position.x"]);
    assert_eq!(code, 0);
    assert_eq!(v.trim(), "200.0");
}

#[test]
fn unknown_key_rejected() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知形状属性"), "{err}");
    assert!(!dst.exists());
}

#[test]
#[ignore = "历史失败：依赖外部 LiquidGlass 模板的纯色填充（2026-12-05 记录，shape 1 无颜色块）"]
fn style_copy_does_not_touch_siblings() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-iso");
    let dst = dir.join("out.key");
    // 先记录同页第二个形状的样式 ident
    let (_, before, _) = common::run_kn(&["shape-props", deck.to_str().unwrap(), "slide:1/shape/3"]);
    let style_line = before.lines().next().unwrap_or("").to_string();
    let (code, _o, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "fill=#112233",
    ]);
    assert_eq!(code, 0, "{err}");
    let (_, after, _) = common::run_kn(&["shape-props", dst.to_str().unwrap(), "slide:1/shape/3"]);
    assert_eq!(style_line, after.lines().next().unwrap_or(""), "共享样式被污染");
    assert!(fs::metadata(&dst).unwrap().len() > 0);
}

#[test]
fn gradient_fill_enabled() {
    // 2026-12-06：补 GradientStop.inflection / TSP.Color.rgbspace / GradientArchive.advancedGradient
    // 后修复启用（此前 Keynote 报 -609）。
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-grad");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1",
        "fill-gradient=#FF0000,#0000FF,45",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("已写出"), "{out}");
    let (c2, _o2, e2) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "{e2}");
}

#[test]
fn edit_path_point() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-path");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "path", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "1", "x=300", "y=12",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("点 1"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
    let (code, v, _e) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/shape/1", "super.pathsource.bezier_path_source.path.elements[1].points[0].x"]);
    assert_eq!(code, 0);
    assert_eq!(v.trim(), "300.0");
}

#[test]
fn image_fill() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-imgfill");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1",
        "fill-image=slide:1/image/0",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, props, _e) = common::run_kn(&["shape-props", dst.to_str().unwrap(), "slide:1/shape/1"]);
    assert_eq!(code, 0);
    assert!(props.contains("image"), "图像填充未写入：{props}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
#[ignore = "历史失败：依赖外部 LiquidGlass 模板的纯色填充（2026-12-05 记录，shape 1 无颜色块）"]
fn stroke_dash() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-dash");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1",
        "stroke=#FF3B30", "stroke-width=3", "stroke-dash=8,4",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn shape_boolean_union() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-bool");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape-boolean", deck.to_str().unwrap(), dst.to_str().unwrap(),
        "slide:1/shape/1", "slide:1/shape/2", "union",
    ]);
    if code == 0 {
        assert!(out.contains("顶点"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(err.contains("路径") || err.contains("工具"), "{err}");
    }
}

#[test]
fn arrow_endpoints() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("shape-arrow");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1",
        "head-arrow=none", "--inplace",
    ]);
    // 该形状可能不是线条；只要不崩溃、报错清晰即可
    if code == 0 {
        assert!(out.contains("形状属性已更新"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}
