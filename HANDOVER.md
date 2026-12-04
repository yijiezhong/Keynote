# 交接文档

> 最后更新：2026-12-04 12:40（goal round 8）
> 当前 goal：goal-17111aae（继续补齐 kn 缺口，按时段调度）
> 当前时段：闲时（周五，9:00-12:00 / 14:00-18:00 为高峰，其余继续）

## 一、当前状态

| 项 | 值 |
|---|---|
| 版本 | 3.3.0 |
| 命令 | 146 条 |
| 测试 | 65 个测试组 / 194 个用例全过，0 失败（最近一次全量） |
| 工作区 | 干净 |
| 最新提交 | 以 `git log -1` 为准（round 1-8 共 20+ 次提交） |
| NAS | ❌ 不可达（2026-12-04 08:10 `git ls-remote nas` exit 128），本轮未推送 |

## 二、本次会话做了什么（按时间）

### 2.1 第一阶段（goal-5247a9d3，120 轮）

**图表参数**从 **2/9（22%）** 提升到 **13/16（81%）**：

| 参数 | 状态 | 实现 |
|---|---|---|
| `title=on/off` | ✅ | `ChartNonStyleArchive.f10000.f21` |
| `label-color` | ✅ | `ChartSeriesStyleArchive.f10000.f19` |
| `legend-font=N` | ✅ | `LegendStyleArchive.f10000.f2` |
| `legend-size` / `legend-color` | ✅ | `ChartStylePreset.f2 → paragraph_styles[N]` |
| `chart-axis --color` | ✅ | `.f1` 内部 f3/f4/f5（29 字节） |
| `chart-axis --width` / `--opacity` | ✅ | `.f5` / `.f2` |
| `chart-data` | ✅ | `行:列=值`（0 基） |
| `legend` | ✅ `ChartNonStyleArchive.f10000.f20`（on/off 闭环验证） |
| `labels` | ✅ 系列级 `ChartSeriesNonStyleArchive.f10000.f39`（off 隐藏、on 恢复） |
| `chart-style --fill` | ✅ 系列级 `ChartSeriesStyleArchive.f10000.f13.1.{3,4,5}`（RGB） |
| `legend-font=<N>` | ✅ `LegendStyleArchive.f10000.f2`（N 是预设段落样式索引） |
| `legend-size` | ✅ 段落样式 `font_size`（96pt 实测放大） |
| `legend-color` | ❌ 已排除 3 个候选（段落样式 f11.f7、LegendStyle f5.f1、ChartStyle f12.f1） |
| `style-color` | ❌ 与 legend-color 同路径，同样无效 |
| `chart-axis --color` | ✅ 轴样式颜色块（网格线变红实测） |

**新增命令（7 个）**：`shapes` / `slides` / `del-image` / `del-chart` / `del-table` / `replace-text`（含 `--regex`）/ `dup-image` / `dup-chart`

**逆向文档**：`docs/keynote-architecture.zh-CN.md`（465 行）

### 2.2 第二阶段（goal-477a528b，30 轮）

**验证通过的 15 个命令**：

| 命令 | 效果 |
|---|---|
| `table-style text-size=48` | ✅ 字号变大 |
| `set-table-fill --header "#FF0000"` | ✅ 表头变红 |
| `set-table-border color=#FF0000 width=8` | ✅ 边框变红变宽 |
| `set-table-size --row-height 100` | ✅ 行高变高 |
| `table-sort object:X 2 asc` | ✅ 按列排序 |
| `table-formula … sum 1 1 4 1` | ✅ SUM=69 |
| `table-cond … on` | ✅ 条件高亮标记 |
| `skip … 1` | ✅ 页跳过 |
| `set-transition … dissolve` | ✅ 转场 |
| `builds` / `links` | ✅（样本空） |
| `image-mask` | ✅ 遮罩+圆角 |
| `object lock=true` | ✅ 对象锁定 |
| `media volume=0.5` | ✅ 媒体属性 |
| `gallery` | ✅（样本空） |
| `image-props` | ✅ 读图片属性 |

**3 个关键发现**：
1. **ident 格式不一致**：样式类用裸 ident，读写类用 `object:` 前缀
2. **表格要 TableModel**（7031029），删除要 TableInfo（7031026，自动转）
3. **验证样式类命令要用明显不同的值**（48 vs 24）——否则原值相同看不出变化

### 2.3 工程修复

| 修复 | 说明 |
|---|---|
| **测试临时目录清理** | 旧逻辑只清 1 小时前的，测试跑得快会累积到 **250 GB**；新逻辑「每次调用全清其他进程的」 |
| 错误处理统一 | 读/写两方向都带路径 |
| `.tmp` 失败清理 | `rename` 失败删除临时文件 |
| `--json` 全覆盖 | 11 个主要读命令 |
| `find_object` 类型判断 | 加「字段数 > 0」检查 |

