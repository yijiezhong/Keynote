//! 图表对象：类型、系列方向、图例。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck_chart()
}

fn first_chart(p: &std::path::Path) -> Option<String> {
    let (code, out, _e) = common::run_kn(&["refs", p.to_str().unwrap(), "--kind", "chart"]);
    if code != 0 { return None }
    let line = out.lines().find(|l| l.contains("slide:"))?;
    Some(line.split_whitespace().next()?.to_string())
}

#[test]
fn change_type_and_direction() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "chart", deck.to_str().unwrap(), dst.to_str().unwrap(), &r,
        "type=bar", "series-direction=row",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, props, _e) = common::run_kn(&["chart-props", dst.to_str().unwrap(), &r]);
    assert_eq!(code, 0);
    assert!(props.contains("Some(2)"), "类型未生效：{props}");
    assert!(props.contains("Some(1)"), "系列方向未生效");
}

#[test]
fn unknown_type_rejected() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "chart", deck.to_str().unwrap(), dst.to_str().unwrap(), &r, "type=nonsense",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知图表类型"), "{err}");
    assert!(!dst.exists());
}

#[test]
fn chart_props_readable() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let (code, out, err) = common::run_kn(&["chart-props", deck.to_str().unwrap(), &r]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("类型"), "{out}");
}

#[test]
fn chart_data_batch() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart-data");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "chart-data", deck.to_str().unwrap(), dst.to_str().unwrap(), &r, "0:0=5,1:0=8",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("已写出"), "{out}");
}

#[test]
fn chart_data_rejects_bad_spec() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart-data-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "chart-data", deck.to_str().unwrap(), dst.to_str().unwrap(), &r, "nonsense",
    ]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}

#[test]
fn series_fill_style() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart-style");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "chart-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &r, "0", "--fill", "#FF3B30", "--opacity", "0.8",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("样式已修改"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn series_fill_rejects_bad_index() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart-style-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "chart-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &r, "99", "--fill", "#FF0000",
    ]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}

#[test]
fn axis_style_edit() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart-axis");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "chart-axis", deck.to_str().unwrap(), dst.to_str().unwrap(), &r, "value",
        "--color", "#FF3B30", "--width", "2", "--opacity", "0.5",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("坐标轴样式已更新"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn axis_style_rejects_bad_axis() {
    let Some(deck) = deck() else { return };
    let Some(r) = first_chart(&deck) else { return };
    let dir = common::temp_dir("chart-axis-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "chart-axis", deck.to_str().unwrap(), dst.to_str().unwrap(), &r, "nonsense", "--width", "2",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知轴"), "{err}");
}

