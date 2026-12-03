//! 帮助输出完整性：新命令必须出现在 kn help 里。
mod common;

#[test]
fn help_lists_new_commands() {
    let (code, out, err) = common::run_kn(&["help"]);
    assert_eq!(code, 0, "{err}");
    for c in [
        "table-formulas", "table-formula", "table-deps", "table-cond",
        "table-cond-rules", "table-cond-rule", "registry", "gallery",
        "layout-add", "shape-boolean", "chart-styles",
    ] {
        assert!(out.contains(&format!("kn {c} ")), "帮助里缺少命令 {c}");
    }
}
