//! 仓库自检：命令数与帮助完整性（防止新增命令忘记写进 help）。
mod common;

#[test]
fn help_lists_all_commands() {
    let (code, out, err) = common::run_kn(&["help"]);
    assert_eq!(code, 0, "{err}");
    // 帮助里每条命令形如 `  kn xxx ...`（首行 `kn (Rust) — ...` 不是命令）
    let n = out.lines().filter(|l| l.starts_with("  kn ")).count();
    assert!(n >= 159, "命令数应 >= 159，实际 {n}（新增命令要写进 help）");
}

#[test]
fn every_help_line_has_description() {
    let (code, out, _err) = common::run_kn(&["help"]);
    assert_eq!(code, 0);
    let mut bare = Vec::new();
    for line in out.lines() {
        if !line.starts_with("  kn ") { continue; }
        let t = line.trim_start();
        // 至少要有两段（命令 + 描述）
        let parts: Vec<&str> = t.split_whitespace().collect();
        if parts.len() < 3 { bare.push(t.to_string()); }
    }
    assert!(bare.is_empty(), "以下命令缺描述：{bare:?}");
}
