//! set-transition：转场设置。

mod common;

#[test]
fn set_transition_rejects_flag_form() {
    let p = "tests/samples/标准验证样本.key";
    let dst = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/标准验证样本.key");
    let (code, _o, err) = common::run_kn(&[
        "set-transition", p, "/tmp/kn-tr-test.key", "1", "--effect", "apple:dissolve",
    ]);
    assert_ne!(code, 0);
    // 错误信息随实现演进（2026-12-06 起支持 k=v，提示改为「用法」）
    assert!(err.contains("用法") || err.contains("effect="), "{err}");
    let _ = dst;
}
