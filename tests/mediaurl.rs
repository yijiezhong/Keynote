//! kn media：在线视频 URL / 流式 / 版权署名（2026-12-06 补齐）。
mod common;

const S: &str = "tests/samples/对照-媒体-播放.key";
const R: &str = "slide:1/movie/0";

#[test]
fn media_writes_url_streaming_attribution() {
    let dir = common::temp_dir("mediaurl");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "media", S, dst.to_str().unwrap(), R,
        "movie-url=https://example.com/v.mp4", "streaming=on", "attribution-title=测试视频",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [
        ("movieRemoteURL", "https://example.com/v.mp4"),
        ("streaming", "true"),
        ("attribution.title", "测试视频"),
    ] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), R, field]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}

/// 播放参数：volume / start-time / plays-across-slides（B 档：只验结构）。
#[test]
fn media_writes_playback_params() {
    let dir = common::temp_dir("media-play");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "media", S, dst.to_str().unwrap(), R,
        "volume=0.5", "start-time=2", "plays-across-slides=on",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    for (field, want) in [("volume", "0.5"), ("startTime", "2"), ("playsAcrossSlides", "true")] {
        let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), R, field]);
        assert_eq!(c, 0, "{e}");
        assert!(o.contains(want), "{field} 应为 {want}：{o}");
    }
}
