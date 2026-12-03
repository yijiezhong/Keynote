# 需要你配合的事项

> 每轮更新；处理完的条目移到「已解决」。
> 最后更新：2026-12-04（第四轮收尾 — 图表 title/label-color 已通）

## 待处理

### 1. 表格公式样本（优先级最高）

**要做什么**（约 30 秒）：

1. 打开 Keynote，新建文档
2. 插一个 2×3 表格：B1 填 `1`、B2 填 `2`、B3 输入 `=SUM(B1:B2)`
3. 保存为 `表格公式样本.key`，放到 `~/PARA/8.Code/Keynote/tests/`

**为什么需要**：

`kn table-formula` 已经把公式写进去了（文件能正常打开、`table-formulas` 能读回、Keynote 重存也不修正），但单元格**不算结果**。

已经试过 7 种 Cell 编码组合都无效：

| 试过的 | 结果 |
|---|---|
| 改尾部格式 key | 无效 |
| Cell 头改 `05 03`（text） | 无效 |
| Cell 头改 `05 04`（formula，CellType 枚举里正确值） | 无效 |
| 改 host_row / host_column | 无效 |
| 让 Keynote 重存对比 | Keynote 不改我的写入 |
| 找 FormulaStoreArchive | 内联，无独立对象 |
| 找 HiddenStateFormulaOwnerArchive | 无关（是隐藏行列用的） |

**有样本后能做的**：逐字节对比「公式格」和我写的格子，缺什么一目了然。


### 3. 幻灯片渐变背景样本（可选，不紧急）

`slide bg-gradient` 现在文件安全（Keynote 能打开），但**渐变不渲染**（背景还是白的）。

**需要**：一份「在 Keynote 里把某页背景设成渐变（比如橙→青）」的 `.key`，另存为 `渐变背景样本.key` 放到 `tests/`。

有了它能对比出 fill 到底要写在哪个层级（现在写的是 `SlideStylePropertiesArchive.fill`，可能被母版的同字段覆盖）。

### 2. Apple Events 授权（可选，能加速逆向）

系统设置 → 隐私与安全性 → 自动化 → 给运行 DSH 的程序勾选 **Hopper Disassembler**。

开了之后静态反汇编秒开；现在只能用 Ghidra（26MB 二进制要分析几分钟，经常超时）。

## 说明（2026-12-03 第二轮收尾）

这一阶段（59 轮）完成了：

- 新增 5 个命令（table-cell / notes / insert-shape / insert-table / insert-chart）
- 55 项写入能力逐条验证（51 通过 / 8 不生效）
- 修复 text-style 对标题无效的问题
- 整理 20 个测试样本到 tests/samples/

## 2026-12-03 第三轮收尾

两个样本都收到了，成果：

| 能力 | 结果 |
|---|---|
| 表格公式 | ✅ **打通**（五种计算：sum/avg/max/min/count，kn 自算结果） |
| 渐变背景 | ⚠️ **有替代方案**（复制 `tests/samples/渐变背景样本.key` 后改内容；无法凭空创建） |

**目前没有待办事项了**——下面三项里，公式样本已完成，Hopper 已确认不可用，只剩渐变样本（已收到）。

如果以后要继续攻「渐变凭空创建」或「图表 4 个参数」，需要新的样本或授权。

## 已解决

### ✅ registry 补了 4002（2026-12-03）

`4002 → TSCE.FormulaArchive`，`kn schema TSCE.FormulaArchive` 可读，写出的文件 Keynote 能正常打开。

### ✅ 找到条件高亮规则对象（2026-12-03）

`TST.ConditionalStyleSetArchive` 一直存在于样本里，之前因为 `kn types` 只输出前 30 条而漏看。已修 `types`（默认全量），并新增 `table-cond-rules` / `table-cond-rule` 两个命令。

### ✅ Frida 可注入（但写路径不触发）

Frida 17.25 能 attach Keynote、ObjC bridge 可用（94934 个类），但 6 个写入/读取 hook 点全部不触发，动态法拿不到 type-id。

## 2026-12-04 新增请求：图表对照样本（如果方便）

要修图表剩下 5 个空操作参数（`labels` / `style-color` / `legend-font` / `legend-size` / `legend-color`），
盲试效率太低（4 轮没定位到字段）。

**两个对照文件就能一次解决**，放 `tests/samples/`：

| 文件 | 做法 |
|---|---|
| `图表有标签.key` | 插入柱状图 → 打开「数据标签」→ 保存 |
| `图表无标签.key` | 同一个图 → 关掉「数据标签」→ 保存 |

有了这两个，`kn diff` 一次就能找到字段。

**如果也想要 legend 相关**，再加两个：
- `图表图例隶书.key`（图例用隶书字体）
- `图表图例黑体.key`（图例用黑体）

**不做也行**——我会继续盲试，只是慢。

