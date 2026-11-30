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

    // diff 应报告修改，且不报告新增/删除（无结构变化）
    let (code, diff, err) = common::run_kn(&["diff", deck.to_str().unwrap(), fin.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(diff.contains("修改"), "{diff}");
    assert!(diff.contains("新增 0"), "{diff}");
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
