//! 测试共用工具：样例 deck 路径、临时目录、运行 kn 二进制。
use std::path::{Path, PathBuf};
use std::process::Command;

/// 样例 deck：优先环境变量 KN_SAMPLE_DECK，否则用本机 AIDoc 里的一份真实文件。
pub fn sample_deck() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("KN_SAMPLE_DECK") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let p = PathBuf::from(
        "/Users/yijiezhong/PARA/8.Code/AIDoc/Karpathy的LLM-Wiki搭建操作指南.key",
    );
    p.exists().then_some(p)
}

/// 第二份样例（含形状、图片；LiquidGlass 模板）。
pub fn sample_deck_rich() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("KN_SAMPLE_DECK_RICH") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let p = PathBuf::from(
        "/Users/yijiezhong/PARA/8.Code/AIDoc/设计规范/liquid-glass/LiquidGlass模板-4C培训设计系统.key",
    );
    p.exists().then_some(p)
}

/// 含构建动画与转场的样例。
pub fn sample_deck_anim() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("KN_SAMPLE_DECK_ANIM") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let p = PathBuf::from("/Users/yijiezhong/PARA/8.Code/AIDoc/实战项目管理/实战项目管理V4.key");
    p.exists().then_some(p)
}

/// 含图表的样例（客户文件，只读使用；不存在则跳过）。
pub fn sample_deck_chart() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("KN_SAMPLE_DECK_CHART") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let p = PathBuf::from("/Users/yijiezhong/PARA/8.Code/AIDoc/长江存储/培训课件/长江存储培训-Day4-大规模敏捷.key");
    p.exists().then_some(p)
}

/// 含表格的样例。
pub fn sample_deck_image() -> Option<PathBuf> {
    let p = PathBuf::from("tests/samples/图片验证样本.key");
    if p.exists() { Some(p) } else { None }
}

pub fn sample_deck_table() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("KN_SAMPLE_DECK_TABLE") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let p = PathBuf::from("/Users/yijiezhong/PARA/8.Code/AIDoc/自建知识库-选型与实现.key");
    p.exists().then_some(p)
}

/// 测试专用临时目录（进程级，测试结束不自动删，便于失败排查）。
pub fn temp_dir(tag: &str) -> PathBuf {
    // 顺手清理超过 1 小时的旧测试目录（避免大样本复制累积占满磁盘）
    if let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) {
        for e in rd.flatten() {
            let name = e.file_name();
            let n = name.to_string_lossy();
            if n.starts_with("kn-test-") {
                if let Ok(md) = e.metadata() {
                    if let Ok(el) = md.modified() {
                        if el.elapsed().map(|d| d.as_secs() > 3600).unwrap_or(false) {
                            let _ = std::fs::remove_dir_all(e.path());
                        }
                    }
                }
            }
        }
    }
    let mut p = std::env::temp_dir();
    p.push(format!("kn-test-{tag}-{}", std::process::id()));
    // 先清理同名旧目录（同一进程重复调用时），避免临时文件累积
    let _ = std::fs::remove_dir_all(&p);
    let _ = std::fs::create_dir_all(&p);
    p
}

/// 编译出的 kn 二进制路径（cargo test 时由 CARGO_BIN_EXE_kn 提供）。
pub fn kn_bin() -> &'static str {
    env!("CARGO_BIN_EXE_kn")
}

/// 运行 kn，返回 (退出码, stdout, stderr)。
pub fn run_kn(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(kn_bin())
        .args(args)
        .output()
        .expect("无法启动 kn");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

pub fn assert_file(p: &Path) {
    assert!(p.exists(), "期望文件存在：{}", p.display());
}
