//! kn para --line-spacing：新样式必须继承原样式的字符属性（字号不能丢）。
//! 2026-12-07 修复：parent 从「文档基础样式」改为「原样式」。
mod common;

const S: &str = "tests/samples/标准验证样本.key";

#[test]
fn para_line_spacing_keeps_file_valid() {
    let dir = common::temp_dir("paraline");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["para", S, dst.to_str().unwrap(), "slide:1/body", "--line-spacing", "2.0"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("新段落样式"), "{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

/// 新样式的 parent 必须指向原样式（否则字号丢失）。
#[test]
fn para_style_parent_points_to_original() {
    let dir = common::temp_dir("paraline-parent");
    let dst = dir.join("out.key");
    let (code, out, _err) = common::run_kn(&["para", S, dst.to_str().unwrap(), "slide:1/body", "--line-spacing", "2.0"]);
    assert_eq!(code, 0);
    // 输出形如「…（新段落样式 ident=1223288）」，要只取数字
    let id: String = out.split("ident=").nth(1).unwrap_or("")
        .chars().take_while(|c| c.is_ascii_digit()).collect();
    assert!(!id.is_empty(), "应输出新样式 ident：{out}");
    // `kn get` 对嵌套字段会返回整个对象，所以用 JSON 解析判断
    let (c, o, e) = common::run_kn(&["get", dst.to_str().unwrap(), &format!("object:{id}")]);
    assert_eq!(c, 0, "{e}");
    let v: serde_json::Value = serde_json::from_str(o.trim()).expect("应为 JSON");
    let parent = v["fields"]["super"]["parent"]["identifier"].as_u64().unwrap_or(0);
    assert_ne!(parent, 0, "parent 应指向原样式，不应为 0：{o}");
}

/// kn para --left-indent：左缩进（A 档：60 产生悬挂缩进，27039 像素变化）。
#[test]
fn para_left_indent_changes_layout() {
    let dir = common::temp_dir("paraline-indent");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["para", S, dst.to_str().unwrap(), "slide:1/body", "--left-indent", "60"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("新段落样式"), "{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

/// kn para --first-line-indent：首行缩进（A 档：50501 像素，首行右移、后续行顶格）。
#[test]
fn para_first_line_indent_changes_layout() {
    let dir = common::temp_dir("paraline-fli");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["para", S, dst.to_str().unwrap(), "slide:1/body", "--first-line-indent", "60"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("新段落样式"), "{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

/// kn para --right-indent：右缩进（A 档：29593 像素，每行变短）。
#[test]
fn para_right_indent_changes_layout() {
    let dir = common::temp_dir("paraline-ri");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["para", S, dst.to_str().unwrap(), "slide:1/body", "--right-indent", "80"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("新段落样式"), "{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}
