//! 位置别名换算。
#[test]
fn resolve_position_aliases() {
    let (x, y) = kn::apple::resolve_position("center", 400, 200);
    assert_eq!((x, y), (312, 284));  // (1024-400)/2, (768-200)/2
    let (x2, y2) = kn::apple::resolve_position("bottom-left", 100, 100);
    assert_eq!((x2, y2), (60, 608)); // 60, 768-100-60
    let (x3, y3) = kn::apple::resolve_position("unknown", 100, 100);
    assert_eq!((x3, y3), (100, 100)); // 默认
}
