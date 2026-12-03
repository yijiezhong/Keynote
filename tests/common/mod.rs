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

/// PID 是否还活着（`kill -0` 只做存在性探测，不发信号）。
fn pid_alive(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// 测试专用临时目录（进程级）。
///
/// **清理策略（2026-12-04 二次修订）**：只删**确定已废弃**的 `kn-test-*` 目录——
/// ① 目录名末尾 PID 已不存活；② 或目录修改时间超过 6 小时。
/// 不再「全清其他进程」：cargo test 默认并行跑多个测试二进制、同一二进制内
/// 也多线程并发，上一版把兄弟进程/线程正在使用的目录删掉，导致 chart 等测试
/// 写 `out.key.tmp` 报 `No such file or directory`（11 过 5 挂）。
/// 累积问题仍在控制内：每个测试进程结束即留下可回收目录，下一次跑测试就会清掉。
pub fn temp_dir(tag: &str) -> PathBuf {
    let my_prefix = format!("kn-test-{}-{}", tag, std::process::id());
    if let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) {
        for e in rd.flatten() {
            let name = e.file_name();
            let n = name.to_string_lossy();
            if !n.starts_with("kn-test-") {
                continue;
            }
            // 目录名格式：kn-test-<tag>-<pid>，从末尾解析 PID
            let pid = n.rsplit('-').next().and_then(|s| s.parse::<u32>().ok());
            let too_old = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map(|d| d.as_secs() > 6 * 3600)
                .unwrap_or(false);
            let owner_dead = pid.map(|p| !pid_alive(p)).unwrap_or(true);
            if too_old || owner_dead {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
    let mut p = std::env::temp_dir();
    p.push(&my_prefix);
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
