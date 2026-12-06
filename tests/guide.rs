//! guide：幻灯片参考线（KN.SlideArchive.staticGuides）。
mod common;

#[test]
fn guide_add_and_clear() {
    let dir = common::temp_dir("guide");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["guide", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1", "h:100", "v:200"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("2 条"), "应加 2 条：{out}");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1", "staticGuides"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("Horizontal") && o2.contains("Vertical"), "应含横竖两条：{o2}");

    let dst2 = dir.join("out2.key");
    let (c3, o3, e3) = common::run_kn(&["guide", dst.to_str().unwrap(), dst2.to_str().unwrap(), "slide:1", "--clear"]);
    assert_eq!(c3, 0, "{e3}");
    assert!(o3.contains("0 条"), "应清空：{o3}");
}

/// 非法方向应报错。
#[test]
fn guide_rejects_bad_direction() {
    let dir = common::temp_dir("guide-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["guide", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1", "x:100"]);
    assert_ne!(code, 0);
    assert!(err.contains("h 或 v"), "{err}");
}
