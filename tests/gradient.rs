//! shape fill-gradient（linear）：能写出且文件可解析（A 档：蓝→红渐变已目检）。
mod common;

#[test]
fn gradient_linear_writes() {
    let dir = common::temp_dir("gradient");
    let base = dir.join("base.key");
    let shaped = dir.join("shaped.key");
    let out = dir.join("out.key");

    // 新建文档 + 插入形状
    let (c0, _o0, e0) = common::run_kn(&["new", base.to_str().unwrap(), "--title", "渐变测试", "--force"]);
    assert_eq!(c0, 0, "new 失败：{e0}");
    let (c1, o1, e1) = common::run_kn(&["insert-shape", base.to_str().unwrap(), shaped.to_str().unwrap(), "1", "100", "100", "500", "350"]);
    assert_eq!(c1, 0, "insert-shape 失败：{e1}\n{o1}");

    // 给插入的形状加线性渐变（新文档里 shape/3 是刚插入的那个）
    let (c2, o2, e2) = common::run_kn(&["shape", shaped.to_str().unwrap(), out.to_str().unwrap(), "slide:1/shape/3", "fill-gradient=#FF0000,#0000FF,90"]);
    assert_eq!(c2, 0, "fill-gradient 失败：{e2}\n{o2}");

    let (c3, o3, _e3) = common::run_kn(&["verify", out.to_str().unwrap()]);
    assert_eq!(c3, 0, "写出后应可解析");
    assert!(o3.contains("objects="), "{o3}");
}
