# 交接记录

> 最后更新：2026-12-04 18:45（新 goal）
> 更新频率：每 20 轮
> 当前 goal：goal-5247a9d3（用户睡觉期间的持续工作）

## 一、当前状态

| 项 | 值 |
|---|---|
| 版本 | 3.3.0 |
| 命令 | 148 条 |
| 测试块 | 65 个块 / 67 个用例全过，0 失败 |
| 工作区 | 干净 |
| 新 goal 进度 | 18/200 轮 |

## 二、这 19 轮的成果

### 2.1 图表参数（最大成果）

从「2/9 可用」提升到「10/13 可用」：

| 参数 | 状态 | 实现 |
|---|---|---|
| `title=on/off` | ✅ | `ChartNonStyleArchive.f10000.f21` |
| `label-color=black/white` | ✅ | `ChartSeriesStyleArchive.f10000.f19` |
| `legend-font=N` | ✅ | `LegendStyleArchive.f10000.f2` |
| `legend-size=N` | ✅ | `ChartStylePreset.f2 → LegendStyleArchive.f2 → paragraph_styles[idx]` |
| `legend-color=#RRGGBB` | ✅ | 同上 |
| `chart-axis --color/--width/--opacity` | ✅ 修复 | `ChartAxisStyleArchive.f10000.f17/f23` |
| `legend-x/y/width/height` | ✅ 原有 | `ChartArchive` |
| `type` / `series-direction` | ✅ 原有 | `ChartArchive` |
| `style-color=#RRGGBB` | ⚠️ | 需配合 `style-font=<idx>` |
| `labels=on/off` | ❌ | 排除 8 个位置未找到 |
| `legend=on/off` | ❌ | f20 无效 |

### 2.2 新增命令（9 个）

| 命令 | 作用 |
|---|---|
| `kn shapes` | 列出所有形状（含位置/尺寸，支持 `--page`） |
| `kn slides` | 列出所有幻灯片（支持 `--page` 单页详情） |
| `kn del-image` | 删除页上的图片 |
| `kn del-chart` | 删除页上的图表 |
| `kn del-table` | 删除页上的表格（自动从 model 找 info） |
| `kn dup-image` / `dup-chart` | 复制图片/图表（`dup-shape` 的别名） |
| `kn replace-text` | 全局文字替换 |
| `images --page N` / `shapes --page N` | 只列指定页的对象 |

### 2.3 逆向分析文档

`docs/keynote-architecture.zh-CN.md`（**350+ 行**），记录：

1. 应用结构（686 MB，42 个 framework）
2. framework 对照表（TSCharts 15MB / TSTables 26MB / TSDrawables 12.5MB）
3. 字段语义（charts / tables / text / shapes）
4. 公式节点类型（24 种 TSCE*FormulaNode）
5. ObjC 类结构（GSSP 属性系统，10380 符号）
6. 形状机制（py pathsource，不是枚举）
7. **工具实测**：strings + nm 够用，Ghidra 深反编译不实用（MCP 超时）

### 2.4 第 41-69 轮新增

| 成果 | 说明 |
|---|---|
| `chart-axis` 修复 | f3/f4/f5 是 RGB（29 字节结构），三参数都生效 |
| `export-png --pages` | 页范围过滤（`pdftoppm -f/-l`） |
| `replace-text --regex` | 正则替换（加了 `regex` crate） |
| `texts --page` | 明确报错（指向 `outline`） |
| `image-info` | 加用法提示 |
| `types` / `stats` / `check` / `diff` / `verify` | 加 `--json` |
| **命令矩阵** | `docs/command-matrix.zh-CN.md`（219 行，105/146 覆盖） |

### 2.5 第 70-79 轮新增

| 成果 | 说明 |
|---|---|
| `comment-add` bug 定位 | 报「字段不存在：super」（set_path 不自动创建中间层），暂缓 |
| `layouts` 正常 | 版式名与 V9 不同（`标题与项目符号` vs `标题项目符号`） |
| `change-layout` 依赖 Keynote | AppleScript 实现，需先打开文件 |
| `group` 正常 | 把 2 个对象打成组 |
| **命令矩阵补依赖小节** | 7 个命令需要 Keynote 打开文件 |

