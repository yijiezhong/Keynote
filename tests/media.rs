//! 媒体属性：字段映射（无真实影片素材时用反射构造验证）。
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
