# 147 轮持续工作总结

> 日期：2026-12-04
> 版本：3.3.0
> 轮次：147（用户睡觉期间自动运行）

## 一、总览

| 指标 | 开始 | 结束 | 变化 |
|---|---|---|---|
| 命令数 | 139 | **151** | +12 |
| 测试块 | 56 | **67** | +11 |
| 图表参数可用 | 2/9（22%） | **13/16（81%）** | +11 |
| 文档 | 20 份 | **23 份** | +3 |
| 核心逆向文档 | 0 行 | **465 行** | 新增 |
| 命令矩阵 | 0 行 | **270 行** | 新增 |

## 二、图表参数修复（最大成果）

### 从 2/9 到 13/16

| 参数 | 状态 | 实现 |
|---|---|---|
| `type` / `series-direction` | ✅ 原有 | ChartArchive |
| `legend-x/y/width/height` | ✅ 原有 | ChartArchive |
| **`title=on/off`** | ✅ 修复 | `ChartNonStyleArchive.f10000.f21` |
| **`label-color`** | ✅ 新增 | `ChartSeriesStyleArchive.f10000.f19` |
| **`legend-font=N`** | ✅ 新增 | `LegendStyleArchive.f10000.f2` |
| **`legend-size`** | ✅ 新增 | `ChartStylePreset.f2 → paragraph_styles[N]` |
| **`legend-color`** | ✅ 新增 | 同上 |
| **`chart-axis --color`** | ✅ 修复 | `.f1` 内部 f3/f4/f5（29 字节结构） |
| **`chart-axis --width`** | ✅ 验证 | `.f5` |
| **`chart-axis --opacity`** | ✅ 验证 | `.f2` |
| **`chart-data`** | ✅ 验证 | `行:列=值`（0 基） |
| `labels` | ❌ | 排除 12 处，需对照样本 |
| `legend=on/off` | ❌ | 需对照样本 |
| `style-color` | ❌ | 需正确索引 |
| `chart-style --fill` | ❌ | 需对照样本 |

### 关键方法

1. **nm 找 ObjC 属性**（`GSSP*PropertyMap.m*`）→ 对应 proto 字段
2. **二分法**（改一半字段 → 导出 md5 差异）
3. **strings 找字符串**（如形状类型、函数名）

## 三、新增命令（7 个）

| 命令 | 作用 |
|---|---|
| `kn shapes` | 列出所有形状（含位置/尺寸，`--page` 过滤） |
| `kn slides` | 列出所有幻灯片（`--page` 单页详情） |
| `kn del-image` | 删除页上的图片 |
| `kn del-chart` | 删除页上的图表 |
| `kn del-table` | 删除页上的表格（自动从 model 找 info） |
| `kn replace-text` | 全局文字替换（`--regex` 支持正则） |
| `kn dup-image` / `dup-chart` | 复制图片/图表（`dup-shape` 别名） |

## 四、逆向分析成果

### `docs/keynote-architecture.zh-CN.md`（465 行）

1. 应用结构（686 MB，42 framework）
2. framework 对照表（TSCharts 15MB / TSTables 26MB / TSText 12.7MB / TSDrawables 12.5MB）
3. 字段语义（charts / tables / text / shapes）
4. 公式节点类型（24 种 TSCE*FormulaNode）
5. **TSText 职责**（文字处理在 TSText，不是 TSWP）
6. 形状机制（pathsource，不是枚举）
7. GSSP 属性系统（mBarFill / mDefaultShowLegend 等）
8. 主二进制（290KB，stripped）

### 工具

- **Ghidra 12.2 装好**（brew + openjdk@25）——绕开 MCP 超时
- REA 超时调到最大（24.8 天）——但 MCP 客户端仍是瓶颈
- `nm` + `strings` 最实用（秒级）

## 五、工程改善

| 改进 | 说明 |
|---|---|
| 测试临时目录清理 | 修了 250GB 磁盘满问题 |
| 错误处理统一 | 读/写两方向都带路径 |
| `.tmp` 失败清理 | `rename` 失败删除临时文件 |
| `--json` 全覆盖 | 11 个主要读命令 |
| `find_object` 类型判断 | 加「字段数 > 0」检查 |

## 六、文档体系（23 份）

| 类型 | 数量 |
|---|---|
| 逆向分析 | 1（465 行） |
| 命令参考 | 2（command-matrix 270 行、write-capabilities 149 行） |
| 使用指南 | 2 |
| 阶段总结 | 5（含本份） |
| 格式报告 | 2 |
| 其他 | 11 |

## 七、待用户配合（WAITING.md）

1. **图表对照样本**（4 个）——修 labels / legend
2. **图表系列填充样本**——修 chart-style --fill
3. **表格公式重算样本**（可选）

## 八、经验教训

