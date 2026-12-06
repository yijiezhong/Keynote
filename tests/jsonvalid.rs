//! 所有支持 --json 的命令都应输出合法 JSON（2026-12-08 新增）。
mod common;

const S: &str = "tests/samples/标准验证样本.key";

#[test]
fn all_json_commands_emit_valid_json() {
    let cmds = [
        "outline", "verify", "types", "images", "shapes", "tables",
        "charts", "texts", "audit", "movies", "links", "registry", "colors",
    ];
    let mut bad = Vec::new();
    for c in cmds {
        let args: Vec<&str> = if c == "registry" {
            vec![c, "Chart", "--json"]
        } else {
            vec![c, S, "--json"]
        };
        let (code, out, err) = common::run_kn(&args);
        if code != 0 {
            bad.push(format!("{c}: 退出码 {code}（{err}）"));
            continue;
        }
        if serde_json::from_str::<serde_json::Value>(out.trim()).is_err() {
            let head: String = out.chars().take(80).collect();
            bad.push(format!("{c}: 输出不是 JSON，开头是 {head:?}"));
        }
    }
    assert!(bad.is_empty(), "以下命令的 --json 输出不合法：\n{}", bad.join("\n"));
}
