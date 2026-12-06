//! kn limits：三种输出形态（默认 / --json / --md）的条目数必须一致。
mod common;

/// 统计默认形态的条目数（以 `❌` / `⚠️` 开头的行）。
fn count_default(out: &str) -> usize {
    out.lines().filter(|l| l.starts_with("  ❌") || l.starts_with("  ⚠️")).count()
}

/// 统计 --json 的条目数。
fn count_json(out: &str) -> usize {
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("limits --json 应为合法 JSON");
    v["limits"].as_array().map(|a| a.len()).unwrap_or(0)
}

/// 统计 --md 的表格数据行数（排除表头与分隔行）。
fn count_md(out: &str) -> usize {
    out.lines().filter(|l| l.starts_with("| `")).count()
}

#[test]
fn limits_three_forms_agree() {
    let (c1, o1, e1) = common::run_kn(&["limits"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, o2, e2) = common::run_kn(&["limits", "--json"]);
    assert_eq!(c2, 0, "{e2}");
    let (c3, o3, e3) = common::run_kn(&["limits", "--md"]);
    assert_eq!(c3, 0, "{e3}");

    let n1 = count_default(&o1);
    let n2 = count_json(&o2);
    let n3 = count_md(&o3);
    assert!(n1 > 0, "默认形态应至少一条：{o1}");
    assert_eq!(n1, n2, "默认({n1}) 与 --json({n2}) 条数应一致");
    assert_eq!(n2, n3, "--json({n2}) 与 --md({n3}) 条数应一致");
}

#[test]
fn limits_json_has_required_fields() {
    let (code, out, err) = common::run_kn(&["limits", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["limits"].as_array().expect("应含 limits 数组");
    assert!(!arr.is_empty(), "不应为空");
    for item in arr {
        for k in ["command", "feature", "state", "reason", "workaround"] {
            assert!(item.get(k).is_some(), "缺少字段 {k}：{item}");
        }
        let state = item["state"].as_str().unwrap_or("");
        assert!(state == "broken" || state == "partial", "state 只能是 broken/partial：{item}");
    }
}

/// 每条 limits 的 workaround 若引用 `kn <命令>`，该命令必须在 help 里真实存在。
#[test]
fn limits_workaround_commands_exist() {
    let (_c, out, err) = common::run_kn(&["limits", "--json"]);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("limits --json 应为合法 JSON");
    let items = v["limits"].as_array().expect("应有 limits 数组");

    // 收集 help 里出现的全部命令名
    let (_c2, help, _e2) = common::run_kn(&["help"]);
    let mut known: std::collections::HashSet<String> = std::collections::HashSet::new();
    for line in help.lines() {
        if let Some(pos) = line.find("kn ") {
            let rest = &line[pos + 3..];
            let name: String = rest.chars().take_while(|c| c.is_ascii_lowercase() || *c == '-' || c.is_ascii_digit()).collect();
            if !name.is_empty() { known.insert(name); }
        }
    }
    assert!(known.len() > 100, "help 命令集应足够大，实际 {}", known.len());

    let mut bad: Vec<String> = Vec::new();
    for it in items {
        let Some(w) = it["workaround"].as_str() else { continue };
        let mut rest = w;
        while let Some(p) = rest.find("kn ") {
            rest = &rest[p + 3..];
            let name: String = rest.chars().take_while(|c| c.is_ascii_lowercase() || *c == '-' || c.is_ascii_digit()).collect();
            if !name.is_empty() && !known.contains(&name) {
                bad.push(format!("{} / {} 引用了不存在的命令 kn {}", it["command"], it["feature"], name));
            }
        }
    }
    assert!(bad.is_empty(), "limits 里有失效的命令引用：\n{}", bad.join("\n"));
    let _ = (&err);
}

/// --command 过滤：三态都只返回该命令的条目。
#[test]
fn limits_command_filter_works() {
    let (_c, out, err) = common::run_kn(&["limits", "--json", "--command", "chart"]);
    assert_eq!(_c, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为合法 JSON");
    let items = v["limits"].as_array().expect("应有 limits");
    assert!(!items.is_empty(), "chart 应有限制条目");
    for it in items {
        assert_eq!(it["command"], "chart", "过滤后只应有 chart：{it}");
    }

    // 文本态同样只剩 chart 的行
    let (_c2, text, _e2) = common::run_kn(&["limits", "--command", "chart"]);
    let cmd_lines: Vec<&str> = text.lines().filter(|l| l.trim_start().starts_with("❌") || l.trim_start().starts_with("⚠️")).collect();
    assert!(!cmd_lines.is_empty(), "文本态应有条目");
    for l in &cmd_lines {
        assert!(l.contains("chart"), "文本态只应有 chart：{l}");
    }
}

/// --command 传不存在的命令应报错并列出可用命令（而不是输出空表）。
#[test]
fn limits_command_filter_rejects_unknown() {
    let (code, _out, err) = common::run_kn(&["limits", "--command", "nonexistent"]);
    assert_ne!(code, 0, "未知命令应非零退出");
    assert!(err.contains("没有该命令的限制"), "{err}");
    assert!(err.contains("shape"), "应列出可用命令：{err}");
}

/// limits 里出现的每个 command，--command 都必须能过滤出非空结果。
/// 这条同时保证「新增限制条目时，若用了新命令名但没加进允许列表」会被发现。
#[test]
fn limits_command_filter_covers_all_commands() {
    let (_c, out, _e) = common::run_kn(&["limits", "--json"]);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为合法 JSON");
    let items = v["limits"].as_array().expect("应有 limits");
    let mut cmds: Vec<String> = items.iter()
        .filter_map(|x| x["command"].as_str().map(|s| s.to_string()))
        .collect();
    cmds.sort();
    cmds.dedup();
    assert!(!cmds.is_empty(), "应至少有一个命令");

    for c in &cmds {
        let (code, o, err) = common::run_kn(&["limits", "--json", "--command", c]);
        assert_eq!(code, 0, "命令 {c} 过滤失败：{err}");
        let vv: serde_json::Value = serde_json::from_str(o.trim()).expect("应为合法 JSON");
        let n = vv["limits"].as_array().map(|a| a.len()).unwrap_or(0);
        assert!(n > 0, "命令 {c} 过滤后应为非空（说明它没被加进 --command 允许列表）");
    }
}
