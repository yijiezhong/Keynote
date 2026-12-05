//! 文本对象：读取、写入、字符样式、段落样式。
mod common;

use std::fs;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck()
}

fn rich() -> Option<std::path::PathBuf> {
    common::sample_deck_rich()
}

#[test]
fn read_placeholder_text() {
    let Some(k) = deck() else { return };
    let (code, out, err) = common::run_kn(&["text-get", k.to_str().unwrap(), "slide:1/title"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.trim().is_empty(), "标题不应为空");
}

#[test]
fn write_text_and_read_back() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "text-set", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title", "命令行写入的标题",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = common::run_kn(&["text-get", dst.to_str().unwrap(), "slide:1/title"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out.trim(), "命令行写入的标题");
}

#[test]
fn char_style_creates_new_object() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-style");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "text-style", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title",
        "--size", "88", "--bold", "--color", "#FF0000",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    // 2026-12-05 起 slide:N/title|body 走「新建段落样式 + f46」实现
    assert!(out.contains("段落样式") || out.contains("字符样式"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "写后 check 失败：{err}");
}

#[test]
fn paragraph_style_creates_new_object() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("para");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "para", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title",
        "--align", "center", "--line-spacing", "1.15",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("段落样式"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "写后 check 失败：{err}");
}

#[test]
fn substr_only_affects_slice() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-sub");
    let dst = dir.join("out.key");
    let text = {
        let (_, out, _) = common::run_kn(&["text-get", k.to_str().unwrap(), "slide:1/title"]);
        out.trim().to_string()
    };
    if text.is_empty() { return }
    let sub: String = text.chars().take(2).collect();
    let (code, _o, err) = common::run_kn(&[
        "text-style", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title",
        "--color", "#00AA00", "--substr", &sub,
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(fs::metadata(&dst).unwrap().len() > 0);
}

#[test]
fn columns_on_text_box() {
    let Some(d) = rich() else { return };
    let dir = common::temp_dir("text-col");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "columns", d.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "2", "24",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("分栏"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn apply_list_style() {
    let Some(k) = deck() else { return };
    let (_, styles, _e) = common::run_kn(&["styles", k.to_str().unwrap()]);
    let line = match styles.lines().find(|l| l.contains("列表")) { Some(l) => l, None => return };
    let id = match line.split_whitespace().next() { Some(s) => s.to_string(), None => return };
    let dir = common::temp_dir("text-list");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "list", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/body", &id,
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("列表样式"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

/// `kn list <deck>` 的另一种语义：列出 zip 条目。
/// 回归：曾被同名「套用列表样式」分支拦死（退出码 2）。
#[test]
fn list_zip_entries() {
    let Some(k) = deck() else { return };
    let (code, out, err) = common::run_kn(&["list", k.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("entries\t"), "应输出 entries 计数：{out}");
}

/// 参数不完整（3~4 个）时，两条用法都要提示出来。
#[test]
fn list_usage_hint_covers_both_semantics() {
    let (code, _o, err) = common::run_kn(&["list", "a", "b"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("列出 zip 条目"), "缺列条目用法：{err}");
    assert!(err.contains("套用列表样式"), "缺套样式用法：{err}");
}

#[test]
fn set_tab_stops() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-tabs");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "tabs", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/body", "1.0:left,2.5:right:dot",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("制表位"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn drop_cap_toggle() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-dropcap");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "dropcap", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/body", "on", "3",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("首字下沉"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn text_highlight() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-hl");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "text-style", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title",
        "--highlight", "#FFF3B0",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("字符样式"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn text_shadow() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-shadow");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "text-style", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title",
        "--shadow", "--shadow-color", "#000000", "--shadow-offset", "4", "--shadow-radius", "6",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn text_emphasis_marks() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-em");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "text-style", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title", "--emphasis", "•",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn underline_style() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-ul");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "text-style", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title",
        "--underline", "single", "--underline-color", "#FF3B30", "--underline-width", "3",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn text_language_and_direction() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-lang");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "text-style", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/title",
        "--language", "zh-Hans", "--direction", "ltr",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn paragraph_pagination_controls() {
    let Some(k) = deck() else { return };
    let dir = common::temp_dir("text-page");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "para", k.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/body",
        "--keep-next", "--page-break", "--hyphenate",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn unequal_columns() {
    let Some(d) = rich() else { return };
    let dir = common::temp_dir("text-necol");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "columns", d.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "3", "0.2", "--widths", "3,1,1",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn text_props_accept_placeholder_ref() {
    // 2026-12-04 修：placeholder 的样式写回路径是 super.super.style（不是 style）
    let deck = "tests/samples/标准验证样本.key";
    let dir = common::temp_dir("text-placeholder-ref");
    for (cmd, args, want) in [
        ("columns", vec!["slide:1/body", "2"], "分栏"),
        ("dropcap", vec!["slide:1/body", "on", "2"], "首字下沉"),
    ] {
        let dst = dir.join(format!("{cmd}.key"));
        let mut argv = vec![cmd, deck, dst.to_str().unwrap()];
        argv.extend(args);
        let (code, out, err) = common::run_kn(&argv);
        assert_eq!(code, 0, "{cmd} 失败：{err}\n{out}");
        assert!(out.contains(want), "{cmd} 输出缺少「{want}」：{out}");
    }
}

/// 2026-12-05：texts 输出页码（slides_with_ids 映射）。
#[test]
fn texts_outputs_page() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, err) = common::run_kn(&["texts", p, "验证"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第1页"), "应含页码：{out}");
}

/// 2026-12-05：set-text 拒绝 -- 开头的文本（此前会被静默写入）。
#[test]
fn set_text_rejects_flag_form() {
    let p = "tests/samples/标准验证样本.key";
    let (code, _o, err) = common::run_kn(&[
        "set-text", p, "/tmp/kn-settext-test.key", "1", "title", "--force",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("位置参数"), "{err}");
}
