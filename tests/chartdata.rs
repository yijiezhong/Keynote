//! kn chart-data：改图表数据（A 档：0:0=99,0:1=11 后柱子高度真的变化，158371 像素）。
mod common;

const S: &str = "tests/samples/图表标签样本.key";
const C: &str = "chart:2655295";

#[test]
fn chart_data_changes_values() {
    let dir = common::temp_dir("chartdata");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart-data", S, dst.to_str().unwrap(), C, "0:0=99,0:1=11"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("2 个数据点"), "{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn chart_data_bad_spec_reports() {
    let (_c, _o, err) = common::run_kn(&["chart-data", S, "/tmp/cdbad.key", C, "bogus"]);
    assert!(!err.is_empty(), "非法格式应有提示");
    let _ = std::fs::remove_file("/tmp/cdbad.key");
}
