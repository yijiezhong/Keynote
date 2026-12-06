//! lock：锁定/解锁对象（DrawableArchive.locked）。
mod common;

#[test]
fn lock_set_and_unlock() {
    let dir = common::temp_dir("lock");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["lock", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "slide:1/shape/1", "on"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "slide:1/shape/1", "super.super.locked"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(o2.contains("true"), "应为锁定：{o2}");

    let dst2 = dir.join("out2.key");
    let (c3, _o3, e3) = common::run_kn(&["lock", dst.to_str().unwrap(), dst2.to_str().unwrap(), "slide:1/shape/1", "off"]);
    assert_eq!(c3, 0, "{e3}");
    let (c4, o4, _e4) = common::run_kn(&["get", dst2.to_str().unwrap(), "slide:1/shape/1", "super.super.locked"]);
    assert_eq!(c4, 0);
    assert!(o4.contains("false"), "应已解锁：{o4}");
}
