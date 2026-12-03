//! `kn replace-text --regex`。

mod common;

#[test]
fn replace_text_regex() {
    let Some(deck) = common::sample_deck() else { return };
    let dir = common::temp_dir("regex-replace");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["replace-text", deck.to_str().unwrap(), dst.to_str().unwrap(), "验证|测试", "X", "--regex"]);
    assert_eq!(code, 0, "replace-text --regex 失败：{err}");
    assert!(out.contains("已替换") || out.contains("没有找到"), "{out}");
    if out.contains("已替换") {
        let (_, _, _e) = common::run_kn(&["check", dst.to_str().unwrap()]);
    }
}

#[test]
fn replace_text_bad_regex() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, _o, err) = common::run_kn(&["replace-text", deck.to_str().unwrap(), "/tmp/badrx.key", "[", "X", "--regex"]);
    assert_ne!(code, 0);
    assert!(err.contains("正则无效"), "{err}");
}
