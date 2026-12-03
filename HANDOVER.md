# 交接记录

> 最后更新：2026-12-04 02:40
> 本轮 goal：goal-5247a9d3（用户睡觉期间的持续工作）

## 一、当前状态

| 项 | 值 |
|---|---|
| 版本 | 3.3.0 |
| 命令 | 142 条 |
| 测试 | 51 个全过 |
| 提交 | 540+ |
| 工作区 | 干净 |

## 二、刚完成的工作

### 图表参数（本阶段重点）

- ✅ `title=on/off` 修复（`ChartNonStyleArchive.f10000.f21`）
- ✅ `label-color=black|white` 新增（`ChartSeriesStyleArchive.f10000.f19`）
- ✅ `chart-props` 现在输出标题/标签/图例状态
- ✅ **`legend-font` 实现成功**（改 `LegendStyleArchive.f2` 段落样式索引，支持数字或字体名）
- ⚠️ `legend-size` / `legend-color`：实现为「改样式池第 N 条」（默认 1 = 数据标签的样式）
- ✅ `legend-font=N`：选样式池第 N 条（改 LegendStyleArchive.f2）
- ❌ `labels`（显示/隐藏）：排除 8 个位置，仍未找到
- ❌ `legend=on/off`：加了参数但实测无效（保留待查）
- ⚠️ `style-color=#RRGGBB`：实现但默认索引 0 是空样式，需配合 `style-font=<idx>` 指定索引

### Keynote 逆向（用户要求的重点）

产出了 `docs/keynote-architecture.zh-CN.md`（350+ 行），记录：

1. **应用结构**：686 MB，主二进制 585 KB，42 个 framework
2. **framework 对照表**：TSCharts（图表）/ TSTables（表格）/ TSDrawables（图形）/ TSPersistence（IWA）
3. **字段语义**：charts 的 f19/f21、tables 的 list_type、text 的样式路径
4. **公式节点类型**：24 种 TSCE*FormulaNode
5. **ObjC 类结构**：GSSP 属性系统、10380 个符号
6. **形状机制**：由 pathsource 描述，不是枚举字段
7. **工具实测**：strings/nm 够用，Ghidra 深反编译不实用（MCP 超时）

### 关键教训

1. **strings + nm 比 Ghidra 实用**：秒级出结果，能拿到「有哪些类/属性/方法」
2. **REA 的 Ghidra 分析 15MB 二进制会超时**：即使把 `startup_timeout` 调到 2 小时，
   MCP 客户端仍超时（REA 无法控制客户端超时）
3. **二分法定位字段有效**：`label-color` 就是这么找到的（f18-f25 全改 → 逐半缩小 → f19）

## 三、待办事项

### 需要用户配合（WAITING.md 已记录）

1. **图表对照样本**：
   - `图表有标签.key` / `图表无标签.key` → 修 `labels`
   - `图表图例隶书.key` / `图表图例黑体.key` → 修 `legend-font`

### 不需要用户

1. `legend=on/off` 的字段位置（f20 无效，需继续找）
2. 形状类型（AppleScript 不支持，proto 层改 pathsource 成本高）
3. 日期自定义格式（架构限制，无解）

## 四、下次接手建议

1. **先读** `docs/keynote-architecture.zh-CN.md`（351 行，全部逆向成果）
2. **再读** `docs/write-capabilities.zh-CN.md`（能力清单，标注哪些 ✅ 哪些 ❌）
3. **看** `log.md` 最后 50 行（最近的进展）
4. **继续方向**：
   - 有对照样本 → 修 labels / legend-font
   - 没有 → 做其他能力补齐，或继续逆向其他 framework

## 五、重要文件索引

| 文件 | 内容 |
|---|---|
| `docs/keynote-architecture.zh-CN.md` | **逆向成果总索引**（350+ 行） |
| `docs/write-capabilities.zh-CN.md` | 写能力清单（55 项） |
| `docs/read-capabilities.zh-CN.md` | 读能力清单 |
| `docs/verification-protocol.zh-CN.md` | 验证规程（含极端值原则） |
| `tests/samples/` | 20 个测试样本（含公式/渐变/图表） |
| `WAITING.md` | 需要用户配合的事项 |
| `log.md` | 全部进展日志（2000+ 行） |
