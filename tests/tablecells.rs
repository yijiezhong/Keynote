//! 单元格值读取。
mod common;

#[test]
fn table_cells_reads_values() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/表格样本1.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-cells", p.to_str().unwrap(), "table:7031029"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("R1C1"), "{out}");
    assert!(out.contains("共"), "{out}");
}

#[test]
fn table_cells_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/表格样本1.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["table-cells", p.to_str().unwrap(), "table:7031029", "--json"]);
    assert_eq!(code, 0);
    assert!(out.lines().any(|l| l.starts_with('{') && l.contains("\"int\"")), "{out}");
}
