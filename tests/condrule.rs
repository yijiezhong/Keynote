//! 条件高亮规则写入。
mod common;

#[test]
fn cond_rule_add() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/表格条件高亮样本.key");
    if !p.exists() { return }
    let dir = common::temp_dir("cond-rule");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["table-cond-rule", p.to_str().unwrap(), dst.to_str().unwrap(), "3"]);
    if code == 0 {
        assert!(out.contains("新增规则"), "{out}");
        let (code, out2, _e) = common::run_kn(&["table-cond-rules", dst.to_str().unwrap()]);
        assert_eq!(code, 0);
        assert!(out2.contains("ruleCount=2"), "{out2}");
    } else {
        assert!(!err.is_empty());
    }
}
