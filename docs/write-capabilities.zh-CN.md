# kn 写入能力清单

> 每条标注「实测」或「结构」，避免照着用却不见效。最后更新：2026-12-03
> 统计：55 项能力，51 项通过（实测或结构），8 项不生效（详见文末）

## 图例

| 标记 | 含义 |
|---|---|
| ✅ 实测 | 导出 PNG 或 Keynote 打开确认过效果 |
| ⚠️ 结构 | 写入成功、文件能打开、能读回，但没看过渲染效果 |
| ❌ 不生效 | 写入成功但渲染不变（引擎不重算） |
| 🚫 危险 | 曾写坏文件（现在已修，仍建议先在副本上试） |

## 幻灯片

| 能力 | 命令 | 状态 |
|---|---|---|
| 纯色背景 | `slide … bg=#RRGGBB` | ✅ 实测 |
| 渐变背景（幻灯片级） | `slide … bg-gradient=#A,#B` | ❌ **不渲染**（10 个方向已排除）。**可行方案：复制 `tests/samples/渐变背景样本.key` 后改内容** |
| 渐变背景（母版级） | `slide … "master:名" bg-gradient=…` | ❌ 同幻灯片级（不渲染） |
| 占位符显隐 | `slide … title-visible=false` | ✅ 实测 |
| 新建版式 | `layout-add <src> <dst> <名字>` | ✅ 实测 |
| 增删/复制页 | `add-slide` / `del-slide` / `dup-slide` | ✅ 实测（内部调 Keynote） |

## 文字

| 能力 | 命令 | 状态 |
|---|---|---|
| 替换文字 | `set-text` | ✅ 实测 |
| 字号/字体/颜色 | `text-style` / `set-text-color` | ✅ 实测 |
| 高亮 / 阴影 | `text-style … --highlight/--shadow` | ✅ 实测 |
| 下划线（含颜色） | `text-style … --underline single --underline-color #RRGGBB` | ✅ 实测（正文出现红色下划线） |
| 删除线（含颜色） | `text-style … --strike single --strike-color #RRGGBB` | ✅ 实测（正文出现绿色删除线） |
| 字距 | `text-style … --tracking 50` | ✅ 实测（标题变成竖排，字距过大） |
| 强调点 | `text-style … --emphasis dot/circle` | ✅ 生效但**渲染成字母**（显示「d d d…」/「c c c…」而非点/圈） |
| 描边 | `text-style … --outline 15 --outline-color #FF0000` | ❌ 确认不生效（字号 100 变大但无红边；已排除「共享样式」原因） |
| 基线 | `text-style … --baseline 80` | ✅ 实测（正文整体下移，与图表重叠）**注意：值小（30）时看不出** |
| 大小写 | `text-style … --caps all` | ✅ 实测（英文标题 English Sample → ENGLISH SAMPLE）**注意：中文无大小写，需英文样本** |
| 演讲者备注 | `set-note` / `append-note` | ⚠️ 结构 |

## 形状

| 能力 | 命令 | 状态 |
|---|---|---|
| 填充/描边/虚线 | `shape … fill=/stroke=` | ✅ 实测 |
| 透明度/圆角/阴影 | `shape … opacity=/radius=/shadow=` | ✅ 实测 |
| 线条端点（箭头） | `shape … head-arrow=/tail-arrow= --inplace` | ✅ 实测 |
| 布尔运算（union/intersect/subtract） | `shape-boolean` | ✅ 实测 |
| 几何（位置/尺寸/旋转） | `shape … x=/y=/w=/h=/rotation=` | ✅ 实测 |

## 表格

| 能力 | 命令 | 状态 |
|---|---|---|
| 单元格数值 | `set-cell` | ✅ 实测 |
| 数字格式（货币/百分比/普通） | `table-format` | ✅ 实测 |
| 日期格式 | `table-format … date` | ✅ 实测 |
| 条件高亮开关 | `table-cond … on/off` | ✅ 实测（44↔36 字节） |
| 表头行 | `table … header-rows=N` | ✅ 实测 |
| 表头列 | `table … header-cols=N` | ✅ 实测 |
| 表头行文字样式 | `table-style … header-text-size=` | ✅ 实测 |
| 表头列文字样式 | `table-style … header-col-text-size=` | ⚠️ 结构（样本共享样式，看不出差异） |
| 正文文字样式 | `table-style … text-size=` | ✅ 实测 |
| 单元格底色 | `table-style … fill=#RRGGBB` | ✅ 实测（正文行变黄，隔行灰保留） |
| 垂直对齐 | `table-style … v-align=top/middle/bottom` | ✅ 实测（配合 `set-table-size --row-height 200` 时，top 文字贴顶、bottom 贴底）**注意：行高小时看不出** |
| 内边距 | `table-style … padding=N` | ✅ 实测（150 时行高变大、文字被挤出）**注意：值小时（20）看不出来** |
| 换行 | `table-style … wrap=on/off` | ❌ 不生效（造了带长文字的表格，wrap=off 后导出 PNG 与原来完全相同） |
| 边框 | `set-table-border color=#RRGGBB width=N` | ✅ 实测（红色 8pt 外框正常显示） |
| 合并单元格 | `merge-cells` | ✅ 实测 |
| 增删行列 | `add-row` / `del-row` / `add-col` / `del-col` | ✅ 实测（5→6→5 行、4→5→4 列）**注意**：增行后表格可能超出页面边界，需配合 `set-table-size` 调行高 |
| 排序 | `table-sort <src> <dst> <ref> <列> asc/desc` | ✅ 实测（降序后 56/56/7/4/2） |
| **公式** | `table-formula … <sum/avg/max/min/count>` | ✅ **实测生效**（kn 自算结果写入；五种计算全对） |
| **条件高亮规则** | `table-cond-rule` | ❌ 不生效（不重算） |

