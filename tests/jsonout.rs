//! 表格新命令的 --json 输出。
mod common;

#[test]
fn table_deps_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["table-deps", p.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    // JSON 行必须是可解析的对象
    let mut ok = 0;
    for line in out.lines().filter(|l| l.starts_with('{')) {
        if serde_json::from_str::<serde_json::Value>(line).is_ok() { ok += 1; }
    }
    assert!(ok > 0, "没有可解析的 JSON 行：{out}");
}

#[test]
fn table_cond_rules_json() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if !p.exists() { return }
    let (code, out, _e) = common::run_kn(&["table-cond-rules", p.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0);
    assert!(out.lines().any(|l| l.starts_with('{') && l.contains("\"style\"")), "{out}");
}

/// 2026-12-05：kn get 省略字段路径时输出整个对象（JSON）。
#[test]
fn get_without_path_outputs_object() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, err) = common::run_kn(&["get", p, "slide:1/title"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let kind = v["fields"]["kind"].as_str().unwrap_or("");
    assert!(kind.contains("Title"), "应为标题占位符：{kind}");
}

/// 2026-12-05：--version 输出 x.y.z (build)（符合版本规则）。
#[test]
fn version_includes_build() {
    let (code, out, _e) = common::run_kn(&["--version"]);
    assert_eq!(code, 0);
    // 动态读 VERSION，避免每次升版本都要改测试（2026-12-06）
    let ver_file = std::fs::read_to_string("VERSION").expect("应有 VERSION 文件");
    let mut lines = ver_file.lines();
    let ver = lines.next().unwrap_or("").trim();
    let build = lines.next().unwrap_or("").trim();
    assert!(!ver.is_empty(), "VERSION 第一行应为版本号");
    assert!(out.contains(ver), "输出应含版本 {ver}：{out}");
    assert!(out.contains(build), "输出应含 build {build}：{out}");
    assert!(build.starts_with("2026"), "build 应是时间戳：{build}");
}

/// 2026-12-05：colors --json 输出合法 JSON。
#[test]
fn colors_json_valid() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, err) = common::run_kn(&["colors", p, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v["count"].as_u64().unwrap_or(0) > 0, "{v}");
}

/// 2026-12-05：registry --json（此前 --json 被当过滤词，返回 0 条）。
#[test]
fn registry_json() {
    let (code, out, err) = common::run_kn(&["registry", "TSCE", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert_eq!(v["count"].as_u64(), Some(11), "{v}");
    assert_eq!(v["types"][0]["name"].as_str(), Some("TSCE.CalculationEngineArchive"), "{v}");
}