### 2.6 第 80-97 轮新增

| 成果 | 说明 |
|---|---|
| `comment-add` / `link` | **完全可用**（之前「bug」是 ident 选错） |
| `chart-data` | 完全可用（`行:列=值` 语法） |
| `ident 类型速查表` | 命令矩阵新增（避免选错） |
| **Ghidra 12.2 装好** | `brew install ghidra` + openjdk@25（绕开 MCP 超时） |
| 测试 | 从 64 增到 67 |

### 2.7 第 98-109 轮新增

| 成果 | 说明 |
|---|---|
| `chart-style --fill` 定位 | 试了 `ChartStyleArchive.f10000.f2` 和 `ChartSeriesStyleArchive.f10000.f4`，都无效 |
| `chart-data` 完全可用 | 99/88 覆盖验证 |
| `write-capabilities` 补最终状态 | 图表参数 13/16 可用 |
| **Ghidra 12.2** | brew 装好（openjdk@25），导入可用，脚本待调 |

### 2.8 新 goal（按计费时段调度）

**时段**：周一至周五 9:00-12:00、14:00-18:00 高峰（暂停）；其余闲时（继续）。

**本轮验证通过的命令**（18 轮）：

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

**关键发现**：
1. **ident 格式不一致**：样式类用裸 ident，读写类用 `object:` 前缀
2. **表格要 TableModel**（7031029），删除要 TableInfo（7031026，自动转）
3. **验证样式类命令要用明显不同的值**（48 vs 24）

### 2.9 工程改善

1. **磁盘满事件**：测试的 `temp_dir` 从不清理，累积 250GB。已修：
   - 先删同名旧目录
   - 顺手清理超过 1 小时的旧测试目录
2. **`--json` 全覆盖**：`check` / `diff` / `types` / `verify` 都加了 `--json`
3. **错误处理统一**：
   - 读：`读取 X 失败：...` / `X 不是有效的 .key（zip）文件：...`
   - 写：`无法写入 X.tmp（目录不存在/磁盘满/无权限？）：...`
4. **`.tmp` 清理**：`rename` 失败时删除临时文件
5. **命令能力矩阵**：新增 `docs/command-matrix.zh-CN.md`（219 行，105/146 覆盖）
6. **`batch` 验证**：批量处理 2 个文件成功

## 三、待办事项

### 需要用户配合（`WAITING.md`）

1. **图表对照样本**（修 labels / legend 显示）：
   - `图表有标签.key` / `图表无标签.key`
   - `图表图例隶书.key` / `图表图例黑体.key`

### 不需要用户

1. `style-color` 的索引问题
2. `dup-table`（需复制整个子图，成本高）
3. 形状类型（AppleScript 不支持，proto 层改 pathsource 成本高）

## 四、下次接手建议

1. **先读** `docs/keynote-architecture.zh-CN.md`（全部逆向成果）
2. **再读** `docs/write-capabilities.zh-CN.md`（能力清单）
3. **看** `log.md` 最后 100 行
4. **继续方向**：
   - 有对照样本 → 修 labels / legend
   - 没有 → 继续找缺口或补 `dup-table`

## 五、重要文件索引

| 文件 | 内容 |
|---|---|
| `docs/keynote-architecture.zh-CN.md` | **逆向成果总索引**（350+ 行） |
| `docs/write-capabilities.zh-CN.md` | 写能力清单（55 项） |
| `docs/read-capabilities.zh-CN.md` | 读能力清单 |
| `docs/kn-guide.zh-CN.md` | 使用指南（286+ 命令示例） |
| `docs/verification-protocol.zh-CN.md` | 验证规程 |
| `tests/samples/` | 20 个测试样本 |
| `WAITING.md` | 需要用户配合的事项 |
| `log.md` | 全部进展日志（2500+ 行） |
| `docs/final-summary-20261204.zh-CN.md` | **120 轮最终总结**（116 行） |

## 六、NAS 推送状态

- remote `nas`: `ssh://gitcommiter@nas/volume2/gitrepos/Keynote.git`
- 上次探测：**可达**（`git ls-remote` 成功）
- 计划：每 20 轮 push 一次
