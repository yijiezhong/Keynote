//! 参数用错命令时的跨命令提示（2026-12-08 新增）。
mod common;

#[test]
fn para_suggests_text_style_for_char_arg() {
    let (_c, _o, err) = common::run_kn(&["para", "tests/samples/标准验证样本.key", "/tmp/eh1.key", "slide:1/body", "--size", "20"]);
    assert!(err.contains("字符属性"), "应提示是字符属性：{err}");
    assert!(err.contains("text-style"), "应指向 text-style：{err}");
    let _ = std::fs::remove_file("/tmp/eh1.key");
}

#[test]
fn text_style_suggests_para_for_para_arg() {
    let (_c, _o, err) = common::run_kn(&["text-style", "tests/samples/标准验证样本.key", "/tmp/eh2.key", "slide:1/body", "--align", "center"]);
    assert!(err.contains("段落属性"), "应提示是段落属性：{err}");
    assert!(err.contains("kn para"), "应指向 kn para：{err}");
    let _ = std::fs::remove_file("/tmp/eh2.key");
}

#[test]
fn unknown_arg_without_hint_still_errors() {
    let (_c, _o, err) = common::run_kn(&["para", "tests/samples/标准验证样本.key", "/tmp/eh3.key", "slide:1/body", "--bogus", "x"]);
    assert!(err.contains("未知参数"), "{err}");
    assert!(!err.contains("请用"), "无对应提示时不应硬编：{err}");
    let _ = std::fs::remove_file("/tmp/eh3.key");
}
