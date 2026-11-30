fn dump(nodes: &[kn::iwa::Node], depth: usize, max_depth: usize, out: &mut Vec<String>) {
    for n in nodes {
        let pad = "  ".repeat(depth);
        match &n.value {
            kn::iwa::NodeValue::Bytes(v) => {
                let pr: String = v.iter().map(|b| if *b >= 32 && *b < 127 { *b as char } else { '.' }).collect();
                let is_text = pr.trim_matches('.').chars().count() > 3;
                out.push(format!("{pad}f{} b[{}]{}", n.field, v.len(), if is_text { format!(" «{pr}»") } else { String::new() }));
                if depth < max_depth {
                    if let Ok(sub) = kn::iwa::pb_parse_nodes(v) { if !sub.is_empty() { dump(&sub, depth+1, max_depth, out); } }
                }
            }
            kn::iwa::NodeValue::Varint(x) => out.push(format!("{pad}f{} v={}", n.field, x)),
            kn::iwa::NodeValue::F32(b) => out.push(format!("{pad}f{} f32={}", n.field, f32::from_le_bytes(*b))),
            kn::iwa::NodeValue::F64(b) => out.push(format!("{pad}f{} f64={}", n.field, f64::from_le_bytes(*b))),
        }
    }
}

#[test]
fn dump_7580980() {
    let path = "/Users/yijiezhong/PARA/8.Code/AIDoc/长江存储/培训课件/长江存储培训-Day4-大规模敏捷.key";
    let docs = kn::write::load_docs(path).unwrap();
    let map = kn::write::ident_map(&docs);
    let (_, b) = map.get(&7580980u64).unwrap();
    let top = kn::iwa::pb_parse_nodes(b).unwrap();
    for n in &top {
        if n.field == 10000 {
            if let kn::iwa::NodeValue::Bytes(v) = &n.value {
                let sub = kn::iwa::pb_parse_nodes(v).unwrap();
                let mut out = Vec::new();
                dump(&sub, 0, 2, &mut out);
                for l in out.iter().take(40) { println!("{l}"); }
            }
        }
    }
}
