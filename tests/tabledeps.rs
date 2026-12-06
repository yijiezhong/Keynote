//! table-deps / table-cond-rules：ref 参数此前被静默忽略（2026-12-07 改为明确报错）。
mod common;

const S: &str = "tests/samples/日期格式样本.key";

#[test]
fn table_deps_without_ref_works() {
    let (code, out, err) = common::run_kn(&["table-deps", S]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("依赖块") || out.contains("共 "), "{out}");
}

#[test]
fn table_deps_with_ref_reports_unsupported() {
    let (code, _o, err) = common::run_kn(&["table-deps", S, "slide:1/table/0"]);
    assert_ne!(code, 0, "传 ref 应报错而不是静默忽略");
    assert!(err.contains("不支持按 ref 过滤"), "{err}");
}

#[test]
fn table_cond_rules_with_ref_reports_unsupported() {
    let (code, _o, err) = common::run_kn(&["table-cond-rules", S, "slide:1/table/0"]);
    assert_ne!(code, 0);
    assert!(err.contains("不支持按 ref 过滤"), "{err}");
}

/// table-style h-align：新增参数（写入不重绘，B 档；至少不应报错或损坏文件）。
#[test]
fn table_style_h_align_writes() {
    let dir = common::temp_dir("halign");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["table-style", "tests/samples/对照-同格红.key", dst.to_str().unwrap(), "slide:1/table/1", "h-align=right"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}
