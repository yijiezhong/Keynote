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
