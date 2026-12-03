//! 条件高亮规则读取。
mod common;

#[test]
fn cond_rules_reads_sample() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-cond-rules", p.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("条件高亮"), "{out}");
    assert!(out.contains("规则"), "{out}");
}
