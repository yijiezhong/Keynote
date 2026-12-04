//! insert-text：插入文本框（需要 Keynote）。
mod common;

#[test]
fn insert_text_runs() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/标准验证样本.key");
    if !p.exists() { return }
    let dir = common::temp_dir("insert-text");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "insert-text", p.to_str().unwrap(), dst.to_str().unwrap(), "1", "100", "450", "400", "120", "测试文本框",
    ]);
    if code == 0 {
        assert!(out.contains("文本框"), "{out}");
        let (code2, refs, err2) = common::run_kn(&["refs", dst.to_str().unwrap()]);
        assert_eq!(code2, 0, "refs 失败：{err2}");
        assert!(refs.contains("shape"), "插入后应有 shape：{refs}");
        let (code3, _o, err3) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code3, 0, "check 失败：{err3}");
    } else {
        // 没有 Keynote 或 AppleScript 超时：只要求报错清晰
        assert!(!err.is_empty(), "失败时应给出错误信息");
    }
}
