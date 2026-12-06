//! kn --version：版本 + 构建号 + 命令数 + descriptor 类型数（2026-12-08 加命令数）。
mod common;

#[test]
fn version_prints_commands_count() {
    let (code, out, err) = common::run_kn(&["--version"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("3.3.2"), "应含版本：{out}");
    assert!(out.contains("条命令"), "应含命令数：{out}");
    assert!(out.contains("descriptor"), "应含 descriptor 类型数：{out}");
}

#[test]
fn version_json_has_commands_field() {
    let (code, out, err) = common::run_kn(&["--version", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v["commands"].as_u64().unwrap_or(0) > 100, "commands 应 >100：{out}");
    assert!(v["version"].is_string(), "应有 version：{out}");
    assert!(v["build"].is_string(), "应有 build：{out}");
}
