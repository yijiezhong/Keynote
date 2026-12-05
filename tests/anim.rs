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

#[test]
fn add_build_then_set_build_by_build_ident() {
    let Some(deck) = deck() else { return };
    let dir = common::temp_dir("anim-add");
    let dst = dir.join("add.key");
    // 第 2 页第 2 个 drawable 加构建动画（path 必须是纯数字索引，2026-12-06 起校验）
    let (code, out, err) = common::run_kn(&[
        "add-build", deck.to_str().unwrap(), dst.to_str().unwrap(), "2", "1", "effect=apple:appear",
    ]);
    assert_eq!(code, 0, "add-build 失败：{err}\n{out}");
    let new_id: String = out
        .split("build=")
        .nth(1)
        .unwrap_or_default()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    assert!(!new_id.is_empty(), "add-build 未输出 build ident：{out}");

    // set-build 传 build ident（不是 chunk ident）应自动映射并改到 BuildArchive
    let dst2 = dir.join("set.key");
    let (c2, _o2, e2) = common::run_kn(&[
        "set-build", dst.to_str().unwrap(), dst2.to_str().unwrap(), &new_id, "duration=2.0", "automatic=true",
    ]);
    assert_eq!(c2, 0, "set-build 失败：{e2}");

    let (c3, out3, _e3) = common::run_kn(&["builds", dst2.to_str().unwrap(), "--json"]);
    assert_eq!(c3, 0);
    let rows: serde_json::Value = serde_json::from_str(&out3).expect("builds --json 不是合法 JSON");
    let id_num: u64 = new_id.parse().unwrap();
    let row = rows
        .as_array()
        .expect("builds --json 应为数组")
        .iter()
        .find(|r| r["ident"].as_u64() == Some(id_num))
        .unwrap_or_else(|| panic!("builds --json 里找不到 build {new_id}：{out3}"));
    assert_eq!(row["duration"].as_f64(), Some(2.0), "时长未落到 BuildArchive：{row}");
}
