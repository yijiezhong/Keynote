//! `kn link` / `kn link-get`。

mod common;

#[test]
fn link_set_and_get() {
    let Some(deck) = common::sample_deck() else { return };
    // 找一个形状
    let (code, out, _e) = common::run_kn(&["shapes", deck.to_str().unwrap()]);
    assert_eq!(code, 0);
    let ident = out.lines()
        .find(|l| l.contains("ShapeInfoArchive"))
        .and_then(|l| l.split_whitespace().next())
        .map(|s| s.to_string());
    let Some(ident) = ident else { return };
    let dir = common::temp_dir("link");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["link", deck.to_str().unwrap(), dst.to_str().unwrap(), &format!("object:{ident}"), "https://example.com"]);
    assert_eq!(code, 0, "link 失败：{err}");
    let (code, out2, err2) = common::run_kn(&["link-get", dst.to_str().unwrap(), &format!("object:{ident}")]);
    assert_eq!(code, 0, "link-get 失败：{err2}");
    assert!(out2.contains("https://example.com"), "{out2}");
}

#[test]
fn link_rejects_bad_target() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, _o, err) = common::run_kn(&["link", deck.to_str().unwrap(), "/tmp/x.key", "object:1", "not-a-valid-link"]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}
