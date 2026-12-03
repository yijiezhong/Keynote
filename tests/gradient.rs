//! 幻灯片渐变背景：至少不能写坏文件。
mod common;

#[test]
fn slide_gradient_keeps_file_valid() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let dir = common::temp_dir("slide-grad");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["slide", p.to_str().unwrap(), dst.to_str().unwrap(), "slide:1", "bg-gradient=#FF6B6B,#4ECDC4"]);
    if code == 0 {
        assert!(out.contains("已写出"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}
