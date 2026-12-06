//! kn doc locale=：区域标识（TSK.DocumentArchive.locale_identifier，三层 super）。
mod common;

#[test]
fn doc_locale_writes_identifier() {
    let dir = common::temp_dir("doclocale");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["doc", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "locale=zh_CN"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), "doc", "super.super.locale_identifier"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("zh_CN"), "locale 应写入：{o}");
}
