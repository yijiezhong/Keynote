//! search：跨对象文字搜索（StorageArchive）。
mod common;

fn deck() -> &'static str { "tests/samples/标准验证样本.key" }

#[test]
fn search_finds_text() {
    let (code, out, err) = common::run_kn(&["search", deck(), "验证"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("匹配 2 个"), "{out}");
    assert!(out.contains("标准验证样本"), "{out}");
    assert!(out.contains("第1页"), "应含页码：{out}");
}

#[test]
fn search_empty_keyword_rejected() {
    let (code, _o, err) = common::run_kn(&["search", deck(), ""]);
    assert_ne!(code, 0);
    assert!(err.contains("关键字不能为空"), "{err}");
}

#[test]
fn search_json_output() {
    let (code, out, err) = common::run_kn(&["search", deck(), "验证", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v["count"].as_u64().unwrap_or(0) >= 1, "{v}");
    assert!(v["matches"].as_array().map(|a| !a.is_empty()).unwrap_or(false), "{v}");
}

/// 备注的 storage 也要被搜到，并标出「备注」（NoteArchive.containedStorage 反查）。
#[test]
fn search_labels_note_text() {
    let dir = common::temp_dir("search-note");
    let dst = dir.join("note.key");
    let (code, _o, _e) = common::run_kn(&[
        "append-note", deck(), dst.to_str().unwrap(), "1", "备注里的验证文字",
    ]);
    if code != 0 { return }
    let (c2, out2, e2) = common::run_kn(&["search", dst.to_str().unwrap(), "验证"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out2.contains("备注"), "应标出备注：{out2}");
}

#[test]
fn search_page_limits() {
    let (code, out, err) = common::run_kn(&["search", deck(), "验证", "--page", "1"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第 1 页"), "{out}");
}

#[test]
fn search_page_out_of_range() {
    let (code, _o, err) = common::run_kn(&["search", deck(), "验证", "--page", "5"]);
    assert_ne!(code, 0);
    assert!(err.contains("页码越界"), "{err}");
}

#[test]
fn search_regex() {
    let (code, out, err) = common::run_kn(&["search", deck(), "验证|样本", "--regex"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("匹配"), "{out}");
}

#[test]
fn search_bad_regex() {
    let (code, _o, err) = common::run_kn(&["search", deck(), "[", "--regex"]);
    assert_ne!(code, 0);
    assert!(err.contains("正则无效"), "{err}");
}

/// 批注文本存在 TSD.CommentStorageArchive（不是 StorageArchive），也要能被搜到。
#[test]
fn search_finds_comments() {
    let dir = common::temp_dir("search-comment");
    let dst = dir.join("cm.key");
    let (code, _o, _e) = common::run_kn(&[
        "comment-add", deck(), dst.to_str().unwrap(), "slide:1/title", "批注文字测试",
    ]);
    if code != 0 { return }
    let (c2, out2, e2) = common::run_kn(&["search", dst.to_str().unwrap(), "批注"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out2.contains("批注"), "应搜到批注：{out2}");
}

#[test]
fn search_kind_filter() {
    let (code, out, err) = common::run_kn(&["search", deck(), "验证", "--kind", "正文"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("正文"), "{out}");
}

#[test]
fn search_kind_note_only_empty() {
    let (code, out, _e) = common::run_kn(&["search", deck(), "验证", "--kind", "备注"]);
    assert_eq!(code, 0);
    assert!(out.contains("匹配 0 个"), "{out}");
}

#[test]
fn search_count_only() {
    let (code, out, _e) = common::run_kn(&["search", deck(), "验证", "--count"]);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "2");
}

/// 2026-12-05 新增：目录批量搜索（临时目录放 1 个文件，避免遍历全样本）。
#[test]
fn search_dir_finds_across_files() {
    let dir = common::temp_dir("search-dir");
    let src = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/标准验证样本.key");
    if !src.exists() { return }
    std::fs::copy(&src, dir.join("a.key")).unwrap();
    let (code, out, err) = common::run_kn(&["search-dir", dir.to_str().unwrap(), "验证"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("共搜 1 个文件"), "{out}");
    assert!(out.contains("==="), "{out}");
}
