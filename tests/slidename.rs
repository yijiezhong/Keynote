//! slide name=：幻灯片名（KN.SlideArchive.name）。
mod common;

#[test]
fn slide_name_roundtrip() {
    let dir = common::temp_dir("slidename");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["slide", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1", "name=封面页"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1", "name"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("封面页"), "页名应写入：{o2}");
}

/// outline 应显示 `kn slide name=` 设置的页名。
#[test]
fn outline_shows_slide_name() {
    let dir = common::temp_dir("slidename-outline");
    let dst = dir.join("out.key");
    let (c1, _o1, e1) = common::run_kn(&["slide", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1", "name=封面页"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, out, e2) = common::run_kn(&["outline", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out.contains("封面页"), "outline 应显示页名：{out}");
    assert!(out.contains("第 1 页"), "{out}");
}
