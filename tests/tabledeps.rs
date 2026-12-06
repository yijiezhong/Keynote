//! table-deps / table-cond-rules：ref 参数此前被静默忽略（2026-12-07 改为明确报错）。
mod common;

const S: &str = "tests/samples/日期格式样本.key";

#[test]
fn table_deps_without_ref_works() {
    let (code, out, err) = common::run_kn(&["table-deps", S]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("依赖块") || out.contains("共 "), "{out}");
}

#[test]
fn table_deps_with_ref_reports_unsupported() {
    let (code, _o, err) = common::run_kn(&["table-deps", S, "slide:1/table/0"]);
    assert_ne!(code, 0, "传 ref 应报错而不是静默忽略");
    assert!(err.contains("不支持按 ref 过滤"), "{err}");
}

#[test]
fn table_cond_rules_with_ref_reports_unsupported() {
    let (code, _o, err) = common::run_kn(&["table-cond-rules", S, "slide:1/table/0"]);
    assert_ne!(code, 0);
    assert!(err.contains("不支持按 ref 过滤"), "{err}");
}
