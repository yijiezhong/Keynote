//! 文档一致性：guide 里声明的命令数必须与 `kn help` 实际输出一致。
mod common;

#[test]
fn guide_command_count_matches_help() {
    let (code, out, err) = common::run_kn(&["help"]);
    assert_eq!(code, 0, "{err}");
    // 命令行以两个空格缩进（首行 `kn (Rust) — ...` 不是命令）
    let actual = out.lines().filter(|l| l.starts_with("  kn ")).count();

    let guide = std::fs::read_to_string("docs/kn-guide.zh-CN.md").expect("应有 guide 文档");
    let line = guide
        .lines()
        .find(|l| l.starts_with("共 ") && l.contains("条命令"))
        .expect("guide 里应有「共 N 条命令」的说明");
    let declared: usize = line
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0);

    assert!(declared > 0, "未能从 guide 解析出命令数：{line}");
    assert_eq!(
        declared, actual,
        "guide 声明 {declared} 条命令，实际 {actual} 条——新增命令请同步 guide 与 README"
    );
}
