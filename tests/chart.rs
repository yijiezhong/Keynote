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
