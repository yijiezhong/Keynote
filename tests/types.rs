//! kn types 输出完整性。
mod common;

#[test]
fn types_full_output() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["types", p.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    // 全量输出应包含排在后面的类型（ConditionalStyleSetArchive）
    assert!(out.contains("ConditionalStyleSetArchive"), "types 输出被截断：{out}");
}

#[test]
fn types_limit() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["types", p.to_str().unwrap(), "3"]);
    assert_eq!(code, 0);
    assert!(out.contains("对象总数"), "{out}");
}
