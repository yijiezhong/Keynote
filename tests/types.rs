//! `kn types` 输出类型名。
mod common;

#[test]
fn types_shows_names() {
    let Some(d) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["types", d.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("TSWP.StorageArchive") || out.contains("TSWP.ShapeInfoArchive"), "{out}");
    assert!(out.contains("对象总数"), "{out}");
}
