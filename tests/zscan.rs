#[test]
fn scan_cell_sizes() {
    use prost::Message;
    let dirs = ["/Users/yijiezhong/PARA/8.Code/AIDoc"];
    let mut files = Vec::new();
    for d in dirs {
        for e in walkdir(d) {
            if e.ends_with(".key") { files.push(e); }
        }
    }
    files.truncate(25);
    for f in files {
        let Ok(docs) = kn::write::load_docs(&f) else { continue };
        let map = kn::write::ident_map(&docs);
        let mut sizes = std::collections::BTreeMap::new();
        for (t, b) in map.values() {
            if kn::schema::type_name(*t) != Some("TST.TableModelArchive") { continue }
            let Ok(tm) = <kn::tst::TableModelArchive as Message>::decode(b.as_slice()) else { continue };
            let Some(tile) = tm.base_data_store.tiles.tiles.first() else { continue };
            let Some((di, si, oi)) = kn::write::find_object(&docs, tile.tile.identifier, "tile") else { continue };
            let Ok(tile) = <kn::tst::Tile as Message>::decode(docs[di].segs[si].objs[oi].as_slice()) else { continue };
            for ri in &tile.row_infos {
                let offs = ri.cell_offsets.as_ref().unwrap_or(&ri.cell_offsets_pre_bnc);
                for c in 0..ri.cell_count as usize {
                    if (c * 2 + 1) >= offs.len() { break }
                    let s = u16::from_le_bytes([offs[c*2], offs[c*2+1]]) as usize;
                    let e = if (c+1)*2+1 < offs.len() { u16::from_le_bytes([offs[(c+1)*2], offs[(c+1)*2+1]]) as usize } else { ri.cell_storage_buffer.as_ref().unwrap_or(&ri.cell_storage_buffer_pre_bnc).len() };
                    *sizes.entry(e.saturating_sub(s)).or_insert(0usize) += 1;
                }
            }
        }
        if !sizes.is_empty() {
            println!("{} -> {:?}", f.rsplit('/').next().unwrap_or(""), sizes);
        }
    }
}

fn walkdir(d: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(d) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { out.extend(walkdir(p.to_str().unwrap_or(""))) }
            else if let Some(s) = p.to_str() { out.push(s.to_string()) }
        }
    }
    out
}
