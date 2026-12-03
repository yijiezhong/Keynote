# Keynote 架构与逆向成果索引

日期：2026-12-04
用途：记录 Keynote Creator Studio 的内部结构分析成果，方便以后重用
方法：strings + proto 对照 + 动态验证（二分法）

## 一、应用结构

```
/Applications/Keynote Creator Studio.app   （686 MB）
  Contents/MacOS/Keynote                    585 KB   ← 启动器，逻辑很少
  Contents/Frameworks/                      42 个 framework
```

**关键**：主二进制只有 585 KB，真正的逻辑全在 frameworks 里。

## 二、核心 framework 对照表

| Framework | 二进制大小 | 负责 | 对应 proto |
|---|---|---|---|
| **TSCalculationEngine** | — | 公式计算引擎 | `TSCEArchives.proto` |
| **TSCharts** | 32 MB | 图表 | `TSCHArchives*.proto` |
| **TSTables** | — | 表格 | `TSTArchives.proto` |
| **TSDrawables** | — | 图形/图片/形状 | `TSDArchives*.proto` |
| **TSPersistence** | — | IWA 包格式 | `TSPArchives*.proto` |
| **TSStyles** | — | 样式系统 | `TSSArchives*.proto` |
| **TSAccessibility** | — | 无障碍 | `TSAArchives.proto` |
| **TSApplication** | — | 应用主体 | `TSKArchives.proto` |

**Keynote 专属**（不在 Frameworks 里，在 app 的 PlugIns 或主二进制）：
- `KNArchives.proto`（幻灯片/母版/转场）
- `KNCommandArchives.proto`（编辑命令）

## 三、已确认的字段语义

### 3.1 图表（TSCharts）

**ChartNonStyleArchive.f10000**（ext，`TSCH.Generated.ChartNonStyleArchive`）：

| 字段 | proto 名 | 语义 | 验证 |
|---|---|---|---|
| f20 | `tschchartinfodefaultshowlegend` | 显示图例 | 未试 |
| **f21** | `tschchartinfodefaultshowtitle` | **显示标题** | ✅ 实测（title=on 后标题出现） |
| f22 | `tschchartinfodefaultskiphiddendata` | 跳过隐藏数据 | 未试 |
| f30 | `tschchartinfodefaultsummarylabelshowlabels` | 显示摘要标签 | 写入成功但画面不变 |
| f43 | `tschchartinfosummarylabelshowlabels` | 显示摘要标签（另一层） | 未试 |

**ChartSeriesStyleArchive.f10000**：

| 字段 | proto 名 | 语义 | 验证 |
|---|---|---|---|
| **f19** | （未在 proto 找到） | **数据标签颜色**（0=黑 1=白） | ✅ 实测 |
| f50 | `tschchartseriesshowserieslabels` | 显示系列标签 | 未试 |
| f53 | `tschchartseriesshowvaluelabels` | 显示值标签 | 试了无效 |
| f100/101 | `showlabelsinfront` | 标签在前 | 未试 |

**结构**：
```
ChartDrawableArchive
  f10000 = ChartArchive
    f7 = grid（数据网格）
    f10 = Reference → ChartNonStyleArchive
    f17 = Reference[] → ChartSeriesStyleArchive（每系列一个）
```

### 3.2 表格（TSTables）

**TableDataList.listType**（关键——曾经搞错过）：

| 值 | 含义 | 用途 |
|---|---|---|
| 1 | STRING | 文本 |
| **2** | **FORMAT** | 数字格式（`table-format` 用这个） |
| **3** | **FORMULA** | **公式**（`table-formula` 必须用这个！） |
| 4 | STYLE | 样式 |

**曾踩坑**：`table-formulas` / `table-formula` 一直查 `list_type=2`，
所以永远读不到、写不进公式。改成 3 就好了。

**单元格字节布局**：

| 类型 | 字节数 | 标记 | 说明 |
|---|---|---|---|
| 数字 | 36 | `05 02` | 值在 12-15（int32） |
| 文本 | 20/24/28 | `05 03` | 12-15 是文本 key |
| 日期 | 24 | `05 03` | 本质是文本格（缓存显示） |
| 公式 | 40 | `05 02` | 数字格 + 尾部 4 字节公式 key |
| 条件高亮 | 44 | — | +8 字节样式引用 |

