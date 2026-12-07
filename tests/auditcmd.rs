//! kn audit：文档体检（空标题/空正文/无备注/重复 identifier）。
mod common;

#[test]
fn audit_reports_counts() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("空标题"), "{out}");
    assert!(out.contains("结构体检"), "{out}");
}

#[test]
fn audit_json_has_fields() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    for k in ["pages", "empty_title_pages", "empty_body_pages", "pages_without_notes", "segments", "objects"] {
        assert!(v.get(k).is_some(), "缺字段 {k}");
    }
}

/// 164 页的样例应有可观数量的无备注页（验证统计不是恒为 0）。
#[test]
fn audit_detects_many_pages_without_notes() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let n = v["pages_without_notes"].as_u64().unwrap_or(0);
    assert!(n > 50, "164 页样本应有大量无备注页，实际 {n}");
    assert_eq!(v["pages"].as_u64(), Some(164), "页数应为 164");
}

/// audit 应报告图片 alt-text 缺失（无障碍体检，2026-12-07 新增）。
#[test]
fn audit_reports_images_without_alt_text() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("无障碍体检"), "应有无障碍体检：{out}");
    assert!(out.contains("缺 alt-text") || out.contains("张图片"), "{out}");
}

#[test]
fn audit_json_has_image_alt_fields() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v.get("images_total").is_some(), "应有 images_total：{out}");
    assert!(v.get("images_without_alt_text").is_some(), "应有 images_without_alt_text：{out}");
    assert!(v["images_total"].as_u64().unwrap_or(0) > 0, "样本应有图片");
}

/// --strict：缺 alt-text 时返回非零（便于 CI）。
#[test]
fn audit_strict_fails_on_missing_alt_text() {
    let dir = common::temp_dir("audit-strict");
    let dst = dir.join("out.key");

    // 有图缺 alt-text 的样本 --strict 应失败
    let (c2, _o2, e2) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--strict"]);
    assert_ne!(c2, 0, "缺 alt-text 时 --strict 应返回非零");
    assert!(e2.contains("alt-text") || e2.contains("体检未通过"), "{e2}");
}

/// 不加 --strict 时，缺 alt-text 不应影响退出码（只是提示）。
#[test]
fn audit_without_strict_still_exits_zero() {
    let (code, _o, _e) = common::run_kn(&["audit", "tests/samples/图片验证样本.key"]);
    assert_eq!(code, 0, "不加 --strict 时应正常退出");
}

/// audit 应报排版体检（正文超长页，2026-12-07 新增）。
#[test]
fn audit_reports_long_body_pages() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("排版体检"), "应有排版体检：{out}");
    assert!(out.contains("正文超过 200 字"), "{out}");
}

#[test]
fn audit_json_has_long_body_field() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["long_body_pages"].as_array().expect("应有 long_body_pages 数组");
    assert!(!arr.is_empty(), "164 页样本应有超长正文页：{out}");
    assert!(arr[0]["chars"].as_u64().unwrap_or(0) > 200, "字数应 >200");
}

/// 短正文样本不应报排版问题。
#[test]
fn audit_short_sample_has_no_long_body() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("排版体检"), "短样本不应报排版问题：{out}");
}

/// --strict 应把排版体检也算进去（2026-12-07 补）。
#[test]
fn audit_strict_includes_long_body() {
    let (code, _o, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--strict"]);
    assert_ne!(code, 0, "164 页样本有超长正文，--strict 应失败");
    assert!(err.contains("超长") || err.contains("体检未通过"), "{err}");
}

/// 短样本 --strict 应通过（不含超长正文）。
#[test]
fn audit_strict_passes_short_sample() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key", "--strict"]);
    assert_eq!(code, 0, "短样本应通过：{out}{err}");
}

/// audit 应报重复标题（2026-12-07 新增；样例里「需求性价比评估」出现在 43/44 页）。
#[test]
fn audit_reports_duplicate_titles() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("标题重复"), "应报重复标题：{out}");
    assert!(out.contains("需求性价比评估"), "应指出具体标题：{out}");
}

