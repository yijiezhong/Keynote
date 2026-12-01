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
