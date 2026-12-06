//! kn movies：列出影片/音频（2026-12-08 新增）。
mod common;

const S: &str = "tests/samples/图片验证样本.key";

#[test]
fn movies_lists_media() {
    let (code, out, err) = common::run_kn(&["movies", S]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("影片/音频"), "{out}");
}

#[test]
fn movies_json_has_fields() {
    let (code, out, err) = common::run_kn(&["movies", S, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(!arr.is_empty(), "应有媒体对象：{out}");
    for k in ["ident", "page", "loop", "volume", "auto_play"] {
        assert!(arr[0].get(k).is_some(), "缺字段 {k}: {out}");
    }
}

#[test]
fn movies_page_out_of_range() {
    let (code, _o, err) = common::run_kn(&["movies", S, "--page", "99"]);
    assert_ne!(code, 0);
    assert!(err.contains("越界"), "{err}");
}

#[test]
fn movies_no_media_reports() {
    let (code, _o, err) = common::run_kn(&["movies", "tests/samples/对照-同格红.key"]);
    assert_ne!(code, 0, "无媒体应报错");
    assert!(err.contains("没有影片"), "{err}");
}

/// 164 页样例：影片应有页码与真实时长（2026-12-08 验证）。
#[test]
fn movies_sample_has_page_and_duration() {
    let (code, out, err) = common::run_kn(&["movies", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert_eq!(arr.len(), 2, "样例应有 2 个影片：{out}");
    let with_page = arr.iter().filter(|x| x["page"].as_u64().is_some()).count();
    assert_eq!(with_page, 2, "两个影片都应有页码：{out}");
    let with_dur = arr.iter().filter(|x| x["end_time"].as_f64().unwrap_or(0.0) > 1.0).count();
    assert_eq!(with_dur, 2, "两个影片都应有真实时长：{out}");
}

/// movies 应区分音频/视频（2026-12-08 新增 audio_only 字段）。
#[test]
fn movies_distinguishes_audio_and_video() {
    let (code, out, err) = common::run_kn(&["movies", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("音频"), "应标出音频：{out}");
    assert!(out.contains("视频"), "应标出视频：{out}");
}

#[test]
fn movies_json_has_audio_streaming_fields() {
    let (code, out, err) = common::run_kn(&["movies", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    for k in ["audio_only", "streaming", "remote_url"] {
        assert!(arr[0].get(k).is_some(), "缺字段 {k}");
    }
    // 样例里第一个是音频
    assert!(arr.iter().any(|x| x["audio_only"].as_bool() == Some(true)), "应有音频对象");
}
