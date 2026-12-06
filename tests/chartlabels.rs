//! kn chart-labels：改图表行/列标签（A 档：X 轴「四月/五月」→「产品A/产品B」）。
mod common;

const S: &str = "tests/samples/图表标签样本.key";
const C: &str = "chart:2655295";

#[test]
fn chart_labels_rewrites_axis_labels() {
    let dir = common::temp_dir("chartlabels");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["chart-labels", S, dst.to_str().unwrap(), C, "col:0=产品A,col:1=产品B"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("2 个标签"), "{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn chart_labels_rejects_out_of_range() {
    let (_c, _o, err) = common::run_kn(&["chart-labels", S, "/tmp/clbad.key", C, "col:99=X"]);
    assert!(err.contains("列越界"), "{err}");
    let _ = std::fs::remove_file("/tmp/clbad.key");
}

#[test]
fn chart_labels_rejects_bad_kind() {
    let (_c, _o, err) = common::run_kn(&["chart-labels", S, "/tmp/clbad2.key", C, "bogus:0=X"]);
    assert!(err.contains("未知类型"), "{err}");
    let _ = std::fs::remove_file("/tmp/clbad2.key");
}

/// charts --page N：只列该页的图表（2026-12-07 新增）。
#[test]
fn charts_page_filter() {
    let (code, out, err) = common::run_kn(&["charts", S, "--page", "1"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("图表"), "应有图表：{out}");
}

#[test]
fn charts_page_out_of_range() {
    let (code, _o, err) = common::run_kn(&["charts", S, "--page", "99"]);
    assert_ne!(code, 0);
    assert!(err.contains("越界"), "{err}");
}

/// charts 应输出页码（2026-12-07 新增）。
#[test]
fn charts_shows_page_number() {
    let (code, out, err) = common::run_kn(&["charts", S]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第1页"), "应显示页码：{out}");
}

#[test]
fn charts_json_has_page_field() {
    let (code, out, err) = common::run_kn(&["charts", S, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert_eq!(arr[0]["page"].as_u64(), Some(1), "应在第 1 页：{out}");
}

/// 序号非法时应说清格式（2026-12-08 改进）。
#[test]
fn chart_labels_bad_index_explains_format() {
    let (_c, _o, err) = common::run_kn(&["chart-labels", S, "/tmp/clbad3.key", C, "col:abc=X"]);
    assert!(err.contains("格式应为"), "应说明格式：{err}");
    assert!(err.contains("col:0="), "应给示例：{err}");
    let _ = std::fs::remove_file("/tmp/clbad3.key");
}
