//! 组合验证：形状填充 + 正文文字样式在同一文档上共存（不遮挡的干净样本）。
mod common;

#[test]
fn shape_fill_and_text_style_coexist() {
    let dir = common::temp_dir("combo");
    let base = dir.join("base.key");
    let shaped = dir.join("shaped.key");
    let filled = dir.join("filled.key");
    let out = dir.join("out.key");

    let (c0, _o0, e0) = common::run_kn(&["new", base.to_str().unwrap(), "--title", "组合测试", "--body", "这段文字用来验证字号变化是否与形状填充共存而不冲突。", "--force"]);
    assert_eq!(c0, 0, "new 失败：{e0}");
    let (c1, _o1, e1) = common::run_kn(&["insert-shape", base.to_str().unwrap(), shaped.to_str().unwrap(), "1", "100", "700", "500", "250"]);
    assert_eq!(c1, 0, "insert-shape 失败：{e1}");

    // 形状填充（不遮挡正文：y=700 在正文下方）
    let (c2, _o2, e2) = common::run_kn(&["shape", shaped.to_str().unwrap(), filled.to_str().unwrap(), "slide:1/shape/3", "fill=#FF9900"]);
    assert_eq!(c2, 0, "shape fill 失败：{e2}");

    // 正文文字样式
    let (c3, o3, e3) = common::run_kn(&["text-style", filled.to_str().unwrap(), out.to_str().unwrap(), "slide:1/body", "--size", "48"]);
    assert_eq!(c3, 0, "text-style 失败：{e3}\n{o3}");

    let (c4, o4, _e4) = common::run_kn(&["verify", out.to_str().unwrap()]);
    assert_eq!(c4, 0, "组合后文件应可解析");
    assert!(o4.contains("objects="), "{o4}");
}
