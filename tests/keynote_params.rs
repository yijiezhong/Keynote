//! 依赖 Keynote 本体才能跑的参数测试（2026-12-08 补全）。
//!
//! 这些参数在 round 147 的参数覆盖检查里被标为「未测」；`open POSIX file` → `open -a`
//! 修好后（见 `docs/verification-status.zh-CN.md`）才第一次能真跑。
//!
//! **本组测试会调用 Keynote**（新建文档 / 导出），比纯文件测试慢，单例 5-15 秒。
//!
//! 2026-12-08：Keynote 同一时刻只能打开一个文档，**并发跑会互相干扰**
//! （实测 2 个失败、重跑全过）。用全局锁把所有会调 Keynote 的用例串行化。
mod common;

use std::sync::Mutex;

/// 保护「同一时刻只有一个用例在用 Keynote」。
static KEYNOTE_LOCK: Mutex<()> = Mutex::new(());

/// 拿锁跑一段会调用 Keynote 的逻辑。
fn with_keynote<T>(f: impl FnOnce() -> T) -> T {
    let _guard = KEYNOTE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    f()
}

/// `export-png --pages`：只导出指定页。
#[test]
fn export_png_pages_option() {
    with_keynote(|| {
    let dir = common::temp_dir("kp-export");
    let (code, out, err) = common::run_kn(&[
        "export-png", "tests/samples/标准验证样本.key", dir.to_str().unwrap(), "100", "--pages", "1",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("已导出"), "应报导出成功：{out}");
    let png = dir.join("slide-1.png");
    assert!(png.exists(), "应生成 slide-1.png");
    // 只导出 1 页，不应有 slide-2.png
    let png2 = dir.join("slide-2.png");
    assert!(!png2.exists(), "--pages 1 不应导出第 2 页");
    });
}

/// `new --layout`：指定版式新建。
#[test]
fn new_with_layout() {
    with_keynote(|| {
    let dir = common::temp_dir("kp-newlayout");
    let dst = dir.join("a.key");
    let (code, out, err) = common::run_kn(&[
        "new", dst.to_str().unwrap(), "--title", "测试", "--layout", "标题与项目符号",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(dst.exists(), "应生成文件");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "生成的文件应可解析");
    assert!(o2.contains("show_slides=1"), "应有 1 页：{o2}");
    });
}

/// `new --theme`：指定主题新建。
#[test]
fn new_with_theme() {
    with_keynote(|| {
    let dir = common::temp_dir("kp-newtheme");
    let dst = dir.join("b.key");
    let (code, out, err) = common::run_kn(&[
        "new", dst.to_str().unwrap(), "--title", "T", "--theme", "V9", "--layout", "标题项目符号",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("V9"), "应回显主题名：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0);
    assert!(o2.contains("show_slides=1"), "{o2}");
    });
}

/// `add-slide --after N`：插到指定页之后。
#[test]
fn add_slide_after() {
    with_keynote(|| {
    let dir = common::temp_dir("kp-after");
    let base = dir.join("base.key");
    let out2 = dir.join("two.key");
    let (c1, _o1, e1) = common::run_kn(&["new", base.to_str().unwrap(), "--title", "第一页", "--layout", "标题与项目符号"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, o2, e2) = common::run_kn(&["add-slide", base.to_str().unwrap(), out2.to_str().unwrap(), "标题与项目符号", "--after", "1"]);
    assert_eq!(c2, 0, "{e2}\n{o2}");
    assert!(o2.contains("共 2 页"), "应变成 2 页：{o2}");
    let (c3, o3, _e3) = common::run_kn(&["verify", out2.to_str().unwrap()]);
    assert_eq!(c3, 0);
    assert!(o3.contains("show_slides=2"), "读回应为 2 页：{o3}");
    });
}

/// `add-slide --replace N`：替换指定页（页数不变）。
#[test]
fn add_slide_replace() {
    with_keynote(|| {
    let dir = common::temp_dir("kp-replace");
    let base = dir.join("base.key");
    let out2 = dir.join("rep.key");
    let (c1, _o1, e1) = common::run_kn(&["new", base.to_str().unwrap(), "--title", "第一页", "--layout", "标题与项目符号"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, o2, e2) = common::run_kn(&["add-slide", base.to_str().unwrap(), out2.to_str().unwrap(), "标题与项目符号", "--replace", "1"]);
    assert_eq!(c2, 0, "{e2}\n{o2}");
    assert!(o2.contains("共 1 页"), "替换后仍是 1 页：{o2}");
    let (c3, o3, _e3) = common::run_kn(&["verify", out2.to_str().unwrap()]);
    assert_eq!(c3, 0);
    assert!(o3.contains("show_slides=1"), "读回应为 1 页：{o3}");
    });
}
