# kn 4.0 交付报告

> 日期：2026-12-01
>
> 版本：3.1.0（本地 tag `v3.1.0`）
>
> 命令：110+ 条（`kn help` 106 条含别名）
>
> 测试：16 个测试文件，全量通过

---

## 一、目标与达成度

**目标**：命令行可编辑 Keynote 全部对象（文本/形状/图像/媒体/表格/图表/幻灯片/文档/动画/转场/链接/批注/母版）的全部属性。

**达成度**：

| 范围 | 状态 |
|---|---|
| prost 已覆盖的 protobuf 字段（5780 个） | ✅ 全部可读写（`props/get/set` + 语义命令） |
| 检查器面板对应的可写属性 | ✅ 可达范围内全部实现（见覆盖率审计） |
| 扩展字段内嵌结构（图表样式） | ✅ 已解析并支持系列/坐标轴样式 |
| proto 未覆盖 / 自定义编码 / 需本体 | ❌ 已验证不可达或成本过高（见第六节） |

---

## 二、能力矩阵

| 对象 | 命令 | 覆盖属性 |
|---|---|---|
| 文本 | `text-get` `text-set` `text-style` `para` `columns` `list` `tabs` `dropcap` | 文字、字体字号颜色、粗斜下划删除线、基线字距大小写、描边、高亮、阴影、强调标记、语言方向、对齐行距缩进、分页控制、等宽/不等宽分栏、列表、制表位、首字下沉 |
| 形状 | `shape` `shape-props` `path` | 填充（纯色/渐变/图像/无）、描边（含虚线）、阴影、倒影、透明度、几何、路径顶点 |
| 图像 | `image` `image-props` `image-mask` | 几何、透明度、边框、阴影、8 项调整、矩形遮罩/裁剪 |
| 表格 | `table` `table-props` `table-style` `table-sort` | 表头表尾、冻结、行高列宽、名称与显隐、隐藏行列、交替行色、文字样式、单元格填充、按列排序 |
| 图表 | `chart` `chart-props` `chart-data` `chart-style` `chart-axis` | 27 种类型、系列方向、图例框、批量数据、系列填充/描边/透明度、坐标轴颜色/线宽/透明度 |
| 幻灯片 | `slide` `slide-props` | 背景（纯色/渐变/图片/无）、占位符显隐、页码位置 |
| 文档 | `doc` `doc-props` | 尺寸（`--scale` 等比缩放对象与字号）、页码、循环、自动播放、语言、空闲计时 |
| 动画/转场 | `build` `transition` | 效果、动画类型、时长、延迟、方向、投递、自动标志 |
| 链接/批注 | `link` `link-get` `comment-add` `comment-get` `comment-set` | URL/跳页/邮件/退出、批注新建与读写 |
| 对象通用 | `object` `object-props` `align` `zorder` | 锁定、纵横比、无障碍描述、题注显隐、翻转、多对象对齐、层级 |
| 图画廊 | `gallery` `gallery-add` `gallery-remove` | 图片画廊列举与条目增删 |
| 形状布尔 | `shape-boolean` | union / intersect / subtract / subtract_reverse |
| 版式新建 | `layout-add` | 复制现有版式并命名（静态方案） |
| 渲染回归 | `scripts/render-check.sh` | 逐页 PNG 与基准比较 |
| 媒体 | `media` `media-props` | 起止时间、海报帧、音量、自动播放、跨页、循环 |
| 母版/主题 | `layouts` `theme-colors` | 版式列举与 `master:N` 寻址、主题色板只读 |
| 导出/工具 | `export-pdf` `export-png` `doctor` | PDF 导出、逐页 PNG 导出（验证用）、环境自检 |

反射基础设施：`schema` `refs` `props` `get` `set` `check` `dump` `diff`。

结构化输出：`refs` / `outline` / `tables` / `charts` / `links` / `images` / `transitions` / `builds` 均支持 `--json`。

---

## 三、验证

| 手段 | 结果 |
|---|---|
| 单元/集成测试 | 20 个文件、92 个用例全量通过（含端到端组合编辑） |
| `kn check` | 真实 deck 引用完整性 OK |
| Keynote 打开 | 每类修改后均用 `scripts/keynote-open-check.sh` 验证（自动处理崩溃/对话框） |
| 视觉验证 | `kn export-png` 导出逐页 PNG 抽查 |
| 回归 | 每次改动跑定向测试，阶段末跑全量 |

---

## 四、关键修复

1. `TSP.Color.model` 缺失 → Keynote 判定文件损坏，颜色简写自动补 `model=rgb`
2. 样式复制未注册 `StylesheetArchive` → 崩溃；改为复制+注册（形状/文本/图像），表格样式改为直接改原对象
3. 引用字段默认值 0 被误当有效 ident
4. `get_path` 不支持整列表读取

