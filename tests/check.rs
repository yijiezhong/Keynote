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

#[test]
fn check_verbose_lists_all() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/线条形状样本.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["check", p.to_str().unwrap()]);
    let _ = code;
    let default_lines = out.lines().filter(|l| l.contains("→")).count();
    let (code2, out2, _e2) = common::run_kn(&["check", p.to_str().unwrap(), "--verbose"]);
    assert_eq!(code2, 0);
    let verbose_lines = out2.lines().filter(|l| l.contains("→")).count();
    assert!(verbose_lines >= default_lines, "verbose 应不少于默认输出：{default_lines} vs {verbose_lines}");
}
