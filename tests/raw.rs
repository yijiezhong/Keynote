//! `kn raw`：原始 protobuf 字段树（逆向入口）。
mod common;

#[test]
fn raw_prints_field_tree() {
    let deck = "tests/samples/图表标签样本.key";
    let (code, out, err) = common::run_kn(&["raw", deck, "chart:2655295"]);
    assert_eq!(code, 0, "raw 失败：{err}");
    assert!(out.contains("TSCH.ChartDrawableArchive"), "{out}");
    // 图表主体在 f10000 扩展里，必须能看到扩展字段。
    assert!(out.contains("f10000"), "{out}");
}

#[test]
fn raw_rejects_unknown_ref() {
    let deck = "tests/samples/图表标签样本.key";
    let (code, _out, err) = common::run_kn(&["raw", deck, "chart:999999"]);
    assert_ne!(code, 0);
    assert!(!err.is_empty(), "应报错");
}
