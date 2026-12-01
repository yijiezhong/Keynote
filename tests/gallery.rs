//! 图片画廊。
mod common;

#[test]
fn gallery_list_runs() {
    let Some(d) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["gallery", d.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("画廊"), "{out}");
}

#[test]
fn gallery_add_rejects_non_gallery() {
    let Some(d) = common::sample_deck_rich() else { return };
    let dir = common::temp_dir("gallery-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "gallery-add", d.to_str().unwrap(), dst.to_str().unwrap(), "724", "724",
    ]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}
