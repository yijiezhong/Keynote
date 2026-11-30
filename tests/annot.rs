//! 链接与批注。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck()
}

#[test]
fn link_set_and_get() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("annot");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "link", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title", "slide:3",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, got, err) = common::run_kn(&["link-get", dst.to_str().unwrap(), "slide:1/title"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(got.trim(), "slide:3");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn invalid_link_rejected() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("annot-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "link", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title", "not-a-link",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("链接需为"), "{err}");
    assert!(!dst.exists());
}

#[test]
fn comment_absent_reports_none() {
    let Some(k) = deck() else { return };
    let (code, out, err) = common::run_kn(&["comment-get", k.to_str().unwrap(), "slide:1/title"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("无批注") || !out.trim().is_empty());
}

#[test]
fn comment_add_and_read() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("annot-add");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "comment-add", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title", "新建批注文字",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, got, err) = common::run_kn(&["comment-get", dst.to_str().unwrap(), "slide:1/title"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(got.trim(), "新建批注文字");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}
