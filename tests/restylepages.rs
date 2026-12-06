//! kn restyle-pages：一次读写同时改段落+字符（2026-12-07，批量能力最终形态）。
mod common;

#[test]
fn restyle_pages_does_both() {
    let dir = common::temp_dir("restyle");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "restyle-pages", "tests/samples/样例.key", dst.to_str().unwrap(), "1-10",
        "--first-line-indent", "40", "--line-spacing", "1.5", "--size", "20", "--color", "#333333",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("10 页段落"), "应报告段落页数：{out}");
    assert!(out.contains("10 页字符"), "应报告字符页数：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
    let (c3, o3, _e3) = common::run_kn(&["outline", dst.to_str().unwrap()]);
    assert!(o3.contains("共 164 页"), "页数应不变：{o3}");
}

#[test]
fn restyle_pages_only_para() {
    let dir = common::temp_dir("restyle-para");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["restyle-pages", "tests/samples/样例.key", dst.to_str().unwrap(), "1-3", "--first-line-indent", "40"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("3 页段落"), "{out}");
}

#[test]
fn restyle_pages_rejects_bad_range() {
    let (code, _o, err) = common::run_kn(&["restyle-pages", "tests/samples/样例.key", "/tmp/rsbad.key", "x-y", "--size", "20"]);
    assert_ne!(code, 0);
    assert!(err.contains("页范围") || err.contains("整数"), "{err}");
    let _ = std::fs::remove_file("/tmp/rsbad.key");
}

/// --dry-run 只统计不写文件（2026-12-08 新增）。
#[test]
fn restyle_pages_dry_run_writes_nothing() {
    let dir = common::temp_dir("restyle-dry");
    let dst = dir.join("never.key");
    let (code, out, err) = common::run_kn(&[
        "restyle-pages", "tests/samples/样例.key", dst.to_str().unwrap(), "1-5",
        "--first-line-indent", "40", "--dry-run",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("dry-run"), "应说明是 dry-run：{out}");
    assert!(out.contains("5 页"), "应报告会改 5 页：{out}");
    assert!(!dst.exists(), "dry-run 不应创建文件");
}

/// 带 --dry-run 时 --dry-run 本身不应被当成未知参数。
#[test]
fn restyle_pages_dry_run_not_unknown_arg() {
    let (_c, _o, err) = common::run_kn(&[
        "restyle-pages", "tests/samples/样例.key", "/tmp/never2.key", "1-1",
        "--size", "20", "--dry-run",
    ]);
    assert!(!err.contains("未知参数"), "不应报未知参数：{err}");
    let _ = std::fs::remove_file("/tmp/never2.key");
}
