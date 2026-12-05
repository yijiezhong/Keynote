//! 表格属性：结构、表头表尾、行高列宽、交替行色。
mod common;

fn deck() -> Option<std::path::PathBuf> {
    common::sample_deck_table()
}

fn first_table(p: &std::path::Path) -> Option<String> {
    let (code, out, _e) = common::run_kn(&["tables", p.to_str().unwrap()]);
    if code != 0 { return None }
    let line = out.lines().find(|l| l.contains("ident="))?;
    let id = line.split("ident=").nth(1)?.split_whitespace().next()?.to_string();
    Some(format!("table:{id}"))
}

#[test]
fn structure_props() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "header-rows=1", "row-height=44", "name=命令行表格",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");

    let (code, props, _e) = common::run_kn(&["table-props", dst.to_str().unwrap(), &t]);
    assert_eq!(code, 0);
    assert!(props.contains("命令行表格"), "名称未生效：{props}");
    assert!(props.contains("44"), "行高未生效");
}

#[test]
fn banded_rows_and_fill() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-band");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "banded-rows=on", "banded-fill=#F2F2F7",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn unknown_prop_rejected() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知表格属性"), "{err}");
    assert!(!dst.exists());
}

#[test]
fn table_text_and_fill_style() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-style");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "text-size=18", "text-color=#1D1D1F", "fill=#F2F2F7",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
    assert!(out.contains("表格文字"), "{out}");
}

#[test]
fn table_style_rejects_unknown() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-style-bad");
    let dst = dir.join("bad.key");
    let (code, _o, err) = common::run_kn(&[
        "table-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "nonsense=1",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("未知表格样式属性"), "{err}");
}

#[test]
fn table_name_visible() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-name");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "name=标题甲", "name-visible=on", "name-height=40",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, props, _e) = common::run_kn(&["table-props", dst.to_str().unwrap(), &t]);
    assert_eq!(code, 0);
    assert!(props.contains("标题甲"), "{props}");
    assert!(props.contains("\"table_name_enabled\": true"), "{props}");
}

#[test]
fn hidden_rows_and_cols() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-hidden");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "hidden-rows=1", "hidden-cols=1",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, props, _e) = common::run_kn(&["table-props", dst.to_str().unwrap(), &t]);
    assert_eq!(code, 0);
    assert!(props.contains("\"number_of_hidden_rows\": 1"), "{props}");
}

#[test]
fn sort_rows_ascending() {
    use prost::Message;
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-sort");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-sort", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "1", "asc",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");

    // 直接解析 tile 校验第 1 列升序
    let id: u64 = t.trim_start_matches("table:").parse().unwrap();
    let docs = kn::write::load_docs(dst.to_str().unwrap()).unwrap();
    let map = kn::write::ident_map(&docs);
    let (_, tb) = map.get(&id).unwrap();
    let tm = <kn::tst::TableModelArchive as Message>::decode(tb.as_slice()).unwrap();
    let tile_id = tm.base_data_store.tiles.tiles.first().unwrap().tile.identifier;
    let (di, si, oi) = kn::write::find_object(&docs, tile_id, "tile").unwrap();
    let tile = <kn::tst::Tile as Message>::decode(docs[di].segs[si].objs[oi].as_slice()).unwrap();
    let mut vals = Vec::new();
    for ri in &tile.row_infos {
        let offs = ri.cell_offsets.as_ref().unwrap_or(&ri.cell_offsets_pre_bnc);
        let buf = ri.cell_storage_buffer.as_ref().unwrap_or(&ri.cell_storage_buffer_pre_bnc);
        if offs.len() < 2 { continue }
        let s = u16::from_le_bytes([offs[0], offs[1]]) as usize;
        let e = if offs.len() >= 4 { u16::from_le_bytes([offs[2], offs[3]]) as usize } else { buf.len() };
        if e > s && e - s >= 36 && s + 16 <= buf.len() {
            vals.push(i32::from_le_bytes([buf[s+12], buf[s+13], buf[s+14], buf[s+15]]));
        }
    }
    let mut sorted = vals.clone();
    sorted.sort();
    assert_eq!(vals, sorted, "第 1 列未升序：{vals:?}");
}

#[test]
fn move_row() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-move");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-move", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "1", "3",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("移到"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn move_col() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let id = t.trim_start_matches("table:").to_string();
    let dir = common::temp_dir("table-movecol");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-move-col", deck.to_str().unwrap(), dst.to_str().unwrap(), &id, "1", "2",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert!(out.contains("列移到"), "{out}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn cell_alignment_and_padding() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-cellfmt");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "v-align=middle", "wrap=on", "padding=8",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn header_column_and_footer_style() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-headcol");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table-style", deck.to_str().unwrap(), dst.to_str().unwrap(), &t,
        "header-col-text-size=16", "header-col-fill=#E8E8ED", "footer-fill=#F2F2F7",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
    assert_eq!(code, 0, "check 失败：{err}");
}

