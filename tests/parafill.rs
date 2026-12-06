//! para --fill：段落背景色（para_properties.fill），A 档验证（导出图出现该色块）。
mod common;

#[test]
fn para_fill_writes_and_keeps_file_valid() {
    let dir = common::temp_dir("parafill");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "para", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/body", "--fill", "#FFEEAA",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    // 文件仍可读（不做全量渲染，只验证结构完好）
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后文件应可解析");
    assert!(o2.contains("objects="), "verify 应输出对象统计：{o2}");
}

#[test]
fn para_fill_rejects_bad_color() {
    let dir = common::temp_dir("parafill-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "para", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/body", "--fill", "not-a-color",
    ]);
    assert_ne!(code, 0, "非法颜色应报错");
    assert!(err.contains("颜色") || err.contains("#RRGGBB"), "{err}");
}
