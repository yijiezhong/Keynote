//! 单元格值读取。
mod common;

#[test]
fn table_cells_reads_values() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格样本1.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-cells", p.to_str().unwrap(), "table:7031029"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("R1C1"), "{out}");
    assert!(out.contains("共"), "{out}");
}

#[test]
fn table_cells_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格样本1.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["table-cells", p.to_str().unwrap(), "table:7031029", "--json"]);
    assert_eq!(code, 0);
    assert!(out.lines().any(|l| l.starts_with('{') && l.contains("\"int\"")), "{out}");
}

#[test]
fn table_cells_cond_sample() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-cells", p.to_str().unwrap(), "table:7032013"]);
    assert_eq!(code, 0, "{err}");
    // 表头第一格应为 43
    assert!(out.contains("R1C1 = 43"), "{out}");
    // 不应出现超长单元格（>512 字节的误判）
    assert!(!out.contains("65403"), "{out}");
}

#[test]
fn table_cell_single() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格样本1.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-cell", p.to_str().unwrap(), "table:7031029", "1", "1"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("R1C1"), "{out}");
    // 越界应报错
    let (code2, _o, err2) = common::run_kn(&["table-cell", p.to_str().unwrap(), "table:7031029", "99", "99"]);
    assert_ne!(code2, 0);
    assert!(err2.contains("越界"), "{err2}");
}
