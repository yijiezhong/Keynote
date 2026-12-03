# 交接文档

> 最后更新：2026-12-04 07:05
> 当前 goal：goal-477a528b（按 DeepSeek 计费时段调度）
> 当前时段：闲时（周五 07:05，距 9:00 高峰还有约 2 小时）

## 一、当前状态

| 项 | 值 |
|---|---|
| 版本 | 3.3.0 |
| 命令 | 146 条 |
| 测试 | 65 个块 / 67 个用例全过，0 失败 |
| 工作区 | 干净 |
| 最新提交 | `440360d` |
| NAS | 已同步（第 20 轮 push） |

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
| `labels` / `legend` / `style-color` / `chart-style --fill` | ❌ | 需对照样本 |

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

## 三、磁盘空间问题（已解决）

**你问的「剩余空间突然增加」**：

**主因**：我清理了 **250 GB** 测试临时目录（`/tmp/kn-test-*`，累积了数百个）。

**复核**：
- `df` 显示 142 GB 可用
- APFS 容器可用 152.6 GB
- APFS 快照 3 个（Time Machine 每小时，会自动清）

**隐患已修**：`temp_dir` 改成「每次调用全清其他进程的」（提交 `440360d`）。

## 四、文档索引（24 份）

| 文件 | 内容 |
|---|---|
| **`docs/keynote-architecture.zh-CN.md`** | **465 行逆向成果总索引** |
| `docs/command-matrix.zh-CN.md` | 270+ 行命令矩阵（含 ident 规则、参数格式） |
| `docs/write-capabilities.zh-CN.md` | 149 行写能力清单 |
| `docs/final-summary-20261204.zh-CN.md` | 116 行 120 轮总结 |
| `docs/kn-guide.zh-CN.md` | 使用指南 |
| `WAITING.md` | 需要你配合的 3 项 |
| `log.md` | 全部进展日志（2600+ 行） |

## 五、需要你配合的（WAITING.md）

| # | 样本 | 用途 |
|---|---|---|
| 1 | 图表对照样本（4 个） | 修 `labels` / `legend` |
| 2 | 图表系列填充样本 | 修 `chart-style --fill` |
| 3 | 条件高亮样本 | 修 `table-cond-rule` |

## 六、下一步建议

1. **有样本时**：先修 4 个待样本的图表参数
2. **继续验证**：还有几十个命令没测（`link` / `comment` / `chart-*` 系列）
3. **DeepSeek 高峰时段**（9:00-12:00 / 14:00-18:00）暂停

## 七、重要教训

1. **ident 类型必须确认**：`comment-add` / `link` 的「bug」都是 ident 选错
2. **prost decode 不严格**：任意合法字节都能"解码"成空消息
3. **验证样式类命令要用明显值**（48 vs 24）
4. **MCP 客户端超时无法绕过**：REA 调到 24.8 天也没用，只能绕开（Ghidra 命令行）
