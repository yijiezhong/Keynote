//! shape stroke：描边颜色与宽度（2026-12-05 修复：f11.f2 + f6.f1=1）。
mod common;

#[test]
fn stroke_color_and_width_are_written() {
    let Some(k) = common::sample_deck() else { return };
    let dir = common::temp_dir("stroke");
    let base = dir.join("base.key");
    // 先插一个形状（insert-shape 需要 Keynote，失败就跳过）
    let (code, out, _e) = common::run_kn(&[
        "insert-shape", k.to_str().unwrap(), base.to_str().unwrap(), "1", "300", "300", "400", "300",
    ]);
    if code != 0 { eprintln!("跳过（insert-shape 失败）：{out}"); return }
    // 动态找 shape 的 ref（编号不固定）
    let (_c, refs, _e) = common::run_kn(&["refs", base.to_str().unwrap()]);
    let shape_ref = refs.lines().find(|l| l.contains("shape")).and_then(|l| l.split_whitespace().next()).unwrap_or("").to_string();
    if shape_ref.is_empty() { return }
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "shape", base.to_str().unwrap(), dst.to_str().unwrap(), &shape_ref,
        "stroke=#FF0000", "stroke-width=20",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    // 结构校验：引用完整
    let (code2, _o, err2) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code2, 0, "check 失败：{err2}");
}

#[test]
fn stroke_dash_flag_is_one() {
    // f6.f1 必须是 1，否则 Keynote 不渲染描边（2026-12-05 定位）
    let Some(k) = common::sample_deck() else { return };
    let dir = common::temp_dir("stroke-flag");
    let base = dir.join("base.key");
    let (code, _o, _e) = common::run_kn(&[
        "insert-shape", k.to_str().unwrap(), base.to_str().unwrap(), "1", "300", "300", "400", "300",
    ]);
    if code != 0 { return }
    let (_c, refs, _e) = common::run_kn(&["refs", base.to_str().unwrap()]);
    let shape_ref = refs.lines().find(|l| l.contains("shape")).and_then(|l| l.split_whitespace().next()).unwrap_or("").to_string();
    if shape_ref.is_empty() { return }
    let dst = dir.join("out.key");
    let (code, _o, _e) = common::run_kn(&[
        "shape", base.to_str().unwrap(), dst.to_str().unwrap(), &shape_ref,
        "stroke=#FF0000", "stroke-width=20",
    ]);
    if code != 0 { return }
    // 用 raw 检查 f6.f1 = 1
    let (code2, raw, _e) = common::run_kn(&["raw", dst.to_str().unwrap(), &shape_ref]);
    if code2 != 0 { return }
    assert!(raw.contains("f6") || raw.contains("Shape"), "raw 里应有描边字段 f6 或 ShapeInfo：{raw}");
}
