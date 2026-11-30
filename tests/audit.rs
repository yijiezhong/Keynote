//! 交付体检。
mod common;

#[test]
fn audit_reports_content_stats() {
    let Some(d) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["audit", d.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("内容体检"), "{out}");
    assert!(out.contains("空标题"), "{out}");
    assert!(out.contains("结构检查"), "{out}");
}
