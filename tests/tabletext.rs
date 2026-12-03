//! 表格文字提取。
mod common;

#[test]
fn table_text_reads_strings() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/样例.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-text", p.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("需求定义"), "{out}");
    assert!(out.contains("表格文字"), "{out}");
}

#[test]
fn table_text_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/样例.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["table-text", p.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0);
    assert!(out.lines().any(|l| l.starts_with('{') && l.contains("\"text\"")), "{out}");
}
