//! 端到端：多对象组合编辑后仍结构完整、差异可解释。
mod common;

use std::fs;

fn rich() -> Option<std::path::PathBuf> {
    common::sample_deck_rich()
}

#[test]
fn multi_object_edit_keeps_structure() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("e2e");
    let mut cur = dir.join("s0.key");
    fs::copy(&deck, &cur).unwrap();

    let steps: Vec<Vec<String>> = vec![
        vec!["text-set".into(), cur.to_str().unwrap().into(), dir.join("s1.key").to_str().unwrap().into(), "slide:1/shape/1".into(), "端到端验收标题".into()],
        vec!["text-style".into(), dir.join("s1.key").to_str().unwrap().into(), dir.join("s2.key").to_str().unwrap().into(), "slide:1/shape/1".into(), "--size".into(), "60".into(), "--color".into(), "#1D1D1F".into()],
        vec!["shape".into(), dir.join("s2.key").to_str().unwrap().into(), dir.join("s3.key").to_str().unwrap().into(), "slide:1/shape/2".into(), "fill=#FF3B30".into(), "shadow=on".into()],
        vec!["image".into(), dir.join("s3.key").to_str().unwrap().into(), dir.join("s4.key").to_str().unwrap().into(), "slide:1/image/0".into(), "exposure=0.1".into()],
        vec!["slide".into(), dir.join("s4.key").to_str().unwrap().into(), dir.join("s5.key").to_str().unwrap().into(), "slide:2".into(), "bg=#F5F5F7".into()],
        vec!["doc".into(), dir.join("s5.key").to_str().unwrap().into(), dir.join("s6.key").to_str().unwrap().into(), "width=960".into(), "height=540".into(), "--scale".into()],
    ];
    for step in &steps {
        let args: Vec<&str> = step.iter().map(|s| s.as_str()).collect();
        let (code, out, err) = common::run_kn(&args);
        assert_eq!(code, 0, "步骤失败 {:?}\n{err}\n{out}", args);
    }

    let fin = dir.join("s6.key");
    let (code, out, err) = common::run_kn(&["check", fin.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}\n{out}");

    // diff 应报告修改；新增对象数量无硬性要求（编辑可能创建新样式对象）
    let (code, diff, err) = common::run_kn(&["diff", deck.to_str().unwrap(), fin.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(diff.contains("修改"), "{diff}");
    // 仅左侧不应出现大量对象（说明没有大面积删除）
    assert!(!diff.contains("仅左侧 5"), "{diff}");
}

#[test]
fn text_after_edit_is_readable() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("e2e-text");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "text-set", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "可检索新标题",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = common::run_kn(&["text-get", dst.to_str().unwrap(), "slide:1/shape/1"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out.trim(), "可检索新标题");
}

/// 需要 Keynote 本体，默认忽略；手动跑 `cargo test --release --test e2e -- --ignored`
#[test]
#[ignore]
fn export_pdf_via_keynote() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("e2e-export");
    let dst = dir.join("out.pdf");
    let (code, out, err) = common::run_kn(&["export-pdf", deck.to_str().unwrap(), dst.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(std::fs::metadata(&dst).map(|m| m.len()).unwrap_or(0) > 1000);
}

#[test]
fn new_capabilities_combine() {
    let Some(deck) = rich() else { return };
    let dir = common::temp_dir("e2e-new");
    let s1 = dir.join("s1.key");
    // 新建版式
    let (code, out, err) = common::run_kn(&["layout-add", deck.to_str().unwrap(), s1.to_str().unwrap(), "E2E版式"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, lay, _e) = common::run_kn(&["layouts", s1.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(lay.contains("E2E版式"), "{lay}");

    // 布尔（若该页形状带路径）
    let s2 = dir.join("s2.key");
    let (code, b_out, _b_err) = common::run_kn(&[
        "shape-boolean", s1.to_str().unwrap(), s2.to_str().unwrap(),
        "slide:1/shape/1", "slide:1/shape/2", "union",
    ]);
    let final_path = if code == 0 {
        assert!(b_out.contains("顶点"), "{b_out}");
        s2
    } else {
        s1
    };
    let (code, _o, err) = common::run_kn(&["check", final_path.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
#[ignore = "需要 Keynote 本体"]
fn export_png_with_retry() {
    let dir = common::temp_dir("export-retry");
    let sample = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/图表图例字体8.key");
    if !sample.exists() { return }
    let out = dir.join("png");
    let (code, _o, err) = common::run_kn(&["export-png", sample.to_str().unwrap(), out.to_str().unwrap(), "40"]);
    assert_eq!(code, 0, "{err}");
}
