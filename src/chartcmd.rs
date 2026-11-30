//! 图表对象：类型、系列方向、图例、数据标记。
//!
//! 图表数据存在 `TSCH.ChartDrawableArchive` 的扩展字段 10000（内嵌 ChartArchive），
//! 反射路径看不到，所以这里单独读写。
use prost::Message;

use crate::iwa::{self, NodeValue};
use crate::{object, schema, tsch, write};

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
        other => return Err(format!("未知图表类型：{other}")),
    })
}

pub fn apply(src: &str, dst: &str, ref_str: &str, pairs: &[String]) -> Result<(), String> {
    let docs = write::load_docs(src)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let mut chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| format!("参数应为 key=value：{pair}"))?;
        match key.trim() {
            "type" => chart.chart_type = Some(chart_type_value(value)?),
            "series-direction" => {
                chart.series_direction = Some(match value {
                    "row" | "by-row" => 1,
                    "column" | "col" | "by-column" => 2,
                    other => return Err(format!("未知系列方向：{other}")),
                });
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
            other => return Err(format!("未知图表属性：{other}")),
        }
    }
    chart.is_dirty = Some(true);
    let new_bytes = write_chart(b, &chart);
    let (di, si, oi) = write::find_object(&docs, ident, "").ok_or("找不到图表对象")?;
    write::save_rewrite(src, dst, &docs[di].name, si, oi, &new_bytes)?;
    Ok(())
}

pub fn props(path: &str, ref_str: &str) -> Result<(), String> {
    let docs = write::load_docs(path)?;
    let map = write::ident_map(&docs);
    let ident = object::resolve(&map, ref_str)?.ident;
    let (t, b) = map.get(&ident).ok_or("图表不存在")?;
    if schema::type_name(*t) != Some("TSCH.ChartDrawableArchive") {
        return Err(format!("{ref_str} 不是图表对象"));
    }
    let chart = chart_of(b).ok_or("图表没有 ChartArchive 扩展字段")?;
    println!("图表 #{ident}");
    println!("类型：{:?}", chart.chart_type);
    println!("系列方向：{:?}", chart.series_direction);
    println!("网格：{} 行 × {} 列", chart.grid.as_ref().map(|g| g.grid_row.len()).unwrap_or(0), chart.grid.as_ref().map(|g| g.column_name.len()).unwrap_or(0));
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