**公式 AST**（`TSCE.FormulaArchive.ast_node_array`）：

```
NODE0 type=67（COLON_TRACT）→ 范围
NODE1 type=16（FUNCTION）→ fn_index=168 是 SUM
```

### 3.3 文字（TSWP）

**样式寻址的层次**：

```
slide:N/title                    → KN.PlaceholderArchive
  super.owned_storage            → TSWP.StorageArchive
    table_para_style.entries[0]  → TSWP.ParagraphStyleArchive（字号等）
    table_char_style             → TSWP.CharacterStyleArchive（字符样式）
```

**关键**：Keynote 改样式是「**新建样式对象 + 改引用**」，不是改原样式。
直接改原样式会被忽略（共享对象）。

### 3.4 幻灯片（KN）

**SlideStyleArchive.f11（slide_properties）**：

```
f1 = fill（背景填充）
  f1 = color（纯色）
  f2 = gradient（渐变）
    f1 = type（0=Linear）
    f2 = stops[]（渐变色标）
    f3 = opacity
    f5 = anglegradient
```

**渐变问题**（未解）：kn 构造的渐变 Keynote 不渲染，但**复制样本文件再改内容可以**。
判断为「文件级渐变状态」，静态构造改不动。

## 四、逆向方法（验证有效）

### 4.1 strings 快速定位

```bash
strings /Applications/Keynote\ Creator\ Studio.app/Contents/Frameworks/TSCharts.framework/Versions/A/TSCharts \
  | grep -i "label.*shown\|show.*label"
```

**这次就是这么找到 6 个 labels 字段的**（比 Ghidra 分析 32MB 二进制快得多）。

### 4.2 proto 对照

`proto/` 目录下有 100+ 个 `.proto` 文件（从 Keynote 的符号表还原）。
`strings` 出的字段名与 proto 字段名**完全一致**（全小写），可以交叉验证。

### 4.3 二分法动态验证

定位未知字段的有效方法：

1. 先大范围改（如 f18-f25 全改 0）看有没有效果
2. 有效果就逐半缩小（f18-f21 → f18/f19/f20/f21）
3. 用**导出 PNG 的 md5 差异**作为客观判据（比肉眼看可靠）

`label-color`（f19）就是这么两步定位的。

### 4.4 对比法

在 Keynote UI 里手动操作 → 保存 → `kn diff` 看改了什么。

**注意**：AppleScript 不支持的操作（如设渐变背景）就不能用这个方法。

## 五、工具选择

| 工具 | 适用 | 限制 |
|---|---|---|
| **strings** | 快速找符号/字段名 | 只能找字符串 |
| **proto 对照** | 确认字段编号和语义 | 需要已有 proto |
| **二分法** | 定位未知字段 | 需要能导出验证 |
| **对比法** | 看 Keynote 自己怎么做 | 需要 AppleScript 支持 |
| **Ghidra/REA** | 全量反汇编 | 32MB 二进制很慢（330 秒超时） |
| **Hopper** | — | ❌ 无法授权（REA 缺 entitlement） |

**结论**：大多数场景用 **strings + proto + 二分法** 就够了，不需要全量反汇编。

## 六、待解问题（记录备查）

| 问题 | 已排除 | 需要什么 |
|---|---|---|
| 图表 labels 显示/隐藏 | f30 / f53 / f22-f28 / f21 | 对照样本（有/无标签） |
| 图表 legend-font | — | 对照样本（隶书/黑体图例） |
| 渐变背景凭空创建 | 10 个方向 | 新思路（文件级状态） |
| 日期自定义格式 | — | 架构限制（缓存文本） |
| 公式计算 | — | 架构限制（Keynote 不重算） |

## 七、ObjC 方法名索引（strings 提取）

### 图表 labels 相关（TSCharts）

```
setShowLabels:                       通用
setDefaultShowLabels:                默认显示
setDefaultSummaryLabelShowLabels:    摘要标签（对应 proto f30）
p_labelsVisible:                     内部判据方法
bottomAxisLabelsVisible              底轴标签
leftAxisLabelsVisible                左轴标签
rightAxisLabelsVisible               右轴标签
```

