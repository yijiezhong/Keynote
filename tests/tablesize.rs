//! table row-size / col-size：单行行高、单列列宽（HeaderStorageBucket.Header.size）。
mod common;

const S: &str = "tests/samples/对照-同格红.key";
const T: &str = "slide:1/table/1";

#[test]
fn row_size_sets_size_and_is_1based() {
    let dir = common::temp_dir("tablesize-row");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["table", S, dst.to_str().unwrap(), T, "row-size=2:80"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "object:7031033", "headers"]);
    assert_eq!(c2, 0, "{e2}");
    let v: serde_json::Value = serde_json::from_str(&o2).expect("headers 应为 JSON");
    let sizes: Vec<f64> = v.as_array().unwrap().iter().map(|x| x["size"].as_f64().unwrap()).collect();
    assert_eq!(sizes[1], 80.0, "第 2 行（1-based）应为 80：{sizes:?}");
    assert_eq!(sizes[0], 160.0, "第 1 行应保持 160：{sizes:?}");
}

#[test]
fn col_size_sets_size() {
    let dir = common::temp_dir("tablesize-col");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["table", S, dst.to_str().unwrap(), T, "col-size=1:200"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, o2, e2) = common::run_kn(&["get", dst.to_str().unwrap(), "object:7031032", "headers"]);
    assert_eq!(c2, 0, "{e2}");
    let v: serde_json::Value = serde_json::from_str(&o2).expect("headers 应为 JSON");
    assert_eq!(v.as_array().unwrap()[0]["size"].as_f64().unwrap(), 200.0, "第 1 列应为 200：{o2}");
}

#[test]
fn row_size_rejects_out_of_range() {
    let dir = common::temp_dir("tablesize-bad");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&["table", S, dst.to_str().unwrap(), T, "row-size=99:80"]);
    assert_ne!(code, 0);
    assert!(err.contains("行号 越界") || err.contains("越界"), "{err}");
}
