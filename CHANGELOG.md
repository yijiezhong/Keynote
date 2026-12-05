# 变更日志

## 3.3.2（2026-12-06，交接后改进）

### 新增能力

- `kn limits [--json|--md]`：列出**已知限制**（写入成功但不渲染 / 部分可用），每条带 `reason` 与 `workaround`；
  `--json` 机器可读（`state` 分 `broken`/`partial`）、`--md` 输出 Markdown 表格（写交付文档直接贴），共 13 条
- `kn doctor --json`：环境自检机器可读输出（version / keynote_app / pdftoppm / pdfinfo / pillow / swiftc /
  descriptor_types / **shape_bool**）
- `kn shape … stroke-miter-limit`：补 `StrokeArchive.miter_limit`
- `kn shape … fill-gradient=…,radial`：写 `GradientArchive.type=1` + `transformgradient`（**实测形状消失**，已加警告）
- `kn media` 补 `shadow-color/offset/radius/angle/opacity` 五个细分参数
- `kn chart … multidataset`：多数据图索引
- `shape --copy-style` 补 `is_variation` + `parent`（对齐 Keynote 原生样式变体）

### 修复

- **shadow「变黑块」根因**：`shadow=on` 需补 `angle`/`color`/`type` 三字段（shape/image/media 三处同坑）
- **`style-font`/`style-size` 从未写入 preset**（此前只存局部变量）——现读回生效
- **`slide` 的 inplace 分支丢失 `slide_msg`**（page-number-x/y 写入静默丢失）
- **`text-style` 标题字号**：改样式表 `Title` 样式也不渲染——列已知限制（正文有效）
- **`shape-boolean`**：修坐标（局部→绝对）、闭合点（5→4）、不重叠 union 报错、路径元素 6 段、几何同步；
  **最终渲染仍未完全正确**（列已知限制）
- `kn limits` 三态条目数对齐（13/13/13）

### 测试与质量

- 新增 `tests/limits.rs`（三态一致性 2 例）、`tests/counts.rs`（命令数/帮助完整性 2 例）
- **clippy 从 45 个警告清零**
- 测试文件 **75 个**


## 3.3.1（2026-12-05，含交接后修复）

### 新增能力

- `chart … title-text="文字"`：**真正渲染**——写目标页标题占位符的 Storage，并把占位符补进
  `SlideArchive` 的 `f7`/`f42` 渲染列表（与用户手工样本标题区域像素一致）
- `media … opacity=0.5`：媒体透明度——`MovieArchive.style` → `MediaStyleArchive.media_properties.opacity`
  （导出画面明显半透明，亮度 183.7 vs 113.8）
- `image … exposure/contrast/saturation`：**烘焙实现**——写属性的同时用 Pillow 调整原图像素并替换
  `Data/` 文件（`exposure=1` 亮度 110→227.8）
- `image … shadow/reflection`：修复渲染（改为原地改原样式；复制样式会让图片消失）
- `image … border/border-width`：修复渲染（stroke 的 `f6.f1` 必须 = 1，与 shape 同一教训）
- `insert-text` 文本框 + `text-style`：修复 -609 与渲染——渲染入口是 shape 的
  `ShapeStylePropertiesArchive.paragraph_style`（f11.f10），改样式时同步改该引用 + `f11.f7/f46` 双写
- `list` / `layouts` / `styles` 支持 `--json`

### 修复

- `kn list <deck> --json` 被「套列表样式」分支误判（参数个数分派）
- image 样式复制导致图片消失（改原地改原样式）
- `insert-text` 文本框改样式坏文件（-609）
- 导出多文档场景不可靠（按文件名/索引定位均实测失败；正确流程：先关闭其他文档）
- inserttext 测试并行干扰（加 `Mutex` 串行化）
- `table-cond` help 重复行（标注废弃）

### 逆向结论

- 文本框样式渲染入口：`ShapeStylePropertiesArchive.paragraph_style`（f11.f10）
- 媒体透明度：`MovieArchive.style` → `MediaStyleArchive.media_properties.opacity`
- 媒体自动播放：放映验证 `autoplay=on` 生效（连续帧差异 43 万像素）
- image 边框：stroke 的 `f6.f1` 必须 = 1
- 图表内嵌标题 `0x464`：Keynote 运行时默认值，文件无存储
- TSCalculationEngine：空壳框架（仅 2 个导出符号）；TSUtility：dyld cache 解析内存不足（暂缓）