**推断**：`labels=on/off` 可能不只是改 f30——`p_labelsVisible:` 说明显示由**多个条件**决定
（可能还有轴标签、series 标签等开关）。

### 图表 title 相关

（已确认 f21 有效）

## 八、下一步建议（给未来）

1. **labels 显示/隐藏**：需要「有标签 / 无标签」对照样本，用 `kn diff` 定位
2. **legend-font**：同法，需要「隶书 / 黑体」图例对照
3. **渐变凭空创建**：需要在**不同主题**下建渐变样本，对比 Theme 差异
4. **日期自定义格式**：架构限制，无解（除非能让 Keynote 重新格式化）

## 九、工具实测结论

| 工具 | 结果 |
|---|---|
| `strings` | ✅ 最快，能找符号/字段名/ObjC 方法 |
| `proto` 对照 | ✅ 准确，字段名与 strings 完全一致 |
| 二分法 + md5 | ✅ 有效（label-color 就这么找到的） |
| `lipo -thin` | ✅ 能把 universal 拆成 thin slice |
| Ghidra（REA） | ❌ 15MB 二进制分析超时（>5 分钟） |
| Hopper（REA） | ❌ 无法授权（缺 entitlement） |

## 十、ObjC 类结构（nm 提取，10380 个符号）

### GSSP 前缀的类（图表属性系统）

`GSSP` = **Generated Spreadsheet/Chart Style Properties**？——Keynote 自动生成的图表属性映射类。

**每个图表组件都有一套**：
```
GSSPChartAxisGenericPropertyMap / NonStyleProperties / StyleProperties / ...
GSSPChartSeriesGenericPropertyMap / NonStyleProperties / StyleProperties / ...
```

### 关键属性名（ChartSeries）

| ObjC 属性 | proto 对应 | 语义 |
|---|---|---|
| `mShowValueLabels` / `mDefinedShowValueLabels` | f53 | 显示值标签 |
| `mShowSeriesLabels` / `mDefinedShowSeriesLabels` | f50 | 显示系列标签 |
| `mShowLabelsInFront` / `mDefinedShowLabelsInFront` | f47 | 标签在前面 |
| `mLabelParagraphStyleIndex` | f41 | 标签段落样式 |
| `mValueLabelPosition` | — | 标签位置 |
| `mValueLabelSpacing` | — | 标签间距 |
| `mValueLabelsAxis` | — | 标签轴 |
| `mOutsideLabelParagraphStyleIndex` | — | 外部标签样式 |
| `mLabelExplosion` | — | 饼图爆炸 |

### 关键属性名（ChartAxis）

| ObjC 属性 | proto 对应 |
|---|---|
| `mCategoryShowLabels` | f9 |
| `mDefaultShowLabels` | f10 |
| `mValueShowLabels` | f11 |
| `mDefinedCategoryShowLabels` | —（defined 标记） |

**关键洞察**：`mDefined*` 是「是否显式设置」的标记，
真正生效的值是 `m*`（不带 Defined）。这解释了为什么改某些字段无效——
可能需要**同时**改 `m*` 和 `mDefined*`。

### nm 能拿到的信息

```bash
nm -U /tmp/TSCharts-arm64 | grep -iE "GSSPChartSeries.*Label"
```

**10380 个符号**（含所有 ObjC 类、方法、属性）。

**这是最快的「反编译」替代**——不用 Ghidra 全量分析，直接看符号表。

## 十一、深度反编译的限制（实测）

| 工具 | 结果 |
|---|---|
| REA + Ghidra（15MB 二进制） | ❌ 超时（即使把 startup_timeout 调到 2 小时，MCP 客户端仍超时） |
| REA + Hopper | ❌ 无法授权（缺 entitlement） |
| **nm + strings** | ✅ **秒级，够用** |
| `lipo -thin` | ✅ 能拆 universal |

**结论**：深度反编译（看函数伪代码）在 MCP 架构下不实用。
**但**：nm/strings 已经能拿到「有哪些类、哪些属性、哪些方法」——
对理解数据模型足够，不需要看具体实现。

## 十二、公式节点类型（TSTables，nm 提取）

