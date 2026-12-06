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
