//! 图表对象：类型、系列方向、图例、数据标记。
//!
//! 图表数据存在 `TSCH.ChartDrawableArchive` 的扩展字段 10000（内嵌 ChartArchive），
//! 反射路径看不到，所以这里单独读写。
use prost::Message;

use crate::iwa::{self, NodeValue};
use crate::{object, schema, tsch, write};

/// 按 ident 定位对象：取「最后一个 ident 匹配的 seg 的第一个对象」。
/// 与 `write::ident_map`（raw/props 等读命令用的）覆盖语义一致——
/// 同一 ident 出现多个 seg 时，find_object 取第一个、ident_map 取最后一个，
/// 实测两者可能指向不同对象（2026-12-05 B 项踩坑）。
fn locate_like_map(docs: &[write::Doc], id: u64) -> Option<(usize, usize, usize)> {
    let mut hit = None;
    for (di, d) in docs.iter().enumerate() {
        for (si, seg) in d.segs.iter().enumerate() {
            if crate::iwa::ident_of(seg) == Some(id) && !seg.objs.is_empty() {
                hit = Some((di, si, 0));
            }
        }
    }
    hit
}

#[allow(dead_code)]
fn parse_hex_color(s: &str) -> Result<(f32, f32, f32), String> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 { return Err("颜色应为 #RRGGBB".into()) }
    let r = u8::from_str_radix(&t[0..2], 16).map_err(|_| "颜色解析失败")? as f32 / 255.0;
    let g = u8::from_str_radix(&t[2..4], 16).map_err(|_| "颜色解析失败")? as f32 / 255.0;
    let b = u8::from_str_radix(&t[4..6], 16).map_err(|_| "颜色解析失败")? as f32 / 255.0;
    Ok((r, g, b))
}

fn chart_of(b: &[u8]) -> Option<tsch::ChartArchive> {
    let nodes = iwa::pb_parse_nodes(b).ok()?;
    for n in &nodes {
        if n.field == 10000 {
            if let NodeValue::Bytes(v) = &n.value {
                return <tsch::ChartArchive as Message>::decode(v.as_slice()).ok();
            }
        }
    }
    None
}

fn write_chart(b: &[u8], chart: &tsch::ChartArchive) -> Vec<u8> {
    let mut nodes = iwa::pb_parse_nodes(b).unwrap_or_default();
    let blob = chart.encode_to_vec();
    for n in &mut nodes {
        if n.field == 10000 {
            n.value = NodeValue::Bytes(blob.clone());
        }
    }
    iwa::pb_serialize_nodes(&nodes)
}

fn chart_type_value(name: &str) -> Result<i32, String> {
    Ok(match name {
        "column" | "column2d" => 1,
        "bar" | "bar2d" => 2,
        "line" | "line2d" => 3,
        "area" | "area2d" => 4,
        "pie" | "pie2d" => 5,
        "stacked-column" => 6,
        "stacked-bar" => 7,
        "stacked-area" => 8,
        "scatter" => 9,
        "mixed" => 10,
        "two-axis" => 11,
        "column3d" => 12,
        "bar3d" => 13,
        "line3d" => 14,
        "area3d" => 15,
        "pie3d" => 16,
        "stacked-column3d" => 17,
        "stacked-bar3d" => 18,
        "stacked-area3d" => 19,
        "multi-column" => 20,
        "multi-bar" => 21,
        "bubble" => 22,
        "multi-scatter" => 23,
        "multi-bubble" => 24,
        "donut" | "donut2d" => 25,
        "donut3d" => 26,
        "radar" => 27,
        other => return Err(format!("未知图表类型：{other}（如 bar/column/line/area/pie/donut/scatter/bubble/radar，另有 3d、stacked-、multi- 变体）")),
    })
}

