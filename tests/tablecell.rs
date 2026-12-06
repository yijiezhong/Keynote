//! table-cell-style：单格文字颜色（2026-12-06 逆向确认的 styleTable 机制）。
mod common;

fn sample() -> &'static str {
    "tests/samples/对照-同格红.key"
}

/// 把第 1 行第 2 列改成绿色，读回该样式的 font_color。
#[test]
fn table_cell_style_sets_color() {
    let dir = common::temp_dir("tablecell");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-cell-style", sample(), dst.to_str().unwrap(), "slide:1/table/1", "1", "2", "color=#00CC00",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("样式键"), "应报告样式键：{out}");

    // 从输出里取样式 ident
    let style_id: u64 = out
        .split("样式 #")
        .nth(1)
        .and_then(|s| s.split(['，', ' ', '\n']).next())
        .and_then(|s| s.parse().ok())
        .expect("应能解析样式 ident");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{style_id}"), "char_properties.font_color"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("\"g\":0.8") || o2.contains("\"g\":0.8000"), "绿色应写入：{o2}");
    assert!(o2.contains("\"r\":0") || o2.contains("\"r\":0.0"), "红色通道应为 0：{o2}");
}

/// 行号越界应报错。
#[test]
fn table_cell_style_rejects_bad_row() {
    let dir = common::temp_dir("tablecell-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table-cell-style", sample(), dst.to_str().unwrap(), "slide:1/table/1", "99", "1", "color=#FF0000",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("行越界") || err.contains("越界"), "{err}");
}

/// size 属性也能写入。
#[test]
fn table_cell_style_sets_size() {
    let dir = common::temp_dir("tablecell-size");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-cell-style", sample(), dst.to_str().unwrap(), "slide:1/table/1", "1", "2", "size=40",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let style_id: u64 = out.split("样式 #").nth(1)
        .and_then(|s| s.split(['，', ' ', '\n']).next())
        .and_then(|s| s.parse().ok()).expect("应能解析样式 ident");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{style_id}"), "char_properties.font_size"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("40"), "字号应为 40：{o2}");
}

/// table-cell-info：红字格应报告样式键 1，普通格报告键 0。
#[test]
fn table_cell_info_reports_style_key() {
    let (code, out, err) = common::run_kn(&["table-cell-info", sample(), "slide:1/table/1", "1", "2"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("样式键 1"), "红字格应是键 1：{out}");
    assert!(out.contains("7035952"), "应报告样式 ident：{out}");

    let (c2, o2, _e2) = common::run_kn(&["table-cell-info", sample(), "slide:1/table/1", "2", "1"]);
    assert_eq!(c2, 0);
    assert!(o2.contains("样式键 0"), "普通格应是键 0：{o2}");
}
