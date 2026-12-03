//! 公式依赖读取。
mod common;

#[test]
fn table_deps_runs() {
    let sample = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格样本1.key");
    if !sample.exists() { return }
    let (code, out, err) = common::run_kn(&["table-deps", sample.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("依赖块") || out.contains("没有公式依赖记录"), "{out}");
}
