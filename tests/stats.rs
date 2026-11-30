//! 内容统计。
mod common;

#[test]
fn stats_counts() {
    let Some(d) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["stats", d.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("页数"), "{out}");
    assert!(out.contains("字数"), "{out}");
}
