# Keynote 逆向函数索引（按主题检索）

> 2026-12-05 · 632,700 个函数符号 · 清单在 `tools/rea/out/*.txt`
>
> 用途：想查某个机制时，先在这里找主题 → 拿函数名 → 在对应框架清单里 `grep` 地址 → 反编译。
> 反编译方法见 `docs/rea-howto.zh-CN.md`（5 步 + 4 坑）；工具链 `tools/rea/run_headless.sh`。

## 一、框架与清单

| 框架 | 函数数 | 清单文件 | 主要关注点 |
|---|---|---|---|
| Keynote（主） | 165,589 | `Keynote-funcs.txt` | 版式、占位符、幻灯片树、Show |
| TSTables | 119,122 | `TSTables-funcs.txt` | 表格模型、条件样式、公式 |
| TSApplication | 108,694 | `TSApplication-funcs.txt` | 文档打开/保存/导出 |
| TSCharts | 71,931 | `TSCharts-funcs.txt` | 图表模型、标题、图例、轴 |
| TSDrawables | 67,777 | `TSDrawables-funcs.txt` | 形状、图片、填充、描边 |
| TSText | 62,015 | `TSText-funcs.txt` | 文字样式、段落、颜色解析 |
| TSCollaborationKit | 26,824 | `TSCollaborationKit-funcs.txt` | 协作（低价值） |
| TSStyles | 6,666 | `TSStyles-funcs.txt` | 样式表、样式移动 |
| EquationKit | 3,166 | `EquationKit-funcs.txt` | 公式（低价值） |
| TSAccessibility | 916 | `TSAccessibility-funcs.txt` | 无障碍（低价值） |

## 二、已定位的机制（带函数名与地址）

### 2.1 文字颜色：f7 + f46 双写（TSText）

| 函数 | 地址 | 说明 |
|---|---|---|
| `p_characterFillByResolvingWithParagraphStyle:` | `0005bd1c` | 字符属性 `0xbb` 优先，回退段落样式 `0x30`——所以两个颜色块都要有值 |

**kn 落地**：`textstyle.rs` 新建段落样式 + `f11.f7` + `f11.f46` + 样式表 `f5` 映射。
**验证**：body 红 721 / title 红 264 / 标题整行红 10,589 像素。

### 2.2 图表标题（TSCharts / Keynote）

| 函数 | 框架 | 地址 | 说明 |
|---|---|---|---|
| `titleTextForModel:` | TSCharts | `006faf38` 等 3 处 | 读 chartInfo 属性 `0x464` |
| `axisTitleLayoutItem` | TSCharts | `000a2b90` | 轴标题布局项 |
| `mainTitleTransform` | TSCharts | `002d1aec` 等 | 主标题变换 |

**结论**：`0x464` 是运行时属性，图表内嵌标题在文件里没有存储；
`kn chart … title-text` 走 **slide 标题占位符**路径实现（`SlideArchive.f5` + `f7/f42` 渲染列表），已渲染验证。

### 2.3 图例样式：GSSP 编码（TSCharts）

| 函数 | 地址 | 说明 |
|---|---|---|
| `populateGSSPChartSeriesStyle:withEncodeContext:` | `00004164` | GSSP（Generic Style Specification Property）序列化 |
| `saveChartLegendStylePropertyChangeSetToArchive:archiver:` | 见 `rea-summary` | 图例样式：`_definedXxx` 标志 + 值 |
| `gsspMessageInstance` / `newGsspMessageInstance` | `00004148` / `00004154` | GSSP 消息实例 |

**kn 落地**：`legend-color` 需 `legend=on` + prost 构造新样式 + `sheet.styles.push` + legend 独立样式（618 像素）。

### 2.4 表格条件高亮：按 cellID 的条件样式集（TSTables）

| 函数 | 地址 | 说明 |
|---|---|---|
| `conditionalStyleSetAtBaseCellCoord:` | `00028118` | 按 base cell 坐标取条件样式集 |
| `conditionalStyleSetAtCellID:` | `000645b0` | 按 cellID 取 |
| `enumerateConditionalStyleSetUsingBlock:` | `000e7b90` | 遍历规则 |
| `noRuleConditionalStyleSet` | `000647cc` | 空规则集 |

