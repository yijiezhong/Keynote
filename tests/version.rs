//! 版本命令。
mod common;

#[test]
fn version_prints() {
    let (code, out, err) = common::run_kn(&["version"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("kn "), "{out}");
    assert!(out.contains("descriptor"), "{out}");
}
