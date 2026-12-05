# kn 字段映射表（.key 内部结构）

> 建立：2026-12-04
> 来源：黑盒实验（改字段→导出看渲染）+ Keynote 模块静态分析（见 `docs/rea-keynote-modules.zh-CN.md`）
> 用途：以后改属性先查这张表，别再试错

---

## 一、图表（TSCH）

### 1.1 图表对象图（`chart:<ident>` → `TSCH.ChartDrawableArchive`）

| 字段 | 指向 | 说明 |
|---|---|---|
| f4 | `TSCH.ChartStylePreset` | 样式预设集合（引用式） |
| f9 | `TSCH.ChartStyleArchive` | 图表样式库（3600 字节，含 "Default" 等样式） |
| f10 | `TSCH.ChartNonStyleArchive` | 图表非样式（标题/图例/数据标签开关） |
| f11 | `TSCH.LegendStyleArchive` | 图例样式 |
| f12 | `TSCH.LegendNonStyleArchive` | 图例非样式（通常空） |
| f13 | `TSCH.ChartAxisStyleArchive` ×2 | 轴样式（value/category） |
| f14 | `TSCH.ChartAxisNonStyleArchive` ×2 | 轴非样式 |
| f17 | `TSCH.ChartSeriesStyleArchive` ×N | **每个系列**的样式（填充色在这里） |
| f2（系列内） | `TSCH.ChartSeriesNonStyleArchive` | **每个系列**的非样式（数据标签开关在这里） |
| f20 | `TSWP.ParagraphStyleArchive` ×25 | 预设的段落样式池 |

### 1.2 已确认的属性 → 字段

| 属性 | 对象 | 字段 | 验证方式 |
|---|---|---|---|
| 图表标题显隐 | `ChartNonStyleArchive` | `f10000.f21`（1/0） | 导出对比 |
| **图例显隐** | `ChartNonStyleArchive` | `f10000.f20`（1/0） | on 出现、off 消失 |
| **数据标签显隐** | 系列级 `ChartSeriesNonStyleArchive` | `f10000.f39`（1/0） | off 后标签全消失 |
| **数据标签文字色** | 系列级 `ChartSeriesNonStyleArchive` | `f10000.f19`（0=黑 1=白） | 白→黑导出对比 |
| **系列填充色** | 系列级 `ChartSeriesStyleArchive` | `f10000.f13.1.{3,4,5}`（RGB f32） | 改红后柱子变红 |
| 轴线色 | `ChartStyleArchive` | `f10000.f12.1` | x 轴变红 |
| 网格线色 | `ChartAxisStyleArchive` | `f10000` 内的颜色块（f17/f23…） | 网格线变红 |
| 图例字体/字号 | 图例段落样式 | `LegendStyleArchive.f10000.f2`（样式索引）+ 该样式的 `char_properties.font_size` | 字体变粗、字号变大 |
| 图例透明度 | `LegendStyleArchive` | `f10000.f3`（f32 0..1） | 0.25 后整体变淡 |
| 图例文字颜色 | **未找到** | — | 排除 7 组候选，等对照样本 |

### 1.3 已排除的位置（别再试）

- `ChartNonStyleArchive.f10000.f30`（不是 labels 开关）
- `ChartStyleArchive.f10000.f2~f7` 的 Fill Center 颜色（不影响图例）
- `LegendStyleArchive.f10000.f5.f1`（不是图例文字色）
- 段落样式 `f11.f7`（图例渲染不读它）
- `ChartStyleArchive.f10000.f18/f21/f30/f31`（图表边框）

---

## 二、表格（TST）

| 属性 | 对象 | 字段/入口 | 验证 |
|---|---|---|---|
| 表头行数 | TableModel | `number_of_header_rows` | `table header-rows=N` |
| 表头列数 | TableModel | `number_of_header_columns` | `table header-cols=N` |
| 单元格值 | TableModel | 行列矩阵 | `table-cells` 读取 |
| 数字格式 | TableModel | cell format | `table-format currency/percent/date` 已验证 |
| 条件高亮 | TableModel | `ConditionalStyleSetArchive` | 结构可读写，渲染不重算 |
| 公式 | TableModel | 公式记录 | 写入成功但不重算 |

