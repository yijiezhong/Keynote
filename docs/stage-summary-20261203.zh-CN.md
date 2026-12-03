# 阶段总结：Keynote 逆向与表格能力补齐

日期：2026-12-03
版本：3.3.0（从 3.2.1 起）
命令数：135（从 122 起，+13）
测试套件：43（从 36 起，+7）

## 一、这一阶段做了什么

起点是「表格公式写不进去」这一个卡点，终点是：

1. 逆向出 Keynote 的类型注册表结构，补了 `4002 → TSCE.FormulaArchive`
2. 表格读取能力从「只能看行列数」做到「能读单元格值、表格文字、公式、依赖、条件高亮规则」
3. 新增 13 个命令、修了 7 个 bug、写了 6 份文档

## 二、逆向成果

### 类型注册表

| 发现 | 内容 |
|---|---|
| proto 消息总数 | 1349（含嵌套），registry 632 条 type-id 映射 |
| TSCE 特殊性 | 101 个 proto 消息只有 11 个独立 type-id，其余 90 个是内联消息 |
| 补的映射 | 4002 → TSCE.FormulaArchive |
| 空缺 | 4006 未确认 |

### 单元格编码

| 类型 | 字节 | 头部 | 值位置 |
|---|---|---|---|
| 数字格 | 36 | `05 02` | 12–15（int32） |
| 文本格 | 20/24/28 | `05 03` | 12–15（文本 key） |
| 日期格 | 28 | `05 03` | 12–19（double，2001 纪元秒） |
| 条件高亮格 | 44 | `05 02` | 12–15 + 尾部 8 字节 |

### 枚举

- `TST.CellType`：generic=0 / span=1 / number=2 / text=3 / **formula=4** / date=5 / bool=6 / duration=7 / formulaError=8 / automatic=9
- `TSCE.ASTNodeType` 比较节点：GT=7 / GE=8 / LT=9 / LE=10 / EQ=11 / NE=12

### 条件高亮规则的完整结构

```
ConditionalStyleSetArchive
  ruleCount
  rules.rule[]
    cell_style → TSP.Reference
    predicate
      predicate_type = 5
      formula.ast_node_array.ast_node
        [0] LINKED_CELL_REF_NODE
        [1] NUMBER_NODE（阈值）
        [2] EQUAL_TO_NODE / GREATER_THAN_NODE / ...
```

## 三、新增命令（13 个）

| 命令 | 作用 | 状态 |
|---|---|---|
| `table-cells` | 读单元格值 | ✅ 数字准确，文本可读 |
| `table-text` | 列表格所有文字 | ✅ |
| `table-formulas` | 列公式 | ✅ |
| `table-deps` | 列公式依赖 | ✅ |
| `table-cond-rules` | 列条件高亮规则 | ✅ |
| `table-formula` | 写 SUM 公式 | ⚠️ 结构写入，不计算 |
| `table-cond-rule` | 写条件高亮规则 | ⚠️ 结构写入，不重算 |
| `registry` | 查类型注册表 | ✅ |
| （其余为修复与增强） | | |

## 四、修复的 bug

1. `types` 写死 30 条截断 → 默认全量（这个 bug 导致之前漏看 `ConditionalStyleSetArchive`）
2. `check --verbose` 只显示前 50 条 → 全量
3. `help` 缺 9 个新命令 → 补齐（代码能用但查不到）
4. `diff` 按「类型#页」匹配导致永远报 0 差异 → 改按 ident + 字节比较
5. `diff` 加 `--type` / `--page` 过滤
6. `slide bg-gradient` 缺字段会写坏文件 → 补 `inflection` / `advancedGradient`
7. `table-cells` 单元格边界误判（读出 65403 字节）→ 限制 512 字节

## 五、六份文档

| 文档 | 作用 |
|---|---|
| `read-capabilities.zh-CN.md` | 想读什么，用哪个命令 |
| `write-capabilities.zh-CN.md` | 想改什么，灵不灵 |
| `verification-status.zh-CN.md` | 哪些验证过（A/B/C 三档） |
| `verification-protocol.zh-CN.md` | 怎么可靠验证（三轮误判教训） |
| `registry-coverage.zh-CN.md` | IWA 类型覆盖报告 |
| `stage-summary-20261203.zh-CN.md` | 本文 |

## 六、三轮误判的教训

这一阶段最有价值的收获之一，是发现了自己验证方法的问题：

| 误判项 | 当时结论 | 真相 |
|---|---|---|
| `slide bg-gradient` | 写坏文件 | 缺字段，补上后正常渲染 |
| `table header-cols=1` | 写坏文件 | Keynote 进程残留状态 |
| `chart style-*` | 改了无效 | 改预设有效，导出的是旧图 |

共同点：**都没在干净环境下验证**。

已固化成规程：验证前必须 `pkill -9` + 等 5 秒 + 确认文档数归零。

## 七、剩余缺口

| 缺口 | 需要什么 |
|---|---|
| 公式不计算 | 一份真实公式样本（Cell 编码无法从现有样本反推） |
| 条件高亮不重算 | 同上，或引擎重算触发方式 |
| 文本格 key→string 不精确 | 小样本（单页带文字表格） |
| 4006 的类型 | 未确认，不阻塞功能 |
| 图表文字索引映射 | 需试（已知 idx 0-4 影响数据标签） |

**这些都在 `WAITING.md` 里，等你提供样本后可以继续。**

## 八、验证状态

- `cargo test --release`：46 个测试全部通过
- 版本：3.3.0
- 提交：本节结束时 295 个

## 九、逆向方法的记录

试过的方法与结论：

| 方法 | 结果 |
|---|---|
| Hopper 反汇编 | 需 Apple Events 授权，DSH 里被拒 |
| Ghidra 分析 26MB 二进制 | 超过 330 秒默认超时（可调到 30 分钟，但占满整轮） |
| Frida 动态 hook | 能 attach，ObjC bridge 可用，但 6 个写入/读取 hook 点全部不触发 |
| 静态符号搜索 | 无 `archiveType` 符号、无 Swift 符号 |
| proto 定义比对 | **有效**——通过消息数量 vs type-id 数量推断内联关系 |
| 样本字节比对 | **有效**——单元格编码就是这样摸出来的 |

结论：静态 proto 分析 + 样本比对比动态插桩有效得多。
