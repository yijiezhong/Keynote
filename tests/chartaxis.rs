//! chart-axis --color：坐标轴/网格线颜色（A 档：导出图网格线变红）。
mod common;

#[test]
fn chart_axis_color_writes_and_keeps_valid() {
    let dir = common::temp_dir("chartaxis");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "chart-axis", "tests/samples/图表标签样本.key", dst.to_str().unwrap(),
        "chart:2655295", "value", "--color", "#FF0000",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn chart_axis_rejects_bad_kind() {
    let dir = common::temp_dir("chartaxis-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "chart-axis", "tests/samples/图表标签样本.key", dst.to_str().unwrap(),
        "chart:2655295", "bogus", "--color", "#FF0000",
    ]);
    assert_ne!(code, 0, "非法轴类型应报错");
    assert!(err.contains("value") || err.contains("category"), "{err}");
}
