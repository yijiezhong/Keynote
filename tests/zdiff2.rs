#[test]
fn diff_format_samples() {
    use prost::Message;
    let base = std::env::var("HOME").unwrap() + "/Desktop/kn-格式样本/";
    let mut files = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&base) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "key").unwrap_or(false) {
                files.push(p.to_string_lossy().to_string());
            }
        }
    }
    files.sort();
    for path in &files {
        println!("== {}", path.rsplit('/').next().unwrap_or(""));
        let Ok(docs) = kn::write::load_docs(path) else { println!("  读取失败"); continue };
        let map = kn::write::ident_map(&docs);
        for (_id, (t, b)) in &map {
            if kn::schema::type_name(*t) != Some("TST.TableModelArchive") { continue }
            let Ok(tm) = <kn::tst::TableModelArchive as Message>::decode(b.as_slice()) else { continue };
            let Some(tile_ref) = tm.base_data_store.tiles.tiles.first() else { continue };
            let Some((di, si, oi)) = kn::write::find_object(&docs, tile_ref.tile.identifier, "tile") else { continue };
            let Ok(tile) = <kn::tst::Tile as Message>::decode(docs[di].segs[si].objs[oi].as_slice()) else { continue };
            for (ri, row) in tile.row_infos.iter().enumerate() {
                let offs = row.cell_offsets.as_ref().unwrap_or(&row.cell_offsets_pre_bnc);
                let buf = row.cell_storage_buffer.as_ref().unwrap_or(&row.cell_storage_buffer_pre_bnc);
                for c in 0..row.cell_count as usize {
                    if c*2+1 >= offs.len() { break }
                    let s = u16::from_le_bytes([offs[c*2], offs[c*2+1]]) as usize;
                    let e = if (c+1)*2+1 < offs.len() { u16::from_le_bytes([offs[(c+1)*2], offs[(c+1)*2+1]]) as usize } else { buf.len() };
                    let len = e.saturating_sub(s);
                    if len > 60000 { continue }
                    if ri >= 1 && c == 1 {
                        println!("  row={ri} col={c} len={len} {:02x?}", &buf[s..e.min(buf.len())]);
                    }
                }
            }
            break;
        }
    }
}
