//! 边界情况的错误信息（2026-12-08 改进：目录/非 zip 文件报错更直白）。
mod common;

#[test]
fn directory_arg_gives_clear_error() {
    let (code, _o, err) = common::run_kn(&["outline", "tests/samples"]);
    assert_ne!(code, 0);
    assert!(err.contains("是一个目录"), "应说明是目录：{err}");
    assert!(err.contains("请传具体的 .key 文件"), "应给出建议：{err}");
    assert!(!err.contains("os error 21"), "不应暴露底层错误码：{err}");
}

#[test]
fn non_zip_file_gives_clear_error() {
    let dir = common::temp_dir("badfile");
    let p = dir.join("fake.key");
    std::fs::write(&p, b"hello world").unwrap();
    let (code, _o, err) = common::run_kn(&["outline", p.to_str().unwrap()]);
    assert_ne!(code, 0);
    assert!(err.contains("不是 Keynote 文件"), "应说明不是 Keynote：{err}");
    assert!(!err.contains("EOCD"), "不应暴露 zip 内部错误：{err}");
}

#[test]
fn empty_file_gives_clear_error() {
    let dir = common::temp_dir("badfile-empty");
    let p = dir.join("empty.key");
    std::fs::write(&p, b"").unwrap();
    let (code, _o, err) = common::run_kn(&["outline", p.to_str().unwrap()]);
    assert_ne!(code, 0);
    assert!(err.contains("不是 Keynote 文件") || err.contains("不是有效的 .key"), "{err}");
}
