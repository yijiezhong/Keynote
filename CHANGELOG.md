# 变更日志

## 3.2.1（2026-12-02）

### 新增

- **图表样式池列举**：`kn chart-styles <deck> <ref>`（索引 / 字体 / 字号 / 颜色）
- **图表样式颜色**：`kn chart … style-color=#RRGGBB`（配合 style-font 指定索引）
- **图例位置验证**：`legend-x` / `legend-y` 视觉确认（图例从顶部移到右侧）

### 文档

- 指南新增「字体能力矩阵」，汇总四类对象的字体命令


## 3.2.0（2026-12-02）

### 新增

- **图表图例样式**：`kn chart … legend-font=<字体名> legend-size=<字号> legend-color=#RRGGBB`
  - 定位规则：全篇唯一的「font_name 不属于 Helvetica 系」段落样式
  - 三项均已视觉验证：改字体变隶书、字号 48→24 变小、颜色蓝→绿


## 3.1.9（2026-12-01）

### 新增

- **图表图例字体**：`kn chart … legend-font=<字体名>`
  - 定位规则（五份样本归纳）：全篇唯一的「font_name 不属于 Helvetica 系」段落样式即图例字体样式
  - 视觉验证：样本改 `STBaoliSC-Regular` 后图例明显变隶书


## 3.1.8（2026-12-01）

### 新增

- **表格条件高亮**：`kn table-cond <src> <dst> <ref> <行> <列> on|off`
  - 44 字节单元格 = 已应用条件高亮，36 字节 = 未应用；命令在两者间转换并保留数值
  - 视觉验证：`off` 后目标格橙色背景消失

### 修正

- 交付报告：条件高亮从「未突破」改为「完成」，附对照样本结论


## 3.1.7（2026-12-01）

### 新增

- **图表样式池字体**：`kn chart … style-font=<索引> style-size=<字号> [style-name=<字体>]`
  - 已验证：改本样本索引 8 后图例文字变大

### 文档

- 交付报告补「四份样本结果」与两项未突破的后续路径


## 3.1.6（2026-12-01）

### 新增

- **图片画廊**：`gallery` / `gallery-add` / `gallery-remove`（画廊存在 `TSD.ImageArchive` 的 f200；删除条目已用真实样本目检）
- **线条端点**：`kn shape … head-arrow=… tail-arrow=… --inplace`（none 与类型切换，视觉验证通过）
- `kn shape --inplace`：原地修改样式，解决 TSWP 线条形状复制样式后被 Keynote 丢弃的问题

### 未完成

- 表格条件高亮：Cell 尾部试验无效，规则实体未定位
- 图表图例字体：样式映射表已定位，文字样式对应关系缺判据


## 3.1.5（2026-12-01）

### 新增

- **图表数据标签** `kn chart … labels=on|off`（系列级 `ChartSeriesNonStyleArchive` 的 f39）
- **图表标题开关** `kn chart … title=on|off`（`ChartNonStyleArchive` 的 f21）
- **单元格日期格式** `kn table-format … date --decimals <2001 起秒数>`（28 字节日期格，double 秒数）

### 修复 / 校正

- 日期格式两次失败的原因：头部标记（`05 05`/`08 00`/`04 90`）与值编码（double 秒数而非天数）此前都判断错了


## 3.1.4（2026-12-01）

### 新增

- **形状布尔** `shape-boolean`：union / intersect / subtract / subtract_reverse（CGPath 实现）
- **新建版式** `layout-add`：静态复制现有版式并命名
- **图片画廊** `gallery` / `gallery-add` / `gallery-remove`
- **单元格数字格式** `table-format`：货币（已验证）、数字、百分比（已验证）；日期暂不支持
- **渲染回归** `scripts/render-check.sh` + `render-diff.py`

### 修复

- `export-png` / `export-pdf` 在 Keynote 后台或文档名不匹配时找不到文档

### 已知限制

- 表格日期格式：编码与其他类型不同，写入后显示为空，已回滚
- 图表数据标签：需对照样本
- 画廊：样例库无画廊对象，写入未在真实样本验证


## 3.1.3（2026-12-01）

### 新增

- `kn align`：多对象对齐（left/center/right/top/middle/bottom，支持 `--kind` 过滤）
- `kn zorder`：对象层级调整（front/back）

### 文档

- 覆盖率报告校正：排序、文本高亮/阴影、构建顺序、批注新建、对齐与层级的状态更新


## 3.1.2（2026-12-01）

### 新增与改进

