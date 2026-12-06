//! kn check：对象可解码性 + 引用完整性（2026-12-07 修输出措辞）。
mod common;

#[test]
fn check_reports_scope_and_skipped() {
    let (code, out, err) = common::run_kn(&["check", "tests/samples/标准验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("检查范围内"), "应说明「检查范围内」：{out}");
    assert!(out.contains("不在检查范围"), "应说明跳过数：{out}");
    assert!(out.contains("引用完整性：OK"), "{out}");
}

#[test]
fn check_json_has_skipped_field() {
    let (code, out, err) = common::run_kn(&["check", "tests/samples/标准验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v.get("skipped_out_of_scope").is_some(), "应有 skipped_out_of_scope：{out}");
    assert_eq!(v["ok"].as_bool(), Some(true), "应通过");
    assert_eq!(v["decode_failures"].as_array().map(|a| a.len()), Some(0), "不应有解码失败");
}

/// 大样本也应通过（3700+ 对象里引用完整性 OK 才有说服力）。
#[test]
fn check_large_sample_ok() {
    let (code, out, err) = common::run_kn(&["check", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("引用完整性：OK"), "{out}");
    assert!(!out.contains("解码失败"), "163 页样本不应有解码失败：{out}");
}

/// check-notes：默认要求「内容依据/设计依据」，缺则报错。
#[test]
fn check_notes_reports_missing_sections() {
    let (code, out, err) = common::run_kn(&["check-notes", "tests/samples/标准验证样本.key"]);
    assert_ne!(code, 0, "样本页无备注，应报错");
    assert!(out.contains("缺少") || err.contains("缺少"), "{out}{err}");
    assert!(out.contains("内容依据") || err.contains("内容依据"), "应提默认必填项：{out}{err}");
}

/// --require 可自定义必填文字。
#[test]
fn check_notes_require_custom_text() {
    let (_c, out, err) = common::run_kn(&["check-notes", "tests/samples/标准验证样本.key", "--require", "自定义关键词"]);
    let text = format!("{out}{err}");
    assert!(text.contains("自定义关键词"), "应报自定义关键词缺失：{text}");
}