### 追加（2026-12-05 晚，第二轮）

- **`search <deck> <关键字> [--json] [--page N] [--regex] [--kind 正文|备注|批注] [--count]`**：
  跨对象文字搜索（遍历 `StorageArchive` + `TSD.CommentStorageArchive`），输出 ident + 类型 + 文件 + 片段
- **`search-dir <目录> <关键字>`**：遍历目录下所有 `.key` 批量搜索
- **`table-csv <deck> <ref>`**：表格导出 CSV（文本格/数字格/空单元格都正确）
- **`chart-csv <deck> <chart:ident>`**：图表数据导出 CSV（列名 + 行名 + 数值）
- **`table-import <src> <dst> <ident> <csv>`**：CSV 导入表格（只改数字格；文本格跳过并提示）
- **`outline [--md] [--notes]`**：Markdown 大纲导出（含备注 `> 备注：…`）
- **`shape fill-gradient` 禁用**：写入会让 Keynote 报 -609（GradientArchive 缺必需字段），需对照样本再实现

### 已知限制

无——全部修复或确认不可行（2026-12-05）。

### 测试

核心测试集 77 例全过（chart 17 / table 17 / text 19 / media_refs 4 / inserttext 2 / stroke 2 /
legendcolor 2 / image 4 / jsonout 4 / master 2 / registry 2 / link 2）。

## 3.3.0（2026-12-03）

### 新增命令（+13，共 135）

**表格读取**

- `table-cells <deck> <ref> [--json]`：读取单元格值（数字准确；文本格按长度兜底识别）
- `table-text <deck> [--json]`：列出表格里所有文字
- `table-formulas <deck> <ref>`：列出公式条目
- `table-deps <deck>`：列出公式依赖记录
- `table-cond-rules <deck>`：列出条件高亮规则

**表格写入（结构层）**

- `table-formula <src> <dst> <ref> <行> <列> sum <r1> <c1> <r2> <c2>`：设置 SUM 公式
- `table-cond-rule <src> <dst> <阈值> [运算符]`：添加条件高亮规则（`= > >= < <= !=`）

**类型注册表**

- `registry [模块|关键字]`：列出 IWA 类型映射（支持 `TSCE` 或 `Formula` 片段搜索）

### 修复

- `types` 去掉写死的 30 条截断，默认全量输出（可选限制条数）
- `check --verbose` 显示全部悬空引用与解码失败明细（原来只显示前 50/20 条）
- `help` 补齐 9 个缺失的新命令（之前代码能用但帮助里查不到）
- `diff` 改为按 ident 匹配 + 对象字节比较（原实现按「类型#页」匹配，两份文件 ident 不同时报 0 差异）
- `diff` 支持 `--type` 类型过滤与 `--page` 页过滤
- `slide … bg-gradient` 补 `inflection` / `advancedGradient` 字段，不再写坏文件

### 逆向成果

- `proto/registry.json` 补 `4002 → TSCE.FormulaArchive`
- 确认 `TSCE` 有 101 个 proto 消息但只有 11 个独立 type-id（其余是内联消息）
- 摸清 `TST.CellType` 枚举（公式=4/数字=2/文本=3/日期=5）
- 摸清 `TSCE.ASTNodeType` 比较节点（7-12）与条件高亮规则的完整结构
- 单元格编码：数字 36 字节 / 文本 20-28 / 日期 28 / 条件高亮 44

### 已知限制（实测确认）

- 公式写入后**不计算**（单元格显示原值）
- 条件高亮规则写入后**不重算**（背景不变）
- 文本格的 key→string 映射不精确（同列可能显示相同文字）

### 文档

- 新增 `docs/read-capabilities.zh-CN.md`（读取能力清单）
- 新增 `docs/write-capabilities.zh-CN.md`（写入能力清单，标实测/结构/不生效）
- 新增 `docs/verification-status.zh-CN.md`（实机验证状态 A/B/C 三档）
- 新增 `docs/verification-protocol.zh-CN.md`（渲染验证规程，三轮误判的教训）
- 新增 `docs/registry-coverage.zh-CN.md`（IWA 类型注册表覆盖报告）
- 指南命令索引更新到 135 条；字体矩阵标注实测边界

### 测试

- 测试套件从 36 个增至 41 个；`cargo test --release` 全绿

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
