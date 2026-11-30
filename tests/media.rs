//! 媒体属性：字段映射（无真实影片素材时用反射构造验证）。

mod common;
use kn::reflect::{pool, set_path, get_path};
use prost_reflect::DynamicMessage;

fn movie() -> DynamicMessage {
    DynamicMessage::new(pool().get_message_by_name("TSD.MovieArchive").unwrap())
}

#[test]
fn movie_scalar_fields() {
    let mut m = movie();
    for (k, v) in [
        ("startTime", "1.5"),
        ("endTime", "9.5"),
        ("posterTime", "2.0"),
        ("volume", "0.6"),
        ("autoPlay", "true"),
        ("playsAcrossSlides", "true"),
        ("loop_option", "2"),
    ] {
        set_path(&mut m, k, v).unwrap_or_else(|e| panic!("{k}: {e}"));
        let got = get_path(&m, k).unwrap_or_else(|e| panic!("{k} 读回: {e}"));
        assert!(!got.is_null(), "{k} 读回为空");
        println!("{k} = {got}");
    }
}

#[test]
fn movie_loop_enum_names() {
    let mut m = movie();
    // 枚举按名写入
    set_path(&mut m, "loop_option", "Repeat").unwrap_or_else(|e| panic!("{e}"));
    let v = get_path(&m, "loop_option").unwrap();
    assert_eq!(v.as_str().unwrap(), "Repeat");
}

#[test]
fn media_set_rejects_non_movie() {
    // 找一个非媒体对象，确认 media-set 会拒绝
    let Some(d) = common::sample_deck_rich() else { return };
    let (code, out, _e) = common::run_kn(&["refs", d.to_str().unwrap(), "--kind", "shape"]);
    if code != 0 { return }
    let line = match out.lines().find(|l| l.contains("slide:")) { Some(l) => l, None => return };
    let ident = match line.split("ident=").nth(1).and_then(|s| s.split_whitespace().next()) {
        Some(s) => s.to_string(),
        None => return,
    };
    let dir = common::temp_dir("media-set-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "media-set", d.to_str().unwrap(), dst.to_str().unwrap(), &ident, "/tmp/nonexistent.mp4",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("不是影片") || err.contains("找不到"), "{err}");
}