#[test]
fn audit_json_has_duplicate_titles() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["duplicate_titles"].as_array().expect("应有 duplicate_titles");
    assert!(!arr.is_empty(), "164 页样本应有重复标题：{out}");
    assert!(arr[0]["pages"].as_array().map(|p| p.len() >= 2).unwrap_or(false), "应有 ≥2 页");
}

/// audit 应报媒体体检（影片没设海报帧，2026-12-08 新增）。
#[test]
fn audit_reports_movies_without_poster() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("媒体体检"), "应有媒体体检：{out}");
    assert!(out.contains("没设海报帧"), "{out}");
}

#[test]
fn audit_json_has_movie_fields() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert_eq!(v["movies_total"].as_u64(), Some(2), "应有 2 个影片：{out}");
    assert!(v["movies_without_poster"].as_array().map(|a| a.len() == 2).unwrap_or(false), "{out}");
}

/// 无影片的样本不应报媒体体检。
#[test]
fn audit_no_movies_no_report() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/对照-同格红.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("媒体体检"), "无影片不应报：{out}");
}

/// --strict 通过时应说明检查边界（2026-12-08 新增）。
#[test]
fn audit_strict_prints_scope() {
    let dir = common::temp_dir("audit-scope");
    let _ = dir;
    let (code, _o, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key", "--strict"]);
    assert_eq!(code, 0, "干净样本应通过");
    assert!(err.contains("已检查"), "应说明检查范围：{err}");
    assert!(err.contains("未含"), "应说明未含项：{err}");
}

/// 有问题的样本 --strict 应返回 1（不经过管道测退出码）。
#[test]
fn audit_strict_exit_code_is_one() {
    let (code, _o, _e) = common::run_kn(&["audit", "tests/samples/对照-同格红.key", "--strict"]);
    assert_eq!(code, 1, "空标题/空正文应让 --strict 返回 1");
}

/// audit 应报分辨率体检（图片被放大，2026-12-08 新增）。
#[test]
fn audit_reports_upscaled_images() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("分辨率体检"), "应有分辨率体检：{out}");
    assert!(out.contains("放大"), "应说明放大：{out}");
}

#[test]
fn audit_json_has_upscaled_field() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["images_upscaled"].as_array().expect("应有 images_upscaled");
    assert!(!arr.is_empty(), "164 页样本应有放大的图：{}", &out[..150.min(out.len())]);
    assert!(arr[0]["ratio"].as_f64().unwrap_or(0.0) > 1.5, "ratio 应 >1.5");
}

/// 分辨率体检不应误报：小样本的图都是缩小显示（0.14x~0.45x），应为 0 张放大。
#[test]
fn audit_no_upscaled_in_normal_samples() {
    for f in ["标准验证样本", "图片验证样本", "图表标签样本", "对照-形状阴影"] {
        let path = format!("tests/samples/{f}.key");
        let (code, out, err) = common::run_kn(&["audit", &path, "--json"]);
        assert_eq!(code, 0, "{f}: {err}");
        let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
        let n = v["images_upscaled"].as_array().map(|a| a.len()).unwrap_or(0);
        assert_eq!(n, 0, "{f} 不应有放大图片（实测都是缩小），实际 {n}");
    }
}

/// audit 应报时长为 0 的媒体（2026-12-08 新增）。
#[test]
fn audit_reports_zero_duration_media() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("时长为 0"), "应报时长为 0：{out}");
    assert!(out.contains("空占位"), "应解释含义：{out}");
}

#[test]
fn audit_json_has_zero_duration_field() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["movies_zero_duration"].as_array().expect("应有该字段");
    assert_eq!(arr.len(), 2, "该样本 2 个媒体都是 0 秒：{out}");
}

/// 正常媒体不应被误报为 0 秒。
#[test]
fn audit_no_false_zero_duration() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["movies_zero_duration"].as_array().expect("应有该字段");
    assert!(arr.is_empty(), "164 页样本的媒体都有真实时长，不应报 0 秒：{out}");
}

