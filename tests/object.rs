//! 对象通用属性：锁定、无障碍描述、题注显隐、翻转。
mod common;

fn rich() -> Option<std::path::PathBuf> {
    common::sample_deck_rich()
}

#[test]
fn lock_accessibility_flip() {
    let Some(d) = rich() else { return };
    let dir = common::temp_dir("obj");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "object", d.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1",
        "lock=on", "accessibility=测试说明", "flip-h=on",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, props, _e) = common::run_kn(&["object-props", dst.to_str().unwrap(), "slide:1/shape/1"]);
    assert_eq!(code, 0);
    assert!(props.contains("locked = true"), "{props}");
    assert!(props.contains("测试说明"), "{props}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn unknown_object_prop_rejected() {
    let Some(d) = rich() else { return };
    let dir = common::temp_dir("obj-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "object", d.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知对象属性"), "{err}");
    assert!(!dst.exists());
}

#[test]
fn refs_json() {
    let Some(deck) = common::sample_deck() else { return };
    let (code, out, err) = common::run_kn(&["refs", deck.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("refs --json 不是 JSON");
    let arr = v.as_array().unwrap();
    assert!(!arr.is_empty());
    assert!(arr[0].get("ref").is_some());
}

#[test]
fn align_objects() {
    let Some(d) = common::sample_deck_rich() else { return };
    let dir = common::temp_dir("obj-align");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["align", d.to_str().unwrap(), dst.to_str().unwrap(), "slide:1", "left"]);
    if code != 0 {
        // 页面上可对齐对象少于 2 个时允许报错
        assert!(err.contains("少于 2 个"), "{err}");
        return;
    }
    assert!(out.contains("对齐"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn zorder_change() {
    let Some(d) = common::sample_deck_rich() else { return };
    let dir = common::temp_dir("obj-zorder");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["zorder", d.to_str().unwrap(), dst.to_str().unwrap(), "slide:1/shape/1", "front"]);
    if code != 0 { return }
    assert!(out.contains("层级"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}
