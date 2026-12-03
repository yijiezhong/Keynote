# 阶段总结（第四轮）：图表参数突破

日期：2026-12-04
版本：3.3.0
期间：第三轮收尾后的 20 轮
命令数：141 → 142

## 一、这 20 轮做了什么

围绕「修复图表 4 个空操作参数」（title / labels / legend-font / style-color），
外加「日期格支持」和「扫其他空操作」。

## 二、成果

### ✅ title=on/off 修复（第 1 轮）

**引用链**：
```
ChartDrawableArchive
  f10000 = ChartArchive
    f10 = TSP.Reference → ChartNonStyleArchive
      f10000 (ext)
        f21 = 标题可见性（0=隐藏 1=显示）
```

**实测**：`chart … title=on` → 标题出现；`title=off` → 消失。

**关键坑**：改了两个对象（ChartDrawableArchive + ChartNonStyleArchive），
必须用 `save_docs`（全量写），不能用 `save_rewrite`（只写一个）。

### ✅ label-color=black|white 新增（第 16-17 轮）

**字段**：`ChartSeriesStyleArchive.f10000.f19`（0=黑 1=白）

**定位方法**：二分法
1. 把 f18-f25 全改 0 → 标签颜色变了（白→黑）
2. 逐个试 f18/f19/f20/f21
3. **只有 f19 的导出 md5 不同** → 精确定位

**实测**：`label-color=black` → 数据标签从白变黑。

### ❌ labels（显示/隐藏）未找到（排除 6 个位置）

1. ChartNonStyle.f10000.f21 → 实际是 title
2. ChartNonStyle.f10000.f22-f28 → 无效果
3. ChartSeriesNonStyle.f10001-3 → 无效果
4. ChartStyleArchive.f10000 → 样式表
5. ChartArchive.f7（grid）→ 数据网格
6. ChartArchive.f21-f30 → 无效果

**需要**：有标签 / 无标签的对照样本。

### ⚠️ 日期格支持（部分）

**发现**：日期格是 **24 字节文本格**（不是代码预设的 28 字节）。
已放宽尺寸限制让格式 key 可改。

**但**：自定义 `--date-format` 不生效——日期文本是**缓存值**，Keynote 静态打开不重新格式化。
这和「公式不计算」是同一类架构限制。

### ✅ 全局扫空操作（完成）

`cargo clippy` 扫全项目，只有 5 个「assigned to, but never used」，全在 chartcmd：
`labels` / `style-color` / `legend-font` / `legend-size` / `legend-color`。

**顺手纠正误判**：之前「图例字号/颜色 ✅ 实测」是误判——这两个从未实现。

## 三、方法论的沉淀

### 二分法定位未知字段

1. 先大范围改（如 f18-f25）看有没有效果
2. 有效果就逐半缩小（f18-f21 → f18/f19/f20/f21）
3. 用**导出 PNG 的 md5 差异**作为判断依据（比肉眼看更可靠）

`label-color` 就是这么两步定位的。

### save_rewrite vs save_docs

- `save_rewrite`：只写单个对象
- `save_docs`：全量写

**如果一个命令改了多个 IWA 对象，必须用 save_docs**——否则其他对象的改动会丢失。
这是修 title 时踩的坑。

## 四、最终状态

| 图表参数 | 状态 |
|---|---|
| `type` / `series-direction` | ✅ 原有 |
| `legend-x/y/width/height` | ✅ 原有 |
| `title=on/off` | ✅ 本轮修复 |
| `label-color=black/white` | ✅ 本轮新增 |
| `labels`（显示/隐藏） | ❌ 排除 6 个位置，需对照样本 |
| `style-color` / `legend-font` / `legend-size` / `legend-color` | ❌ 未挖 |

## 五、一句话总结

**从「7 个参数全是空操作」到「2 个可用、1 个待对照样本、4 个未挖」**。

`title` 和 `label-color` 的修复证明了「盲试 + 二分法」这条路可行，
只是效率取决于字段的嵌套深度。
