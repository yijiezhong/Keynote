# 需要你配合的事项

> 每轮更新；处理完的条目打 ✅ 并保留历史。

## 待处理

### 1. 表格公式样本（当前最需要）

逆向两轮后，公式的存储位置还没定位：

- `proto/TSCEArchives.proto` 有 `FormulaArchive` 定义，但 `proto/registry.json` 里**没有它的 type-id**
- 三份现有样本（表格样本1 / 样例 / 条件高亮样本）都只有 `FormulaOwnerDependenciesArchive`，没有公式本体
- Frida 动态 hook 了 IWA 写入路径（`writeArchiver:` / `updateMessageInfo:` / `beginWrite`），另存/保存都没触发这些方法

**需要你做的**（约 30 秒）：

1. 打开 Keynote，新建一个文档
2. 插一个 2×3 表格，B1 填 1、B2 填 2、B3 输入 `=SUM(B1:B2)`
3. 保存为 `表格公式样本.key`，放到 `~/PARA/8.Code/Keynote/tests/`

有了它我能：
- 看到公式对象的真实 type-id（决定 registry 补哪个数）
- 看到 AST 的实际结构（构造公式时照抄）
- 直接实现 `table-formulas`（读取）和 `table-formula`（写入）

### 2. Apple Events 授权（可选）

逆向时 Hopper 需要「自动化」权限，DSH 里被系统拒绝，只能用 Ghidra（较慢）。

如果方便，到 **系统设置 → 隐私与安全性 → 自动化**，给运行 DSH 的程序勾选「Hopper Disassembler」。

勾了之后逆向会快很多（Hopper 秒开，Ghidra 要几分钟）。

## 已解决

### ✅ registry 已补 4002（2026-12-03）

已把 `4002` 映射到 `TSCE.FormulaArchive`，`kn schema TSCE.FormulaArchive` 可读，写出的文件 Keynote 能正常打开。

### 仍未解决：公式不计算

`table-formula` 写入后，目标单元格仍显示原值（没有算出 SUM 结果）。说明只改 Cell 尾部的「格式 key」不够，还需要改值类型 / 计算引擎记录。

**这份样本就是解决它的关键**。