/// 把「字体名」映射到样式池索引（style-font 支持字体名）。
fn font_index(map: &std::collections::HashMap<u64, (u64, Vec<u8>)>, chart: &crate::tsch::ChartArchive, font: &str) -> Option<usize> {
    let preset_id = chart.preset.as_ref()?.identifier;
    let (_, pb) = map.get(&preset_id)?;
    let preset = <tsch::ChartStylePreset as prost::Message>::decode(pb.as_slice()).ok()?;
    for (i, r) in preset.paragraph_styles.iter().enumerate() {
        let Some((_, sb)) = map.get(&r.identifier) else { continue };
        let Ok(msg) = crate::reflect::decode_bytes("TSWP.ParagraphStyleArchive", sb.as_slice()) else { continue };
        let name = crate::reflect::get_path(&msg, "char_properties.font_name").ok()
            .and_then(|v| v.as_str().map(|s| s.to_string()));
        if name.as_deref() == Some(font) { return Some(i) }
    }
    None
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let mut chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    let mut chart_title: Option<bool> = None;
    let mut chart_title_text: Option<String> = None;
    let mut label_changed = false;
    let mut warned_direction = false;
    let mut warned_style = false;
    let mut chart_labels: Option<bool> = None;
    let mut style_font: Option<(usize, Option<f32>, Option<String>)> = None;
    let mut style_color: Option<(usize, String)> = None;
    let mut legend_font: Option<String> = None;
    let mut legend_size: Option<f32> = None;
    let mut legend_color: Option<String> = None;
    let mut legend_opacity: Option<f32> = None;
    let mut label_color: Option<String> = None;
    let mut chart_legend: Option<bool> = None;

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        match key.trim() {
            "type" => chart.chart_type = Some(chart_type_value(value)?),
            "multidataset" => {
                let n: u32 = value.parse().map_err(|_| "multidataset 需要非负整数")?;
                chart.multidataset_index = Some(n);
            }
            "series-direction" => {
                chart.series_direction = Some(match value {
                    "row" | "by-row" => 1,
                    "column" | "col" | "by-column" => 2,
                    other => return Err(format!("未知系列方向：{other}（1=按系列 2=按类别）")),
                });
                if !warned_direction {
                    eprintln!("⚠️  series-direction 只写入属性，Keynote 不重绘（2026-12-04 实测 md5 不变）");
                    warned_direction = true;
                }
            }
            "title" => {
                chart_title = Some(matches!(value, "on" | "yes" | "true" | "1"));
            }
            "title-text" => {
                chart_title_text = Some(value.to_string());
            }
            "labels" | "value-labels" => {
                chart_labels = Some(matches!(value, "on" | "yes" | "true" | "1"));
            }
            "legend-font" => {
                legend_font = Some(value.to_string());
            }
            "legend-size" => {
                legend_size = Some(value.parse().map_err(|_| "legend-size 需要数字")?);
            }
            "legend-color" => {
                legend_color = Some(value.to_string());
            }
            "legend-opacity" => {
                legend_opacity = Some(value.parse().map_err(|_| "legend-opacity 需要数字")?);
            }
            "label-color" => {
                label_color = Some(value.to_string());
            }
            "legend" => {
                chart_legend = Some(matches!(value, "on" | "yes" | "true" | "1"));
            }
            "style-font" => {
                let idx: usize = match value.parse::<usize>() {
                    Ok(i) => i,
                    Err(_) => font_index(&map, &chart, value).ok_or_else(|| {
                        format!("样式池里没有字体「{value}」（可传索引，或用 `kn chart-styles <deck> <图表引用>` 查看可用字体）")
                    })?,
                };
                let cur = style_font.clone();
                style_font = Some((idx, cur.as_ref().and_then(|c| c.1), cur.as_ref().and_then(|c| c.2.clone())));
            }
            "style-size" => {
                let sz: f32 = value.parse().map_err(|_| "style-size 需要数字")?;
                let cur = style_font.clone();
                style_font = Some((cur.as_ref().map(|c| c.0).unwrap_or(0), Some(sz), cur.as_ref().and_then(|c| c.2.clone())));
                if !warned_style {
                    eprintln!("⚠️  style-size/style-color 只改样式池，Keynote 不重绘（2026-12-04 实测 md5 不变）");
                    warned_style = true;
                }
            }
            "style-name" => {
                let cur = style_font.clone();
                style_font = Some((cur.as_ref().map(|c| c.0).unwrap_or(0), cur.as_ref().and_then(|c| c.1), Some(value.to_string())));
            }
            "style-color" => {
                let cur = style_font.clone();
                let idx = cur.as_ref().map(|c| c.0).unwrap_or(0);
                style_color = Some((idx, value.to_string()));
                if !warned_style {
                    eprintln!("⚠️  style-size/style-color 只改样式池，Keynote 不重绘（2026-12-04 实测 md5 不变）");
                    warned_style = true;
                }
            }
            "legend-x" => {
                let n: f32 = value.parse().map_err(|_| "legend-x 需要数字")?;
                chart.legend_frame.get_or_insert_with(tsch::RectArchive::default).origin.x = n;
            }
            "legend-y" => {
                let n: f32 = value.parse().map_err(|_| "legend-y 需要数字")?;
                chart.legend_frame.get_or_insert_with(tsch::RectArchive::default).origin.y = n;
            }
            "legend-width" => {
                let n: f32 = value.parse().map_err(|_| "legend-width 需要数字")?;
                chart.legend_frame.get_or_insert_with(tsch::RectArchive::default).size.width = n;
            }
            "legend-height" => {
                let n: f32 = value.parse().map_err(|_| "legend-height 需要数字")?;
                chart.legend_frame.get_or_insert_with(tsch::RectArchive::default).size.height = n;
            }
            other => return Err(format!("未知图表属性：{other}（支持 title/title-text/labels/legend/legend-font/legend-size/legend-color/legend-opacity/label-color/style-font/style-size/style-name/style-color/legend-x/legend-y/legend-width/legend-height）")),
        }
    }
    chart.is_dirty = Some(true);
    let new_bytes = write_chart(b, &chart);
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图表对象")?;

    // title=on/off → 改 ChartNonStyleArchive.f10000.f21（标题可见性）
    // title-text="文字"：写该页标题占位符的 Storage，并把占位符补进渲染列表。
    // 2026-12-05 对照样本结论（对照-图表标题.key vs 图表标签样本.key）：
    //   用户只改标题文字时，Keynote 只动两处——Storage.f3（文字）和 SlideArchive.f7/f42
    //   各多一个 {f1: 占位符ident}；占位符本身（2652199）一个字节都没变。
    //   即：占位符一直存在（f5 引用），但不在 f7/f42 渲染列表里就不显示。
    if let Some(text) = &chart_title_text {
        use crate::iwa::Node;
        // 1. 找图表所在页
        let mut slide_info = None;
        for (sid, (_t2, sb)) in &map {
            if let Ok(candidate) = <crate::kn::SlideArchive as prost::Message>::decode(sb.as_slice()) {
                if candidate.owned_drawables.iter().any(|r| r.identifier == ident) {
                    if let Some((di, si, oi)) = write::find_object(&docs, *sid, "") {
                        slide_info = Some((di, si, oi, candidate, *sid));
                        break;
                    }
                }
            }
        }
        let (sdi, ssi, ssoi, sa, _slide_ident) = slide_info.ok_or("找不到图表所在页（title-text 需要页面上下文）")?;
        let sa_blob = prost::Message::encode_to_vec(&sa);
        let mut sa_nodes = crate::iwa::pb_parse_nodes(&sa_blob).map_err(|e| e.to_string())?;
        // 2. 读 f5 → 标题占位符 ident（模板自带的那个）
        let ref_id = |n: &crate::iwa::Node| -> Option<u64> {
            if let NodeValue::Bytes(v) = &n.value {
                crate::iwa::pb_parse_nodes(v).ok().and_then(|inner| inner.iter().find_map(|x| match &x.value {
                    NodeValue::Varint(id) if x.field == 1 => Some(*id), _ => None,
                }))
            } else { None }
        };
        let ph_id = sa_nodes.iter().filter(|n| n.field == 5).find_map(&ref_id)
            .ok_or("该页没有标题占位符（模板无标题，title-text 不适用）")?;
        // 3. 占位符的 storage 引用（f2/f4 内嵌 f1）
        let (pdi, psi, poi) = locate_like_map(&docs, ph_id).ok_or("找不到标题占位符对象")?;
        let ph_nodes = crate::iwa::pb_parse_nodes(&docs[pdi].segs[psi].objs[poi]).map_err(|e| e.to_string())?;
        // PlaceholderArchive 顶层只有 f1（ShapeInfo 复合体）和 f2（kind）；
        // storage 引用在 f1.f2 / f1.f4，不在顶层（2026-12-05 调试确认）。
        let ph_shape = ph_nodes.iter().find(|n| n.field == 1).and_then(|n| match &n.value {
            NodeValue::Bytes(v) => crate::iwa::pb_parse_nodes(v).ok(),
            _ => None,
        }).ok_or("标题占位符结构异常（无 f1）")?;
        let storage_id = ph_shape.iter()
            .filter(|n| (n.field == 2 || n.field == 4) && matches!(&n.value, NodeValue::Bytes(_)))
            .find_map(&ref_id)
            .ok_or("标题占位符没有 storage 引用")?;
        // 4. 改 Storage 文字（原地改，不新建对象）
        let (st_di, st_si, st_oi) = locate_like_map(&docs, storage_id).ok_or("找不到标题 StorageArchive")?;
        let mut st = <crate::tswp::StorageArchive as prost::Message>::decode(docs[st_di].segs[st_si].objs[st_oi].as_slice())
            .map_err(|e| e.to_string())?;
        st.text = vec![text.clone()];
        docs[st_di].segs[st_si].objs[st_oi] = prost::Message::encode_to_vec(&st);
        // 5. 占位符补进渲染列表 f7/f42（去重）
        let ref_bytes = crate::iwa::pb_serialize_nodes(&[Node { field: 1, value: NodeValue::Varint(ph_id) }]);
        let has_ref = |nodes: &[crate::iwa::Node], field: u64| nodes.iter().any(|n| {
            n.field == field && matches!(&n.value, NodeValue::Bytes(_)) && ref_id(n) == Some(ph_id)
        });
        if !has_ref(&sa_nodes, 7) { sa_nodes.push(Node { field: 7, value: NodeValue::Bytes(ref_bytes.clone()) }); }
        if !has_ref(&sa_nodes, 42) { sa_nodes.push(Node { field: 42, value: NodeValue::Bytes(ref_bytes) }); }
        docs[sdi].segs[ssi].objs[ssoi] = crate::iwa::pb_serialize_nodes(&sa_nodes);
        label_changed = true;
    }

    if let Some(on) = chart_title {
        let nodes = iwa::pb_parse_nodes(new_bytes.as_slice()).unwrap_or_default();
        let mut non_style_ref: Option<u64> = None;
        for n in nodes.iter() {
            if n.field != 10000 { continue }
            if let NodeValue::Bytes(v) = &n.value {
                if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                    for x in inner.iter() {
                        if x.field == 10 {
                            if let NodeValue::Bytes(r) = &x.value {
                                if let Ok(n3) = iwa::pb_parse_nodes(r.as_slice()) {
                                    for y in n3.iter() {
                                        if y.field == 1 {
                                            if let NodeValue::Varint(id) = &y.value { non_style_ref = Some(*id); }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(ns_id) = non_style_ref {
            if let Some((ndi, nsi, noi)) = write::find_object(&docs, ns_id, "") {
                let orig = docs[ndi].segs[nsi].objs[noi].as_slice();
                let orig_nodes = iwa::pb_parse_nodes(orig).unwrap_or_default();
                let mut out = Vec::with_capacity(orig.len());
                for n in orig_nodes.iter() {
                    if n.field == 10000 {
                        if let NodeValue::Bytes(v) = &n.value {
                            if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                                let mut rebuilt = Vec::with_capacity(v.len());
                                let mut found = false;
                                for x in inner.iter() {
                                    if x.field == 21 {
                                        iwa::uvarint_encode(&mut rebuilt, 21 << 3);
                                        iwa::uvarint_encode(&mut rebuilt, if on { 1 } else { 0 });
                                        found = true;
                                    } else {
                                        match &x.value {
                                            NodeValue::Varint(z) => { iwa::uvarint_encode(&mut rebuilt, x.field << 3); iwa::uvarint_encode(&mut rebuilt, *z); }
                                            NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut rebuilt, (x.field << 3) | 2); iwa::uvarint_encode(&mut rebuilt, z.len() as u64); rebuilt.extend_from_slice(z); }
                                            _ => {}
                                        }
                                    }
                                }
                                if !found {
                                    iwa::uvarint_encode(&mut rebuilt, 21 << 3);
                                    iwa::uvarint_encode(&mut rebuilt, if on { 1 } else { 0 });
                                }
                                iwa::uvarint_encode(&mut out, (10000 << 3) | 2);
                                iwa::uvarint_encode(&mut out, rebuilt.len() as u64);
                                out.extend_from_slice(&rebuilt);
                                continue;
                            }
                        }
                    }
                    match &n.value {
                        NodeValue::Varint(z) => { iwa::uvarint_encode(&mut out, n.field << 3); iwa::uvarint_encode(&mut out, *z); }
                        NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 2); iwa::uvarint_encode(&mut out, z.len() as u64); out.extend_from_slice(z); }
                        NodeValue::F32(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 5); out.extend_from_slice(z); }
                        NodeValue::F64(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 1); out.extend_from_slice(z); }
                    }
                }
                docs[ndi].segs[nsi].objs[noi] = out;
            }
        }
    }

    // labels=on/off → 每个 ChartSeriesNonStyleArchive 的 f10000.f39（2026-12-04 单字段实验确认：
    // f39=0 后导出图里数据标签全部消失）。旧 f30 位置无效，已弃用。
    if let Some(on) = chart_labels {
        let mut refs: Vec<u64> = Vec::new();
        collect_refs(new_bytes.as_slice(), &mut refs);
        for id in refs {
            let Some((t, _)) = map.get(&id) else { continue };
            if schema::type_name(*t) != Some("TSCH.ChartSeriesNonStyleArchive") {
                continue;
            }
            let Some((di2, si2, oi2)) = write::find_object(&docs, id, "") else { continue };
            let orig = docs[di2].segs[si2].objs[oi2].clone();
            if let Ok(updated) = set_existing_varint(&orig, &[10000, 39], if on { 1 } else { 0 }) {
                docs[di2].segs[si2].objs[oi2] = updated;
            }
        }
    }
    // legend=on/off → f20（ChartNonStyleArchive.f10000，已验证有效）
    if chart_legend.is_some() {
        let nodes = iwa::pb_parse_nodes(new_bytes.as_slice()).unwrap_or_default();
        let mut non_style_ref: Option<u64> = None;
        for n in nodes.iter() {
            if n.field != 10000 { continue }
            if let NodeValue::Bytes(v) = &n.value {
                if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                    for x in inner.iter() {
                        if x.field == 10 {
                            if let NodeValue::Bytes(r) = &x.value {
                                if let Ok(n3) = iwa::pb_parse_nodes(r.as_slice()) {
                                    for y in n3.iter() {
                                        if y.field == 1 { if let NodeValue::Varint(id) = &y.value { non_style_ref = Some(*id); } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(ns_id) = non_style_ref {
            if let Some((ndi, nsi, noi)) = write::find_object(&docs, ns_id, "") {
                let orig = docs[ndi].segs[nsi].objs[noi].clone();
                let orig_nodes = iwa::pb_parse_nodes(orig.as_slice()).unwrap_or_default();
                let mut out = Vec::with_capacity(orig.len());
                for n in orig_nodes.iter() {
                    if n.field == 10000 {
                        if let NodeValue::Bytes(v) = &n.value {
                            if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                                let mut rebuilt = Vec::with_capacity(v.len());
                                let mut found = false;
                                for x in inner.iter() {
                                    if false {
                                    } else if x.field == 20 && chart_legend.is_some() {
                                        // f20 只是「图例覆盖位」，不是渲染开关：
                                        // 写 0、删字段两次实测渲染都不变（2026-12-04）。
                                        // 保留写 0/1 的语义，真正的开关位置待对照样本确定。
                                        iwa::uvarint_encode(&mut rebuilt, 20 << 3);
                                        iwa::uvarint_encode(&mut rebuilt, if chart_legend.unwrap_or(false) { 1 } else { 0 });
                                        found = true;
                                    } else {
                                        match &x.value {
                                            NodeValue::Varint(z) => { iwa::uvarint_encode(&mut rebuilt, x.field << 3); iwa::uvarint_encode(&mut rebuilt, *z); }
                                            NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut rebuilt, (x.field << 3) | 2); iwa::uvarint_encode(&mut rebuilt, z.len() as u64); rebuilt.extend_from_slice(z); }
                                            _ => {}
                                        }
                                    }
                                }
                                // 原来缺失时 legend=on 什么也不做；补上「显式加 f20=1」
                                if !found && chart_legend == Some(true) {
                                    iwa::uvarint_encode(&mut rebuilt, 20 << 3);
                                    iwa::uvarint_encode(&mut rebuilt, 1);
                                }
                                iwa::uvarint_encode(&mut out, (10000 << 3) | 2);
                                iwa::uvarint_encode(&mut out, rebuilt.len() as u64);
                                out.extend_from_slice(&rebuilt);
                                continue;
                            }
                        }
                    }
                    match &n.value {
                        NodeValue::Varint(z) => { iwa::uvarint_encode(&mut out, n.field << 3); iwa::uvarint_encode(&mut out, *z); }
                        NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 2); iwa::uvarint_encode(&mut out, z.len() as u64); out.extend_from_slice(z); }
                        NodeValue::F32(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 5); out.extend_from_slice(z); }
                        NodeValue::F64(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 1); out.extend_from_slice(z); }
                    }
                }
                docs[ndi].segs[nsi].objs[noi] = out;
            }
        }
    }

    // label-color=black|white → ChartSeriesStyleArchive.f10000.f19（0=黑 1=白）
    if let Some(c) = &label_color {
        let val: u64 = match c.as_str() {
            "black" => 0, "white" => 1,
            other => return Err(format!("label-color 只支持 black/white：{other}")),
        };
        // 从 ChartArchive.f17 取系列样式引用
        let nodes = iwa::pb_parse_nodes(new_bytes.as_slice()).unwrap_or_default();
        let mut series_refs: Vec<u64> = Vec::new();
        for n in nodes.iter() {
            if n.field != 10000 { continue }
            if let NodeValue::Bytes(v) = &n.value {
                if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                    for x in inner.iter() {
                        if x.field == 17 {
                            if let NodeValue::Bytes(r) = &x.value {
                                if let Ok(rn) = iwa::pb_parse_nodes(r.as_slice()) {
                                    for y in rn.iter() {
                                        if y.field == 1 {
                                            if let NodeValue::Varint(id) = &y.value { series_refs.push(*id); }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for sid in &series_refs {
            let Some((sdi, ssi, ssoi)) = write::find_object(&docs, *sid, "") else { continue };
            let sb = docs[sdi].segs[ssi].objs[ssoi].clone();
            let snodes = iwa::pb_parse_nodes(sb.as_slice()).unwrap_or_default();
            let mut out = Vec::with_capacity(sb.len());
            for n in snodes.iter() {
                if n.field == 10000 {
                    if let NodeValue::Bytes(v) = &n.value {
                        if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                            let mut rebuilt = Vec::with_capacity(v.len());
                            let mut found = false;
                            for x in inner.iter() {
                                if x.field == 19 {
                                    iwa::uvarint_encode(&mut rebuilt, 19 << 3);
                                    iwa::uvarint_encode(&mut rebuilt, val);
                                    found = true;
                                } else {
                                    match &x.value {
                                        NodeValue::Varint(z) => { iwa::uvarint_encode(&mut rebuilt, x.field << 3); iwa::uvarint_encode(&mut rebuilt, *z); }
                                        NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut rebuilt, (x.field << 3) | 2); iwa::uvarint_encode(&mut rebuilt, z.len() as u64); rebuilt.extend_from_slice(z); }
                                        _ => {}
                                    }
                                }
                            }
                            if !found {
                                iwa::uvarint_encode(&mut rebuilt, 19 << 3);
                                iwa::uvarint_encode(&mut rebuilt, val);
                            }
                            iwa::uvarint_encode(&mut out, (10000 << 3) | 2);
                            iwa::uvarint_encode(&mut out, rebuilt.len() as u64);
                            out.extend_from_slice(&rebuilt);
                            continue;
                        }
                    }
                }
                match &n.value {
                    NodeValue::Varint(z) => { iwa::uvarint_encode(&mut out, n.field << 3); iwa::uvarint_encode(&mut out, *z); }
                    NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 2); iwa::uvarint_encode(&mut out, z.len() as u64); out.extend_from_slice(z); }
                    NodeValue::F32(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 5); out.extend_from_slice(z); }
                    NodeValue::F64(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 1); out.extend_from_slice(z); }
                }
            }
            docs[sdi].segs[ssi].objs[ssoi] = out;
            label_changed = true;
        }
    }

    // legend-font=<样式索引> → ChartStyleArchive.f11 → LegendStyleArchive.f2（段落样式索引）
    // legend-opacity=<0..1> → LegendStyleArchive.f10000.f3（图例整体透明度，
    // 2026-12-04 单字段实验确认：改 0.2 后图例文字与色块一起变淡）
    if let Some(op) = legend_opacity {
        let mut ls_ref: Option<u64> = None;
        if let Ok(nodes) = iwa::pb_parse_nodes(new_bytes.as_slice()) {
            for node in nodes.iter() {
                if node.field != 10000 { continue }
                if let NodeValue::Bytes(v) = &node.value {
                    if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                        for x in inner.iter() {
                            if x.field == 11 {
                                if let NodeValue::Bytes(r) = &x.value {
                                    if let Ok(rn) = iwa::pb_parse_nodes(r.as_slice()) {
                                        for y in rn.iter() {
                                            if y.field == 1 {
                                                if let NodeValue::Varint(id) = &y.value { ls_ref = Some(*id); }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(ls_id) = ls_ref {
            if let Some((ldi, lsi, loi)) = write::find_object(&docs, ls_id, "") {
                let ob = docs[ldi].segs[lsi].objs[loi].clone();
                if let Ok(upd) = set_legend_opacity(&ob, op) {
                    docs[ldi].segs[lsi].objs[loi] = upd;
                    label_changed = true;
                }
            }
        }
    }
    if let Some(fs) = &legend_font {
        // 先把图例的「段落样式索引」写回 LegendStyleArchive.f10000.f2——
        // 旧实现只读不写，legend-font=<N> 实际没有任何效果（2026-12-04 修）。
        if let Ok(n) = fs.parse::<u64>() {
            let mut ls_ref: Option<u64> = None;
            if let Ok(nodes) = iwa::pb_parse_nodes(new_bytes.as_slice()) {
                for node in nodes.iter() {
                    if node.field != 10000 { continue }
                    if let NodeValue::Bytes(v) = &node.value {
                        if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                            for x in inner.iter() {
                                if x.field == 11 {
                                    if let NodeValue::Bytes(r) = &x.value {
                                        if let Ok(rn) = iwa::pb_parse_nodes(r.as_slice()) {
                                            for y in rn.iter() {
                                                if y.field == 1 {
                                                    if let NodeValue::Varint(id) = &y.value { ls_ref = Some(*id); }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(ls_id) = ls_ref {
                if let Some((ldi, lsi, loi)) = write::find_object(&docs, ls_id, "") {
                    let ob = docs[ldi].segs[lsi].objs[loi].clone();
                    if let Ok(updated) = set_existing_varint(&ob, &[10000, 2], n) {
                        docs[ldi].segs[lsi].objs[loi] = updated;
                        label_changed = true;
                    }
                }
            }
        }
        // 支持数字索引或字体名（字体名需在样式表里找匹配的段落样式）
        let idx: u64 = match fs.parse::<u64>() {
            Ok(n) => n,
            Err(_) => {
                // 找 ChartStyleArchive 的 stylesheet，遍历段落样式找字体名匹配
                let nodes = iwa::pb_parse_nodes(new_bytes.as_slice()).unwrap_or_default();
                let mut cs_ref: Option<u64> = None;
                for n in nodes.iter() {
                    if n.field != 10000 { continue }
                    if let NodeValue::Bytes(v) = &n.value {
                        if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                            for x in inner.iter() {
                                // 图表样式引用在 f9（f3 是图例框 RectArchive，旧代码找错字段，
                                // legend-font 因此报「找不到图表样式」，2026-12-04 修）
                                if x.field == 9 {
                                    if let NodeValue::Bytes(r) = &x.value {
                                        if let Ok(rn) = iwa::pb_parse_nodes(r.as_slice()) {
                                            for y in rn.iter() {
                                                if y.field == 1 { if let NodeValue::Varint(id) = &y.value { cs_ref = Some(*id); } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let _cs_id = cs_ref.ok_or("找不到图表样式")?;
                // 遍历该样式下所有 TSWP.ParagraphStyleArchive，找 font_name 匹配
                let mut found: Option<u64> = None;
                let mut cnt = 0u64;
                for (id, (t, b)) in &map {
                    if schema::type_name(*t) != Some("TSWP.ParagraphStyleArchive") { continue }
                    if b.windows(fs.len()).any(|w| w == fs.as_bytes()) {
                        found = Some(*id);
                        cnt += 1;
                    }
                }
                if cnt > 1 { return Err(format!("图例字体样式「{fs}」匹配到多个（{cnt} 个），请用数字索引")) }
                found.ok_or_else(|| format!("图例字体样式「{fs}」未找到，请用数字索引"))?
            }
        };
        let chart_style_ref: Option<u64> = chart.chart_style.as_ref().map(|r| r.identifier);
        if let Some(cs_id) = chart_style_ref {
            if let Some((cdi, csi, coi)) = write::find_object(&docs, cs_id, "") {
                let cb = docs[cdi].segs[csi].objs[coi].clone();
                let cbn = iwa::pb_parse_nodes(cb.as_slice()).unwrap_or_default();
                let mut legend_ref: Option<u64> = None;
                for n in cbn.iter() {
                    if n.field == 10000 {
                        if let NodeValue::Bytes(v) = &n.value {
                            if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                                for x in inner.iter() {
                                    if x.field == 11 {
                                        if let NodeValue::Bytes(r) = &x.value {
                                            if let Ok(rn) = iwa::pb_parse_nodes(r.as_slice()) {
                                                for y in rn.iter() {
                                                    if y.field == 1 { if let NodeValue::Varint(id) = &y.value { legend_ref = Some(*id); } }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(lg_id) = legend_ref {
                    if let Some((ldi, lsi, loi)) = write::find_object(&docs, lg_id, "") {
                        let lb = docs[ldi].segs[lsi].objs[loi].clone();
                        let lbn = iwa::pb_parse_nodes(lb.as_slice()).unwrap_or_default();
                        let mut out = Vec::with_capacity(lb.len());
                        for n in lbn.iter() {
                            if n.field == 10000 {
                                if let NodeValue::Bytes(v) = &n.value {
                                    if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                                        let mut rebuilt = Vec::with_capacity(v.len());
                                        let mut found = false;
                                        for x in inner.iter() {
                                            if x.field == 2 {
                                                iwa::uvarint_encode(&mut rebuilt, 2 << 3);
                                                iwa::uvarint_encode(&mut rebuilt, idx);
                                                found = true;
                                            } else {
                                                match &x.value {
                                                    NodeValue::Varint(z) => { iwa::uvarint_encode(&mut rebuilt, x.field << 3); iwa::uvarint_encode(&mut rebuilt, *z); }
                                                    NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut rebuilt, (x.field << 3) | 2); iwa::uvarint_encode(&mut rebuilt, z.len() as u64); rebuilt.extend_from_slice(z); }
                                                    _ => {}
                                                }
                                            }
                                        }
                                        if !found {
                                            iwa::uvarint_encode(&mut rebuilt, 2 << 3);
                                            iwa::uvarint_encode(&mut rebuilt, idx);
                                        }
                                        iwa::uvarint_encode(&mut out, (10000 << 3) | 2);
                                        iwa::uvarint_encode(&mut out, rebuilt.len() as u64);
                                        out.extend_from_slice(&rebuilt);
                                        continue;
                                    }
                                }
                            }
                            match &n.value {
                                NodeValue::Varint(z) => { iwa::uvarint_encode(&mut out, n.field << 3); iwa::uvarint_encode(&mut out, *z); }
                                NodeValue::Bytes(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 2); iwa::uvarint_encode(&mut out, z.len() as u64); out.extend_from_slice(z); }
                                NodeValue::F32(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 5); out.extend_from_slice(z); }
                                NodeValue::F64(z) => { iwa::uvarint_encode(&mut out, (n.field << 3) | 1); out.extend_from_slice(z); }
                            }
                        }
                        docs[ldi].segs[lsi].objs[loi] = out;
                        label_changed = true;
                    }
                }
            }
        }
    }

    // legend-size / legend-color → 改样式预设里的段落样式（第 N 条，N 由 legend-font 或 --style-index 指定）
    if legend_size.is_some() || legend_color.is_some() {
        let preset_id = chart.preset.as_ref().map(|r| r.identifier).ok_or("图表没有关联样式预设")?;
        if let Some((_, pb)) = map.get(&preset_id) {
            if let Ok(preset) = <tsch::ChartStylePreset as prost::Message>::decode(pb.as_slice()) {
                // 目标索引：从 chart.preset → ChartStylePreset.f2(legend_style) → LegendStyleArchive.f10000.f2
                let mut idx_from_legend: Option<usize> = None;
                if let Ok(preset) = <tsch::ChartStylePreset as prost::Message>::decode(pb.as_slice()) {
                    if let Some(ls) = &preset.legend_style {
                        if let Some((_, lb)) = map.get(&ls.identifier) {
                            if let Ok(lbn) = iwa::pb_parse_nodes(lb.as_slice()) {
                                for n in lbn.iter() {
                                    if n.field == 10000 {
                                        if let NodeValue::Bytes(v) = &n.value {
                                            if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                                                for x in inner.iter() {
                                                    if x.field == 2 {
                                                        if let NodeValue::Varint(z) = &x.value { idx_from_legend = Some(*z as usize); }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let idx: usize = match legend_font.as_ref() {
                    Some(s) => s.parse::<usize>().map_err(|_| "legend-font 需要索引（用 `kn chart-styles <deck> <图表引用>` 查看；传字体名会静默失效，故报错）".to_string())?,
                    None => idx_from_legend.unwrap_or(1),
                };
                if let Some(pref) = preset.paragraph_styles.get(idx) {
                    if let Some((sdi, ssi, ssoi)) = write::find_object(&docs, pref.identifier, "") {
                        let sb = docs[sdi].segs[ssi].objs[ssoi].clone();
                        if let Ok(mut msg) = crate::reflect::decode_bytes("TSWP.ParagraphStyleArchive", sb.as_slice()) {
                            if let Some(sz) = legend_size {
                                let _ = crate::reflect::set_path(&mut msg, "char_properties.font_size", &sz.to_string());
                            }
                            let mut new_bytes = prost::Message::encode_to_vec(&msg);
                            if let Some(c) = &legend_color {
                                // font_color 在 ParagraphStyleArchive.f11.f7（29 字节颜色块）的
                                // f3/f4/f5。走 reflect 的 font_color.* 在 descriptor 里不存在，
                                // set_path 静默失败（2026-12-04 定位），这里直接按节点写。
                                let rgb = crate::textcmd::rgb(c)?;
                                if let Ok(upd) = set_para_color(&new_bytes, rgb) {
                                    new_bytes = upd;
                                }
                                // 对照样本实测（2026-12-05）：改预设样式不渲染，
                                // Keynote 只认「新建段落样式 + 样式表 f5 映射 + preset 指向新样式」。
                                let legend_ident = chart.legend_style.as_ref().map(|r| r.identifier);
                                if let Ok(new_id) = crate::textstyle::clone_with_color(&mut docs, pref.identifier, rgb, legend_ident) {
                                    docs[sdi].segs[ssi].objs[ssoi] = new_bytes.clone();
                                    // 更新 preset：paragraph_styles[idx] → new_id
                                    if let Some((pdi, psi, psoi)) = write::find_object(&docs, preset_id, "") {
                                        let pb2 = docs[pdi].segs[psi].objs[psoi].clone();
                                        if let Ok(mut p) = <tsch::ChartStylePreset as prost::Message>::decode(pb2.as_slice()) {
                                            if let Some(slot) = p.paragraph_styles.get_mut(idx) {
                                                slot.identifier = new_id;
                                                docs[pdi].segs[psi].objs[psoi] = prost::Message::encode_to_vec(&p);
                                            }
                                        }
                                    }
                                }
                            }
                            docs[sdi].segs[ssi].objs[ssoi] = new_bytes;
                            label_changed = true;
                        }
                    }
                }
            }
        }
    }

    // style-font=<idx> + style-size/style-font-name：改 ChartStylePreset.paragraph_styles[idx] 的字号/字体（此前只存变量未写入）
    if let Some((idx, sz, name)) = &style_font {
        if sz.is_some() || name.is_some() {
            let preset_id = chart.preset.as_ref().map(|r| r.identifier).ok_or("图表没有关联样式预设")?;
            if let Some((_, pb)) = map.get(&preset_id) {
                if let Ok(preset) = <tsch::ChartStylePreset as prost::Message>::decode(pb.as_slice()) {
                    if let Some(pref) = preset.paragraph_styles.get(*idx) {
                        if let Some((sdi, ssi, ssoi)) = write::find_object(&docs, pref.identifier, "") {
                            let sb = docs[sdi].segs[ssi].objs[ssoi].clone();
                            if let Ok(mut msg) = crate::reflect::decode_bytes("TSWP.ParagraphStyleArchive", sb.as_slice()) {
                                if let Some(s) = sz {
                                    let _ = crate::reflect::set_path(&mut msg, "char_properties.font_size", &s.to_string());
                                }
                                if let Some(n) = name {
                                    let _ = crate::reflect::set_path(&mut msg, "char_properties.font_name", n);
                                }
                                docs[sdi].segs[ssi].objs[ssoi] = prost::Message::encode_to_vec(&msg);
                                label_changed = true;
                            }
                        }
                    }
                }
            }
        }
    }

    // style-color=<idx> #RRGGBB → 改 ChartStylePreset.paragraph_styles[idx] 的字体颜色
    if let Some((idx, hex)) = &style_color {
        let preset_id = chart.preset.as_ref().map(|r| r.identifier).ok_or("图表没有关联样式预设")?;
        if let Some((_, pb)) = map.get(&preset_id) {
            if let Ok(preset) = <tsch::ChartStylePreset as prost::Message>::decode(pb.as_slice()) {
                if let Some(pref) = preset.paragraph_styles.get(*idx) {
                    let rgb = crate::textcmd::rgb(hex)?;
                    // 2026-12-05：与 legend-color 同一个坑——直接改原样式的 char_properties 不渲染。
                    // 改用「新建段落样式（prost 构造 + f7/f46）+ sheet.styles.push + f5 映射 + preset 指向新样式」。
                    if let Ok(new_id) = crate::textstyle::clone_with_color(&mut docs, pref.identifier, rgb, None) {
                        if let Some((pdi, psi, psoi)) = write::find_object(&docs, preset_id, "") {
                            let pb2 = docs[pdi].segs[psi].objs[psoi].clone();
                            if let Ok(mut p2) = <tsch::ChartStylePreset as prost::Message>::decode(pb2.as_slice()) {
                                if let Some(slot) = p2.paragraph_styles.get_mut(*idx) {
                                    slot.identifier = new_id;
                                    docs[pdi].segs[psi].objs[psoi] = prost::Message::encode_to_vec(&p2);
                                }
                            }
                        }
                        label_changed = true;
                    }
                }
            }
        }
    }

    // 同时改了 ChartDrawableArchive 与 ChartNonStyleArchive 两个对象，必须全量写。
    // legend 开关（f20）落在 ChartNonStyleArchive 上：漏掉 chart_legend 会让改动只存进内存、不落盘，
    // 表现为「命令成功但 PNG 完全不变」（2026-12-04 定位）。
    if chart_title.is_some() || label_changed || chart_labels.is_some() || chart_legend.is_some() || legend_size.is_some() || legend_color.is_some() || legend_opacity.is_some() || style_color.is_some() {
        docs[di].segs[si].objs[oi] = new_bytes;
        write::save_docs(src, dst, &docs)?;
    } else {
        write::save_rewrite(src, dst, &docs[di].name, si, oi, &new_bytes)?;
    }
    Ok(())
}

pub fn props(path: &str, ref_str: &str, json: bool) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    if json {
        // 解析标题/标签/图例可见性（ChartNonStyleArchive.f10000 的 f21/f30/f20）
        let mut title = "默认"; let mut labels = "默认"; let mut legend = "默认";
        if let Some((_, ns_b)) = chart_non_style_ref(b).and_then(|id| map.get(&id)) {
            if let Ok(nodes2) = iwa::pb_parse_nodes(ns_b.as_slice()) {
                for n in nodes2.iter().filter(|n| n.field == 10000) {
                    if let NodeValue::Bytes(v) = &n.value {
                        if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                            for x in inner.iter() {
                                if let NodeValue::Varint(z) = &x.value {
                                    match x.field {
                                        21 => title = if *z == 0 { "隐藏" } else { "显示" },
                                        30 => labels = if *z == 0 { "隐藏" } else { "显示" },
                                        20 => legend = if *z == 0 { "隐藏" } else { "显示" },
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let rows = chart.grid.as_ref().map(|g| g.grid_row.len()).unwrap_or(0);
        let cols = chart.grid.as_ref().map(|g| g.column_name.len()).unwrap_or(0);
        println!("{}", serde_json::json!({
            "ident": ident,
            "chart_type": format!("{:?}", chart.chart_type),
            "series_direction": format!("{:?}", chart.series_direction),
            "rows": rows, "columns": cols,
            "title_visible": title, "labels": labels, "legend": legend,
            "multidataset": chart.multidataset_index
        }));
        return Ok(());
    }
    println!("图表 #{ident}");
    println!("类型：{:?}", chart.chart_type);
    println!("系列方向：{:?}", chart.series_direction);
    println!("网格：{} 行 × {} 列", chart.grid.as_ref().map(|g| g.grid_row.len()).unwrap_or(0), chart.grid.as_ref().map(|g| g.column_name.len()).unwrap_or(0));
    // 标题/标签可见性（ChartNonStyleArchive.f10000 的 f21/f30/f20）
    let nodes = iwa::pb_parse_nodes(b.as_slice()).unwrap_or_default();
    let mut non_style_ref: Option<u64> = None;
    for n in nodes.iter() {
        if n.field != 10000 { continue }
        if let NodeValue::Bytes(v) = &n.value {
            if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                for x in inner.iter() {
                    if x.field == 10 {
                        if let NodeValue::Bytes(r) = &x.value {
                            if let Ok(n3) = iwa::pb_parse_nodes(r.as_slice()) {
                                for y in n3.iter() {
                                    if y.field == 1 { if let NodeValue::Varint(id) = &y.value { non_style_ref = Some(*id); } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(ns_id) = non_style_ref {
        if let Some((_, nb)) = map.get(&ns_id) {
            if let Ok(nodes2) = iwa::pb_parse_nodes(nb.as_slice()) {
                for n in nodes2.iter() {
                    if n.field != 10000 { continue }
                    if let NodeValue::Bytes(v) = &n.value {
                        if let Ok(inner) = iwa::pb_parse_nodes(v.as_slice()) {
                            let mut title = "默认"; let mut labels = "默认"; let mut legend = "默认";
                            for x in inner.iter() {
                                if let NodeValue::Varint(z) = &x.value {
                                    match x.field {
                                        21 => title = if *z == 0 { "隐藏" } else { "显示" },
                                        30 => labels = if *z == 0 { "隐藏" } else { "显示" },
                                        20 => legend = if *z == 0 { "隐藏" } else { "显示" },
                                        _ => {}
                                    }
                                }
                            }
                            println!("标题：{title}　数据标签：{labels}　图例：{legend}");
                        }
                    }
                }
            }
        }
    }
    println!("图例框：{:?}", chart.legend_frame);
    Ok(())
}

/// 批量改图表数据：spec 形如 "0:0=12,0:1=34,1:0=56"（行:列=值）。
pub fn set_data(src: &str, dst: &str, ref_str: &str, spec: &str) -> Result<usize, String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let mut chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    let grid = chart.grid.as_mut().ok_or("图表没有数据网格")?;
    let mut n = 0usize;
    let mut skipped = 0usize;
    for pair in spec.split(',').filter(|s| !s.trim().is_empty()) {
        let (pos, val) = pair.split_once('=').ok_or_else(|| format!("参数应为 行:列=值：{pair}"))?;
        let (r, c) = pos.split_once(':').ok_or_else(|| format!("缺少行列：{pos}"))?;
        let (r, c): (usize, usize) = (r.trim().parse().map_err(|_| "行不是整数")?, c.trim().parse().map_err(|_| "列不是整数")?);
        let v: f64 = val.trim().parse().map_err(|_| format!("值不是数字：{val}"))?;
        let cell = grid
            .grid_row
            .get_mut(r)
            .and_then(|row| row.value.get_mut(c))
            .ok_or_else(|| format!("行列越界：{r}:{c}"))?;
        if cell.numeric_value.is_none() {
            skipped += 1;
            continue;
        }
        cell.numeric_value = Some(v);
        n += 1;
    }
    chart.is_dirty = Some(true);
    let new_bytes = write_chart(b, &chart);
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图表对象")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &new_bytes)?;
    if skipped > 0 {
        println!("跳过 {skipped} 个非数值格");
    }
    Ok(n)
}

/// 改图表的行/列标签（图例与坐标轴上显示的系列名/类别名）。
/// spec 形如 `col:0=产品A,col:1=产品B,row:0=一月`。
/// 2026-12-07 新增：`ChartGridArchive` 的 `column_name`/`row_name` 是 Vec<String>，可直接改。
pub fn set_labels(src: &str, dst: &str, ref_str: &str, spec: &str) -> Result<usize, String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let mut chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    let grid = chart.grid.as_mut().ok_or("图表没有数据网格")?;
    let mut n = 0usize;
    for pair in spec.split(',').filter(|s| !s.trim().is_empty()) {
        let (pos, val) = pair
            .split_once('=')
            .ok_or_else(|| format!("参数应为 col:N=名 或 row:N=名：{pair}"))?;
        let (kind, idx) = pos
            .split_once(':')
            .ok_or_else(|| format!("缺少序号：{pos}"))?;
        let idx: usize = idx.trim().parse().map_err(|_| format!("序号不是整数：{idx}（格式应为 col:数字=名称 或 row:数字=名称，如 col:0=产品A）"))?;
        match kind.trim() {
            "col" | "column" => {
                let total = grid.column_name.len();
                let slot = grid.column_name.get_mut(idx).ok_or_else(|| format!("列越界：{idx}（共 {total} 列）"))?;
                *slot = val.trim().to_string();
                n += 1;
            }
            "row" => {
                let total = grid.row_name.len();
                let slot = grid.row_name.get_mut(idx).ok_or_else(|| format!("行越界：{idx}（共 {total} 行）"))?;
                *slot = val.trim().to_string();
                n += 1;
            }
            other => return Err(format!("未知类型：{other}（用 col 或 row）")),
        }
    }
    chart.is_dirty = Some(true);
    let new_bytes = write_chart(b, &chart);
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图表对象")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &new_bytes)?;
    Ok(n)
}

/// 从一段字节里取 series 样式项（field 2，内含名称与 20 字节颜色）。
#[allow(dead_code)]
fn series_items(v: &[u8]) -> Option<Vec<usize>> {
    let items = iwa::pb_parse_nodes(v).ok()?;
    let mut out = Vec::new();
    for (i, it) in items.iter().enumerate() {
        if it.field != 2 { continue }
        let iwa::NodeValue::Bytes(b) = &it.value else { continue };
        let Ok(sub) = iwa::pb_parse_nodes(b) else { continue };
        let mut has_color = false;
        for f in &sub {
            if f.field == 2 {
                if let iwa::NodeValue::Bytes(c) = &f.value {
                    if c.len() == 20 { has_color = true }
                }
            }
        }
        if has_color { out.push(i) }
    }
    if out.is_empty() { None } else { Some(out) }
}

/// 在节点列表里找 series 列表：返回 (容器路径, 容器字节, 项索引)。
#[allow(dead_code)]
fn find_series(nodes: &[iwa::Node], prefix: &[usize]) -> Option<(Vec<usize>, Vec<u8>, Vec<usize>)> {
    for (i, n) in nodes.iter().enumerate() {
        let iwa::NodeValue::Bytes(v) = &n.value else { continue };
        if let Some(items) = series_items(v) {
            let mut path = prefix.to_vec();
            path.push(i);
            return Some((path, v.clone(), items));
        }
    }
    // 下钻一层
    for (i, n) in nodes.iter().enumerate() {
        let iwa::NodeValue::Bytes(v) = &n.value else { continue };
        if let Ok(sub) = iwa::pb_parse_nodes(v) {
            let mut p = prefix.to_vec();
            p.push(i);
            if let Some(r) = find_series(&sub, &p) { return Some(r) }
        }
    }
    None
}

pub fn set_series_fill(src: &str, dst: &str, ref_str: &str, series: usize, hex: Option<&str>, stroke: Option<&str>, opacity: Option<f32>) -> Result<usize, String> {
    let mut docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    // 柱子填充色在**每个系列**的 ChartSeriesStyleArchive.f10000.f13.1.{3,4,5}（RGB）。
    // 2026-12-04 单字段实验确认：只改 f13 就能让该系列柱子变色；
    // 旧实现改 ChartStyleArchive 里的系列列表，渲染不认。
    let mut refs: Vec<u64> = Vec::new();
    collect_refs(b, &mut refs);
    let series_ids: Vec<u64> = refs
        .into_iter()
        .filter(|id| {
            map.get(id)
                .map(|(t, _)| schema::type_name(*t) == Some("TSCH.ChartSeriesStyleArchive"))
                .unwrap_or(false)
        })
        .collect();
    if series >= series_ids.len() {
        return Err(format!("系列序号越界：{series}（共 {} 个）", series_ids.len()));
    }
    let sid = series_ids[series];
    let (di, si, oi) = write::find_object(&docs, sid, "").ok_or("找不到系列样式对象")?;
    let orig = docs[di].segs[si].objs[oi].clone();
    let updated = set_fill_color(&orig, hex, opacity)?;
    docs[di].segs[si].objs[oi] = updated;
    write::save_docs(src, dst, &docs)?;
    // 2026-12-07 修复：--stroke 此前被静默丢弃（报告成功但无效果）。
    // f10000 里 fill 确认在 f13，但 stroke 候选 f2 的结构（[1,2,3,5]）与 fill（[1]）不同，
    // 未确认前不猜——明确报错，避免用户以为改了。
    if stroke.is_some() {
        return Err("--stroke 暂未实现（f10000 里 stroke 字段结构未确认），请用 Keynote UI 改系列描边".into());
    }
    Ok(1)
}

/// 改系列样式的填充色（f10000.f13.1 的 f3/f4/f5）与透明度（f13.1 的 f6）。
fn set_fill_color(buf: &[u8], hex: Option<&str>, opacity: Option<f32>) -> Result<Vec<u8>, String> {
    let mut nodes = iwa::pb_parse_nodes(buf)?;
    let fi = nodes
        .iter()
        .position(|n| n.field == 10000)
        .ok_or("系列样式没有扩展字段 10000")?;
    let iwa::NodeValue::Bytes(z) = &nodes[fi].value else {
        return Err("扩展字段格式异常".into());
    };
    let mut ext = iwa::pb_parse_nodes(z)?;
    let ci = ext
        .iter()
        .position(|n| n.field == 13)
        .ok_or("系列样式里没有 f13（填充）")?;
    let iwa::NodeValue::Bytes(z13) = &ext[ci].value else {
        return Err("f13 格式异常".into());
    };
    let mut inner = iwa::pb_parse_nodes(z13)?;
    let p1 = inner
        .iter()
        .position(|n| n.field == 1)
        .ok_or("f13 里没有子消息")?;
    let iwa::NodeValue::Bytes(z1) = &inner[p1].value else {
        return Err("f13.f1 格式异常".into());
    };
    let mut col = iwa::pb_parse_nodes(z1)?;
    if let Some(h) = hex {
        let (r, g, bl) = crate::textcmd::rgb(h)?;
        for c in col.iter_mut() {
            let v = match c.field {
                3 => r,
                4 => g,
                5 => bl,
                6 => 1.0,
                _ => continue,
            };
            c.value = iwa::NodeValue::F32(v.to_le_bytes());
        }
    }
    if let Some(o) = opacity {
        if let Some(c) = col.iter_mut().find(|c| c.field == 6) {
            c.value = iwa::NodeValue::F32(o.to_le_bytes());
        }
    }
    inner[p1].value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&col));
    ext[ci].value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&inner));
    nodes[fi].value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&ext));
    Ok(iwa::pb_serialize_nodes(&nodes))
}

pub fn set_axis_style(
    src: &str,
    dst: &str,
    ref_str: &str,
    which: &str,
    color: Option<&str>,
    width: Option<f32>,
    opacity: Option<f32>,
    label_size: Option<u32>,
) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    // 轴范围在 **NonStyle** 对象里（2026-12-07 逆向：ChartAxisNonStyleArchive 的 f10001/f10002）
    let _nonstyle_id = match which {
        "value" => chart.value_axis_nonstyles.first().map(|r| r.identifier),
        "category" => chart.category_axis_nonstyles.first().map(|r| r.identifier),
        _ => None,
    };
    let sid = match which {
        "value" => chart.value_axis_styles.first().map(|r| r.identifier),
        "category" => chart.category_axis_styles.first().map(|r| r.identifier),
        other => return Err(format!("未知轴：{other}（value|category）")),
    }
    .ok_or("该图表没有对应坐标轴样式")?;

    let (_st, sb) = map.get(&sid).ok_or("找不到轴样式")?;
    let mut top = iwa::pb_parse_nodes(sb.as_slice()).map_err(|e| e.to_string())?;
    let rgb = match color {
        Some(h) => Some(crate::textcmd::rgb(h)?),
        None => None,
    };
    let mut changed = false;
    // 轴样式数据在扩展字段 10000 内
    let mut ext = None;
    for n in &top {
        if n.field == 10000 {
            if let iwa::NodeValue::Bytes(v) = &n.value {
                ext = Some(iwa::pb_parse_nodes(v).map_err(|e| e.to_string())?);
            }
        }
    }
    let mut ext = ext.ok_or("轴样式没有扩展字段 10000")?;
    for n in ext.iter_mut() {
        // 2026-12-07 逆向确认：f8 = 轴标签字号（2/5 正常、10 变大、20 大到放不下则全消失）
        if n.field == 8 {
            if let Some(sz) = label_size {
                n.value = iwa::NodeValue::Varint(sz as u64);
                changed = true;
                continue;
            }
        }
        // 字段 17 / 23 是轴线/网格线样式（颜色 f1、透明度 f2、宽度 f5）
        if n.field != 17 && n.field != 23 {
            continue;
        }
        let iwa::NodeValue::Bytes(inner) = &n.value else { continue };
        let mut sub = iwa::pb_parse_nodes(inner).map_err(|e| e.to_string())?;
        for f in sub.iter_mut() {
            match f.field {
                1 => {
                    if let Some(rgb) = rgb {
                        // 轴样式的 f1 可能是 29 字节（颜色+线型），只处理内嵌 20 字节颜色的情况
                        if let iwa::NodeValue::Bytes(cb) = &f.value {
                            if cb.len() == 20 {
                                let mut c = iwa::pb_parse_nodes(cb).map_err(|e| e.to_string())?;
                                for ch in c.iter_mut() {
                                    let val = match ch.field { 1 => rgb.0, 2 => rgb.1, 3 => rgb.2, 4 => 1.0, _ => continue };
                                    ch.value = iwa::NodeValue::F32(val.to_le_bytes());
                                }
                                f.value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&c));
                                changed = true;
                            } else if let Ok(mut c) = iwa::pb_parse_nodes(cb) {
                                // 29 字节结构：颜色在 f3/f4/f5（实测），先试这个
                                for ch in c.iter_mut() {
                                    let val = match ch.field { 3 => Some(rgb.0), 4 => Some(rgb.1), 5 => Some(rgb.2), 6 => Some(1.0), _ => None };
                                    if let Some(v) = val {
                                        ch.value = iwa::NodeValue::F32(v.to_le_bytes());
                                        changed = true;
                                    }
                                }
                                // 兼容：如果内部还有 20 字节颜色子节点，也改
                                for ch in c.iter_mut() {
                                    if let iwa::NodeValue::Bytes(inner) = &ch.value {
                                        if inner.len() == 20 {
                                            let mut col = iwa::pb_parse_nodes(inner).map_err(|e| e.to_string())?;
                                            for cc in col.iter_mut() {
                                                let val = match cc.field { 1 => rgb.0, 2 => rgb.1, 3 => rgb.2, 4 => 1.0, _ => continue };
                                                cc.value = iwa::NodeValue::F32(val.to_le_bytes());
                                            }
                                            ch.value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&col));
                                            changed = true;
                                        }
                                    }
                                }
                                f.value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&c));
                            }
                        }
                    }
                }
                2 => {
                    if let Some(o) = opacity {
                        f.value = iwa::NodeValue::F32(o.to_le_bytes());
                        changed = true;
                    }
                }
                5 => {
                    if let Some(w) = width {
                        f.value = iwa::NodeValue::F32(w.to_le_bytes());
                        changed = true;
                    }
                }
                _ => {}
            }
        }
        n.value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&sub));
    }
    if !changed {
        return Err(format!(
            "该图表的轴样式里没有可修改的字段（f17/f23）；\
             可能这个图表的轴没有显式样式，或样式字段在别的位置。\
             图表 {ref_str} 的 {which} 轴样式 #{} 只有 {} 个字段",
            sid, ext.len()
        ));
    }
    for n in top.iter_mut() {
        if n.field == 10000 {
            n.value = iwa::NodeValue::Bytes(iwa::pb_serialize_nodes(&ext));
        }
    }
    let new_bytes = iwa::pb_serialize_nodes(&top);
    let (di, si, oi) = write::find_object(&docs, sid, "").ok_or("找不到轴样式对象")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &new_bytes)?;
    Ok(())
}


/// 列出图表的段落样式池（索引、字体、字号、颜色），供 style-font/style-size 使用。
pub fn list_styles(path: &str, ref_str: &str, json: bool) -> Result<(), String> {
    use crate::reflect;
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    let preset_id = chart.preset.as_ref().map(|r| r.identifier).ok_or("图表没有关联样式预设")?;
    let (_, pb) = map.get(&preset_id).ok_or("找不到样式预设对象")?;
    let preset = <tsch::ChartStylePreset as prost::Message>::decode(pb.as_slice()).map_err(|e| e.to_string())?;
    let mut items: Vec<serde_json::Value> = Vec::new();
    for (i, r) in preset.paragraph_styles.iter().enumerate() {
        let Some((_, sb)) = map.get(&r.identifier) else { continue };
        let Ok(msg) = reflect::decode_bytes("TSWP.ParagraphStyleArchive", sb.as_slice()) else { continue };
        let fs = reflect::get_path(&msg, "char_properties.font_size").ok().and_then(|v| v.as_f64());
        let fnm = reflect::get_path(&msg, "char_properties.font_name").ok().and_then(|v| v.as_str().map(|s| s.to_string())).unwrap_or_default();
        let fc = reflect::get_path(&msg, "char_properties.font_color").ok();
        let color = fc.as_ref().and_then(|c| {
            let r = c.get("r")?.as_f64()?;
            let g = c.get("g")?.as_f64()?;
            let b = c.get("b")?.as_f64()?;
            Some(format!("#{:02X}{:02X}{:02X}", (r*255.0) as u8, (g*255.0) as u8, (b*255.0) as u8))
        }).unwrap_or_default();
        items.push(serde_json::json!({"index": i, "font": fnm, "size": fs, "color": color}));
    }
    if json {
        println!("{}", serde_json::json!({"preset_id": preset_id, "styles": items, "count": items.len()}));
        return Ok(());
    }
    println!("图表 {ref_str} 的样式预设 #{preset_id}：{} 条段落样式", preset.paragraph_styles.len());
    for it in &items {
        let i = it["index"].as_u64().unwrap_or(0);
        let fnm = it["font"].as_str().unwrap_or("");
        let fs = it["size"].as_f64();
        let color = it["color"].as_str().unwrap_or("");
        println!("  [{i:>2}] {fnm:<24} {fs:?} {color}");
    }
    Ok(())
}

/// 从指定页删除一个图表（按 ident）。
pub fn delete_chart(src: &str, dst: &str, page: usize, ident: u64) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let slides = write::slides(&map);
    if page == 0 || page > slides.len() { return Err(format!("页码越界：1..{}", slides.len())) }
    let ids = write::slide_node_ids(&map);
    let node = <crate::kn::SlideNodeArchive as prost::Message>::decode(map.get(&ids[page - 1]).ok_or("节点不存在")?.1.as_slice()).map_err(|e| e.to_string())?;
    let slide_id = node.slide.as_ref().ok_or("该页没有 SlideArchive")?.identifier;
    let (di, si, oi) = write::find_object(&docs, slide_id, "slidearchive").ok_or("找不到 SlideArchive")?;
    let mut sa = <crate::kn::SlideArchive as prost::Message>::decode(docs[di].segs[si].objs[oi].as_slice()).map_err(|e| e.to_string())?;
    let before = sa.owned_drawables.len();
    sa.owned_drawables.retain(|r| r.identifier != ident);
    sa.drawables_z_order.retain(|r| r.identifier != ident);
    if sa.owned_drawables.len() == before { return Err(format!("第 {page} 页没有 ident={ident} 的对象")) }
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &prost::Message::encode_to_vec(&sa))?;
    println!("第 {page} 页已移除图表 {ident}");
    Ok(())
}

/// 收集对象字节里所有「5 字节、单节点 f1=ident」的引用，递归。
fn collect_refs(buf: &[u8], out: &mut Vec<u64>) {
    let Ok(nodes) = iwa::pb_parse_nodes(buf) else { return };
    for n in nodes {
        if let NodeValue::Bytes(z) = &n.value {
            if let Ok(inner) = iwa::pb_parse_nodes(z) {
                if inner.len() == 1 && inner[0].field == 1 {
                    if let NodeValue::Varint(id) = inner[0].value {
                        out.push(id);
                    }
                    continue;
                }
            }
            collect_refs(z, out);
        }
    }
}

/// 改写**已存在**的 varint 字段（路径如 [10000, 39]）。字段不存在时返回 Err。
fn set_existing_varint(buf: &[u8], path: &[u64], v: u64) -> Result<Vec<u8>, String> {
    let mut nodes = iwa::pb_parse_nodes(buf)?;
    let idx = nodes
        .iter()
        .position(|n| n.field == path[0])
        .ok_or_else(|| format!("缺少字段 f{}", path[0]))?;
    if path.len() == 1 {
        nodes[idx].value = NodeValue::Varint(v);
    } else if let NodeValue::Bytes(z) = &nodes[idx].value {
        let inner = set_existing_varint(z, &path[1..], v)?;
        nodes[idx].value = NodeValue::Bytes(inner);
    } else {
        return Err(format!("f{} 不是子消息", path[0]));
    }
    Ok(iwa::pb_serialize_nodes(&nodes))
}

/// 改段落样式里字体颜色（ParagraphStyleArchive.f11.f7 的 f3/f4/f5，f6=alpha）。
fn set_para_color(buf: &[u8], rgb: (f32, f32, f32)) -> Result<Vec<u8>, String> {
    fn down(buf: &[u8], path: &[u64], rgb: (f32, f32, f32)) -> Result<Vec<u8>, String> {
        let mut nodes = iwa::pb_parse_nodes(buf)?;
        let i = nodes
            .iter()
            .position(|n| n.field == path[0])
            .ok_or_else(|| format!("缺少字段 f{}", path[0]))?;
        if path.len() == 1 {
            let NodeValue::Bytes(z) = &nodes[i].value else {
                return Err("不是子消息".into());
            };
            let mut col = iwa::pb_parse_nodes(z)?;
            for c in col.iter_mut() {
                let v = match c.field {
                    3 => rgb.0,
                    4 => rgb.1,
                    5 => rgb.2,
                    6 => 1.0,
                    _ => continue,
                };
                c.value = NodeValue::F32(v.to_le_bytes());
            }
            nodes[i].value = NodeValue::Bytes(iwa::pb_serialize_nodes(&col));
        } else if let NodeValue::Bytes(z) = &nodes[i].value {
            let inner = down(z, &path[1..], rgb)?;
            nodes[i].value = NodeValue::Bytes(inner);
        } else {
            return Err("不是子消息".into());
        }
        Ok(iwa::pb_serialize_nodes(&nodes))
    }
    let updated = down(buf, &[11, 7], rgb)?;
    add_char_color_copy(&updated, rgb)
}

/// 复刻一个段落样式：新建 ParagraphStyleArchive（parent = 原样式、不带名字）+ f7/f46 颜色，
/// 并在样式表里加 f5 映射（{f1:原}, {f2:新}）。返回新样式 ident。
/// 对照样本实测（2026-12-05）：Keynote 改文字颜色只认「新建样式」这条路。
/// 补 char_properties.f46（与 f7 相同的颜色块）。
/// 对照样本实测（2026-12-05）：只写 f7 不渲染，f7 + f46 才渲染。
fn add_char_color_copy(buf: &[u8], rgb: (f32, f32, f32)) -> Result<Vec<u8>, String> {
    use crate::iwa::Node;
    let mut nodes = iwa::pb_parse_nodes(buf)?;
    let idx = nodes.iter().position(|n| n.field == 11).ok_or("缺 f11")?;
    let NodeValue::Bytes(z) = &nodes[idx].value else { return Err("f11 不是子消息".into()) };
    let mut cp = iwa::pb_parse_nodes(z)?;
    let color_block = vec![
        Node { field: 1, value: NodeValue::Varint(1) },
        Node { field: 3, value: NodeValue::F32(rgb.0.to_le_bytes()) },
        Node { field: 4, value: NodeValue::F32(rgb.1.to_le_bytes()) },
        Node { field: 5, value: NodeValue::F32(rgb.2.to_le_bytes()) },
        Node { field: 6, value: NodeValue::F32(1.0f32.to_le_bytes()) },
        Node { field: 12, value: NodeValue::Varint(1) },
        Node { field: 13, value: NodeValue::F32(1.0f32.to_le_bytes()) },
    ];
    let inner = iwa::pb_serialize_nodes(&color_block);
    let f46 = vec![Node { field: 1, value: NodeValue::Bytes(inner) }];
    let f46_bytes = iwa::pb_serialize_nodes(&f46);
    if let Some(pos) = cp.iter().position(|n| n.field == 46) {
        cp[pos].value = NodeValue::Bytes(f46_bytes);
    } else {
        cp.push(Node { field: 46, value: NodeValue::Bytes(f46_bytes) });
    }
    nodes[idx].value = NodeValue::Bytes(iwa::pb_serialize_nodes(&cp));
    Ok(iwa::pb_serialize_nodes(&nodes))
}

/// 写图例整体透明度：LegendStyleArchive.f10000.f3（f32）。
fn set_legend_opacity(buf: &[u8], op: f32) -> Result<Vec<u8>, String> {
    fn down(buf: &[u8], path: &[u64], op: f32) -> Result<Vec<u8>, String> {
        let mut nodes = iwa::pb_parse_nodes(buf)?;
        let i = nodes
            .iter()
            .position(|n| n.field == path[0])
            .ok_or_else(|| format!("缺少字段 f{}", path[0]))?;
        if path.len() == 1 {
            nodes[i].value = NodeValue::F32(op.to_le_bytes());
        } else if let NodeValue::Bytes(z) = &nodes[i].value {
            nodes[i].value = NodeValue::Bytes(down(z, &path[1..], op)?);
        } else {
            return Err("不是子消息".into());
        }
        Ok(iwa::pb_serialize_nodes(&nodes))
    }
    down(buf, &[10000, 3], op)
}

/// 图表数据导出 CSV：首行空 + 列名，之后每行「行名 + 数值」。
pub fn chart_csv(path: &str, ref_str: &str, range: Option<(u32, u32, u32, u32)>, json: bool) -> Result<usize, String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    let grid = chart.grid.as_ref().ok_or("图表没有网格数据")?;
    let esc = |s: &str| -> String {
        if s.contains(',') || s.contains('"') || s.contains('\n') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    let rows = grid.grid_row.len() as u32;
    let cols = grid.column_name.len() as u32;
    let (r1, c1, r2, c2) = range.unwrap_or((1, 1, rows.max(1), cols.max(1)));
    if r1 == 0 || c1 == 0 || r2 < r1 || c2 < c1 {
        return Err(format!("range 无效：{r1}:{c1}-{r2}:{c2}"));
    }
    if json {
        let cols: Vec<&String> = grid.column_name.iter().skip(c1 as usize - 1).take((c2 - c1 + 1) as usize).collect();
        let mut series = Vec::new();
        for (ri, row) in grid.grid_row.iter().enumerate().skip(r1 as usize - 1).take((r2 - r1 + 1) as usize) {
            let name = grid.row_name.get(ri).map(|s| s.as_str()).unwrap_or("");
            let vals: Vec<Option<f64>> = row.value.iter().skip(c1 as usize - 1).take((c2 - c1 + 1) as usize)
                .map(|v| v.numeric_value).collect();
            series.push(serde_json::json!({"name": name, "values": vals}));
        }
        println!("{}", serde_json::json!({"columns": cols, "series": series, "count": series.len()}));
        return Ok(series.len());
    }
    let mut out = String::new();
    out.push_str(&esc(""));
    for c in grid.column_name.iter().skip(c1 as usize - 1).take((c2 - c1 + 1) as usize) {
        out.push(',');
        out.push_str(&esc(c));
    }
    out.push('\n');
    let mut n = 0usize;
    for (ri, row) in grid.grid_row.iter().enumerate().skip(r1 as usize - 1).take((r2 - r1 + 1) as usize) {
        let name = grid.row_name.get(ri).map(|s| s.as_str()).unwrap_or("");
        out.push_str(&esc(name));
        for v in row.value.iter().skip(c1 as usize - 1).take((c2 - c1 + 1) as usize) {
            out.push(',');
            if let Some(num) = v.numeric_value {
                out.push_str(&format!("{num}"));
            }
        }
        out.push('\n');
        n += 1;
    }
    print!("{out}");
    Ok(n)
}

/// 从 ChartArchive 字节里提取 ChartNonStyleArchive 的引用（f10000.f10.f1）。
fn chart_non_style_ref(b: &[u8]) -> Option<u64> {
    let nodes = iwa::pb_parse_nodes(b).ok()?;
    for n in nodes.iter().filter(|n| n.field == 10000) {
        let NodeValue::Bytes(v) = &n.value else { continue };
        let inner = iwa::pb_parse_nodes(v.as_slice()).ok()?;
        for x in inner.iter().filter(|x| x.field == 10) {
            let NodeValue::Bytes(r) = &x.value else { continue };
            let n3 = iwa::pb_parse_nodes(r.as_slice()).ok()?;
            for y in n3.iter().filter(|y| y.field == 1) {
                if let NodeValue::Varint(id) = &y.value { return Some(*id); }
            }
        }
    }
    None
}
