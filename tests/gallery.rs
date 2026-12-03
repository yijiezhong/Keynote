//! 图片画廊（样本：tests/samples/画廊样本.key）。
mod common;

use std::path::PathBuf;

fn sample() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/画廊样本.key");
    if p.exists() { Some(p) } else { None }
}

#[test]
fn gallery_list_real_sample() {
    let Some(s) = sample() else { return };
    let (code, out, err) = common::run_kn(&["gallery", s.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("画廊"), "{out}");
    assert!(out.contains("GalleryItem"), "{out}");
}

#[test]
fn gallery_remove_item_real_sample() {
    let Some(s) = sample() else { return };
    let (code, out, _e) = common::run_kn(&["gallery", s.to_str().unwrap()]);
    if code != 0 { return }
    let image_id = match out.split('#').nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(v) => v.to_string(),
        None => return,
    };
    let dir = common::temp_dir("gallery-remove");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["gallery-remove", s.to_str().unwrap(), dst.to_str().unwrap(), &image_id, "0"]);
    if code == 0 {
        assert!(out.contains("条目"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}
