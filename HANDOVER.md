# 交接记录

> 最后更新：2026-12-04 03:00
> 更新频率：每 20 轮
> 当前 goal：goal-5247a9d3（用户睡觉期间的持续工作）

## 一、当前状态

| 项 | 值 |
|---|---|
| 版本 | 3.3.0 |
| 命令 | 147 条 |
| 测试块 | 56 个全过，0 失败 |
| 工作区 | 干净 |
| 本轮 goal 进度 | 19/120 轮 |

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
| `legend-x/y/width/height` | ✅ 原有 | `ChartArchive` |
| `type` / `series-direction` | ✅ 原有 | `ChartArchive` |
| `style-color=#RRGGBB` | ⚠️ | 需配合 `style-font=<idx>` |
| `labels=on/off` | ❌ | 排除 8 个位置未找到 |
| `legend=on/off` | ❌ | f20 无效 |

### 2.2 新增命令（7 个）

| 命令 | 作用 |
|---|---|
| `kn shapes` | 列出所有形状（含位置/尺寸） |
| `kn slides` | 列出所有幻灯片（页号/对象数/备注/标题） |
| `kn del-image` | 删除页上的图片 |
| `kn del-chart` | 删除页上的图表 |
| `kn del-table` | 删除页上的表格（自动从 model 找 info） |
| `kn dup-image` / `dup-chart` | 复制图片/图表（`dup-shape` 的别名） |
| `images --page N` | 只列指定页的图片 |

### 2.3 逆向分析文档

`docs/keynote-architecture.zh-CN.md`（**350+ 行**），记录：

1. 应用结构（686 MB，42 个 framework）
2. framework 对照表（TSCharts 15MB / TSTables 26MB / TSDrawables 12.5MB）
3. 字段语义（charts / tables / text / shapes）
4. 公式节点类型（24 种 TSCE*FormulaNode）
5. ObjC 类结构（GSSP 属性系统，10380 符号）
6. 形状机制（py pathsource，不是枚举）
7. **工具实测**：strings + nm 够用，Ghidra 深反编译不实用（MCP 超时）

### 2.4 工程改善

**磁盘满事件**：测试的 `temp_dir` 从不清理，累积 250GB。已修：
- 先删同名旧目录
- 顺手清理超过 1 小时的旧测试目录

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
| `log.md` | 全部进展日志（2300+ 行） |

## 六、NAS 推送状态

- remote `nas`: `ssh://gitcommiter@nas/volume2/gitrepos/Keynote.git`
- 上次探测：**可达**（`git ls-remote` 成功）
- 计划：每 20 轮 push 一次
