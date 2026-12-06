//! kn tables 显示行高/列宽（2026-12-07 新增：此前 row-size/col-size 写入后看不到）。
mod common;

const S: &str = "tests/samples/对照-同格红.key";

#[test]
fn tables_shows_row_and_col_sizes() {
    let dir = common::temp_dir("tablesize-show");
    let dst = dir.join("out.key");
    let (c1, _o1, e1) = common::run_kn(&["table", S, dst.to_str().unwrap(), "slide:1/table/1", "row-size=2:80", "col-size=1:150"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, out, e2) = common::run_kn(&["tables", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out.contains("行高："), "应显示行高：{out}");
    assert!(out.contains("列宽："), "应显示列宽：{out}");
    assert!(out.contains("80"), "第 2 行应为 80：{out}");
    assert!(out.contains("150"), "第 1 列应为 150：{out}");
}

#[test]
fn tables_json_has_size_arrays() {
    let (code, out, err) = common::run_kn(&["tables", S, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(arr[0].get("row_heights").is_some(), "应有 row_heights：{out}");
    assert!(arr[0].get("column_widths").is_some(), "应有 column_widths：{out}");
    assert!(!arr[0]["row_heights"].as_array().unwrap_or(&vec![]).is_empty(), "行高不应为空");
}

/// tables --page N：只列该页的表格（2026-12-07 新增，用 varint 匹配 TableInfo 引用）。
#[test]
fn tables_page_filter() {
    let (code, out, err) = common::run_kn(&["tables", S, "--page", "1"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("共 1 个表格"), "第 1 页应有 1 个表格：{out}");
}

#[test]
fn tables_page_out_of_range() {
    let (code, _o, err) = common::run_kn(&["tables", S, "--page", "99"]);
    assert_ne!(code, 0);
    assert!(err.contains("越界"), "{err}");
}

/// tables 输出应含页码（2026-12-07 新增）。
#[test]
fn tables_shows_page_number() {
    let (code, out, err) = common::run_kn(&["tables", S]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第1页"), "应显示页码：{out}");
}

#[test]
fn tables_json_has_page_field() {
    let (code, out, err) = common::run_kn(&["tables", S, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(arr[0].get("page").is_some(), "应有 page 字段：{out}");
    assert_eq!(arr[0]["page"].as_u64(), Some(1), "应在第 1 页");
}
