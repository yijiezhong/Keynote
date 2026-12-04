//! `kn slides` 命令：列出所有幻灯片。

mod common;

#[test]
fn slides_lists_all() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["slides", deck.to_str().unwrap()]);
    assert_eq!(code, 0, "slides 失败：{err}");
    assert!(out.contains("页"), "{out}");
    assert!(out.contains("对象"), "{out}");
}

#[test]
fn slides_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["slides", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "slides --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    let arr = v.as_array().expect("应为数组");
    assert!(!arr.is_empty());
    assert!(arr[0].get("page").is_some());
    assert!(arr[0].get("objects").is_some());
}

#[test]
fn slides_page_detail() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["slides", deck.to_str().unwrap(), "--page", "1"]);
    assert_eq!(code, 0, "slides --page 失败：{err}");
    assert!(out.contains("第 1 页"), "{out}");
    assert!(out.contains("对象"), "{out}");
}

#[test]
fn slides_page_out_of_range() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, _o, err) = common::run_kn(&["slides", deck.to_str().unwrap(), "--page", "9999"]);
    assert_ne!(code, 0);
    assert!(err.contains("越界"), "{err}");
}

#[test]
fn move_slide_reorders_pages() {
    // 2026-12-04 新增：页序在 KN.ShowArchive.f3 的 f2 序列里，重排即可
    let Some(deck) = common::sample_deck() else { return };
    let dir = common::temp_dir("move-slide");
    let dst = dir.join("moved.key");
    // 先复制出一份 2 页的样本（原文只有 1 页时用 add-slide 不可靠，这里要求样本 ≥2 页）
    let (code, out, _e) = common::run_kn(&["slides", deck.to_str().unwrap()]);
    if code != 0 { return }
    let pages = out.matches("第 ").count();
    if pages < 2 { return }

    let (code, out, err) = common::run_kn(&["move-slide", deck.to_str().unwrap(), dst.to_str().unwrap(), "2", "1"]);
    assert_eq!(code, 0, "move-slide 失败：{err}\n{out}");
    assert!(out.contains("移到"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}
