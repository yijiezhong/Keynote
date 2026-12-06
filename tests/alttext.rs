//! alt-text：设置/清除对象无障碍描述（DrawableArchive.accessibility_description）。
mod common;

#[test]
fn alt_text_set_and_clear() {
    let dir = common::temp_dir("alttext");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "alt-text", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/shape/1", "一个绿色矩形",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/shape/1", "super.super.accessibility_description"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("一个绿色矩形"), "应写入描述：{o2}");

    // 清除
    let dst2 = dir.join("out2.key");
    let (c3, _o3, e3) = common::run_kn(&["alt-text", dst.to_str().unwrap(), dst2.to_str().unwrap(), "slide:1/shape/1", ""]);
    assert_eq!(c3, 0, "{e3}");
    let (c4, o4, _e4) = common::run_kn(&["get", dst2.to_str().unwrap(), "slide:1/shape/1", "super.super.accessibility_description"]);
    assert_eq!(c4, 0);
    assert!(!o4.contains("一个绿色矩形"), "清除后不应再有描述：{o4}");
}
