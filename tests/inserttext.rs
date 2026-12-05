//! insert-text：插入文本框（需要 Keynote）。
mod common;

use std::sync::Mutex;

/// 两个测试都通过 AppleScript 操作 Keynote，并行会互相干扰（实测文字丢失）——串行化。
static KEYNOTE_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn insert_text_runs() {
    let _guard = KEYNOTE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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

/// 回归（2026-12-05）：insert-text 的文本框再改样式——Keynote 不再 -609，
/// 且 shape 的 shape_properties.paragraph_style 会被更新（渲染入口）。
#[test]
fn insert_text_then_text_style_keeps_file_valid() {
    let _guard = KEYNOTE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/标准验证样本.key");
    if !p.exists() { return }
    let dir = common::temp_dir("insert-text-style");
    let dst = dir.join("out.key");
    let (code, _out, _err) = common::run_kn(&[
        "insert-text", p.to_str().unwrap(), dst.to_str().unwrap(), "1", "100", "450", "400", "120", "样式测试",
    ]);
    if code != 0 { return }
    let (_, refs, _) = common::run_kn(&["refs", dst.to_str().unwrap()]);
    let shape_ref = refs
        .lines()
        .filter(|l| l.contains("shape"))
        .last()
        .and_then(|l| l.split_whitespace().next())
        .unwrap_or("")
        .to_string();
    if shape_ref.is_empty() { return }
    let dst2 = dir.join("out2.key");
    let (code2, out2, err2) = common::run_kn(&[
        "text-style", dst.to_str().unwrap(), dst2.to_str().unwrap(), &shape_ref, "--color", "#E63946", "--size", "40",
    ]);
    assert_eq!(code2, 0, "{err2}\n{out2}");
    let (code3, _o, err3) = common::run_kn(&["check", dst2.to_str().unwrap()]);
    assert_eq!(code3, 0, "check 失败：{err3}");
    let (code4, text, err4) = common::run_kn(&["text-get", dst2.to_str().unwrap(), &shape_ref]);
    assert_eq!(code4, 0, "{err4}");
    assert!(text.contains("样式测试"), "文字丢失：{text}");
}