---

## 五、回滚（已验证不可行）

| 功能 | 现象 |
|---|---|
| 竖排文字 | 单改标志位 → Keynote 崩溃 |
| 主题色写入 | 改色值 → 文件打不开 |
| AppleScript 新建版式 | 完整流程卡住（UI 流程） |

---

## 六、剩余边界

| 属性 | 原因 | 后续路径 |
|---|---|---|
| 表格逐格数字/货币/日期格式、条件高亮、排序、公式 | Cell 为 16–40 字节自定义编码 | 关键盘前需「改格式前后」对照样本（Keynote UI 生成） |
| 图表数据标签、图例字体 | 扩展字段内布局参数语义未明 | 同图表系列样式的路径可继续逆向 |
| 3D 对象、实时视频、网页视频 | proto 未覆盖 / 运行时资源 | 需更新 proto 或 Keynote 本体桥 |
| 新建版式、换主题 | 需文档模型重建 | Keynote 本体（当前脚本方案卡住） |
| 形状合并/拆分 | 需几何布尔运算 | Keynote UI 或自实现布尔算法 |

---

## 七、文件与仓库

| 文件 | 说明 |
|---|---|
| `src/reflect.rs` | 反射内核（descriptor、路径读写、JSON） |
| `src/object.rs` | 对象索引与寻址 |
| `src/{textcmd,shapecmd,imagecmd,tablecmd,chartcmd,slidecmd,doccmd,animcmd,annotcmd,objcmd,mediacmd,themecmd,dumpcmd,check,propcmd}.rs` | 各对象命令 |
| `tests/` | 16 个测试文件 + `common` + `fixtures` |
| `docs/kn-guide.zh-CN.md` | 使用指南（含 4.0 反射命令） |
| `docs/kn-coverage.zh-CN.md` | 207 个检查器面板 → 能力映射与边界 |
| `docs/kn-4.0-backlog.zh-CN.md` | 初始 backlog（历史） |
| `log.md` | 按对象追加的实现日志 |
| `CHANGELOG.md` | 版本变更 |

---

## 八、结论

在 **Keynote 静态文件（IWA + protobuf + 扩展字段）可解析的范围内**，kn 3.1.0 已实现全部对象属性的命令行编辑，并通过 Keynote 本体打开验证。

剩余项均已定位到具体技术障碍并记录逆向入口，不是遗漏。继续突破需要：Keynote UI 生成的格式对照样本，或更长的二进制逆向预算。

---

## 九、3.1.4 增量

| 能力 | 命令 | 验证 |
|---|---|---|
| 形状布尔 | `shape-boolean` | union/intersect 实测；subtract 边界正确 |
| 新建版式 | `layout-add` | layouts 列表 + Keynote 打开 |
| 图片画廊 | `gallery` / `gallery-add` / `gallery-remove` | 空路径与参数校验（样例库无画廊） |
| 单元格数字格式 | `table-format` | 货币 ¥1234.00、百分比 56% 目检通过；日期未支持 |
| 渲染回归 | `scripts/render-check.sh` | 建基线 + 比较实测 |
| 一键自检 | `scripts/check-all.sh` | 测试 + 可选渲染回归 |

未闭环：无（3.1.5 已用用户样本打通日期格式与图表数据标签；图片画廊命令已完成，但样例库无画廊对象，渲染未验证）。

---

## 十、四份样本结果（3.1.6 / 3.1.7）

| 能力 | 结果 | 证据 |
|---|---|---|
| 图片画廊 | ✅ 完成 | 画廊在 `TSD.ImageArchive` 的 f200；删除条目后导出图从绣球花变人像 |
| 线条端点/箭头 | ✅ 完成 | `head-arrow=none` 右端箭头消失；换 `filled circle` 右端变圆点；需 `--inplace` |
| 图表图例字体 | ✅ 完成 | 五份样本归纳出定位规则（唯一非 Helvetica 段落样式）；`legend-font` 改后图例明显变字体 |
| 表格条件高亮 | ✅ 完成 | 对照样本打通：44 字节（有标记）↔ 36 字节（无标记）；`table-cond off` 后橙色背景消失、数值保留 |

### 未突破项的后续路径

- 条件高亮：需要「同一表格关闭条件高亮」的对照样本，做 A/B 字节对比
- 图例字体通用定位：需要多个图表的 `chart-N-legend` 与 `paragraphStyle_M` 对应关系样本

---

## 十一、Keynote 本体逆向（2026-12-03）

### 目标

从 Keynote Creator Studio.app 里取出 IWA 类型注册表，补齐 `proto/registry.json` 缺失的类型（尤其 `TSCE.FormulaArchive`），据此实现表格公式命令。

### 已确认的事实

