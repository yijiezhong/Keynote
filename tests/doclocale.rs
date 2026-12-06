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

/// 区域格式符号：货币代码 / 小数分隔符 / 分组分隔符。
#[test]
fn doc_writes_formatting_symbols() {
    let dir = common::temp_dir("docfmt");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "doc", "tests/samples/标准验证样本.key", dst.to_str().unwrap(),
        "currency-code=CNY", "decimal-separator=.", "grouping-separator=,",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [("currency_code", "CNY"), ("decimal_separator", "."), ("grouping_separator", ",")] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), "doc", &format!("super.super.formatting_symbols.{field}")]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}
