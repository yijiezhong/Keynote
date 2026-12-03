//! `kn comment-add` / `comment-get`。

mod common;

#[test]
fn comment_add_and_get() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, _e) = common::run_kn(&["shapes", deck.to_str().unwrap()]);
    assert_eq!(code, 0);
    let ident = out.lines()
        .find(|l| l.contains("ShapeInfoArchive"))
        .and_then(|l| l.split_whitespace().next())
        .map(|s| s.to_string());
    let Some(ident) = ident else { return };
    let dir = common::temp_dir("comment");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["comment-add", deck.to_str().unwrap(), dst.to_str().unwrap(), &format!("object:{ident}"), "测试批注"]);
    assert_eq!(code, 0, "comment-add 失败：{err}");
    let (code, out2, err2) = common::run_kn(&["comment-get", dst.to_str().unwrap(), &format!("object:{ident}")]);
    assert_eq!(code, 0, "comment-get 失败：{err2}");
    assert!(out2.contains("测试批注"), "{out2}");
    let (code, _o3, err3) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err3}");
}