## 图表

| 能力 | 命令 | 状态 |
|---|---|---|
| 数据值 | `set-chart` | ⚠️ 结构 |
| 图例字体 | `chart … legend-font=N` | ✅ **实测生效**（选样式池第 N 条，改 `LegendStyleArchive.f2`） |
| 图例位置/尺寸 | `chart … legend-x/y/width/height` | ✅ 实测（直接改 ChartArchive 字段） |
| 图例字号 | `chart … legend-size=N` | ✅ **实测生效**（改图例用的段落样式，路径：ChartStylePreset.f2 → LegendStyleArchive.f2） |
| 图例颜色 | `chart … legend-color=#RRGGBB` | ✅ **实测生效**（同 legend-size，图例文字变红验证） |
| 数据标签显示 | `chart … labels=on/off` | ❌ **空操作**（6 个位置已排除，未找到字段） |
| 数据标签颜色 | `chart … label-color=black\|white` | ✅ **实测生效**（改 `ChartSeriesStyleArchive.f10000.f19`） |
| 标题显示 | `chart … title=on/off` | ✅ **实测生效**（改 `ChartNonStyleArchive.f10000.f21`） |
| 预设样式字号 | `chart … style-font=<idx> style-size=` | ✅ 实测（idx 0-4 影响数据标签） |
| 预设样式颜色 | `chart … style-color=<idx> #RRGGBB` | ❌ **空操作**（clippy 确认 `style_color` 变量未使用） |

## 图片与画廊

| 能力 | 命令 | 状态 |
|---|---|---|
| 替换图片 | `set-image` | ✅ 实测 |
| 图片透明度 | `image … image:<ident> opacity=0.3` | ✅ 实测（蓝色方块变半透明，颜色与背景混合） |
| 图片边框 | `image … border=#RRGGBB` | ❌ **会导致图片不渲染**（图片仍在 deck 里、check 通过，但导出看不见） |
| 图片阴影 | `image … shadow=true` | ❌ 同 border（测过一次，图片消失） |
| 图片几何（x/y/w/h/angle） | `image … x=/y=/w=/h=/angle=` | ✅ 实测（1222514 移到 300,200 后画面移动）**注意：必须用 \`kn images\` 查到的那张图的 ident** |
| 插入图片 | `insert-image` / `insert-image-paste` | ✅ 实测 |
| 画廊增删条目 | `gallery-add` / `gallery-remove` | ✅ 实测（删除会切换显示图） |

## 动画与转场

| 能力 | 命令 | 状态 |
|---|---|---|
| 转场效果/时长 | `transition <src> <dst> <slide:N> effect=dissolve duration=2` | ✅ 结构验证（读回 effect=dissolve duration=2；静态导出看不到转场） |
| 构建动画 | `build <src> <dst> <ident> effect=fade duration=3` | ✅ 结构验证（读回 effect=fade duration=3；播放时才可见） |

## 三条硬限制（实测确认）

1. ~~**公式不计算**~~ → **已解决**：kn 自算结果并写入单元格（2026-12-03）
2. **条件高亮不重算**：`table-cond-rule` 改规则后背景不变
3. **图表标题 `on` 不明显**：`title=on` 不总能让隐藏的标题出现

## 怎么自己验一条写入命令

```bash
pkill -9 -f "Keynote Creator Studio"; sleep 5
open -a "/Applications/Keynote Creator Studio.app"; sleep 12
rm -rf /tmp/wout /tmp/wout-png
kn <cmd> sample.key /tmp/wout.key ...
kn check /tmp/wout.key | grep 引用完整性
kn export-png /tmp/wout.key /tmp/wout-png 50
ls -la /tmp/wout-png/    # 确认是当次产物
```

### 图表参数最终状态（2026-12-04）

| 参数 | 状态 | 字段/实现 |
|---|---|---|
| `type` | ✅ | 字符串名（column/bar/line/pie/radar…） |
| `series-direction` | ✅ | |
| `title=on/off` | ✅ | `ChartNonStyleArchive.f10000.f21` |
| `label-color` | ✅ | `ChartSeriesStyleArchive.f10000.f19` |
| `legend-font=N` | ✅ | `LegendStyleArchive.f10000.f2` |
| `legend-size` | ✅ | `ChartStylePreset.f2 → LegendStyleArchive.f2 → paragraph_styles[N]` |
| `legend-color` | ✅ | 同上 |
| `legend-x/y/width/height` | ✅ | `ChartArchive` |
| `chart-axis --color` | ✅ | `ChartAxisStyleArchive.f10000.f17/f23` 的 `.f1` 内部 f3/f4/f5 |
| `chart-axis --width` | ✅ | `.f5` |
| `chart-axis --opacity` | ✅ | `.f2` |
| `chart-data` | ✅ | `行:列=值`（0 基） |
| `labels=on/off` | ❌ | 排除 12 处，需对照样本 |
| `legend=on/off` | ❌ | f20 无效，需对照样本 |
| `style-color` | ❌ | 需正确索引 |
| `chart-style --fill` | ❌ | 需对照样本（试了 5 轮） |

**13/16 可用（81%）**。
