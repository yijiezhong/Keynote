//! kn char-pages：一次读写批量改多页字符样式（2026-12-07，同 para-pages 思路）。
mod common;

#[test]
fn char_pages_updates_many_pages() {
    let dir = common::temp_dir("charpages");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["char-pages", "tests/samples/样例.key", dst.to_str().unwrap(), "1-10", "--size", "20"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("10 页"), "应报告 10 页：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
    let (c3, o3, _e3) = common::run_kn(&["outline", dst.to_str().unwrap()]);
    assert!(o3.contains("共 164 页"), "页数应不变：{o3}");
}

#[test]
fn char_pages_supports_color_and_bold() {
    let dir = common::temp_dir("charpages-color");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["char-pages", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "1-1", "--color", "#FF0000", "--bold"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("1 页"), "{out}");
}

#[test]
fn char_pages_rejects_bad_range() {
    let (code, _o, err) = common::run_kn(&["char-pages", "tests/samples/样例.key", "/tmp/cpbad.key", "abc", "--size", "20"]);
    assert_ne!(code, 0);
    assert!(err.contains("页范围") || err.contains("整数"), "{err}");
    let _ = std::fs::remove_file("/tmp/cpbad.key");
}
