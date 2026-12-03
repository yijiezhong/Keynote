//! `kn images --page` 与 `kn del-image`。

mod common;

#[test]
fn images_page_filter() {
    let Some(deck) = common::sample_deck_image() else { return };
    let (code, out_all, _e) = common::run_kn(&["images", deck.to_str().unwrap()]);
    assert_eq!(code, 0);
    let (code, out_p1, err) = common::run_kn(&["images", deck.to_str().unwrap(), "--page", "1"]);
    assert_eq!(code, 0, "images --page 失败：{err}");
    let all = out_all.lines().filter(|l| l.contains("data=")).count();
    let p1 = out_p1.lines().filter(|l| l.contains("data=")).count();
    assert!(p1 <= all, "第 1 页图片数不应超过总数（{p1} > {all}）");
}

#[test]
fn del_image_removes_from_page() {
    let Some(deck) = common::sample_deck_image() else { return };
    let (code, out, _e) = common::run_kn(&["images", deck.to_str().unwrap(), "--page", "1"]);
    assert_eq!(code, 0);
    // 从输出里取第一个 ident
    let ident = out.lines()
        .find(|l| l.contains("data="))
        .and_then(|l| l.split_whitespace().next())
        .map(|s| s.to_string());
    let Some(ident) = ident else { return };
    let dir = common::temp_dir("del-image");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["del-image", deck.to_str().unwrap(), dst.to_str().unwrap(), "1", &ident]);
    assert_eq!(code, 0, "del-image 失败：{err}");
    let (_, out2, _e2) = common::run_kn(&["images", dst.to_str().unwrap(), "--page", "1"]);
    assert!(!out2.contains(&ident), "删除后第 1 页不应再有 {ident}");
}
