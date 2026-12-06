//! 非法数字参数必须报错，不能静默变默认值（2026-12-07 修）。
mod common;

const S: &str = "tests/samples/标准验证样本.key";

#[test]
fn dropcap_rejects_bad_lines() {
    let (code, _o, err) = common::run_kn(&["dropcap", S, "/tmp/av1.key", "slide:1/body", "on", "abc"]);
    assert_ne!(code, 0, "非法行数应报错");
    assert!(err.contains("行数不是整数"), "{err}");
    let _ = std::fs::remove_file("/tmp/av1.key");
}

#[test]
fn export_png_rejects_bad_dpi() {
    let (code, _o, err) = common::run_kn(&["export-png", S, "/tmp/av2", "abc"]);
    assert_ne!(code, 0, "非法 dpi 应报错");
    assert!(err.contains("dpi 不是整数"), "{err}");
    let _ = std::fs::remove_dir_all("/tmp/av2");
}

#[test]
fn dropcap_accepts_valid_lines() {
    let dir = common::temp_dir("argvalid");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["dropcap", S, dst.to_str().unwrap(), "slide:1/body", "on", "2"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("首字下沉"), "{out}");
}
