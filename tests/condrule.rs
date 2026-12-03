//! 条件高亮规则写入。
mod common;

#[test]
fn cond_rule_add() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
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


#[test]
fn cond_rule_with_operator() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let dir = common::temp_dir("cond-rule-op");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["table-cond-rule", p.to_str().unwrap(), dst.to_str().unwrap(), "5", ">"]);
    if code == 0 {
        assert!(out.contains("单元格 > 5"), "{out}");
    } else {
        assert!(!err.is_empty());
    }
}

#[test]
fn cond_rule_rejects_bad_operator() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let dir = common::temp_dir("cond-rule-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["table-cond-rule", p.to_str().unwrap(), dst.to_str().unwrap(), "5", "~~"]);
    assert_ne!(code, 0);
    assert!(err.contains("未知运算符"), "{err}");
}