**ident 规则**：`kn tables` 输出 TableModel ident；编辑命令传 `object:<TableModel>` 或
`object:<TableInfo>`（内部自动转到 Model）；删除用 TableInfo。

---

## 三、文本 / 形状（TSWP / TSD）

| 属性 | 字段 | 备注 |
|---|---|---|
| 字符颜色 | `ParagraphStyleArchive.f11.f7` 的 `{3,4,5}`（RGB） | `char_properties.font_color` 路径在 descriptor 里不存在，需按节点写 |
| 字体名 | `f11.f5`（字符串） | — |
| 字号 | `f11.f3`（f32） | — |
| 分栏 | `ShapeStylePropertiesArchive.columns`（f4）+ `columns_null`（f3） | `columns … 2` |
| 首字下沉 | 同上 | `dropcap … on` |
| 制表位 | 段落属性 | `tabs … "100:left,200:center"` |
| 形状透明度 | 形状样式 | `shape opacity=0.5` 读回 0.5 |
| 倒影 | 形状样式 `reflection.opacity` | `reflection=0.3` |
| 阴影 | 形状样式 `shadow.*` | `shadow=on` |

**placeholder 的样式路径**：`PlaceholderArchive.super[TSWP.ShapeInfoArchive].super[TSD.ShapeArchive].style`
（即 `super.super.style.identifier`）。写 `style.identifier` 会报「字段不存在：style」。

---

## 四、幻灯片 / 文档

| 属性 | 字段 | 备注 |
|---|---|---|
| 背景色 | `slide_properties.fill` | `set-bg` |
| 标题/正文显隐 | 新建的 `SlideStyleArchive.slide_properties.titlePlaceholderVisibility` | `slide … title-visible=off`，ident 会变 |
| 页码显隐 | 同上 `numberPlaceholderVisibility` | — |
| 转场效果/时长/方向/自动 | `transition.attributes.*` | `transition …` |
| 循环放映 | `KN.ShowArchive.loop_presentation` | `doc loop=on` 读回 true |

---

## 五、媒体 / 备注 / 链接

| 对象 | 字段 | 备注 |
|---|---|---|
| 影片/音频 | `TSD.MovieArchive`：`startTime/endTime/posterTime/volume/loop/...` | `media …` 全属性验证过；`refs --kind movie` 兜底寻址 |
| 备注 | `KN.NoteArchive.contained_storage` | `append-note` 只追加不改写 |
| 链接 | 对象的 `hyperlink_url` | 支持 `http(s)://` / `slide:N` / `mailto:` / `exit` |
| 批注 | `TSD.CommentArchive` | ident 类型要选对（`comment-add` 的坑） |

---

## 六、待补

| 项 | 缺什么 |
|---|---|
| 图例文字颜色 | 对照样本（Keynote 里手工改红后保存） |
| `style-color` | 同 legend-color 路径 |
| 表格条件高亮渲染 | 需要「Keynote 自己重算」的样本 |
| IWA 字段号分配规则 | TSPersistence 反编译（进行中） |

---

## 六、文字颜色与字号（2026-12-05 定案，**Keynote 只认这一条路**）

### 6.1 机制（四步，缺一不渲染）

改 title / body / 表格 cell 的文字颜色或字号，必须：

1. **新建 `TSWP.ParagraphStyleArchive`**
   - `f1.f3.f1` = **parent**（原来的段落样式 ident）
   - `f1.f4` = 1（is_variation）
   - `f1.f5` = stylesheet ident
   - **`f1.f1`（名字）不要写**（写名字反而不生效）
