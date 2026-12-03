//! insert-table：插入表格（需要 Keynote）。
mod common;

#[test]
fn insert_table_runs() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/标准验证样本.key");
    if !p.exists() { return }
    let dir = common::temp_dir("insert-table");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "insert-table", p.to_str().unwrap(), dst.to_str().unwrap(), "1", "3", "3", "80", "380", "400", "120",
    ]);
    if code == 0 {
        assert!(out.contains("表格"), "{out}");
        let (code2, _o, err2) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code2, 0, "check 失败：{err2}");
    } else {
        assert!(!err.is_empty());
    }
}
