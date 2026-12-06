//! kn diff --summary：只看统计不列对象（2026-12-08 新增）。
mod common;

#[test]
fn diff_summary_only_totals() {
    let dir = common::temp_dir("diff-summary");
    let mid = dir.join("mid.key");
    let (c1, _o1, e1) = common::run_kn(&["para", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "slide:1/body", "--first-line-indent", "40"]);
    assert_eq!(c1, 0, "{e1}");

    // 完整输出应含对象行
    let (c2, full, _e2) = common::run_kn(&["diff", "tests/samples/标准验证样本.key", mid.to_str().unwrap()]);
    assert_eq!(c2, 0);
    assert!(full.contains('~') || full.contains('+'), "完整输出应有对象行：{full}");

    // summary 只应有统计行
    let (c3, sum, _e3) = common::run_kn(&["diff", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "--summary"]);
    assert_eq!(c3, 0);
    assert!(sum.contains("差异："), "应有统计行：{sum}");
    assert!(!sum.contains("（仅右侧存在）"), "summary 不应列对象：{sum}");
    assert!(sum.lines().count() <= 2, "summary 应只有统计行：{sum}");
}

#[test]
fn diff_summary_detects_no_change() {
    let (code, out, _e) = common::run_kn(&["diff", "tests/samples/标准验证样本.key", "tests/samples/标准验证样本.key", "--summary"]);
    assert_eq!(code, 0);
    assert!(out.contains("新增 0") && out.contains("修改 0"), "同一文件应无差异：{out}");
}

/// --type 过滤：只显示类型名含该子串的对象（2026-12-08 补测）。
#[test]
fn diff_type_filter() {
    let dir = common::temp_dir("diff-type");
    let mid = dir.join("mid.key");
    let (c1, _o1, e1) = common::run_kn(&["para", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "slide:1/body", "--first-line-indent", "40"]);
    assert_eq!(c1, 0, "{e1}");

    let (c2, para_only, _e2) = common::run_kn(&["diff", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "--type", "Paragraph"]);
    assert_eq!(c2, 0);
    assert!(para_only.contains("ParagraphStyleArchive"), "应只含段落样式：{para_only}");
    assert!(!para_only.contains("StorageArchive"), "不应含 Storage：{para_only}");

    let (c3, storage_only, _e3) = common::run_kn(&["diff", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "--type", "Storage"]);
    assert_eq!(c3, 0);
    assert!(storage_only.contains("StorageArchive"), "{storage_only}");
    assert!(!storage_only.contains("ParagraphStyleArchive"), "不应含段落样式：{storage_only}");
}

/// --page 让「文档级对象（page=0）」始终显示——这是设计，不是 bug（2026-12-08 记录）。
#[test]
fn diff_page_keeps_document_level_objects() {
    let dir = common::temp_dir("diff-page");
    let mid = dir.join("mid.key");
    let (c1, _o1, _e1) = common::run_kn(&["para", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "slide:1/body", "--first-line-indent", "40"]);
    assert_eq!(c1, 0);

    let (c2, p1, _e2) = common::run_kn(&["diff", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "--page", "1", "--summary"]);
    assert_eq!(c2, 0);
    let (c3, p9, _e3) = common::run_kn(&["diff", "tests/samples/标准验证样本.key", mid.to_str().unwrap(), "--page", "9", "--summary"]);
    assert_eq!(c3, 0);
    // 改的是段落样式（文档级），所以 --page 1 和 --page 9 结果相同
    assert_eq!(p1.trim(), p9.trim(), "文档级对象的差异不受 --page 影响：{p1} vs {p9}");
}