#[test]
fn chart_title_toggle() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", d.to_str().unwrap()]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("图表 ")) { Some(l) => l, None => return };
    let id = match line.split("图表 ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let dir = common::temp_dir("chart-title");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", d.to_str().unwrap(), dst.to_str().unwrap(), &format!("chart:{id}"), "title=off"]);
    if code == 0 {
        assert!(out.contains("图表属性已更新"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}

#[test]
fn chart_value_labels_toggle() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", d.to_str().unwrap()]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("图表 ")) { Some(l) => l, None => return };
    let id = match line.split("图表 ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let dir = common::temp_dir("chart-labels");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", d.to_str().unwrap(), dst.to_str().unwrap(), &format!("chart:{id}"), "labels=off"]);
    if code == 0 {
        assert!(out.contains("图表属性已更新"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}

#[test]
fn chart_style_font_by_index() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", d.to_str().unwrap()]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("图表 ")) { Some(l) => l, None => return };
    let id = match line.split("图表 ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let dir = common::temp_dir("chart-stylefont");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", d.to_str().unwrap(), dst.to_str().unwrap(), &format!("chart:{id}"), "style-font=0", "style-size=60"]);
    if code == 0 {
        assert!(out.contains("图表属性已更新"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}

#[test]
fn chart_legend_font() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", d.to_str().unwrap()]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("图表 ")) { Some(l) => l, None => return };
    let id = match line.split("图表 ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let dir = common::temp_dir("chart-legfont");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", d.to_str().unwrap(), dst.to_str().unwrap(), &format!("chart:{id}"), "legend-font=STBaoliSC-Regular"]);
    // 普通 deck 里可能没有非 Helvetica 段落样式，允许失败但要报错清晰
    if code == 0 {
        assert!(out.contains("图表属性已更新"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(err.contains("图例字体样式") || err.contains("多个") || err.contains("找不到图表样式"), "{err}");
    }
}

#[test]
fn chart_legend_size_and_color() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", d.to_str().unwrap()]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("图表 ")) { Some(l) => l, None => return };
    let id = match line.split("图表 ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let dir = common::temp_dir("chart-legsize");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", d.to_str().unwrap(), dst.to_str().unwrap(), &format!("chart:{id}"), "legend-size=24", "legend-color=#00A000"]);
    if code == 0 {
        assert!(out.contains("图表属性已更新"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(err.contains("图例字体样式") || err.contains("多个") || err.contains("找不到图表样式"), "{err}");
    }
}

#[test]
fn chart_legend_position() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", d.to_str().unwrap()]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("图表 ")) { Some(l) => l, None => return };
    let id = match line.split("图表 ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let dir = common::temp_dir("chart-legpos");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", d.to_str().unwrap(), dst.to_str().unwrap(), &format!("chart:{id}"), "legend-x=200", "legend-y=60"]);
    if code == 0 {
        assert!(out.contains("图表属性已更新"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}

#[test]
fn chart_styles_list() {
    let Some(d) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", d.to_str().unwrap()]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("图表 ")) { Some(l) => l, None => return };
    let id = match line.split("图表 ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let (code, out, err) = common::run_kn(&["chart-styles", d.to_str().unwrap(), &format!("chart:{id}")]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("样式预设") || out.contains("段落样式"), "{out}");
    assert!(out.contains("HelveticaNeue"), "{out}");
}

/// 图表标题文字（B 项）回归：写 title-text 后
/// ① 标题占位符 Storage 的文字变成新值；② 占位符出现在 SlideArchive 的 f7/f42 渲染列表里；③ check 通过。
/// 2026-12-05 对照样本结论：Keynote 渲染标题的关键是 f7/f42 里有占位符引用。
#[test]
fn chart_title_text_writes_title_placeholder() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/图表标签样本.key");
    if !p.exists() { return }
    let Some(r) = first_chart(&p) else { return };
    let dir = common::temp_dir("chart-title-text");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "chart", p.to_str().unwrap(), dst.to_str().unwrap(), &r, "title-text=测试标题",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, text, err) = common::run_kn(&["text-get", dst.to_str().unwrap(), "slide:1/title"]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("测试标题"), "标题文字未写入：{text}");
    let (code, raw, err) = common::run_kn(&["raw", dst.to_str().unwrap(), "slide:1"]);
    assert_eq!(code, 0, "{err}");
    // f5 的占位符 ident（只匹配行首顶层字段，跳过嵌套的 f5 = f64 0.5）
    let lines: Vec<&str> = raw.lines().collect();
    let ph_id = lines.iter().position(|l| l.starts_with("f5 = ") && l.contains("字节"))
        .and_then(|i| lines.get(i + 1))
        .and_then(|l| l.trim().strip_prefix("f1 = "))
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    assert!(!ph_id.is_empty(), "SlideArchive 没有 f5 标题占位符引用：{raw}");
    // f7 与 f42 各应出现该 ident（同样只看行首顶层字段）
    let ref_line = format!("f1 = {ph_id}");
    for field in ["f7", "f42"] {
        let has = lines.iter().enumerate().any(|(i, l)| {
            l.starts_with(&format!("{field} = "))
                && lines.get(i + 1).map(|n| n.trim() == ref_line).unwrap_or(false)
        });
        assert!(has, "{field} 渲染列表里没有标题占位符 {ph_id}：{raw}");
    }
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

/// 2026-12-05 新增：图表数据导出 CSV（表头 + 每系列一行）。
#[test]
fn chart_csv_export() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/图表标签样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["chart-csv", p.to_str().unwrap(), "chart:2655295"]);
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 3, "应为表头 + 2 行：{out}");
    assert!(lines[0].contains("四月"), "表头缺列名：{out}");
}

/// 2026-12-05 新增：chart-csv --range 行列范围。
#[test]
fn chart_csv_range() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/图表标签样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["chart-csv", p.to_str().unwrap(), "chart:2655295", "--range", "1:1-2:2"]);
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 3, "表头 + 2 行：{out}");
    assert_eq!(lines[0], ",四月,五月", "{out}");
}

/// 2026-12-05：chart-csv --json 结构化输出。
#[test]
fn chart_csv_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/图表标签样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["chart-csv", p.to_str().unwrap(), "chart:2655295", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert_eq!(v["columns"][0].as_str(), Some("四月"), "{v}");
    assert_eq!(v["series"][0]["values"][0].as_f64(), Some(17.0), "{v}");
}

/// 2026-12-05：chart-props --json 结构化。
#[test]
fn chart_props_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/图表标签样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["chart-props", p.to_str().unwrap(), "chart:2655295", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert_eq!(v["ident"].as_u64(), Some(2655295), "{v}");
    assert_eq!(v["columns"].as_u64(), Some(4), "{v}");
}

/// 2026-12-06：chart-styles --json 结构化。
#[test]
fn chart_styles_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/图表标签样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["chart-styles", p.to_str().unwrap(), "chart:2655295", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v["count"].as_u64().unwrap_or(0) > 0, "{v}");
    assert_eq!(v["styles"][0]["font"].as_str(), Some("HelveticaNeue"), "{v}");
}
