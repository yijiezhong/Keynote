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
