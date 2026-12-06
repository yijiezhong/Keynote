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