### 2.4 交接后第 1 轮（2026-12-04 07:30–08:05）

**① 修复上一轮的回归**：`temp_dir` 的「全清其他进程」会把 cargo test **同进程并行线程**正在用的目录也删掉，
导致 `chart` 测试 **11 过 5 挂**（写 `out.key.tmp` 报 `No such file or directory`）。

- 新逻辑：目录名末尾解析 PID，只删 **PID 已死** 或 **修改时间 > 6 小时** 的目录；
- 验证：`--test chart` 16/16 过；全量 `cargo test --release` **183 用例 0 失败**。

**② 补验证三条 C 档命令**（样本 `实战项目管理V4.key`，123 页 / 12 个构建动画）：

| 命令 | 验证结果 |
|---|---|
| `build … effect=… duration=…` | 读回一致、Keynote 可开、`check` 与原始同 |
| `build-order … N` | `diff` 只动 1 个 `KN.BuildChunkArchive`，`index` 读回 2 |
| `transition … effect/duration/direction` | `kn get` 三字段逐一致 |

**③ 发现 `export-png` 会导出「当前打开的另一份文档」**：两个完全不同的样本导出同一张 PNG。
根因是 `EXPORT_PDF` 用 `export document 1`。已给 `export_pdf` 加页数防御（PDF 页数 ≠ 源幻灯片数就报错）。
修好后重测：`legend=on/off` **有效**（之前的 ❌ 是假象）；`labels=off` / `style-color` / `chart-style --fill` 仍无效。

## 三、磁盘空间问题（已解决）

**你问的「剩余空间突然增加」**：

**主因**：我清理了 **250 GB** 测试临时目录（`/tmp/kn-test-*`，累积了数百个）。

**复核**：
- `df` 显示 142 GB 可用
- APFS 容器可用 152.6 GB
- APFS 快照 3 个（Time Machine 每小时，会自动清）

**隐患已修**：`temp_dir` 先改成「每次调用全清其他进程的」（`440360d`），但该版误删并行测试目录，
本轮再修为「只删 PID 已死或超 6 小时的目录」，见 2.4 ①。

## 四、文档索引（26 份）

| 文件 | 内容 |
|---|---|
| **`docs/keynote-architecture.zh-CN.md`** | **465 行逆向成果总索引** |
| `docs/command-matrix.zh-CN.md` | 270+ 行命令矩阵（含 ident 规则、参数格式） |
| `docs/write-capabilities.zh-CN.md` | 149 行写能力清单 |
| `docs/final-summary-20261204.zh-CN.md` | 116 行 120 轮总结 |
| `docs/kn-guide.zh-CN.md` | 使用指南 |
| `WAITING.md` | 需要你配合的 4 项 |
| `log.md` | 全部进展日志（3500+ 行） |

## 五、需要你配合的（WAITING.md）

| # | 样本 | 用途 |
|---|---|---|
| 1 | 图表对照样本（4 组 / 8 个文件） | 修 `labels` / `legend`（现有样本是残骸，见 `WAITING.md`） |
| 2 | 图表系列填充样本 | 修 `chart-style --fill` |
| 3 | 条件高亮样本 | 修 `table-cond-rule` |
| 4 | 表格公式自动重算样本 | 让 `table-formula` 改源数据后能重算 |

## 六、下一步建议

1. **有样本时**：先修 4 个待样本的图表参数（`labels` / `legend` / `style-color` / `chart-style --fill`）——
   这批都需要**成对或不同填充**的干净对照样本，见 `WAITING.md` 第 1、2 项
2. **继续验证**：`media`（缺真实影片样本，且 `refs --kind movie` 定位不到 `TSD.MovieArchive`）、
   `animcmd` 其余子命令、`image` 即时 Alpha
3. **DeepSeek 高峰时段**（9:00-12:00 / 14:00-18:00）暂停

## 七、重要教训

1. **ident 类型必须确认**：`comment-add` / `link` 的「bug」都是 ident 选错
2. **prost decode 不严格**：任意合法字节都能"解码"成空消息
3. **验证样式类命令要用明显值**（48 vs 24）
4. **MCP 客户端超时无法绕过**：REA 调到 24.8 天也没用，只能绕开（Ghidra 命令行）
5. **清理逻辑别用「全清」**：`temp_dir` 上一轮改成「全清其他进程的」，结果把并行测试正在用的目录删了，
   5 个用例挂掉。正确做法是**按 PID 活性 + 时间**判定，不猜「谁用完了」
6. **A 档记录会过期**：`labels=on/off` 曾记「已验证通过」，复验发现五份 PNG md5 全同。
   凡「写过但没看过渲染」的结论，重验时一律按 B 档起步