**kn 落地**：`table-cond-rule`（读 + 加规则），`table-cond` 已废弃。

### 2.5 形状描边（TSDrawables）

| 函数 | 地址 | 说明 |
|---|---|---|
| `equivalentStrokeWidth` | `00003e50` | 描边宽度 |
| `scaleForStrokeWidth:` | `0001a25c` | 宽度缩放 |
| `dynamicStrokeWidthUpdateToValue:` | `00035ef8` | 动态改宽 |
| `setStrokePatternOffsetDistance:` | `00050570` | 虚线段偏移 |

**kn 落地**：`ShapeStyleArchive.f1.f11.f2`（f1=颜色、f2=宽度、f6=虚线）+ **`f6.f1=1`**（否则不渲染）；红 20pt 13,580 像素。

### 2.6 幻灯片版式 / 占位符（Keynote）

| 函数 | 地址 | 说明 |
|---|---|---|
| `defaultTitlePlaceholder` | `0001a354` | 默认标题占位符 |
| `defaultBodyPlaceholder` | `0001a3b0` | 默认正文占位符 |
| `defaultSlideNumberPlaceholder` | `0001ab44` | 默认页码占位符 |
| `setPlaceholdersForTags:` | `000163f4` | 按 tag 设置占位符 |
| `p_isChildPlaceholderInfo:` | `00017e04` | 判断子占位符 |
| `infoCorrespondingToTemplateSlideInfo:` | `000418fc` | 版式 ↔ 模板页映射 |

**kn 落地**：`change-layout` 机制与此一致；占位符寻址 `slide:N/title|body`。

### 2.7 文档保存 / 导出（TSApplication）

| 函数 | 地址 | 说明 |
|---|---|---|
| `saveToURL:ofType:forSaveOperation:completionHandler:` | `00643a30` | 保存 |
| `beginSaveToURL:updateType:packageType:documentUUID:` | `00b56400` | 保存开始 |
| `exportPDFHeaderMessageString` | `00b6c320` | PDF 导出 |

**kn 落地**：`export-pdf` / `export-png` 走 AppleScript（非直接调用这些函数）。

## 三、检索方法

```bash
# 1. 找函数名（清单是「地址 TAB 符号名」）
grep -i '关键字' ~/PARA/8.Code/Keynote/tools/rea/out/<框架>-funcs.txt

# 2. 反编译（需要 Ghidra 项目；项目被清理时先跑分析）
tools/rea/run_headless.sh <框架>            # ≤15 MB，12.1.4 + JDK21
GHIDRA_VER=12.2 tools/rea/run_headless.sh <框架>  # ≥25 MB，12.2 + JDK25

# 3. 特定函数伪代码（项目已导入时，秒级）
analyzeHeadless <项目目录> <项目名> -process <程序名> -noanalysis \
  -scriptPath tools/rea/ghidra_scripts -postScript DumpDecomp.java <输出> <函数名关键字> [数量]
```

## 四、未深入的线索（下次可继续）

| 方向 | 在哪搜 | 预期价值 |
|---|---|---|
| 幻灯片版式/占位符完整结构 | Keynote: `grep -i 'placeholder\|slideLayout'`（6126 个符号） | V9 交付流程的版式定制 |
| 图表轴 19 个非样式属性 | TSCharts: `grep -i 'axisNonStyle\|AxisNonStyle'` | 轴样式精细控制 |
| 图表序列 96 个非样式属性 | TSCharts: `grep -i 'seriesNonStyle'` | 系列级样式 |
| 样式表移动/样式池 | TSStyles: `grep -i 'moveStyle\|StyleMapper'` | 样式池索引问题 |
| `TSUtility`（14 MB） | 需更大内存/更长分析时间（见 `rea-summary`） | 通用工具，低价值 |

## 五、维护

- 新增逆向结论 → 在本文件「已定位的机制」加一节（函数名+地址+kn 落地）。
- 完整逆向工作总结见 `docs/rea-summary-20261205.zh-CN.md`；实战指南见 `docs/rea-howto.zh-CN.md`。
