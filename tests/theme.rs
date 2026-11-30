//! 主题色板（只读）。
mod common;

#[test]
fn list_theme_colors() {
    let Some(d) = common::sample_deck_rich() else { return };
    let (code, out, err) = common::run_kn(&["theme-colors", d.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("共 "), "{out}");
    assert!(out.contains("#"), "{out}");
}
