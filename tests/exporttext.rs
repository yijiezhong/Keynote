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
    assert!(out.contains("第 1 页"), "应含页码：{out}");
}

#[test]
fn export_text_json() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, err) = common::run_kn(&["export-text", p, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v["count"].as_u64().unwrap_or(0) >= 1, "{v}");
    assert!(v["pages"].as_array().map(|a| !a.is_empty()).unwrap_or(false), "{v}");
    assert_eq!(v["pages"][0]["page"].as_u64(), Some(1), "JSON 应含页码：{v}");
}

/// 2026-12-05 新增：export-text --page N 只导出指定页。
#[test]
fn export_text_page_filter() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, _e) = common::run_kn(&["export-text", p, "--page", "1"]);
    assert_eq!(code, 0);
    assert!(out.contains("第 1 页"), "{out}");
    let (c2, out2, _e2) = common::run_kn(&["export-text", p, "--page", "5"]);
    assert_eq!(c2, 0);
    assert!(!out2.contains("第 5 页"), "{out2}");
}