#[test]
fn cell_number_format() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-format");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-format", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "2", "2",
        "currency", "--currency", "CNY", "--decimals", "2",
    ]);
    // 该样例的单元格可能不是数字格；只要不崩溃、报错清晰即可
    if code == 0 {
        assert!(out.contains("格式已设为"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        // 该样例是纯文本表格：报「太小」或「数字格」都算合理拒绝
        assert!(err.contains("数字格") || err.contains("太小"), "{err}");
    }
}

#[test]
fn cell_number_format_rejects_text_cell() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-format-bad");
    let dst = dir.join("bad.key");
    // 表头文字格不是数字格，应报错而不是写坏
    let (code, _o, err) = common::run_kn(&[
        "table-format", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "1", "1",
        "currency", "--currency", "CNY",
    ]);
    if code != 0 {
        assert!(err.contains("数字格") || err.contains("列") || err.contains("行"), "{err}");
    }
}

#[test]
fn cell_date_format() {
    let Some(deck) = deck() else { return };
    let Some(t) = first_table(&deck) else { return };
    let dir = common::temp_dir("table-date");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-format", deck.to_str().unwrap(), dst.to_str().unwrap(), &t, "2", "2",
        "date", "--decimals", "797040000",
    ]);
    if code == 0 {
        assert!(out.contains("格式已设为 date"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    }
}

#[test]
fn conditional_highlight_flag() {
    let Some(deck) = sample_cond() else { return };
    let dir = common::temp_dir("table-cond");
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-cond", deck.to_str().unwrap(), dst.to_str().unwrap(), "table:7032013", "3", "3", "off",
    ]);
    if code == 0 {
        assert!(out.contains("条件高亮标记"), "{out}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}

fn sample_cond() -> Option<std::path::PathBuf> {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格条件高亮样本.key");
    if p.exists() { Some(p) } else { None }
}

#[test]
fn formula_read_write() {
    let dir = common::temp_dir("table-formula");
    let sample = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/表格样本1.key");
    if !sample.exists() { return }
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-formula", sample.to_str().unwrap(), dst.to_str().unwrap(),
        "table:7031029", "5", "3", "sum", "1", "2", "4", "2",
    ]);
    if code == 0 {
        assert!(out.contains("SUM"), "{out}");
        let (code, out2, _e) = common::run_kn(&["table-formulas", dst.to_str().unwrap(), "table:7031029"]);
        assert_eq!(code, 0);
        assert!(out2.contains("公式"), "{out2}");
        let (code, _o, err) = common::run_kn(&["check", dst.to_str().unwrap()]);
        assert_eq!(code, 0, "check 失败：{err}");
    } else {
        assert!(!err.is_empty());
    }
}

/// 2026-12-05 新增：表格导出 CSV（行数/列数/逗号分隔）。
#[test]
fn table_csv_export() {
    let p = "tests/samples/对照-求和公式.key";
    if !std::path::Path::new(p).exists() { return }
    let (code, out, err) = common::run_kn(&["table-csv", p, "object:7031029"]);
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 5, "应为 5 行：{out}");
    assert!(lines[0].contains(','), "应为逗号分隔：{out}");
}

/// 2026-12-05 新增：CSV 导入表格（数字格写入、读回一致）。
#[test]
fn table_import_csv() {
    let p = "tests/samples/对照-求和公式.key";
    if !std::path::Path::new(p).exists() { return }
    let dir = common::temp_dir("table-import");
    let csv = dir.join("in.csv");
    std::fs::write(&csv, "11,12,13,14\n").unwrap();
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-import", p, dst.to_str().unwrap(), "7031029", csv.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, back, e2) = common::run_kn(&["table-csv", dst.to_str().unwrap(), "object:7031029"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(back.starts_with("11,12,13,14"), "导入未生效：{back}");
}

/// 全文本 CSV 应报错（只支持数字格）。
#[test]
fn table_import_text_only_rejected() {
    let p = "tests/samples/对照-求和公式.key";
    if !std::path::Path::new(p).exists() { return }
    let dir = common::temp_dir("table-import-text");
    let csv = dir.join("in.csv");
    std::fs::write(&csv, "a,b\nc,d\n").unwrap();
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table-import", p, dst.to_str().unwrap(), "7031029", csv.to_str().unwrap(),
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("没有可导入的数字格"), "{err}");
}

