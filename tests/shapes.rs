//! `kn shapes` 命令：列出所有形状。

mod common;

#[test]
fn shapes_lists_all() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["shapes", deck.to_str().unwrap()]);
    assert_eq!(code, 0, "shapes 失败：{err}");
    assert!(out.contains("个形状"), "{out}");
    assert!(out.contains("TSWP.ShapeInfoArchive"), "{out}");
}

#[test]
fn shapes_json_fields() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["shapes", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "shapes --json 失败：{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    let arr = v.as_array().expect("应为数组");
    assert!(!arr.is_empty(), "应有形状");
    let first = &arr[0];
    assert!(first.get("ident").is_some(), "缺 ident");
    assert!(first.get("type").is_some(), "缺 type");
    assert!(first.get("x").is_some(), "缺 x");
}

#[test]
fn shapes_rejects_missing_file() {
    let (code, _o, err) = common::run_kn(&["shapes", "/tmp/不存在-xyz.key"]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}

#[test]
fn shapes_page_filter() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out_all, _e) = common::run_kn(&["shapes", deck.to_str().unwrap()]);
    assert_eq!(code, 0);
    let (code, out_p1, err) = common::run_kn(&["shapes", deck.to_str().unwrap(), "--page", "1"]);
    // 第 1 页可能没有形状，两种都接受
    if code == 0 {
        let all = out_all.lines().filter(|l| l.contains("ShapeInfoArchive")).count();
        let p1 = out_p1.lines().filter(|l| l.contains("ShapeInfoArchive")).count();
        assert!(p1 <= all, "第 1 页形状数不应超过总数（{p1} > {all}）");
    } else {
        assert!(err.contains("没有形状"), "{err}");
    }
}

#[test]
fn shapes_page_out_of_range() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, _o, err) = common::run_kn(&["shapes", deck.to_str().unwrap(), "--page", "9999"]);
    assert_ne!(code, 0);
    assert!(err.contains("越界"), "{err}");
}
