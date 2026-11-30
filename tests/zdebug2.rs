#[test]
fn dump_cell() {
    use prost::Message;
    let path = std::env::var("KN_DUMP").unwrap_or_else(|_| "/Users/yijiezhong/PARA/8.Code/AIDoc/自建知识库-选型与实现.key".into());
    let docs = kn::write::load_docs(&path).unwrap();
    let map = kn::write::ident_map(&docs);
    let (_, tb) = map.get(&7031451).unwrap();
    let tm = <kn::tst::TableModelArchive as Message>::decode(tb.as_slice()).unwrap();
    let tile_id = tm.base_data_store.tiles.tiles.first().unwrap().tile.identifier;
    let (di, si, oi) = kn::write::find_object(&docs, tile_id, "tile").unwrap();
    let tile = <kn::tst::Tile as Message>::decode(docs[di].segs[si].objs[oi].as_slice()).unwrap();
    for ri in &tile.row_infos {
        let offs = ri.cell_offsets.as_ref().unwrap_or(&ri.cell_offsets_pre_bnc);
        let buf = ri.cell_storage_buffer.as_ref().unwrap_or(&ri.cell_storage_buffer_pre_bnc);
        let n = ri.cell_count as usize;
        for c in 0..n {
            let start = u16::from_le_bytes([offs[(c * 2) as usize], offs[(c * 2 + 1) as usize]]) as usize;
            let end = if c + 1 < n {
                u16::from_le_bytes([offs[((c + 1) * 2) as usize], offs[((c + 1) * 2 + 1) as usize]]) as usize
            } else { buf.len() };
            let cell = &buf[start..end];
            println!("row={} col={} len={} bytes={:?}", ri.tile_row_index, c, end - start, &cell[..(end - start).min(48)]);
            if let Ok(nodes) = kn::iwa::pb_parse_nodes(cell) {
                for nd in &nodes {
                    println!("    field={} value={:?}", nd.field, nd.value);
                }
            }
        }
    }
}
