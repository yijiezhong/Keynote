//! 表格新命令的 --json 输出。
mod common;

#[test]
fn table_deps_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-deps", p.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    // JSON 行必须是可解析的对象
    let mut ok = 0;
    for line in out.lines().filter(|l| l.starts_with('{')) {
        if serde_json::from_str::<serde_json::Value>(line).is_ok() { ok += 1; }
    }
    assert!(ok > 0, "没有可解析的 JSON 行：{out}");
}

#[test]
fn table_cond_rules_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["table-cond-rules", p.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0);
    assert!(out.lines().any(|l| l.starts_with('{') && l.contains("\"style\"")), "{out}");
}
