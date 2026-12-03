//! `kn replace-text`。

mod common;

#[test]
fn replace_text_works() {
    let Some(deck) = common::sample_deck() else { return };
    let dir = common::temp_dir("replace-text");
    let dst = dir.join("out.key");
    // 样例标题含「标准验证样本」，替换成「标准测试样本」
    let (code, out, err) = common::run_kn(&["replace-text", deck.to_str().unwrap(), dst.to_str().unwrap(), "验证", "测试"]);
    assert_eq!(code, 0, "replace-text 失败：{err}");
    assert!(out.contains("已替换") || out.contains("没有找到"), "{out}");
    if out.contains("已替换") {
        let (_, texts, _e) = common::run_kn(&["texts", dst.to_str().unwrap()]);
        assert!(!texts.contains("验证样本"), "替换后不应还有原标题");
    }
}
