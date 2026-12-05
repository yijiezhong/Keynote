//! `kn field-map`：.key 内部字段映射表（属性 → 对象 → 字段号）。
//!
//! 来源：黑盒实验（改字段 → 导出看渲染）+ Keynote 模块静态分析。
//! 详细说明见 `docs/kn-field-map.zh-CN.md`。

struct Row {
    group: &'static str,
    prop: &'static str,
    object: &'static str,
    field: &'static str,
    note: &'static str,
}

const ROWS: &[Row] = &[
    // 图表
    Row { group: "chart", prop: "title", object: "ChartNonStyleArchive", field: "f10000.f21", note: "1 显示 / 0 隐藏" },
    Row { group: "chart", prop: "legend", object: "ChartNonStyleArchive", field: "f10000.f20", note: "1 显示 / 0 隐藏" },
    Row { group: "chart", prop: "labels", object: "系列级 ChartSeriesNonStyleArchive", field: "f10000.f39", note: "1 显示 / 0 隐藏（每个系列独立）" },
    Row { group: "chart", prop: "label-color", object: "系列级 ChartSeriesNonStyleArchive", field: "f10000.f19", note: "0 黑 / 1 白" },
    Row { group: "chart", prop: "fill", object: "系列级 ChartSeriesStyleArchive", field: "f10000.f13.1.{3,4,5}", note: "RGB f32（chart-style --fill）" },
    Row { group: "chart", prop: "legend-font", object: "LegendStyleArchive", field: "f10000.f2", note: "段落样式索引（预设 paragraph_styles 的下标）" },
    Row { group: "chart", prop: "legend-size", object: "图例段落样式", field: "char_properties.font_size", note: "字号" },
    Row { group: "chart", prop: "legend-opacity", object: "LegendStyleArchive", field: "f10000.f3", note: "f32 0..1，整体透明度" },
    Row { group: "chart", prop: "chart-axis --color", object: "ChartAxisStyleArchive", field: "f10000 内颜色块（f17/f23…）", note: "网格线/轴线色" },
    Row { group: "chart", prop: "轴线色（样式库）", object: "ChartStyleArchive", field: "f10000.f12.1", note: "x 轴基线色" },
    // 2026-12-05 B 项突破：图表标题的完整对象链
    Row { group: "chart", prop: "title-text 标题文字", object: "KN.SlideArchive.f5 → KN.PlaceholderArchive → TSWP.StorageArchive", field: "StorageArchive.f3（repeated string）", note: "需 geometry 对齐才渲染（实现待完善）" },
    // 已排除
    Row { group: "chart", prop: "（已排除）labels 旧位置", object: "ChartNonStyleArchive", field: "f10000.f30", note: "无效，别再用" },
    Row { group: "chart", prop: "（已排除）legend-color", object: "—", field: "—", note: "已排除 7 组候选，需对照样本" },
    // 文本/形状
    Row { group: "text", prop: "字符色", object: "ParagraphStyleArchive", field: "f11.f7.{3,4,5}", note: "RGB；font_color.* 路径不存在" },
    Row { group: "text", prop: "字体名", object: "ParagraphStyleArchive", field: "f11.f5", note: "字符串" },
    Row { group: "text", prop: "字号", object: "ParagraphStyleArchive", field: "f11.f3", note: "f32" },
    Row { group: "text", prop: "分栏", object: "ShapeStylePropertiesArchive", field: "columns_null(f3) + columns(f4)", note: "columns 命令" },
    Row { group: "text", prop: "首字下沉", object: "同上", field: "同 columns", note: "dropcap 命令" },
    Row { group: "text", prop: "placeholder 样式", object: "PlaceholderArchive", field: "super.super.style.identifier", note: "少一层会报「字段不存在：style」" },
    // 2026-12-05 突破：颜色必须双写 f7 + f46
    Row { group: "text", prop: "字符色（双写）", object: "ParagraphStyleArchive", field: "f11.f7 + f11.f46", note: "Keynote 读 f46；只写 f7 不渲染（2026-12-05 验证 1730 像素）" },
    // 2026-12-05 突破：描边渲染靠 f6.f1=1
    Row { group: "shape", prop: "描边", object: "ShapeStyleArchive", field: "f1.f11.f2（颜色块）+ f6.f1=1", note: "f6.f1 必须为 1 才渲染（2026-12-05 修复）" },
    // 表格
    Row { group: "table", prop: "header-rows", object: "TableModel", field: "number_of_header_rows", note: "table header-rows=N" },
    Row { group: "table", prop: "header-cols", object: "TableModel", field: "number_of_header_columns", note: "table header-cols=N" },
    Row { group: "table", prop: "条件高亮", object: "TableModel", field: "ConditionalStyleSetArchive", note: "结构可读写，渲染不重算" },
    // 幻灯片
    Row { group: "slide", prop: "背景色", object: "SlideStyleArchive", field: "slide_properties.fill", note: "set-bg" },
    Row { group: "slide", prop: "标题显隐", object: "SlideStyleArchive（新建）", field: "slide_properties.titlePlaceholderVisibility", note: "slide … title-visible=off" },
    Row { group: "slide", prop: "转场", object: "SlideArchive", field: "transition.attributes.*", note: "effect/duration/direction/automatic" },
    // 文档
    Row { group: "doc", prop: "循环放映", object: "ShowArchive", field: "loop_presentation", note: "doc loop=on" },
    // 媒体/备注/链接
    Row { group: "media", prop: "媒体属性", object: "MovieArchive", field: "startTime/endTime/volume/loop…", note: "refs --kind movie 兜底寻址" },
    Row { group: "note", prop: "备注", object: "NoteArchive", field: "contained_storage", note: "append-note 只追加" },
    Row { group: "link", prop: "链接", object: "任意对象", field: "hyperlink_url", note: "http(s)/slide:N/mailto:/exit" },
];

pub fn list(filter: Option<&str>, json: bool) -> Result<(), String> {
    let f = filter.map(|s| s.to_lowercase());
    let rows: Vec<&Row> = ROWS
        .iter()
        .filter(|r| {
            f.as_ref().map(|k| {
                r.group.contains(k.as_str())
                    || r.prop.to_lowercase().contains(k.as_str())
                    || r.object.to_lowercase().contains(k.as_str())
            })
            .unwrap_or(true)
        })
        .collect();
    if rows.is_empty() {
        return Err(format!("没有匹配的字段（过滤词：{}）", filter.unwrap_or("")));
    }
    if json {
        let arr: Vec<serde_json::Value> = rows
            .iter()
            .map(|r| {
                serde_json::json!({
                    "group": r.group,
                    "prop": r.prop,
                    "object": r.object,
                    "field": r.field,
                    "note": r.note,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&arr).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let mut cur = "";
    for r in rows {
        if r.group != cur {
            cur = r.group;
            println!("\n[{cur}]");
        }
        println!("  {:<22} {:<34} {:<32} {}", r.prop, r.object, r.field, r.note);
    }
    Ok(())
}
