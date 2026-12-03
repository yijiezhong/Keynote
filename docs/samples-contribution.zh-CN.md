# 两份样本带来的成果

日期：2026-12-03
样本：表格公式样本、渐变背景样本

## 一、表格公式：从「不生效」到「✅ 打通」

### 两个根因

1. **公式存在 `list_type=3`（FORMULA），不是 2（FORMAT）**
   `table-formulas` / `table-formula` 一直查错了 list_type，所以永远读不到、写不进。

2. **Keynote 打开静态文件时不跑计算引擎**
   实测：在完整公式样本上把 B1 从 2 改成 999，公式结果仍是旧缓存值 8。

### 解法

kn 自己算，把结果写进单元格值：

```bash
kn table-formula deck.key out.key table:7031029 5 3 sum 1 2 4 2
# R5C3 从 6 变成 83（SUM(B1:B4) = 2+6+8+67）
```

支持五种计算，全部实测正确：

| 计算 | 结果（B1:B4 = 2,6,8,67） |
|---|---|
| sum | 83 |
| avg | 21 |
| max | 67 |
| min | 2 |
| count | 4 |

### 限制

- 改源数据后结果不自动更新，需重跑命令
- 五种计算共用 SUM 的 AST（`fn=168`），画面显示正确但 Keynote 里看公式会显示成 SUM

## 二、渐变背景：从「不生效」到「有替代方案」

### 排除的 10 个方向

1. 缺 `anglegradient`
2. 缺 `color.rgbspace`
3. 缺 `super.is_variation`
4. `super.parent` 差异
5. 母版 fill
6. `template_slide` / `transition`
7. 字段 13（prost 丢弃未知字段）
8. 复制完整 SlideStyle
9. 引用样本样式
10. `ThemeArchive` 结构

### 关键发现

**kn 的写操作不会破坏已有的渐变。**

在渐变样本上做 `set-text`、`add-slide`、`insert-*`，渐变都完整保留。

### 可行方案

```bash
cp tests/samples/渐变背景样本.key 我的演示.key
kn set-text 我的演示.key out.key 1 title "新标题"
```

### 限制

无法给已有文件**新增**渐变——只能从样本开始。

**定性**：不是数据问题，是 Keynote 的「文件级渐变状态」，静态构造改不动。

## 三、附带成果

### 两个字节层工具（`src/iwa.rs`）

| 函数 | 用途 |
|---|---|
| `append_bytes_at_path(blob, path, extra)` | 在指定路径的消息末尾追加字节（自动修正所有外层长度前缀） |
| `replace_bytes_at_path(blob, path, new_bytes)` | 整体替换指定路径的消息 |

用于处理 prost 会丢弃的未知字段（如 Keynote 的私有扩展）。

### 一个参数增强

`table-format` 加了 `--date-format`（自定义日期格式）。

### 一个已知限制

日期格（28 字节）不支持 `table-format`——只接受数字格（36 字节）。

## 四、对验证方法论的补充

这两轮验证再次确认了三条原则：

1. **极端值验证**（padding 20 看不出，150 才明显）
2. **对比法**（Keynote 手动改 → diff → 看它改了什么）
3. **框架限制优先于代码 bug**（公式不计算是架构问题，不是 kn 写错了）

第 3 条是这次最大的收获：**先搞清楚「这件事能不能做到」，再决定「怎么做」**。

---

## 五、图表参数的突破（2026-12-04，第二批工作）

### ✅ title=on/off 修复

**引用链**：
```
ChartDrawableArchive
  f10000 = ChartArchive
    f10 = TSP.Reference → ChartNonStyleArchive
      f10000 (ext)
        f21 = 标题可见性（0=隐藏 1=显示）
```

**实测**：`chat … title=on` → 图表顶部出现「标题」；`title=off` → 消失。

**关键坑**：改了两个对象（ChartDrawableArchive + ChartNonStyleArchive），
必须用 `save_docs`（全量写），不能用 `save_rewrite`（只写一个）。

### ✅ label-color=black|white 新增

**字段**：`ChartSeriesStyleArchive.f10000.f19`（0=黑 1=白）

**定位方法**：二分法
1. 把 f18-f25 全改 0 → 标签颜色变了（白→黑）
2. 逐个试 f18/f19/f20/f21
3. **只有 f19 的导出 md5 不同** → 精确定位

**实测**：`label-color=black` → 数据标签从白变黑。

### ❌ labels（显示/隐藏）未找到

已排除 6 个位置：
1. ChartNonStyle.f10000.f21 → 实际是 title
2. ChartNonStyle.f10000.f22-f28 → 无效果
3. ChartSeriesNonStyle.f10001-3 → 无效果
4. ChartStyleArchive.f10000 → 样式表
5. ChartArchive.f7（grid）→ 数据网格
6. ChartArchive.f21-f30 → 无效果

**需要**：有标签 / 无标签的对照样本，diff 一次即可定位。

### 这个阶段的教训

**二分法是定位未知字段的有效方法**：
- 先大范围改（f18-f25）看有没有效果
- 有效果就逐半缩小（f18-f21 → f18/f19/f20/f21）
- 用**导出 PNG 的 md5 差异**作为判断依据（比肉眼看更可靠）

`label-color` 就是这样两步定位的。