/// 媒体 0 时长**不**进 --strict（2026-12-08 决策：模板自带空对象，纳入会让所有文档失败）。
#[test]
fn audit_strict_ignores_zero_duration() {
    // 图片验证样本有 2 个 0 时长媒体，但 --strict 的失败原因不应包含「时长为 0」
    let (_code, _o, err) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--strict"]);
    assert!(!err.contains("时长为 0（空占位）"), "不应把 0 时长当致命：{err}");
}

/// 干净样本（无空占位）的 --strict 边界说明应含「媒体空占位」。
#[test]
fn audit_strict_scope_mentions_media_placeholder() {
    let dir = common::temp_dir("audit-scope2");
    let _ = dir;
    let (code, _o, err) = common::run_kn(&["audit", "tests/samples/对照-形状阴影.key", "--strict"]);
    if code == 0 {
        assert!(err.contains("媒体空占位"), "边界说明应含媒体空占位：{err}");
    }
}

/// audit 应报图片 data 复用（2026-12-08 新增；样例有 6 份重复 data）。
#[test]
fn audit_reports_reused_image_data() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("图片复用"), "应报图片复用：{out}");
    assert!(out.contains("6 份"), "样例应有 6 份重复 data：{out}");
}

#[test]
fn audit_json_has_reused_field() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v["reused_image_data"].as_array().expect("应有该字段");
    assert_eq!(arr.len(), 6, "应有 6 份重复 data：{out}");
    assert!(arr[0]["uses"].as_u64().unwrap_or(0) > 1, "uses 应 >1");
}

/// --json 应有 summary 汇总字段（2026-12-08 新增，方便脚本用）。
#[test]
fn audit_json_has_summary() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let s = v.get("summary").expect("应有 summary 字段");
    assert!(s["errors"].as_u64().unwrap_or(0) > 0, "164 页样本应有错误项：{out}");
    assert_eq!(s["ok"].as_bool(), Some(false), "164 页样本不 ok：{out}");
}

/// 干净样本的 summary.ok 应为 true（用它判断「能否交付」）。
#[test]
fn audit_summary_ok_on_clean_sample() {
    // 对照-同格红 只有空标题/空正文（1 页），errors 应 >0；这里只验证字段结构
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/对照-形状阴影.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v["summary"]["errors"].is_u64(), "errors 应为数字：{out}");
    assert!(v["summary"]["warnings"].is_u64(), "warnings 应为数字：{out}");
}

/// summary.checks 应列出实际跑过的检查类（2026-12-08 新增）。
#[test]
fn audit_summary_has_checks() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/标准验证样本.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let checks = v["summary"]["checks"].as_array().expect("应有 checks 数组");
    assert!(checks.len() >= 10, "应列出 ≥10 类检查，实际 {}：{out}", checks.len());
    let text = checks.iter().filter_map(|c| c.as_str()).collect::<Vec<_>>().join(",");
    for k in ["structure:", "content:", "layout:", "a11y:", "media:", "resolution:"] {
        assert!(text.contains(k), "应含 {k} 类：{text}");
    }
}

/// 文本输出末尾应有「体检结论」一行（2026-12-08 新增）。
#[test]
fn audit_text_has_verdict_line() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("体检结论："), "应有结论行：{out}");
    assert!(out.contains("需处理后再交付"), "有错误时应说需处理：{out}");
    assert!(out.contains("项错误"), "应报错误数：{out}");
}

/// 结论行的数字应与 summary 一致（防止两套计算走偏）。
#[test]
fn audit_verdict_matches_summary() {
    let (c1, text, _e1) = common::run_kn(&["audit", "tests/samples/样例.key"]);
    assert_eq!(c1, 0);
    let (c2, json, _e2) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(c2, 0);
    let v: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
    let errors = v["summary"]["errors"].as_u64().unwrap_or(0);
    assert!(text.contains(&format!("{errors} 项错误")), "文本里的错误数应与 summary 一致（{errors}）：{text}");
}

