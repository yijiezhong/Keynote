//! 媒体对象寻址：`refs --kind movie` 的兜底 ref 与 `media` 写入。
mod common;

#[test]
fn refs_lists_movie_objects() {
    let deck = "tests/samples/图片验证样本.key";
    let (code, out, err) = common::run_kn(&["refs", deck, "--kind", "movie"]);
    assert_eq!(code, 0, "{err}");
    // 兜底对象用 object:<ident> 形式，否则用户无法把 ref 交给 media
    assert!(out.contains("object:"), "{out}");
    assert!(out.contains("movie"), "{out}");
}

#[test]
fn media_apply_on_fallback_ref() {
    let deck = "tests/samples/图片验证样本.key";
    let (code, out, err) = common::run_kn(&["refs", deck, "--kind", "movie", "--json"]);
    assert_eq!(code, 0, "{err}");
    let ref_str = out
        .split("\"ref\": \"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .unwrap_or_default()
        .to_string();
    assert!(ref_str.starts_with("object:"), "未取到 object ref：{out}");

    let dir = common::temp_dir("media-ref");
    let dst = dir.join("out.key");
    let (c2, _o2, e2) = common::run_kn(&["media", deck, dst.to_str().unwrap(), &ref_str, "volume=0.5"]);
    assert_eq!(c2, 0, "media 写入失败：{e2}");

    let (c3, out3, e3) = common::run_kn(&["media-props", dst.to_str().unwrap(), &ref_str]);
    assert_eq!(c3, 0, "media-props 失败：{e3}");
    assert!(out3.contains("0.5"), "读回音量不符：{out3}");
}

#[test]
fn media_all_properties_roundtrip() {
    let deck = "tests/samples/图片验证样本.key";
    let dir = common::temp_dir("media-all");
    let dst = dir.join("all.key");
    let (code, _o, err) = common::run_kn(&[
        "media",
        deck,
        dst.to_str().unwrap(),
        "object:1221608",
        "start-time=1.5",
        "end-time=8",
        "poster-time=2",
        "autoplay=on",
        "plays-across-slides=on",
        "audio-only=off",
        "loop=back-and-forth",
        "volume=0.3",
    ]);
    assert_eq!(code, 0, "media 批量写入失败：{err}");

    let (code2, out, err2) = common::run_kn(&["media-props", dst.to_str().unwrap(), "object:1221608"]);
    assert_eq!(code2, 0, "media-props 失败：{err2}");
    for want in ["Some(1.5)", "Some(8.0)", "Some(2.0)", "Some(2)", "Some(0.3)", "Some(true)", "Some(false)"] {
        assert!(out.contains(want), "缺少 {want}：\n{out}");
    }
}

/// 2026-12-05：媒体透明度在 MediaStyleArchive.media_properties.opacity（不是 MovieArchive 顶层字段）。
#[test]
fn media_opacity_roundtrip() {
    let deck = "tests/samples/对照-媒体-播放.key";
    if !std::path::Path::new(deck).exists() { return }
    let dir = common::temp_dir("media-opacity");
    let dst = dir.join("out.key");
    let (c1, _o1, e1) = common::run_kn(&["media", deck, dst.to_str().unwrap(), "slide:1/movie/0", "opacity=0.5"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, out2, e2) = common::run_kn(&["props", dst.to_str().unwrap(), "object:2651176"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(out2.contains("\"opacity\": 0.5"), "透明度未写入：{out2}");
    let (c3, _o3, e3) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(c3, 0, "check 失败：{e3}");
}
