//! kn audit：文档体检（空标题/空正文/无备注/重复 identifier）。
mod common;

#[test]
fn audit_reports_counts() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("空标题"), "{out}");
    assert!(out.contains("结构检查"), "{out}");
}

#[test]
fn audit_json_has_fields() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    for k in ["pages", "empty_title_pages", "empty_body_pages", "pages_without_notes", "segments", "objects"] {
        assert!(v.get(k).is_some(), "缺字段 {k}");
    }
}

/// 164 页的样例应有可观数量的无备注页（验证统计不是恒为 0）。
#[test]
fn audit_detects_many_pages_without_notes() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let n = v["pages_without_notes"].as_u64().unwrap_or(0);
    assert!(n > 50, "164 页样本应有大量无备注页，实际 {n}");
    assert_eq!(v["pages"].as_u64(), Some(164), "页数应为 164");
}

/// audit 应报告图片 alt-text 缺失（无障碍体检，2026-12-07 新增）。
#[test]
fn audit_reports_images_without_alt_text() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("无障碍体检"), "应有无障碍体检：{out}");
    assert!(out.contains("缺 alt-text") || out.contains("张图片"), "{out}");
}

#[test]
fn audit_json_has_image_alt_fields() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v.get("images_total").is_some(), "应有 images_total：{out}");
    assert!(v.get("images_without_alt_text").is_some(), "应有 images_without_alt_text：{out}");
    assert!(v["images_total"].as_u64().unwrap_or(0) > 0, "样本应有图片");
}