2. `char_properties`（`f11`）里写**两个**颜色块：
   - `f11.f7` = 颜色（`f1:1, f3:r, f4:g, f5:b, f6:a, f12:1, f13:1`）
   - **`f11.f46` = 同一个颜色块**（结构是 `f46.f1 = 颜色块`）
   - 字号：`f11.f3`（f32，单位 pt）；加粗：`f11.f1`
3. **样式表（`TSS.StylesheetArchive`）里加映射**：
   ```
   f5 = { f1: { f1: 原段落样式 id }, f2: { f1: 新段落样式 id } }
   ```
   （两个独立的 `TSP.Reference`，不是同一个 message 的两个字段）
4. storage 的 `table_para_style.entries[0].object` 指向**新**段落样式

**验证数据**：body 红 721 像素、title 红 264 像素、字号 60pt 加粗目检通过。

### 6.2 失败过的路（别再试）

| 做法 | 结果 |
|---|---|
| 建 `CharacterStyleArchive` + 写 `table_char_style`（run 覆盖） | 写入成功但不渲染 |
| 改**预设**段落样式的 `f11.f7` | 不渲染（Keynote 只看新建的） |
| 只写 `f7` 不写 `f46` | **不渲染**（两个都要） |
| 不写样式表 `f5` 映射 | 不渲染 |

---

## 七、形状描边（2026-12-05 定案）

### 7.1 字段位置

**`TSWP.ShapeStyleArchive.f1.f11.f2`** = stroke：

| 子字段 | 含义 |
|---|---|
| `f1` | 颜色块：`f1:1`（颜色空间）、`f3`=r、`f4`=g、`f5`=b、`f6`=a、`f12:1`、`f13:1` |
| `f2` | 宽度（f32，pt） |
| `f3` | 0 |
| `f4` | 0 |
| `f5` | 线型（f32，4 = 实线） |
| `f6` | 虚线结构：`f1`（**必须是 1**）、`f2`(f32 0)、`f3`(0)、`f4`×6(f32 0) |

### 7.2 关键坑

- **`f6.f1` 必须是 1**。`set_stroke_width_nodes` 跑完会把它变成 2 → 描边不渲染。
- 形状本来**没有描边**时，需要**新建整个 `f11.f2` 结构**（字段见上表）。

**验证数据**：红描边 20pt 渲染成功（红 13580 像素）。

## 8. 图表标题（`chart title-text`）——B 项链路

**2026-12-05 由用户对照样本 `对照-图表标题.key` 破解。**

**完整对象链**（标题文字不在 ChartArchive 里）：
```
KN.SlideArchive.f5
  → KN.PlaceholderArchive
      f1（super_ 链）→ TSWP.ShapeInfoArchive（含 geometry）
      f2 / f4 → TSWP.StorageArchive（storage 引用）
          → TSWP.StorageArchive
              f3（repeated string）  = 标题文字
              f5（ObjectAttributeTable）= 段落样式
```

**对照样本实测值**（`对照-图表标题.key` 的 Placeholder 2652199）：
| 字段 | 值 |
|---|---|
| `f1.f1.f1.f1` | 位置 (95, 85) |
| `f1.f1.f1.f2` | 尺寸 (825, 113) |
| `f2.f1` | 2652175（**归属当前 SlideArchive**） |

**关键坑**：
1. **`title=on` 只是显示开关**（`ChartNonStyleArchive.f10000.f21`）——它**不新建对象**，
   标题文字来自**模板页**
2. **新建 Placeholder 的 geometry / 归属必须精确**——改错一层就**崩溃（-609）**
3. **`f3` 是 `repeated string`**（不是 bytes）；python 验证 hex `e99480e594aee695b0e68dae` = 「销售数据」
4. **当前实现状态**：`kn chart … title-text="文字"` 可写对象链，但**不保证渲染**
   （Placeholder 的归属/几何未对齐，**已明确放弃继续调**，避免写坏文件）

**教训**：**没有「只改标题文字」的对照样本，不要猜 geometry**——这就是为什么 B 项停在「安全但不渲染」。