Keynote 的公式 AST 有 **24 种节点类**：

| 类名 | 对应 AstNodeType |
|---|---|
| `TSCEColonTractFormulaNode` | 67（范围，如 B1:B4） |
| `TSCEFunctionFormulaNode` | 16（函数，如 SUM） |
| `TSCENumberFormulaNode` | 数字 |
| `TSCEStringFormulaNode` | 字符串 |
| `TSCEBooleanFormulaNode` | 布尔 |
| `TSCEDateFormulaNode` | 日期 |
| `TSCEDurationFormulaNode` | 时长 |
| `TSCEOperatorFormulaNode` | 运算符 |
| `TSCEArrayFormulaNode` | 数组 |
| `TSCEListFormulaNode` | 列表 |
| `TSCECategoryRefFormulaNode` | 分类引用 |
| `TSCEIdentifierFormulaNode` | 标识符 |
| `TSCELambdaFormulaNode` | Lambda（LAMBDA 函数） |
| `TSCELetBindFormulaNode` | LET 绑定 |
| `TSCELinkedRefFormulaNode` | 链接引用 |
| `TSCECombinedReferenceFormulaNode` | 组合引用 |
| `TSCERelativeCoordRefFormulaNode` | 相对坐标引用 |
| `TSCEUidReferenceFormulaNode` | UID 引用 |
| `TSCEViewTractRefFormulaNode` | 视图范围引用 |
| `TSCEVariableFormulaNode` | 变量 |
| `TSCETokenFormulaNode` | Token |
| `TSCEColonFormulaNode` | 冒号 |
| `TSCEEmptyFormulaNode` | 空 |
| `TSCEUnknownFunctionFormulaNode` | 未知函数 |
| `TSCEEndScopeFormulaNode` | 结束作用域 |

**函数索引**：`TSCEFunctionIndex` 是枚举类型，
`SUM = 168` 是实测值。其他函数（AVERAGE/MAX/MIN/COUNT）的索引**未提取**——
需要反汇编 `TSCEEvaluateASTFunctionNodeWithContext` 或找枚举表才能确定。

**现在的做法**：五种计算都用 SUM 的 AST（fn=168），结果由 kn 自己算。
画面显示正确，但在 Keynote 里点开单元格看公式会显示成 SUM。

## 十三、形状预设（TSDrawables，nm/strings 提取）

**形状类型字符串**（内核支持）：
```
ellipse / triangle / arrow / diamond / star
```

**预设系统**：
```
shape_style_presets
ShapeApplyPresetCommandArchive
TSDGetShapeStylePresetOverviewAgentTool
```

**关键发现**：
- 形状类型**在内核支持**（TSDrawables 有这些字符串）
- 但 **AppleScript 不暴露**（sdef 里 shape 类没有 shape type 属性）
- 所以 `insert-shape` 只能用默认矩形

**改进方向**：用 kn 的 proto 层直接改 `TSD.ShapeArchive.shape_type`（不通过 AppleScript）。
需要先创建一个形状（AppleScript 插入矩形），再改它的 shape_type 字段。

## 十四、各 framework 规模（lipo thin 后）

| Framework | 大小 | 符号数 |
|---|---|---|
| TSCharts | 15.3 MB | 10380 |
| TSTables | 26.1 MB | 18990 |
| TSDrawables | 12.5 MB | 9060 |
| TSCalculationEngine | 68 KB | 2 |

**TSCalculationEngine 只有 2 个符号**——说明真正的计算引擎逻辑在 TSTables 里（TSCE* 类）。

## 十五、形状类型的真实机制

**关键**：`TSD.ShapeArchive` **没有** `shape_type` 字段！

```proto
message ShapeArchive {
  required .TSD.DrawableArchive super = 1;
  optional .TSP.Reference style = 2;
  optional .TSD.PathSourceArchive pathsource = 3;   ← 形状的路径在这里
  ...
}
```

**结论**：形状类型（矩形/椭圆/三角）**不是枚举字段**，而是用 `pathsource`（贝塞尔路径）描述的。

- 矩形 = 4 个点的闭合路径
- 椭圆 = 4 个控制点的贝塞尔曲线
- 三角 = 3 个点