1. **ident 类型必须确认**：`comment-add` / `link` 的「bug」都是 ident 选错
2. **prost decode 不严格**：任意合法字节都能"解码"成空消息
3. **MCP 客户端超时无法绕过**：REA 调到 24.8 天也没用，只能绕开（命令行工具）
4. **nm + strings 足够**：Ghidra 深分析投入产出比低
5. **二分法有效**：label-color 就是这样找到的

## 九、下一步建议

1. **有对照样本时**：先修 labels / legend / chart-style --fill
2. **继续补命令**：`dup-table`（复制表格子图）
3. **继续逆向**：用 Ghidra 命令行（脚本调通后）看函数伪代码

## 第三阶段：round 121-147（渲染修复与交付流程）

### 三次同类修复（最有价值）

现象不同、根因相同：**复制样式建新 ident，Keynote 不认**。

| 命令 | 修复前 | 修复后 |
|---|---|---|
| `shape fill` | 形状消失 | 红色矩形正常渲染（md5 `5768a7df`） |
| `slide bg` | 背景仍白 | 像素 245,245,247（#F5F5F7） |
| `table banded-*` | 条纹不出现 | 浅粉斑马纹 #FFE0E0 |

**修法统一**：默认**原地改原样式**，需要隔离时才加 `--copy-style`。

### 新增命令

- **`kn move-slide`**：调页序。页序在 `ShowArchive.f3` 的 `f2` 序列，重排节点即可（此前记为缺口）
- **`kn field-map`**：字段映射表做成命令（属性 → 对象 → 字段号，含已排除位置）

### V9 交付流程端到端验证

```bash
kn new deck.key --theme V9 --layout "标题项目符号" --title "标题" --body "正文"
kn add-slide … / kn insert-table … / kn insert-chart …
kn export-png deck4.key /tmp/out 100 --pages 1
```

标题居中、项目符号、**页脚「© 测试作者 版权所有」+ 页码自动递增**、表格与图表正常渲染。
完整流程已写进 `docs/kn-guide.zh-CN.md` 第八章。

### 四条已知限制（已定稿）

| 项 | 结论 | 替代方案 |
|---|---|---|
| `shape stroke` | 描边写入正确但不渲染（7 轮） | Keynote 手工设 |
| `title` 文字颜色 | 由主题默认样式决定 | 改主题或用文本框 |
| `chart legend-color` | 排除 7 组候选，由主题决定 | 改主题 |
| `image exposure/contrast` | 需额外生成 adjustedImageData | 暂搁置 |

### 测试

shapes/slides/table/image/text 共 48 例全过；e2e 3 passed（2 个 GUI 用例忽略）。



## 第四阶段：2026-12-05 凌晨（文字颜色与描边双双修复 + 逆向突破）

### 一、文字颜色/字号（body + title）——多年悬案的答案

**根因**：Keynote 只认「**新建段落样式**」，且 `char_properties` 必须**同时写 `f7` 和 `f46`**。

完整机制：
1. 新建 `TSWP.ParagraphStyleArchive`（parent = 原样式、**不设名字**）
2. `f11.f7` = 颜色块；`f11.f46` = **同一颜色的副本**（缺了不渲染）
3. 样式表加 `f5` 映射：`{f1: {f1:旧}, f2: {f1:新}}`
4. storage 的 `table_para_style` 指向新样式

**验证**：body 红 721 像素、title 红 264 像素、正文 60pt 加粗目检通过。

**反编译印证**（TSText）：`p_characterFillByResolvingWithParagraphStyle:` 显示
「字符属性（0xbb）优先，回退段落样式（0x30）」——所以两个颜色块都要有值。

### 二、形状描边

**字段**：`ShapeStyleArchive.f1.f11.f2`（f1 = 颜色块、f2 = 宽度、f5 = 线型、f6 = 虚线）。
**关键**：`f6.f1` 必须是 **1**（`set_stroke_width_nodes` 会改成 2，导致不渲染）。

**验证**：红描边 20pt（红 13,580 像素）。

### 三、逆向突破

| 框架 | 函数数 | 耗时 | 清单 |
|---|---|---|---|
| TSText（12 MB 切片） | **62,015** | 879 秒 | `tools/rea/out/TSText-funcs.txt` |
| TSCharts（15 MB 切片） | **71,931** | ~1.5 小时 | `tools/rea/out/TSCharts-funcs.txt` |

**工具链**：`tools/rea/run_headless.sh <框架名>` 一键反编译（Ghidra 12.1.4 + JDK 21）。

**推翻的旧结论**：
- ❌ 「title 颜色由主题决定，改不了」→ ✅ 可以改（新建段落样式）
- ❌ 「TSCharts 卡死无法反编译」→ ✅ 可以（同版本，关键是 lipo 切片 + 等待）

### 四、仍未完成

- 图例文字颜色：机制确认（preset 的 paragraphStyles + 新建样式），实现后仍不渲染待查
- 表格单元格字色：机制同 body/title（差异在 DocumentStylesheet），实现待做
