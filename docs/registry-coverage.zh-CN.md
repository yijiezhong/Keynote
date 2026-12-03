# IWA 类型注册表覆盖报告

> 基于 `proto/registry.json`（632 条映射）与 `proto/*.proto`（1349 个消息，含嵌套）的对比。

## 一句话结论

注册表覆盖了 Keynote 会**独立存成 IWA 对象**的类型；proto 里另有约 700 个消息是**内联消息**（只作为父消息的字段出现，不占 type-id）。

## 按模块对比

| 模块 | proto 顶层消息 | registry 映射 | 说明 |
|---|---|---|---|
| TST | 132 | 174 | 映射多于消息，说明嵌套消息也被注册 |
| KN | — | 95 | Keynote 专有 |
| TSWP | — | 77 | 文本 |
| TSD | — | 73 | 绘图 |
| TSCH | 39 | 64 | 图表 |
| TSCK | — | 33 | 协作 |
| TSK | — | 30 | 通用 |
| TSA | — | 28 | iWork 通用 |
| **TSCE** | **101** | **11** | **计算引擎：绝大多数是内联消息** |

## TSCE 的 11 个独立对象（4000–4011）

| id | 类型 |
|---|---|
| 4000 | CalculationEngineArchive |
| 4001 | FormulaRewriteCommandArchive |
| 4002 | FormulaArchive（本轮补的，猜测试验通过：文件可正常打开） |
| 4003 | NamedReferenceManagerArchive |
| 4004 | TrackedReferenceStoreArchive |
| 4005 | TrackedReferenceArchive |
| 4007 | RemoteDataStoreArchive |
| 4008 | FormulaOwnerDependenciesArchive |
| 4009 | CellRecordTileArchive |
| 4010 | RangePrecedentsTileArchive |
| 4011 | ReferencesToDirtyArchive |

空缺：4006（未确认）、4012+（未使用）。

## 对实现公式命令的影响

- `FormulaArchive` 是**内联**在 `TST.TableDataList.ListEntry.formula` 里的，不是独立对象
- 所以 `table-formula` 把它内联写进 ListEntry 是对的方向
- 仍缺的是「公式格 Cell 如何引用这条 entry」——需要真实样本对照

## 如何验证某类型是否独立存储

```bash
kn types <deck> | grep <类型名>
```

- 有计数 → 独立对象，必有 type-id
- 无计数但 proto 有定义 → 内联消息

## 附：两个关键枚举（逆向确认）

### TST.CellType（proto/TSTArchives.proto:14）

| 值 | 类型 | 说明 |
|---|---|---|
| 0 | genericCellType | |
| 1 | spanCellType | 合并单元格 |
| 2 | numberCellType | 普通数字格（观察到的 `05 02` 对应这个） |
| 3 | textCellType | |
| 4 | formulaCellType | 公式格 |
| 5 | dateCellType | |
| 6 | boolCellType | |
| 7 | durationCellType | |
| 8 | formulaErrorCellType | 公式错误 |
| 9 | automaticCellType | |

### TSCE.ASTNodeType 的比较节点（proto/TSCEArchives.proto:632）

| 值 | 节点 | 用途 |
|---|---|---|
| 7 | GREATER_THAN_NODE | > |
| 8 | GREATER_THAN_OR_EQUAL_TO_NODE | >= |
| 9 | LESS_THAN_NODE | < |
| 10 | LESS_THAN_OR_EQUAL_TO_NODE | <= |
| 11 | EQUAL_TO_NODE | =（条件高亮样本用的） |
| 12 | NOT_EQUAL_TO_NODE | != |

条件高亮规则的比较运算符就存在这里，不在 `predicate_type` 或 `qualifier` 字段。

### 条件高亮规则的完整结构

```
ConditionalStyleSetArchive
  ruleCount = 1
  rules.rule[0]
    cell_style      → TSP.Reference（命中时套用的样式）
    predicate
      predicate_type = 5
      qualifier1/2 = 0
      formula.ast_node_array.ast_node
        [0] LINKED_CELL_REF_NODE   ← 当前单元格
        [1] NUMBER_NODE = 6.0       ← 阈值
        [2] EQUAL_TO_NODE           ← 比较
```
