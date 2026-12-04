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

#[test]
fn gallery_add_image_creates_item() {
    // 2026-12-04：gallery-add 支持传图片 ident，自动复制模板建 GalleryItem
    let Some(s) = sample() else { return };
    let (code, out, _e) = common::run_kn(&["gallery", s.to_str().unwrap()]);
    if code != 0 { return }
    let gallery_id = match out.split('#').nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(v) => v.to_string(),
        None => return,
    };
    // 取一个非画廊的图片做条目源
    let (code, imgs, _e) = common::run_kn(&["images", s.to_str().unwrap()]);
    if code != 0 { return }
    let img_id = imgs
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .find(|id| *id != gallery_id && !id.is_empty())
        .unwrap_or_default()
        .to_string();
    if img_id.is_empty() { return }

    let dir = common::temp_dir("gallery-add");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["gallery-add", s.to_str().unwrap(), dst.to_str().unwrap(), &gallery_id, &img_id]);
    assert_eq!(code, 0, "gallery-add 失败：{err}\n{out}");
    assert!(out.contains("条目"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}
