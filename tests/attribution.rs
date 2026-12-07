//! attribution：图片版权署名（ImageArchive.attribution）。
mod common;

#[test]
fn attribution_sets_fields() {
    let dir = common::temp_dir("attribution");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "attribution", "tests/samples/图片验证样本.key", dst.to_str().unwrap(), "slide:1/image/3",
        "title=测试图", "author=测试作者",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/image/3", "attribution.title"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("测试图"), "title 应写入：{o2}");
    let (c3, o3, _e3) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/image/3", "attribution.author_name"]);
    assert_eq!(c3, 0);
    assert!(o3.contains("测试作者"), "author 应写入：{o3}");
}

/// 非图片对象应报错。
#[test]
fn attribution_rejects_non_image() {
    let dir = common::temp_dir("attribution-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["attribution", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/shape/1", "title=x"]);
    assert_ne!(code, 0);
    assert!(err.contains("版权署名只对图片有效"), "{err}");
}
