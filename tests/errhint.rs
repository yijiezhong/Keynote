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

/// 命令拼错时应给建议（2026-12-08 新增）。
#[test]
fn misspelled_command_suggests() {
    for (typo, expect) in [("tabel", "table"), ("chartt", "chart"), ("outlin", "outline"), ("shapee", "shape")] {
        let (_c, _o, err) = common::run_kn(&[typo]);
        assert!(err.contains("未知命令"), "{typo} 应报未知命令：{err}");
        assert!(err.contains(expect), "{typo} 应建议 {expect}：{err}");
    }
}

/// 完全无关的命令应显示完整帮助，不给乱猜的建议。
#[test]
fn unrelated_command_shows_usage() {
    let (c, out, err) = common::run_kn(&["xyzabc"]);
    assert_ne!(c, 0);
    let text = format!("{out}{err}");
    assert!(text.contains("最常用") || text.contains("完整命令列表"), "应显示帮助：{text}");
    assert!(!text.contains("是否想用"), "无关命令不应给建议：{text}");
}

/// list-style 是「套用列表样式」的清晰别名（2026-12-08 新增）。
#[test]
fn list_style_alias_has_usage() {
    let (c, _o, err) = common::run_kn(&["list-style"]);
    assert_ne!(c, 0);
    assert!(err.contains("用法"), "{err}");
    assert!(err.contains("列表样式"), "{err}");
}

/// list 仍保持原行为（列 zip 条目，双语义兼容）。
#[test]
fn list_still_lists_zip() {
    let (c, out, err) = common::run_kn(&["list", "tests/samples/标准验证样本.key"]);
    assert_eq!(c, 0, "{err}");
    assert!(out.contains("Index") || out.contains("iwa") || !out.is_empty(), "{out}");
}

/// 未知属性应列出支持的属性（2026-12-08 补全）。
#[test]
fn unknown_shape_attr_lists_supported() {
    let (_c, _o, err) = common::run_kn(&["shape", "tests/samples/对照-形状阴影.key", "/tmp/eh4.key", "slide:1/shape/0", "bogus=1"]);
    assert!(err.contains("未知形状属性"), "{err}");
    assert!(err.contains("支持"), "应列出支持项：{err}");
    assert!(err.contains("opacity") && err.contains("stroke-width"), "应含具体属性名：{err}");
    let _ = std::fs::remove_file("/tmp/eh4.key");
}

#[test]
fn unknown_slide_attr_lists_supported() {
    let (_c, _o, err) = common::run_kn(&["slide", "tests/samples/标准验证样本.key", "/tmp/eh5.key", "slide:1", "bogus=1"]);
    assert!(err.contains("未知幻灯片属性"), "{err}");
    assert!(err.contains("bg"), "应列出 bg 等：{err}");
    let _ = std::fs::remove_file("/tmp/eh5.key");
}

/// stroke-dash 报错应说清格式（2026-12-08 改进）。
#[test]
fn stroke_dash_error_explains_format() {
    let (_c, _o, err) = common::run_kn(&["shape", "tests/samples/对照-形状阴影.key", "/tmp/eh6.key", "slide:1/shape/0", "stroke-dash=dash"]);
    assert!(err.contains("虚线长度不是数字"), "{err}");
    assert!(err.contains("6,4"), "应给格式示例：{err}");
    let _ = std::fs::remove_file("/tmp/eh6.key");
}
