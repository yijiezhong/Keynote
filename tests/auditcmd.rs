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

/// --strict：缺 alt-text 时返回非零（便于 CI）。
#[test]
fn audit_strict_fails_on_missing_alt_text() {
    let dir = common::temp_dir("audit-strict");
    let dst = dir.join("out.key");
    // 先造一个干净的：新建文档（无图）
    let (c0, _o0, e0) = common::run_kn(&["new", dst.to_str().unwrap(), "--title", "无图", "--body", "正文", "--force"]);
    assert_eq!(c0, 0, "{e0}");
    let (c1, out, err) = common::run_kn(&["audit", dst.to_str().unwrap(), "--strict"]);
    assert_eq!(c1, 0, "无图无问题的文档 --strict 应通过：{out}{err}");

    // 有图缺 alt-text 的样本 --strict 应失败
    let (c2, _o2, e2) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--strict"]);
    assert_ne!(c2, 0, "缺 alt-text 时 --strict 应返回非零");
    assert!(e2.contains("alt-text") || e2.contains("体检未通过"), "{e2}");
}

/// 不加 --strict 时，缺 alt-text 不应影响退出码（只是提示）。
#[test]
fn audit_without_strict_still_exits_zero() {
    let (code, _o, _e) = common::run_kn(&["audit", "tests/samples/图片验证样本.key"]);
    assert_eq!(code, 0, "不加 --strict 时应正常退出");
}

/// audit 应报排版体检（正文超长页，2026-12-07 新增）。
#[test]
fn audit_reports_long_body_pages() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("排版体检"), "应有排版体检：{out}");
    assert!(out.contains("正文超过 200 字"), "{out}");
}

#[test]
fn audit_json_has_long_body_field() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["long_body_pages"].as_array().expect("应有 long_body_pages 数组");
    assert!(!arr.is_empty(), "164 页样本应有超长正文页：{out}");
    assert!(arr[0]["chars"].as_u64().unwrap_or(0) > 200, "字数应 >200");
}

/// 短正文样本不应报排版问题。
#[test]
fn audit_short_sample_has_no_long_body() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("排版体检"), "短样本不应报排版问题：{out}");
}

/// --strict 应把排版体检也算进去（2026-12-07 补）。
#[test]
fn audit_strict_includes_long_body() {
    let (code, _o, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--strict"]);
    assert_ne!(code, 0, "164 页样本有超长正文，--strict 应失败");
    assert!(err.contains("超长") || err.contains("体检未通过"), "{err}");
}

/// 短样本 --strict 应通过（不含超长正文）。
#[test]
fn audit_strict_passes_short_sample() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key", "--strict"]);
    assert_eq!(code, 0, "短样本应通过：{out}{err}");
}

/// audit 应报重复标题（2026-12-07 新增；样例里「需求性价比评估」出现在 43/44 页）。
#[test]
fn audit_reports_duplicate_titles() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("标题重复"), "应报重复标题：{out}");
    assert!(out.contains("需求性价比评估"), "应指出具体标题：{out}");
}

#[test]
fn audit_json_has_duplicate_titles() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["duplicate_titles"].as_array().expect("应有 duplicate_titles");
    assert!(!arr.is_empty(), "164 页样本应有重复标题：{out}");
    assert!(arr[0]["pages"].as_array().map(|p| p.len() >= 2).unwrap_or(false), "应有 ≥2 页");
}