- 结构化输出：`refs` / `outline` / `tables` / `charts` / `links` / `images` / `transitions` / `builds` 全部支持 `--json`
- `kn stats`：页数、总字数、平均每页字数、单页字数极值
- `kn version`：版本与 descriptor 类型数
- `kn types`：输出 protobuf 类型名并按数量排序
- `kn audit`：增加内容体检（空标题/空正文/缺备注）
- 性能：968 MB 的 deck 上 `refs` / `check` 各约 0.7 秒

### 已知限制

同 3.1.1（表格 Cell 格式、图表标签、3D 等）。


## 3.1.1（2026-12-01）

### 新增能力

- **表格**：按列排序 `table-sort`、行移动 `table-move`、列移动 `table-move-col`、单元格对齐/换行/内边距、表头列与表尾样式
- **文本**：高亮、文字阴影、强调标记（着重号）、下划线/删除线颜色与宽度、语言、书写方向、分页控制（与下段同页/段前分页/孤行控制/断字）、不等宽分栏
- **形状**：描边虚线、图像填充（引用文档内图片）
- **幻灯片**：背景图片
- **图表**：系列填充/描边/透明度 `chart-style`、坐标轴颜色/线宽/透明度 `chart-axis`、批量数据 `chart-data`
- **动画**：构建顺序 `build-order`
- **媒体**：替换影片/音频数据 `media-set`
- **工具**：逐页 PNG 导出 `export-png`、PDF 导出 `export-pdf`、环境自检 `doctor`

### 文档

- `docs/kn-4.0-report.zh-CN.md`：交付报告（能力矩阵、边界、验证）
- `docs/kn-coverage.zh-CN.md`：覆盖率终审（207 面板映射 + 技术边界）
- `log.md`：按对象追加的实现日志

### 已知限制

表格逐格数字格式/条件高亮/公式（Cell 紧凑编码）、图表数据标签/图例字体、3D/实时视频、新建版式、竖排、主题色写入。详见覆盖率审计。


## 3.1.0（2026-12-01）

### 新增：反射内核与任意属性读写

- 编译期嵌入 protobuf descriptor（1074 个 message / 5780 个字段）
- `kn schema`：列出类型、字段、枚举取值
- `kn refs`：统一对象索引（`slide:N/shape:P`、`table:IDENT`、`master:N`）
- `kn props` / `kn get` / `kn set`：任意字段读写，写后自动读回自检
- `kn check`：对象可解码性 + 引用完整性（`--strict` 严格模式）
- `kn dump` / `kn diff`：结构化导出与对象级差异

### 新增：对象语义命令

| 对象 | 命令 |
|---|---|
| 文本 | `text-get` `text-set` `text-style` `para` `columns` `list` `tabs` `dropcap` |
| 形状 | `shape` `shape-props` `path` |
| 图像 | `image` `image-props` `image-mask` |
| 表格 | `table` `table-props` `table-style` |
| 图表 | `chart` `chart-props` `chart-data` |
| 幻灯片 | `slide` `slide-props` |
| 文档 | `doc` `doc-props` |
| 动画/转场 | `build` `transition` |
| 链接/批注 | `link` `link-get` `comment-add` `comment-get` `comment-set` |
| 对象通用 | `object` `object-props` |
| 媒体 | `media` `media-props` |
| 母版/主题 | `layouts` `theme-colors` |

### 修复

- `TSP.Color.model` 缺失导致 Keynote 判定文件损坏：颜色简写现在自动补 `model=rgb`
- 样式复制后未注册进 `StylesheetArchive` 导致 Keynote 崩溃：改为复制+注册（形状/文本/图像），表格样式改为直接改原对象
- `get_path` 对 repeated 字段整列表读取报错
- 引用字段默认值 0 被误当成有效 ident

### 回滚（已验证不可行）

- 竖排文字：单改标志位会让 Keynote 崩溃
- 主题色写入：改色值导致文件打不开

### 测试与文档

- `tests/` 15 个测试文件，覆盖反射、对象、文本、形状、图像、表格、图表、幻灯片、文档、动画、链接、批注、媒体、母版、主题、导出
- `scripts/keynote-open-check.sh`：非阻塞 Keynote 验证（崩溃自动重启重试）
- `docs/kn-coverage.zh-CN.md`：207 个检查器面板 → 能力映射与不可达边界
- `log.md`：按对象追加的实现日志

### 已知限制

图表坐标轴/数据标签/系列样式/3D、表格逐格数字格式、条件高亮、排序、公式、3D 对象、实时视频、新建版式、换主题。详见覆盖率审计的「技术边界」章节。
