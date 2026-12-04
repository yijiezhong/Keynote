//! `kn field-map`：字段映射表命令（2026-12-04 新增）。
mod common;

#[test]
fn field_map_lists_chart_fields() {
    let (code, out, err) = common::run_kn(&["field-map", "labels"]);
    assert_eq!(code, 0, "field-map 失败：{err}");
    assert!(out.contains("f10000.f39"), "缺少 labels 字段：{out}");
    assert!(out.contains("ChartSeriesNonStyleArchive"), "{out}");
}

#[test]
fn field_map_json_shape() {
    let (code, out, err) = common::run_kn(&["field-map", "fill", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON 解析失败");
    let arr = v.as_array().expect("应为数组");
    assert!(!arr.is_empty(), "数组为空");
    let row = &arr[0];
    for k in ["group", "prop", "object", "field", "note"] {
        assert!(row.get(k).is_some(), "缺字段 {k}");
    }
}

#[test]
fn field_map_unknown_filter_errors() {
    let (code, _out, err) = common::run_kn(&["field-map", "不存在的属性xyz"]);
    assert_ne!(code, 0, "未知过滤词应报错");
    assert!(err.contains("没有匹配"), "{err}");
}
