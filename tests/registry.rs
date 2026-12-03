//! IWA 类型注册表查询。
mod common;

#[test]
fn registry_lists_tsce() {
    let (code, out, err) = common::run_kn(&["registry", "TSCE"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("TSCE.FormulaArchive"), "{out}");
    assert!(out.contains("4002"), "{out}");
    assert!(out.contains("共"), "{out}");
}

#[test]
fn registry_lists_all() {
    let (code, out, _e) = common::run_kn(&["registry"]);
    assert_eq!(code, 0);
    assert!(out.contains("KN.DocumentArchive"), "{out}");
}
