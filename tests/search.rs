//! search：跨对象文字搜索（StorageArchive）。
mod common;

fn deck() -> &'static str { "tests/samples/标准验证样本.key" }

#[test]
fn search_finds_text() {
    let (code, out, err) = common::run_kn(&["search", deck(), "验证"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("匹配 2 个"), "{out}");
    assert!(out.contains("标准验证样本"), "{out}");
}

#[test]
fn search_empty_keyword_rejected() {
    let (code, _o, err) = common::run_kn(&["search", deck(), ""]);
    assert_ne!(code, 0);
    assert!(err.contains("关键字不能为空"), "{err}");
}

#[test]
fn search_json_output() {
    let (code, out, err) = common::run_kn(&["search", deck(), "验证", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v["count"].as_u64().unwrap_or(0) >= 1, "{v}");
    assert!(v["matches"].as_array().map(|a| !a.is_empty()).unwrap_or(false), "{v}");
}
