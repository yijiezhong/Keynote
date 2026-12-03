//! 演讲者备注读取。
mod common;

#[test]
fn notes_reads_presenter_notes() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/样例.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["notes", p.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第") || out.contains("没有演讲者备注"), "{out}");
}

#[test]
fn notes_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/样例.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["notes", p.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0);
    assert!(out.lines().any(|l| l.starts_with('{') || l.contains("没有")), "{out}");
}
