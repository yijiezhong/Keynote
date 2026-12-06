//! kn texts：列出文字对象（2026-12-07 修：此前混入模板页内容）。
mod common;

#[test]
fn texts_excludes_template_slides() {
    let (code, out, err) = common::run_kn(&["texts", "tests/samples/标准验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("TemplateSlide"), "不应出现模板页：{out}");
    assert!(!out.contains("正文级别 1"), "不应出现模板占位文字：{out}");
    assert!(out.contains("标准验证样本"), "应含真实标题：{out}");
}

#[test]
fn texts_shows_page_numbers() {
    let (code, out, err) = common::run_kn(&["texts", "tests/samples/标准验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第1页"), "应显示页码：{out}");
}

#[test]
fn texts_json_excludes_templates() {
    let (code, out, err) = common::run_kn(&["texts", "tests/samples/标准验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(!arr.is_empty(), "应有文本对象");
    assert!(
        arr.iter().all(|x| !x["file"].as_str().unwrap_or("").contains("TemplateSlide")),
        "JSON 里不应有模板页：{out}"
    );
}

/// texts --page N：只列该页文字（2026-12-07 新增，此前明确拒绝该参数）。
#[test]
fn texts_page_filter() {
    let (code, out, err) = common::run_kn(&["texts", "tests/samples/标准验证样本.key", "--page", "1"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第1页"), "应只列第 1 页：{out}");
    assert!(!out.contains("第2页"), "不应有第 2 页：{out}");
}

#[test]
fn texts_page_beyond_range_is_empty() {
    let (code, out, err) = common::run_kn(&["texts", "tests/samples/标准验证样本.key", "--page", "50"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("0 个"), "越界页应为 0 个：{out}");
}
