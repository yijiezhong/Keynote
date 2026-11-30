//! 构建动画与转场参数。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck_anim()
}

fn first_build(p: &std::path::Path) -> Option<String> {
    let (code, out, _e) = common::run_kn(&["builds", p.to_str().unwrap()]);
    if code != 0 { return None }
    let line = out.lines().find(|l| l.contains("build "))?;
    let id = line.split("build ").nth(1)?.split(':').next()?.to_string();
    Some(id)
}

#[test]
fn build_effect_and_timing() {
    let Some(deck) = deck() else { return };
    let Some(id) = first_build(&deck) else { return };
    let dir = common::temp_dir("anim");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "build", deck.to_str().unwrap(), dst.to_str().unwrap(), &id,
        "effect=apple:page-flip", "duration=1.5", "delay=0.2",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, after, _e) = common::run_kn(&["builds", dst.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(after.contains("apple:page-flip"), "效果未生效：{after}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn transition_params() {
    let Some(deck) = deck() else { return };
    let dir = common::temp_dir("anim-tr");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "transition", deck.to_str().unwrap(), dst.to_str().unwrap(), "slide:2",
        "effect=apple:wipe", "duration=1.2", "automatic=off",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, tr, _e) = common::run_kn(&["transitions", dst.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(tr.contains("wipe"), "转场未生效：{tr}");
}

#[test]
fn reject_unknown() {
    let Some(deck) = deck() else { return };
    let dir = common::temp_dir("anim-bad");
    let dst = dir.join("bad.key");
    let Some(id) = first_build(&deck) else { return };
    let (code, _o, err) = common::run_kn(&[
        "build", deck.to_str().unwrap(), dst.to_str().unwrap(), &id, "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知构建属性"), "{err}");
}

#[test]
fn build_order() {
    let Some(deck) = deck() else { return };
    let Some(id) = first_build(&deck) else { return };
    let dir = common::temp_dir("anim-order");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "build-order", deck.to_str().unwrap(), dst.to_str().unwrap(), &id, "3",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("顺序设为"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}
