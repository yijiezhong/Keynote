//! 对象级差异对比。
mod common;

#[test]
fn diff_detects_object_changes() {
    let cond_orig = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/表格条件高亮原样.key");
    let cond_new = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/表格条件高亮样本.key");
    if !cond_orig.exists() || !cond_new.exists() { return }
    let (code, out, err) = common::run_kn(&["diff", cond_orig.to_str().unwrap(), cond_new.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("差异："), "{out}");
    assert!(out.contains("修改"), "{out}");
}