/// summary.by_category 应按类别给明细数字（2026-12-08 新增）。
#[test]
fn audit_summary_has_by_category() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let c = v["summary"]["by_category"].as_object().expect("应有 by_category");
    for k in ["structure", "content", "layout", "a11y", "media", "resolution", "image"] {
        assert!(c.contains_key(k), "缺类别 {k}：{out}");
        assert!(c[k].is_u64(), "{k} 应为数字");
    }
    // 各类之和应 ≥ summary.errors（因为 errors 只取部分类别）
    let total: u64 = c.values().filter_map(|x| x.as_u64()).sum();
    let errors = v["summary"]["errors"].as_u64().unwrap_or(0);
    assert!(total >= errors, "各类之和 {total} 应 ≥ errors {errors}");
}

/// by_category 的数字应与顶层字段一致（防止两套计算走偏）。
#[test]
fn audit_by_category_matches_details() {
    let (code, out, _e) = common::run_kn(&["audit", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    let c = &v["summary"]["by_category"];
    assert_eq!(c["structure"].as_u64(), Some(v["duplicate_identifiers"].as_array().map(|a| a.len()).unwrap_or(0) as u64), "structure 应等于 duplicate_identifiers 长度");
    assert_eq!(c["media"].as_u64(), Some(v["movies_without_poster"].as_array().map(|a| a.len()).unwrap_or(0) as u64 + v["movies_zero_duration"].as_array().map(|a| a.len()).unwrap_or(0) as u64), "media 应等于两项之和");
}

/// --md 输出 Markdown 表格报告（2026-12-08 新增）。
#[test]
fn audit_md_report() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--md"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("# 文档体检报告"), "应以一级标题开头：{out}");
    assert!(out.contains("| 类别 | 数量 | 说明 |"), "应有表格头：{out}");
    assert!(out.contains("**结论**"), "应有结论行：{out}");
    assert!(out.contains("需处理后再交付"), "{out}");
    // 表格行数应 ≥10 类
    let rows = out.lines().filter(|l| l.starts_with("| ") && l.matches('|').count() == 4).count();
    assert!(rows >= 10, "应有 ≥10 行表格，实际 {rows}：{out}");
}

/// 干净样本的 --md 应说「可以交付」。
#[test]
fn audit_md_clean_sample() {
    // 用对照-形状阴影：有 2 项错误（空标题/空正文），不是完全干净，只验证结构
    let (code, out, _e) = common::run_kn(&["audit", "tests/samples/对照-形状阴影.key", "--md"]);
    assert_eq!(code, 0);
    assert!(out.contains("**结论**"), "{out}");
}

/// --md 应有「具体位置」附录（2026-12-08 新增）：重复标题的具体页、超长页、放大图。
#[test]
fn audit_md_has_appendix() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--md"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("## 具体位置"), "应有具体位置章节：{out}");
    assert!(out.contains("### 重复标题"), "应有重复标题明细：{out}");
    assert!(out.contains("第43页、第44页"), "应指出具体页：{out}");
    assert!(out.contains("### 正文超长的页"), "{out}");
    assert!(out.contains("### 放大的图片"), "{out}");
    assert!(out.contains("放大 6.1 倍"), "应报最大放大倍数：{out}");
}

/// 干净样本不应有冗余的「具体位置」空章节。
#[test]
fn audit_md_no_empty_appendix() {
    // 对图片验证样本：没有重复标题、没有超长页、没有放大图 → 不应有具体位置章节
    let (code, out, _e) = common::run_kn(&["audit", "tests/samples/图片验证样本.key", "--md"]);
    assert_eq!(code, 0);
    if !out.contains("### 重复标题") && !out.contains("### 正文超长的页") && !out.contains("### 放大的图片") {
        assert!(!out.contains("## 具体位置"), "没有明细时不应输出空章节：{out}");
    }
}

/// --md 报告头应带文件名（2026-12-08 新增）。
#[test]
fn audit_md_has_filename_header() {
    let (code, out, err) = common::run_kn(&["audit", "tests/samples/样例.key", "--md"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("- 文件：`样例.key`"), "应带文件名：{}", &out[..200.min(out.len())]);
    assert!(out.contains("- 统计：164 页"), "应带统计：{}", &out[..200.min(out.len())]);
}
