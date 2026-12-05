//! legend-color：图例文字颜色（2026-12-05 修复：prost 构造 + sheet.styles.push + legend 独立样式 + 需 legend=on）。
mod common;

#[test]
fn legend_color_requires_legend_on() {
    let k = std::path::PathBuf::from("tests/samples/图表标签样本.key");
    if !k.exists() { return }
    let dir = common::temp_dir("legend-color");
    let dst = dir.join("out.key");
    // 不开图例时改色：命令应成功（写进去），但图例不可见
    let (code, out, err) = common::run_kn(&[
        "chart", k.to_str().unwrap(), dst.to_str().unwrap(), "chart:2655295",
        "legend-color=#E63946",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    // 结构校验
    let (code2, _o, err2) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code2, 0, "check 失败：{err2}");
}

#[test]
fn legend_on_and_color_both_write() {
    let k = std::path::PathBuf::from("tests/samples/图表标签样本.key");
    if !k.exists() { return }
    let dir = common::temp_dir("legend-on-color");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "chart", k.to_str().unwrap(), dst.to_str().unwrap(), "chart:2655295",
        "legend=on", "legend-color=#E63946",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code2, _o, err2) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code2, 0, "check 失败：{err2}");
}
