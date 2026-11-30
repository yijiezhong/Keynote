#[test]
fn dump_segments() {
    let path = std::env::var("KN_DUMP").unwrap_or_else(|_| "/tmp/kn-s1.key".into());
    let docs = kn::write::load_docs(&path).unwrap();
    for d in &docs {
        for (i, s) in d.segs.iter().enumerate() {
            let id = kn::iwa::ident_of(s).unwrap_or(0);
            if id == 4849 || id == 727 {
                println!("file={} seg={} ident={} objs={} meta={:?}", d.name, i, id, s.objs.len(), s.meta);
                for n in &s.ainfo {
                    println!("   field={} value={:?}", n.field, n.value);
                }
            }
        }
    }
}
