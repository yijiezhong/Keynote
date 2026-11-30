//! 表格属性：结构、表头表尾、行高列宽、交替行色。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck_table()
}

fn first_table(p: &std::path::Path) -> Option<String> {
    let (code, out, _e) = common::run_kn(&["tables", p.to_str().unwrap()]);
    if code != 0 { return None }
    let line = out.lines().find(|l| l.contains("ident="))?;
    let id = line.split("ident=").nth(1)?.split_whitespace().next()?.to_string();
    Some(format!("table:{id}"))
}

#[test]
fn structure_props() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "header-rows=1", "row-height=44", "name=命令行表格",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");

    let (code, props, _e) = common::run_kn(&["table-props", dst.to_str().unwrap(), &t]);
    assert_eq!(code, 0);
    assert!(props.contains("命令行表格"), "名称未生效：{props}");
    assert!(props.contains("44"), "行高未生效");
}

#[test]
fn banded_rows_and_fill() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-band");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "banded-rows=on", "banded-fill=#F2F2F7",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn unknown_prop_rejected() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知表格属性"), "{err}");
    assert!(!dst.exists());
}

#[test]
fn table_text_and_fill_style() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-style");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "text-size=18", "text-color=#1D1D1F", "fill=#F2F2F7",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
    assert!(out.contains("表格文字"), "{out}");
}

#[test]
fn table_style_rejects_unknown() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-style-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "table-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知表格样式属性"), "{err}");
}

#[test]
fn table_name_visible() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-name");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "name=标题甲", "name-visible=on", "name-height=40",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, props, _e) = common::run_kn(&["table-props", dst.to_str().unwrap(), &t]);
    assert_eq!(code, 0);
    assert!(props.contains("标题甲"), "{props}");
    assert!(props.contains("\"table_name_enabled\": true"), "{props}");
}

#[test]
fn hidden_rows_and_cols() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-hidden");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "hidden-rows=1", "hidden-cols=1",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, props, _e) = common::run_kn(&["table-props", dst.to_str().unwrap(), &t]);
    assert_eq!(code, 0);
    assert!(props.contains("\"number_of_hidden_rows\": 1"), "{props}");
}
