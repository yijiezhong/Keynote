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
    assert!(err.contains("位置参数"), "{err}");
    let _ = dst;
}
