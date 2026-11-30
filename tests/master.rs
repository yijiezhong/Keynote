//! 母版/版式：列举与背景修改。
mod common;

fn rich() -> Option<std::path::PathBuf> {
    common::sample_deck_rich()
}

#[test]
fn list_layouts() {
    let Some(d) = rich() else { return };
    let (code, out, err) = common::run_kn(&["layouts", d.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("master:"), "{out}");
    assert!(out.contains("个版式"), "{out}");
}

#[test]
fn master_background() {
    let Some(d) = rich() else { return };
    let dir = common::temp_dir("master");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "slide", d.to_str().unwrap(), dst.to_str().unwrap(), "master:1", "bg=#EEEEEE",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn unknown_master_rejected() {
    let Some(d) = rich() else { return };
    let dir = common::temp_dir("master-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "slide", d.to_str().unwrap(), dst.to_str().unwrap(), "master:9999", "bg=#FFFFFF",
    ]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}
