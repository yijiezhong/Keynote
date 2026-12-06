//! kn chart-style --fill：系列填充色（A 档：309861 像素变化 7.75%）。
mod common;

const S: &str = "tests/samples/图表标签样本.key";
const C: &str = "chart:2655295";

#[test]
fn chart_style_fill_keeps_file_valid() {
    let dir = common::temp_dir("chartfill");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart-style", S, dst.to_str().unwrap(), C, "0", "--fill", "#FF0000"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn chart_style_rejects_series_out_of_range() {
    let dir = common::temp_dir("chartfill-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["chart-style", S, dst.to_str().unwrap(), C, "99", "--fill", "#FF0000"]);
    assert_ne!(code, 0);
    assert!(err.contains("越界"), "{err}");
}

/// table-format percent：数字格变百分比（A 档：4 → 400%）。
#[test]
fn table_format_percent_changes_cell() {
    let dir = common::temp_dir("tableformat");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-format", "tests/samples/对照-同格红.key", dst.to_str().unwrap(), "slide:1/table/1", "2", "1", "percent",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("percent"), "应报告 percent：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

/// table-format currency：货币格式（A 档：4 → ¥4.00）。
#[test]
fn table_format_currency_changes_cell() {
    let dir = common::temp_dir("tableformat-cur");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-format", "tests/samples/对照-同格红.key", dst.to_str().unwrap(),
        "slide:1/table/1", "2", "1", "currency", "--currency", "CNY", "--decimals", "2",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("currency"), "应报告 currency：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

/// --stroke 此前被静默丢弃（报告成功但无效果），现应明确报错。
#[test]
fn chart_style_stroke_reports_unsupported() {
    let dir = common::temp_dir("chartstyle-stroke");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["chart-style", S, dst.to_str().unwrap(), C, "0", "--stroke", "#FF0000"]);
    assert_ne!(code, 0, "应报错而不是静默成功");
    assert!(err.contains("--stroke 暂未实现"), "{err}");
}

/// table-format date：日期格式（A 档：4 → 2001/1/1）。
#[test]
fn table_format_date_changes_cell() {
    let dir = common::temp_dir("tableformat-date");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-format", "tests/samples/对照-同格红.key", dst.to_str().unwrap(),
        "slide:1/table/1", "2", "1", "date", "--date-format", "y/M/d",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("date"), "应报告 date：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}
