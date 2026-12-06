//! kn chart type=：图表类型切换（A 档：column → pie 后导出图变成饼图 24%/76%）。
mod common;

const S: &str = "tests/samples/图表标签样本.key";
const C: &str = "chart:2655295";

#[test]
fn chart_type_switch_keeps_file_valid() {
    let dir = common::temp_dir("charttype");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", S, dst.to_str().unwrap(), C, "type=pie"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn chart_type_rejects_unknown() {
    let dir = common::temp_dir("charttype-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["chart", S, dst.to_str().unwrap(), C, "type=bogus"]);
    assert_ne!(code, 0);
    assert!(err.contains("未知图表类型"), "{err}");
    assert!(err.contains("bar") || err.contains("pie"), "应列合法类型：{err}");
}

/// chart type=stacked-column：柱状图 → 堆叠柱状图（A 档：588352 像素 14.72%）。
#[test]
fn chart_type_stacked_column() {
    let dir = common::temp_dir("charttype-stacked");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart", S, dst.to_str().unwrap(), C, "type=stacked-column"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}
