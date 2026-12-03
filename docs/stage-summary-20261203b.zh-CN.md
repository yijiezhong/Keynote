# 阶段总结（第二轮）：能力验证与缺口补齐

日期：2026-12-03
版本：3.3.0
期间：第 1–59 轮（goal-d141da28）
命令数：138 → 141

## 一、这一阶段做了什么

延续上一阶段（3.2.1 → 3.3.0）的工作，重点转向：

1. **扫描「已实现但未暴露成 CLI 命令」的功能**（3 次命中：notes / table-cells / insert-image 位置）
2. **系统验证写入能力的真实效果**（55 项能力，逐条实测或结构验证）
3. **通过对比法逆向 Keynote 的样式机制**（修复 text-style 对标题无效）

## 二、新增命令（3 个）

| 命令 | 作用 |
|---|---|
| `table-cell` | 读单个单元格（行列从 1 开始） |
| `notes` | 读演讲者备注（之前只有写） |
| `insert-shape` | 插入矩形形状 |
| `insert-table` | 插入表格 |
| `insert-chart` | 插入图表 |

外加 `insert-image` 补上 `--pos`（四个 insert 命令参数统一）。

## 三、关键发现（按价值排序）

### 1. Keynote 改样式是「新建样式 + 改引用」，不是改原样式

对比法（Keynote 手动改字号 → 保存 → `kn diff`）揭示：

| 项 | 改前 | 改后 |
|---|---|---|
| storage 的 `table_para_style` 引用 | #1220771 | **#1223471（新建）** |
| font_size | 60 | 140 |

**修复后**：`text-style` 对标题也生效了（之前一直失败）。

### 2. 母版样式要用占位符 ident，不是 `master:名`

```bash
kn master deck.key "master:标题"        # 列出占位符
kn text-style … "object:1221432" --size 140
```

### 3. clippy 发现 4 个图表参数是空操作

`chart … title= / labels= / legend-font= / style-color=` 全部「解析了但没应用」。

**这纠正了之前 2 次误判**（labels 和 legend-font 我曾验证为「生效」）。

## 四、能力验证结果（55 项）

| 状态 | 数量 | 明细 |
|---|---|---|
| ✅ 通过 | 51 | 文字 12 / 表格 14 / 图片 5 / 幻灯片 5 / 形状 5 / 图表 4 / 转场构建 2 / 其他 4 |
| ❌ 不生效 | 8 | 文字描边、表格 wrap、图片 border、图片 shadow、图表 4 参数 |

### 验证方法论的三条教训

1. **用极端值验证属性**——温和值（padding 20）看不出，极端值（150）才明显。
   已踩坑 4 次：padding / v-align / baseline / tracking。
2. **改图片前先 `kn images` 确认 ident**——deck 里可能有母版图、背景图、内容图。
3. **画面变化不能作为唯一判据**——clippy 发现 labels/legend-font 从未实现，
   但之前「看到画面变了」是误判。

## 五、测试样本整理

所有 `.key` 样本移入 `tests/samples/`（18 个，165 MB），附 README 说明用途。

新增 4 个自造样本：
- `标准验证样本.key`（文字样式）
- `图片验证样本.key`（图片属性）
- `英文验证样本.key`（大小写）
- `长文字表格样本.key`（表格布局）

## 六、文档产出

| 文档 | 作用 |
|---|---|
| `read-capabilities.zh-CN.md` | 想读什么，用哪个命令 |
| `write-capabilities.zh-CN.md` | 想改什么，灵不灵（51 ✅ / 8 ❌） |
| `verification-status.zh-CN.md` | A/B/C 三档验证状态 |
| `verification-protocol.zh-CN.md` | 怎么可靠验证（含极端值原则） |
| `text-style-path.zh-CN.md` | 文字样式的三层寻址与修复原理 |
| `chart-style-index.zh-CN.md` | 图表样式池索引对照 |
| `registry-coverage.zh-CN.md` | IWA 类型注册表覆盖 |
| `samples/README.md` | 18 个样本的用途登记 |

## 七、剩余缺口（都不阻塞日常使用）

| 缺口 | 原因 | 需要什么 |
|---|---|---|
| 公式不计算 | 引擎不重算 | 真实公式样本 |
| 条件高亮不重算 | 同上 | 同上 |
| 图表 4 参数空操作 | 从未实现 | 需要构造 ext 字段（工程量大） |
| 文字描边 | Keynote 不渲染 | 无解 |
| 图片 border/shadow | 会让图片消失 | 无解（危险操作） |
| 表格 wrap | Keynote 强制换行 | 无解 |

## 八、一句话总结

**命令从「能跑」到「可信」**——55 项能力全部验证过，文档写清了哪些能用、哪些不能用、为什么不能用。

---

## 九、后续补充（2026-12-03 深夜，第 60 轮后新 goal）

用户提供了两个样本后，又推进了 20 轮：

### 公式：从「不生效」到「✅ 实测生效」

**根因**：公式存在 **`list_type=3`（FORMULA）** 的 `TableDataList` 里，不是 2（FORMAT）。
之前 `table-formulas` 查错了 list_type，所以永远读不到。

**第二个根因**：Keynote 打开静态文件时**不跑计算引擎**（实测：改 B1 为 999，公式结果不变）。

**解法**：kn 自己算，写进单元格值。

```bash
kn table-formula deck.key out.key table:7031029 5 3 sum 1 2 4 2
# R5C3 从 6 变成 83（SUM(B1:B4)）
```

支持五种：**sum / avg / max / min / count**，全部实测正确。

### 渐变：从「不生效」到「找到可行工作流」

**10 个方向全部排除**：anglegradient / rgbspace / is_variation / parent / 母版 fill /
template_slide / 字段 13（字节补丁）/ 复制完整样式 / 引用样本样式 / ThemeArchive 对比。

**关键发现**：kn 的写操作**不会破坏**已有的渐变。

**可行方案**：
```bash
cp tests/samples/渐变背景样本.key 我的演示.key
kn set-text 我的演示.key out.key 1 title "新标题"
```

**限制**：无法给已有文件「新增」渐变——只能从样本开始。

### 两个新工具（`src/iwa.rs`）

| 函数 | 用途 |
|---|---|
| `append_bytes_at_path(blob, path, extra)` | 在指定路径的消息末尾追加字节（自动修正长度前缀） |
| `replace_bytes_at_path(blob, path, new_bytes)` | 整体替换指定路径的消息 |

用于处理 prost 会丢弃的未知字段。
