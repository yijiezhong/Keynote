//! 环境自检。
mod common;

#[test]
fn doctor_reports_environment() {
    let (code, out, err) = common::run_kn(&["doctor"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("kn "), "{out}");
    assert!(out.contains("descriptor"), "{out}");
    assert!(out.contains("Keynote"), "{out}");
    assert!(out.contains("Pillow"), "{out}");
    assert!(out.contains("swiftc"), "{out}");
}
