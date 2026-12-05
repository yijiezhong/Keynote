//! `--json` 输出必须是合法 JSON（防止参数被静默忽略，如 audit 曾经的 bug）。
mod common;

fn sample() -> &'static str {
    "tests/samples/标准验证样本.key"
}

/// 跑一条命令并断言输出是合法 JSON。
fn assert_json(args: &[&str]) {
    let (code, out, err) = common::run_kn(args);
    assert_eq!(code, 0, "{args:?} 失败：{err}");
    let trimmed = out.trim();
    assert!(
        trimmed.starts_with('{') || trimmed.starts_with('['),
        "{args:?} 的 --json 输出不是 JSON：{trimmed}"
    );
    serde_json::from_str::<serde_json::Value>(trimmed)
        .unwrap_or_else(|e| panic!("{args:?} 的 JSON 解析失败：{e}\n{trimmed}"));
}

#[test]
fn json_without_ref_commands() {
    let p = sample();
    for cmd in ["verify", "stats", "audit", "outline", "refs", "shapes", "images", "links", "builds", "transitions"] {
        assert_json(&[cmd, p, "--json"]);
    }
}

#[test]
fn json_with_slide_ref() {
    let p = sample();
    assert_json(&["slide-props", p, "slide:1", "--json"]);
    assert_json(&["shape-props", p, "slide:1/shape/1", "--json"]);
    assert_json(&["object-props", p, "slide:1/shape/1", "--json"]);
    assert_json(&["image-props", p, "slide:1/shape/1", "--json"]);
}

#[test]
fn version_json() {
    assert_json(&["version", "--json"]);
}

#[test]
fn doctor_and_limits_json() {
    assert_json(&["doctor", "--json"]);
    assert_json(&["limits", "--json"]);
}
