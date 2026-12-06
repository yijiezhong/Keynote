//! kn para-pages：一次读写批量改多页（2026-12-07 性能优化，实测 47×）。
mod common;

#[test]
fn para_pages_writes_once_for_many_pages() {
    let dir = common::temp_dir("parapages");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["para-pages", "tests/samples/样例.key", dst.to_str().unwrap(), "1-10", "--first-line-indent", "40"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("10 页"), "应报告 10 页：{out}");
    // 文件必须仍可解析且页数不变
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
    let (c3, o3, _e3) = common::run_kn(&["outline", dst.to_str().unwrap()]);
    assert_eq!(c3, 0);
    assert!(o3.contains("共 164 页"), "页数应不变：{o3}");
}

#[test]
fn para_pages_rejects_bad_range() {
    let (code, _o, err) = common::run_kn(&["para-pages", "tests/samples/样例.key", "/tmp/ppbad.key", "abc", "--first-line-indent", "40"]);
    assert_ne!(code, 0);
    assert!(err.contains("页范围") || err.contains("整数"), "{err}");
    let _ = std::fs::remove_file("/tmp/ppbad.key");
}

#[test]
fn para_pages_rejects_out_of_range_page() {
    let (code, _o, err) = common::run_kn(&["para-pages", "tests/samples/样例.key", "/tmp/ppbad2.key", "160-200", "--first-line-indent", "40"]);
    assert_ne!(code, 0, "超出页数应报错");
    assert!(err.contains("越界"), "{err}");
    let _ = std::fs::remove_file("/tmp/ppbad2.key");
}

/// para-pages 支持 --fill（段落背景色）与 --align。
#[test]
fn para_pages_supports_fill_and_align() {
    let dir = common::temp_dir("parapages-fill");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["para-pages", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "1-1", "--fill", "#FFEEAA", "--align", "center"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("1 页"), "{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}
