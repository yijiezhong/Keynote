//! kn images 显示 alt-text（2026-12-07 新增：此前 alt-text 写入后看不到）。
mod common;

const S: &str = "tests/samples/图片验证样本.key";

#[test]
fn images_json_has_alt_text_field() {
    let (code, out, err) = common::run_kn(&["images", S, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(arr[0].get("alt_text").is_some(), "应有 alt_text 字段：{out}");
}

#[test]
fn images_shows_alt_text_for_known_image() {
    let (code, out, err) = common::run_kn(&["images", S, "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().unwrap();
    // 样本里至少有前几张图带 Keynote 自动生成的描述
    let with_alt = arr.iter().filter(|x| x["alt_text"].as_str().map(|s| !s.is_empty()).unwrap_or(false)).count();
    assert!(with_alt >= 3, "样本应有多张带 alt-text 的图，实际 {with_alt}：{out}");
}

#[test]
fn images_written_alt_text_roundtrips() {
    let dir = common::temp_dir("imagesalt");
    let dst = dir.join("out.key");
    let (c1, _o1, e1) = common::run_kn(&["alt-text", S, dst.to_str().unwrap(), "slide:1/image/3", "测试用的绿色图标"]);
    assert_eq!(c1, 0, "{e1}");
    let (c2, out, _e2) = common::run_kn(&["images", dst.to_str().unwrap(), "--json"]);
    assert_eq!(c2, 0);
    let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    let arr = v.as_array().unwrap();
    assert!(arr.iter().any(|x| x["alt_text"].as_str() == Some("测试用的绿色图标")), "应能读到刚写的 alt-text：{out}");
}

/// images 应输出页码（2026-12-07 新增）。
#[test]
fn images_json_has_page_field() {
    let (code, out, err) = common::run_kn(&["images", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    assert!(arr[0].get("page").is_some(), "应有 page 字段：{}", &out[..200.min(out.len())]);
    let with_page = arr.iter().filter(|x| x["page"].as_u64().is_some()).count();
    assert!(with_page > 10, "164 页样本应有多张图带页码，实际 {with_page}");
}

#[test]
fn images_text_shows_page() {
    let (code, out, err) = common::run_kn(&["images", "tests/samples/样例.key"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("第") && out.contains("页"), "应显示页码：{}", &out[..200.min(out.len())]);
}

/// images --json 应含显示几何（2026-12-08 新增，用于判断是否被放大）。
#[test]
fn images_json_has_geometry() {
    let (code, out, err) = common::run_kn(&["images", "tests/samples/样例.key", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    let arr = v.as_array().expect("应为数组");
    for k in ["x", "y", "w", "h"] {
        assert!(arr[0].get(k).is_some(), "缺字段 {k}: {}", &out[..150.min(out.len())]);
    }
    // 至少一张有非零宽高
    assert!(arr.iter().any(|x| x["w"].as_f64().unwrap_or(0.0) > 1.0), "应有非零宽度");
}