**改进路径**（如果以后要做）：
1. 用 `kn insert-shape` 插入矩形
2. 改它的 `pathsource` 为椭圆/三角的路径点

**成本**：需要知道每种形状的精确路径参数（比例、控制点）。
**务实**：暂不做——API 层用 AppleScript 不方便，proto 层改路径成本高。

## 十六、图例样式属性（GSSPChartLegendStyleProperties）

从 nm 提取，只有 **5 个**属性：

| ObjC 属性 | proto 字段 | 语义 |
|---|---|---|
| `mDefaultFill` | f1 | 图例填充 |
| `mDefaultLabelParagraphStyleIndex` | **f2** | **图例文字段落样式索引**（`legend-font` 已实现） |
| `mDefaultOpacity` | f3 | 图例透明度 |
| `mDefaultShadow` | f4 | 图例阴影 |
| `mDefaultStroke` | f5 | 图例描边 |

**关键**：**没有独立的 `legend-size` / `legend-color` 字段**！

字号和颜色都在**段落样式**（`TSWP.ParagraphStyleArchive`）里。

**所以**：
- `legend-size` = 先改图例段落样式的 `char_properties.font_size`
- `legend-color` = 先改图例段落样式的 `char_properties.font_color`

**正确做法**：
1. 从 `LegendStyleArchive.f2` 拿到段落样式索引
2. 在 `ChartStyleArchive` 的 stylesheet 里按索引找到 `TSWP.ParagraphStyleArchive`
3. 改它的字号/颜色（用 `text-style` 同类逻辑）

## 十七、TSDrawables 的职责

从 nm 提取 TSDrawables（12.5MB / 9060 符号）的类：

**主要是「命令/对齐/绘图逻辑」**，不是「形状类型定义」：
- `TSDCommandArchive`（命令归档）
- `TSDEncodeAlignmentGuideToArchive` / `TSDCreateAlignmentGuideFromArchive`（对齐参考线）
- `TSDGetShapeStylePresetOverviewAgentTool`（形状样式预设工具）

**形状类型字符串**（`ellipse` / `triangle` / `arrow` / `diamond` / `star`）在 strings 里，
但**没有对应的 Archive 类**——说明形状类型是**运行时计算**的（从 pathsource 推导），
不是持久化的枚举字段。

**这解释了为什么 `ShapeArchive` 没有 `shape_type` 字段**（详见第十五节）。

## 十八、TSText 的职责

**注意**：Keynote Creator Studio 里**没有 `TSWP.framework`**，文字处理在 **`TSText.framework`**（12.7MB / 10276 符号）。

**核心类**：

| 类 | 作用 |
|---|---|
| `TSWPStorageInputCharacterProperties` | 字符属性（字号/字体/颜色） |
| `TSWPStorageInputParagraphProperties` | 段落属性（对齐/行距/缩进） |
| `TSWPStorageInputColumnProperties` | 分栏属性 |
| `TSWPStorageInputDropCapCharacterStyleProperties` | 首字下沉 |
| `TSWPStorageInputLabelProperties` | 标签 |

**说明**：TSText 的职责是「文字存储的输入属性」——
即 `kn text-style` / `kn para` 命令改的就是这些。

**`TSWP.*` 类型的 proto 定义仍在别的 framework 里**（可能是 TSCore 或主二进制），
但具体实现在 TSText。

## 十九、framework 名称对照（修正）

之前误以为有 `TSWP.framework`，实际是：

| 功能 | 实际 framework |
|---|---|
| 文字 | **TSText.framework** |
| 表格 | TSTables.framework |
| 图表 | TSCharts.framework |
| 绘图 | TSDrawables.framework |
| 计算引擎 | TSCalculationEngine.framework（68KB，很薄） |

## 二十、主二进制

**路径**：`/Applications/Keynote Creator Studio.app/Contents/MacOS/Keynote`

**大小**：290 KB（arm64 thin）

**符号**：`nm -U` 返回 **0 个符号**（stripped）

**说明**：主二进制是「启动器 + 框架加载」，真正的逻辑都在 framework 里。

**这也解释了为什么 `REA open_binary` 主二进制很快但没内容**——
要分析的话得挑具体的 framework（TSCharts / TSTables / TSText）。
