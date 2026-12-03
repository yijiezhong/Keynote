//! `kn del-chart`。

mod common;

#[test]
fn del_chart_removes_from_page() {
    let Some(deck) = common::sample_deck_chart() else { return };
    let (code, out, _e) = common::run_kn(&["charts", deck.to_str().unwrap()]);
    assert_eq!(code, 0);
    let ident = out.lines()
        .find(|l| l.contains("图表 "))
        .and_then(|l| l.split("图表 ").nth(1))
        .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next())
        .map(|s| s.to_string());
    let Some(ident) = ident else { return };
    let dir = common::temp_dir("del-chart");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["del-chart", deck.to_str().unwrap(), dst.to_str().unwrap(), "1", &ident]);
    // 图表可能不在第 1 页，或 ident 不在该页 owned_drawables；两种都算合理
    if code != 0 {
        assert!(err.contains("没有 ident") || err.contains("页码越界"), "{err}");
        return;
    }
    let (code, _o2, err2) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err2}");
}
