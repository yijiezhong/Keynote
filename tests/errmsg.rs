//! 错误提示质量：未知属性时必须列出合法取值（否则用户只能猜）。
mod common;

#[test]
fn unknown_image_property_lists_keys() {
    let (_c, _o, err) = common::run_kn(&["image", "tests/samples/图片验证样本.key", "/tmp/err1.key", "slide:1/image/3", "bogus=1"]);
    assert!(err.contains("未知图像属性"), "{err}");
    assert!(err.contains("opacity") && err.contains("exposure"), "应列出合法属性：{err}");
    let _ = std::fs::remove_file("/tmp/err1.key");
}

#[test]
fn unknown_doc_property_lists_keys() {
    let (_c, _o, err) = common::run_kn(&["doc", "tests/samples/标准验证样本.key", "/tmp/err2.key", "bogus=1"]);
    assert!(err.contains("未知文档属性"), "{err}");
    assert!(err.contains("width") && err.contains("language"), "应列出合法属性：{err}");
    let _ = std::fs::remove_file("/tmp/err2.key");
}

#[test]
fn unknown_chart_property_lists_keys() {
    let (_c, _o, err) = common::run_kn(&["chart", "tests/samples/图表标签样本.key", "/tmp/err3.key", "chart:2655295", "bogus=1"]);
    assert!(err.contains("未知图表属性"), "{err}");
    assert!(err.contains("labels") && err.contains("legend"), "应列出合法属性：{err}");
    let _ = std::fs::remove_file("/tmp/err3.key");
}
