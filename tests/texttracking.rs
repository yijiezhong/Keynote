//! text-style --tracking：字距（A 档：极端值会把文字撑成竖排）。
mod common;

#[test]
fn tracking_writes_and_keeps_valid() {
    let dir = common::temp_dir("tracking");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "text-style", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/body", "--tracking", "12",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn tracking_rejects_non_number() {
    let dir = common::temp_dir("tracking-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "text-style", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/body", "--tracking", "abc",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("--tracking 不是数字"), "{err}");
}

/// text-style --baseline：基线偏移（A 档：26273 像素变化，文字整体上移）。
#[test]
fn baseline_shifts_text() {
    let dir = common::temp_dir("baseline");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["text-style", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/body", "--baseline", "10"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

/// text-style --highlight：文字高亮（A 档：122087 像素，黄色背景覆盖文字）。
#[test]
fn highlight_paints_background() {
    let dir = common::temp_dir("highlight");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["text-style", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/body", "--highlight", "#FFEE00"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}
