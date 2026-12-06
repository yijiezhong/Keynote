//! kn batch：对目录下所有 .key 批量执行子命令（2026-12-07 首次验证）。
mod common;

#[test]
fn batch_runs_over_directory() {
    let dir = common::temp_dir("batchcmd");
    let indir = dir.join("in");
    let outdir = dir.join("out");
    std::fs::create_dir_all(&indir).unwrap();
    std::fs::copy("tests/samples/标准验证样本.key", indir.join("a.key")).unwrap();
    std::fs::copy("tests/samples/对照-同格红.key", indir.join("b.key")).unwrap();

    let (code, out, err) = common::run_kn(&[
        "batch", indir.to_str().unwrap(), outdir.to_str().unwrap(),
        "text-style", "slide:1/body", "--size", "20",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("成功 2"), "应成功 2 个：{out}");
    assert!(out.contains("失败 0"), "不应有失败：{out}");
    assert!(outdir.join("a.key").exists(), "应写出 a.key");
    assert!(outdir.join("b.key").exists(), "应写出 b.key");
}

#[test]
fn batch_reports_failure_per_file() {
    let dir = common::temp_dir("batchcmd-bad");
    let indir = dir.join("in");
    let outdir = dir.join("out");
    std::fs::create_dir_all(&indir).unwrap();
    std::fs::copy("tests/samples/标准验证样本.key", indir.join("a.key")).unwrap();

    // 故意传不存在的 ref，应逐文件报失败但不中断
    let (code, out, _err) = common::run_kn(&[
        "batch", indir.to_str().unwrap(), outdir.to_str().unwrap(),
        "text-style", "slide:1/nonexistent", "--size", "20",
    ]);
    assert!(out.contains("失败 1") || code != 0, "应报失败：{out}");
}

/// --dry-run 只列文件，不建输出目录、不执行（2026-12-08 新增）。
#[test]
fn batch_dry_run_writes_nothing() {
    let dir = common::temp_dir("batch-dry");
    let indir = dir.join("in");
    let outdir = dir.join("out");
    std::fs::create_dir_all(&indir).unwrap();
    std::fs::copy("tests/samples/标准验证样本.key", indir.join("a.key")).unwrap();
    std::fs::copy("tests/samples/对照-同格红.key", indir.join("b.key")).unwrap();

    let (code, out, err) = common::run_kn(&[
        "batch", indir.to_str().unwrap(), outdir.to_str().unwrap(),
        "text-style", "slide:1/body", "--size", "20", "--dry-run",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("[dry-run]"), "应标注 dry-run：{out}");
    assert!(out.contains("2 个文件"), "应报告 2 个文件：{out}");
    assert!(!outdir.exists(), "dry-run 不应创建输出目录");
}
