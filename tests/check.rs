//! 写后自检测试。
mod common;

#[test]
fn clean_deck_passes_check() {
    let Some(deck) = common::sample_deck_rich() else { return };
    let (code, out, err) = common::run_kn(&["check", deck.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}\n{out}");
    assert!(out.contains("引用完整性：OK"), "{out}");
}

#[test]
fn check_after_set_still_passes() {
    let Some(deck) = common::sample_deck_rich() else { return };
    let dir = common::temp_dir("check");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "set", deck.to_str().unwrap(), dst.to_str().unwrap(),
        "slide:1/shape/1", "super.super.geometry.size.width=600",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "写后 check 失败：{err}\n{out}");
}
