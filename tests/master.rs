//! 母版详情。
mod common;

#[test]
fn master_shows_fields() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格样本1.key");
    if !p.exists() { return }
    let (code, out, err) = common::run_kn(&["master", p.to_str().unwrap(), "master:标题 - 居中"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("KN.SlideArchive"), "{out}");
}

#[test]
fn master_bad_name_fails() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格样本1.key");
    if !p.exists() { return }
    let (code, _o, err) = common::run_kn(&["master", p.to_str().unwrap(), "master:不存在的母版"]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}
//! master 命令：查看单个母版。
mod common;

#[test]
fn master_json_output() {
    let p = "tests/samples/标准验证样本.key";
    let (code, out, err) = common::run_kn(&["master", p, "master:标题", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert_eq!(v["type"].as_str(), Some("KN.SlideArchive"), "{v}");
    assert!(v["placeholders"].as_array().map(|a| !a.is_empty()).unwrap_or(false), "{v}");
}