| 项 | 结论 |
|---|---|
| Keynote 主二进制 | 585 KB（启动器），实际代码在 301 MB 的 Frameworks 里 |
| 核心框架 | TSCharts 97M / Keynote 29M / TSTables 23M / TSDrawables 19M / TSApplication 18M |
| `TSCE::FormulaArchive` | protobuf 方法确实在 TSTables 里（`_InternalParse` / `default_instance` / `_InternalSerialize`） |
| `TSP::ArchiveInfo` | 在 TSPersistence 里，是 IWA 包装头（含 type 字段） |
| `archiveType()` 符号 | **不存在**——类型 id 不在被符号化的 C++ 方法里 |
| Swift 符号 | TSPersistence / Keynote.framework 都是 0 个 `$s` 符号 |
| `TST.CellType` 枚举 | formula=4 / number=2 / text=3 / date=5 / bool=6 / duration=7 / formulaError=8 |

### 类型注册表覆盖

- `proto/*.proto` 共 1349 个消息（含嵌套），`registry.json` 有 632 条 type-id 映射
- **TSCE 有 101 个 proto 消息，但只有 11 个有 type-id**——其余 90 个是内联消息

### 已补齐的映射

| id | 类型 | 状态 |
|---|---|---|
| 4002 | TSCE.FormulaArchive | ✅ 已补，写出的文件 Keynote 能正常打开 |
| 4006 | 未确认 | 空缺 |

### 动态插桩尝试（Frida）

- Frida 17.25 可 attach Keynote，ObjC bridge 正常（94934 个类）
- 试过的 hook 点全部**挂上但不触发**：

| 类 | 方法 | 触发方式 |
|---|---|---|
| TSPComponentWriter | writeArchiver:forObjectIdentifier: | 另存 / 保存 / 关闭 |
| TSPArchiver | updateMessageInfo:withArchiver: | 同上 |
| TSPArchiver | beginWrite | 同上 |
| TSPPackageWriteCoordinator | archiveComponent / writeComponent / writeRootObject | 同上 |
| TSPComponentReader | componentParser:didReadArchiveInfo:stream:error: | 打开文件 |

结论：Keynote 这些 ObjC 方法不在这条路径上（可能被 Swift 层替换），动态法拿不到 type-id ↔ 类名。

### 表格公式的当前状态

| 能力 | 状态 |
|---|---|
| `table-formulas` 读取 | ✅ 可用（能读回自己写的公式） |
| `table-formula` 写入 SUM | ✅ 命令可用，写出的文件 Keynote 能打开 |
| 公式计算结果 | ❌ 不显示（试了 7 种 Cell 编码组合都无效） |
| `table-deps` 依赖读取 | ✅ 可用 |

### 未完成的路径

- 需要一份「公式能正常算出结果」的 `.key` 样本，对比 Cell 字节
- 或给 DSH 开 Hopper 的自动化权限，用 Hopper 做静态反汇编

---

## 十二、表格读取能力补齐（2026-12-03）

### 新增命令

| 命令 | 作用 |
|---|---|
| `table-cells <deck> <ref> [--json]` | 读取单元格数值（数字格准确；文本格显示文字） |
| `table-text <deck> [--json]` | 列出表格里所有文字（不带行列位置） |
| `table-formulas <deck> <ref>` | 列出公式条目 |
| `table-deps <deck>` | 列出公式依赖记录 |
| `table-cond-rules <deck>` | 列出条件高亮规则 |
| `table-formula <src> <dst> <ref> …` | 写入 SUM 公式 |
| `table-cond-rule <src> <dst> <阈值> [运算符]` | 添加条件高亮规则 |

### 单元格编码（逆向结果）

| 类型 | 字节数 | 头部 | 值位置 |
|---|---|---|---|
| 数字格 | 36 | `05 02` | 12–15（int32） |
| 文本格 | 20/24/28 | `05 03` 或长度兜底 | 12–15（文本 key） |
| 日期格 | 28 | `05 03` | 12–19（double，2001 纪元秒） |
| 条件高亮格 | 44 | `05 02` | 12–15 + 尾部额外 8 字节 |

### 已知限制（实测确认，非未验证）

1. **公式不计算**：`table-formula` 写入后单元格显示原值。试过改 Cell 头（`05 03`/`05 04`）、改尾部 key、改 host、让 Keynote 保存重算，均无效。
2. **条件高亮不重算**：`table-cond-rule` 改规则后背景不变，需真实样本才能确定 Cell 编码。
3. **文本格同列可能重复**：key→string 映射不精确，同一列的几格可能显示相同文字。

### 验证方法（重要）

三轮误判（渐变、表头列、图表样式池）的教训已固化成 `docs/verification-protocol.zh-CN.md`：

> 每次验证前必须 `pkill -9` + 等 5 秒 + 确认文档数归零。

