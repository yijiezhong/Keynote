//! 补测「实现了但从没测过」的参数（2026-12-08，由 scripts/check-param-coverage.py 发现）。
mod common;

const S: &str = "tests/samples/样例.key";

/// `outline --limit` 文本模式生效（2026-12-08 修好：第 1028 行的循环漏了 take）。
#[test]
fn outline_limit() {
    let (code, out, err) = common::run_kn(&["outline", S, "--limit", "3"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("第 4 页") && !out.contains("第4页"), "不应超过 3 页：{out}");
}

/// `--json` 模式下 --limit 生效（对照组）。
#[test]
fn outline_limit_json_works() {
    let (code, out, err) = common::run_kn(&["outline", S, "--limit", "3", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v.as_array().map(|a| a.len()).unwrap_or(0) <= 3, "JSON 模式应 ≤3 条：{}", &out[..150.min(out.len())]);
}

#[test]
fn images_limit() {
    let (code, out, err) = common::run_kn(&["images", S, "--limit", "2", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert_eq!(v.as_array().map(|a| a.len()), Some(2), "--limit 2 应只返回 2 条：{out}");
}

#[test]
fn charts_limit() {
    let (code, out, err) = common::run_kn(&["charts", "tests/samples/标准验证样本.key", "--limit", "1", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert!(v.as_array().map(|a| a.len()).unwrap_or(0) <= 1, "--limit 1 应 ≤1 条：{out}");
}

#[test]
fn registry_limit() {
    let (code, out, err) = common::run_kn(&["registry", "Chart", "--limit", "2"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.is_empty() || out.lines().count() <= 4, "--limit 2 应只列 2 条：{out}");
}

#[test]
fn props_all() {
    let (code, out, err) = common::run_kn(&["props", "tests/samples/对照-形状阴影.key", "slide:1/shape/0", "--all"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.is_empty(), "--all 应有输出");
}

#[test]
fn set_color_alpha() {
    let dir = common::temp_dir("paramsetcolor");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["set-color", "tests/samples/对照-形状阴影.key", dst.to_str().unwrap(), "1", "#FF0000", "--alpha", "0.5"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn set_text_style_italic() {
    let dir = common::temp_dir("paramitalic");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["set-text-style", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "1", "body", "--italic"]);
    assert_eq!(code, 0, "{err}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0);
    assert!(o2.contains("objects="), "{o2}");
}

/// `--md` 模式的 --limit 也生效（2026-12-08 补修）。
#[test]
fn outline_limit_md_works() {
    let (code, out, err) = common::run_kn(&["outline", S, "--md", "--limit", "3"]);
    assert_eq!(code, 0, "{err}");
    let n = out.lines().filter(|l| l.starts_with("## ")).count();
    assert!(n <= 3, "--md --limit 3 应有 ≤3 个标题行，实际 {n}：{}", &out[..200.min(out.len())]);
    assert!(!out.contains("## 4. ") && !out.contains("## 第 4 页"), "不应有第 4 页：{}", &out[..200.min(out.len())]);
}

/// set-table-size 按 ident 设置行高/列宽（2026-12-08 补测，纯文件操作）。
#[test]
fn set_table_size_row_height_col_width() {
    let dir = common::temp_dir("paramtablesize");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["set-table-size", "tests/samples/对照-同格红.key", dst.to_str().unwrap(), "7031029", "--row-height", "80", "--col-width", "200"]);
    assert_eq!(code, 0, "{err}\n{out}");
    // 读回确认
    let (c2, json, _e2) = common::run_kn(&["tables", dst.to_str().unwrap(), "--json"]);
    assert_eq!(c2, 0);
    let v: serde_json::Value = serde_json::from_str(json.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert_eq!(arr[0]["row_heights"][0].as_f64(), Some(80.0), "行高应为 80：{json}");
    assert_eq!(arr[0]["column_widths"][0].as_f64(), Some(200.0), "列宽应为 200：{json}");
}

/// add-col --at：在指定位置加列（2026-12-08 补测）。
#[test]
fn add_col_at() {
    let dir = common::temp_dir("paramaddcol");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["add-col", "tests/samples/对照-同格红.key", dst.to_str().unwrap(), "7031029", "--at", "2"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("4 → 5"), "列数应 4→5：{out}");
    let (c2, json, _e2) = common::run_kn(&["tables", dst.to_str().unwrap(), "--json"]);
    assert_eq!(c2, 0);
    let v: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
    assert_eq!(v[0]["columns"].as_u64(), Some(5), "读回应为 5 列：{json}");
}

/// add-row --at：复制某行并插到指定位置（2026-12-08 补测）。
#[test]
fn add_row_at() {
    let dir = common::temp_dir("paramaddrow");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["add-row", "tests/samples/对照-同格红.key", dst.to_str().unwrap(), "7031029", "1", "--at", "2"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("5 → 6"), "行数应 5→6：{out}");
    let (c2, json, _e2) = common::run_kn(&["tables", dst.to_str().unwrap(), "--json"]);
    assert_eq!(c2, 0);
    let v: serde_json::Value = serde_json::from_str(json.trim()).unwrap();
    assert_eq!(v[0]["rows"].as_u64(), Some(6), "读回应为 6 行：{json}");
}

/// dup-shape --offset：复制形状并偏移（2026-12-08 补测）。
#[test]
fn dup_shape_offset() {
    let dir = common::temp_dir("paramdupshape");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["dup-shape", "tests/samples/对照-形状阴影.key", dst.to_str().unwrap(), "1", "slide:1/shape/0", "--offset", "100,100"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("已复制"), "应报告已复制：{out}");
    assert!(out.contains("offset 100,100"), "应确认 offset：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0);
    assert!(o2.contains("objects="), "{o2}");
}

/// edit --resize：文本替换（--resize 表示文件尺寸变了，要重算）2026-12-08 补测。
#[test]
fn edit_replace_with_resize() {
    let dir = common::temp_dir("paramedit");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["edit", "tests/samples/标准验证样本.key", dst.to_str().unwrap(), "-", "验证", "校验", "--resize"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("已替换"), "应报告替换数：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0);
    assert!(o2.contains("objects="), "{o2}");
}

/// `--copy-style` 复制样式（新增样式对象），不带则原地改（2026-12-08 补测）。
#[test]
fn shape_copy_style_adds_new_style() {
    let dir = common::temp_dir("paramcopystyle");
    let copy_dst = dir.join("copy.key");
    let inplace_dst = dir.join("inplace.key");

    let (c1, o1, e1) = common::run_kn(&["shape", "tests/samples/对照-形状阴影.key", copy_dst.to_str().unwrap(), "slide:1/shape/0", "fill=#FF0000", "--copy-style"]);
    assert_eq!(c1, 0, "{e1}\n{o1}");
    assert!(o1.contains("新样式 ident="), "--copy-style 应新建样式：{o1}");

    let (c2, o2, e2) = common::run_kn(&["shape", "tests/samples/对照-形状阴影.key", inplace_dst.to_str().unwrap(), "slide:1/shape/1", "fill=#00FF00"]);
    assert_eq!(c2, 0, "{e2}\n{o2}");

    // --copy-style 应「新增」样式对象；不带则「修改」
    let (c3, d1, _e3) = common::run_kn(&["diff", "tests/samples/对照-形状阴影.key", copy_dst.to_str().unwrap(), "--type", "ShapeStyle"]);
    assert_eq!(c3, 0);
    assert!(d1.contains("新增 1"), "--copy-style 应新增样式对象：{d1}");

    let (c4, d2, _e4) = common::run_kn(&["diff", "tests/samples/对照-形状阴影.key", inplace_dst.to_str().unwrap(), "--type", "ShapeStyle"]);
    assert_eq!(c4, 0);
    assert!(!d2.contains("新增 1"), "不带 --copy-style 不应新增样式：{d2}");
}

/// colors --used：统计去重后的颜色数（2026-12-08 补测）。
#[test]
fn colors_used() {
    let (code, out, err) = common::run_kn(&["colors", "tests/samples/标准验证样本.key", "--used"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("去重后"), "应报去重后颜色数：{out}");
    assert!(out.contains("种颜色"), "{out}");
}

/// set-table-fill --band：隔行变色（2026-12-08 修了 AppleScript 变量名笔误后补测）。
#[test]
fn set_table_fill_band() {
    let dir = common::temp_dir("paramband");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["set-table-fill", "tests/samples/对照-同格红.key", dst.to_str().unwrap(), "7031029", "--band", "#EEEEEE"]);
    // 需要 Keynote；如果环境不可用会超时/失败，这里只断言「不是变量名错误」
    assert!(!err.contains("没有定义"), "不应再出现 AppleScript 变量未定义错误：{err}");
    if code == 0 {
        assert!(out.contains("已写出"), "{out}");
        let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
        assert_eq!(c2, 0, "写出后应可解析");
        assert!(o2.contains("objects="), "{o2}");
    }
}
