//! 文本型位置参数拒绝 -- 开头（防止被当选项写坏）。
mod common;

#[test]
fn append_note_rejects_flag_text() {
    let p = "tests/samples/标准验证样本.key";
    let (code, _o, err) = common::run_kn(&["append-note", p, "/tmp/kn-flag-note.key", "1", "--force"]);
    assert_ne!(code, 0);
    assert!(err.contains("位置参数"), "{err}");
}

#[test]
fn comment_add_rejects_flag_text() {
    let p = "tests/samples/标准验证样本.key";
    let (code, _o, err) = common::run_kn(&["comment-add", p, "/tmp/kn-flag-comment.key", "slide:1/title", "--force"]);
    assert_ne!(code, 0);
    assert!(err.contains("位置参数"), "{err}");
}

#[test]
fn insert_text_rejects_flag_text() {
    let p = "tests/samples/标准验证样本.key";
    let (code, _o, err) = common::run_kn(&[
        "insert-text", p, "/tmp/kn-flag-itext.key", "1", "100", "450", "400", "120", "--force",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("位置参数"), "{err}");
}
