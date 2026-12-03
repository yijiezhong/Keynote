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

#[test]
fn registry_searches_by_name_fragment() {
    let (code, out, err) = common::run_kn(&["registry", "Formula"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("TSCE.FormulaArchive"), "{out}");
    assert!(out.contains("TST.FormulaSelectionArchive"), "{out}");
}

#[test]
fn registry_module_prefix_still_works() {
    let (code, out, _e) = common::run_kn(&["registry", "TSCE"]);
    assert_eq!(code, 0);
    assert!(out.contains("共 11 条"), "{out}");
}