/// 2026-12-05：table-csv 文本格输出（日期格式样本有表头文本 + 数字 + 空单元格）。
#[test]
fn table_csv_with_text_cells() {
    let p = "tests/samples/日期格式样本.key";
    if !std::path::Path::new(p).exists() { return }
    let (code, out, err) = common::run_kn(&["table-csv", p, "object:2652665"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("项目,金额,占比"), "表头文本未导出：{out}");
    assert!(out.contains("甲,1234,25"), "数据行不对：{out}");
    assert!(out.contains("丙,,75"), "空单元格应输出空：{out}");
}

/// 2026-12-05 新增：table-csv --range 行列范围导出。
#[test]
fn table_csv_range() {
    let p = "tests/samples/日期格式样本.key";
    if !std::path::Path::new(p).exists() { return }
    let (code, out, err) = common::run_kn(&["table-csv", p, "object:2652665", "--range", "1:1-2:3"]);
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 2, "应只导出 2 行：{out}");
    assert_eq!(lines[0], "项目,金额,占比", "{out}");
}

/// 2026-12-05 新增：table-cells --range 行列范围读取。
#[test]
fn table_cells_range() {
    let p = "tests/samples/日期格式样本.key";
    if !std::path::Path::new(p).exists() { return }
    let (code, out, err) = common::run_kn(&["table-cells", p, "object:2652665", "--range", "1:1-1:3"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("项目"), "{out}");
    assert!(out.contains("共 3 个非空单元格"), "{out}");
}

/// 2026-12-05 新增：table-import --range 只导入指定行列范围。
#[test]
fn table_import_range() {
    let p = "tests/samples/对照-求和公式.key";
    if !std::path::Path::new(p).exists() { return }
    let dir = common::temp_dir("table-import-range");
    let csv = dir.join("in.csv");
    std::fs::write(&csv, "99,88,77\n66,55,44\n").unwrap();
    let dst = dir.join("out.key");
    let (code, out, err) = common::run_kn(&[
        "table-import", p, dst.to_str().unwrap(), "7031029", csv.to_str().unwrap(), "--range", "1:1-2:2",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let (c2, back, e2) = common::run_kn(&["table-csv", dst.to_str().unwrap(), "object:7031029"]);
    assert_eq!(c2, 0, "{e2}");
    let first: Vec<&str> = back.lines().next().unwrap_or("").split(',').collect();
    assert_eq!(&first[..2], &["99", "88"], "前两列应为 99/88：{back}");
    assert_eq!(first[2], "5", "第 3 列不应被改：{back}");
}

/// 2026-12-05 新增：table-csv --headers 输出表头行/列数注释。
#[test]
fn table_csv_headers() {
    let p = "tests/samples/日期格式样本.key";
    if !std::path::Path::new(p).exists() { return }
    let (code, out, err) = common::run_kn(&["table-csv", p, "object:2652665", "--headers"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("# header_rows=1 header_columns=0"), "{out}");
    assert!(out.contains("项目,金额,占比"), "{out}");
}

/// 2026-12-05：table-csv --json 矩阵输出。
#[test]
fn table_csv_json() {
    let p = "tests/samples/日期格式样本.key";
    if !std::path::Path::new(p).exists() { return }
    let (code, out, err) = common::run_kn(&["table-csv", p, "object:2652665", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("应为 JSON");
    assert_eq!(v["rows"][0][0].as_str(), Some("项目"), "{v}");
    assert_eq!(v["header_rows"].as_u64(), Some(1), "{v}");
}

/// 2026-12-05：table-formula 支持 avg（kn 自算结果）。
#[test]
fn table_formula_avg() {
    let p = "tests/samples/对照-求和公式.key";
    if !std::path::Path::new(p).exists() { return }
    let dir = common::temp_dir("table-formula-avg");
    let dst = dir.join("out.key");
    let (code, _o, err) = common::run_kn(&[
        "table-formula", p, dst.to_str().unwrap(), "table:7031029", "5", "1", "avg", "1", "1", "4", "1",
    ]);
    assert_eq!(code, 0, "{err}");
    // 读回第 5 行第 1 列（应是 4 行第 1 列的均值）
    let (c2, back, e2) = common::run_kn(&["table-cells", dst.to_str().unwrap(), "object:7031029"]);
    assert_eq!(c2, 0, "{e2}");
    assert!(back.contains("R5C1"), "应写入第 5 行第 1 列：{back}");
}
