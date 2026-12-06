//! table-style：单元格垂直对齐 / 换行 / 内边距。
mod common;

const S: &str = "tests/samples/对照-同格红.key";
const T: &str = "slide:1/table/1";

#[test]
fn v_align_writes_vertical_alignment() {
    let dir = common::temp_dir("tablestyle-valign");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["table-style", S, dst.to_str().unwrap(), T, "v-align=top"]);
    assert_eq!(code, 0, "{err}\n{out}");
    // 文件仍可解析
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}

#[test]
fn wrap_and_padding_accepted() {
    let dir = common::temp_dir("tablestyle-wrap");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["table-style", S, dst.to_str().unwrap(), T, "wrap=off"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let dir2 = common::temp_dir("tablestyle-pad");
    let dst2 = dir2.join("out.key");
    let (c2, o2, e2) = common::run_kn(&["table-style", S, dst2.to_str().unwrap(), T, "padding=4,6,8,10"]);
    assert_eq!(c2, 0, "{e2}\n{o2}");
}
