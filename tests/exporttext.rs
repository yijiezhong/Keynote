//! export-text：按 Slide 文件导出完整文字。
mod common;

#[test]
fn export_text_lists_slide_text() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, err) = common::run_kn(&["export-text", p]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("标准验证样本"), "应含标题文字：{out}");
    assert!(out.contains("这是一段用于验证文字样式的正文"), "应含正文：{out}");
    assert!(!out.contains("TemplateSlide"), "不应包含模板页：{out}");
}
