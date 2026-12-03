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
