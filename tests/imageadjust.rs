//! kn image exposure/contrast/saturation：走「烘焙」路线（PIL 改原图再替换 Data/）。
mod common;

const S: &str = "tests/samples/图片验证样本.key";
const R: &str = "slide:1/image/3";

#[test]
fn image_exposure_bakes_and_keeps_valid() {
    let dir = common::temp_dir("imageadjust");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&["image", S, dst.to_str().unwrap(), R, "exposure=0.6"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("烘焙"), "应报告烘焙：{out}");
    let (c2, o2, _e2) = common::run_kn(&["verify", dst.to_str().unwrap()]);
    assert_eq!(c2, 0, "写出后应可解析");
    assert!(o2.contains("objects="), "{o2}");
}
