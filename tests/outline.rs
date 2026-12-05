//! 大纲导出。
mod common;

#[test]
fn outline_json() {
    let Some(d) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["outline", d.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("不是 JSON");
    let arr = v.as_array().unwrap();
    assert!(!arr.is_empty());
    assert!(arr[0].get("title").is_some());
    assert!(arr[0].get("page").is_some());
}

/// 2026-12-05 新增：outline --md --notes 应输出 `> 备注：…`。
#[test]
fn outline_md_with_notes() {
    let p = "tests/samples/标准验证样本.key";
    let dir = common::temp_dir("outline-notes");
    let dst = dir.join("note.key");
    let (code, _o, _e) = common::run_kn(&["append-note", p, dst.to_str().unwrap(), "1", "页备注测试"]);
    if code != 0 { return }
    let (c2, out, err) = common::run_kn(&["outline", dst.to_str().unwrap(), "--md", "--notes"]);
    assert_eq!(c2, 0, "{err}");
    assert!(out.contains("> 备注：页备注测试"), "{out}");
}

/// 2026-12-05 新增：outline --md --numbers 带页码。
#[test]
fn outline_md_numbers() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, err) = common::run_kn(&["outline", p, "--md", "--numbers"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("## 1. 标准验证样本"), "{out}");
}
