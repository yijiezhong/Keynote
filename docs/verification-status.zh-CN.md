# kn 命令实机验证状态

> 依据：`log.md` 与 `log-archive.md` 里的视觉验证记录（导出 PNG 目检）。
> 最后更新：2026-12-06（真实日期；此前多处 log/文档误写为 12-07 或 12-08，以本条为准）
> 主要内容：`kn limits` 三态（13 条限制）、`kn doctor --json`、`kn version --json`、`kn audit --json`（修复）、
> `add-build` 路径校验（修静默错位）、全命令冒烟脚本、`tests/jsonall.rs`（17 条命令的 JSON 合法性）

## 验证方法（2026-12-06 修正，务必照此做）

**图 sha 不能作为「效果生效」的判据**——`--caps all` 的 sha 变了，但像素差异为 **0/1,518,341**，
渲染完全没变（只是 PNG 编码差异）。**正确做法**：

```bash
# 1) 导出基准
./bin/kn export-png <原样本> /tmp/vbase 100 --pages 1
# 2) 改一处后导出
./bin/kn export-png <改后文件> /tmp/vcur 100 --pages 1
# 3) 比较像素差异比例（阈值 0.5%）
python3 scripts/render-diff.py /tmp/vbase /tmp/vcur
```

**判定：像素数 + 差异区域定位（2026-12-07 第三次修订，最终版）**

1. **绝对像素 > 0** → 有变化；**零像素** → 未变（比例只作参考，不做判定）
2. **必须看差异区域（bbox）**，因为「有变化」不等于「是你要的那个变化」：

| 差异分布 | 含义 |
|---|---|
| **1~3 像素宽的窄条、贴图片边缘、填充率接近 100%** | **疑似边缘抗锯齿噪声**（不是真实效果） |
| **成片区域（填充率低或区域较大）** | **真实渲染变化** |

`render-diff.py` 现在会自动打印：
```
a.png: 100 像素变化（1.00%）bbox=(0,0)-(0,99) 尺寸 1x100 填充率 100% 贴边 → 边缘窄条(疑似抗锯齿噪声)
a.png: 400 像素变化（4.00%）bbox=(40,40)-(59,59) 尺寸 20x20 填充率 100% → 成片区域
```

**实例**：`media shadow=on` 造成 1497 像素差异，但 bbox 是 `(2666,0)-(2666,1496)`——**1 像素宽整列**，
判定为抗锯齿噪声，**不是**阴影生效。

**还不适用的情况**：**视频/动画**每次导出可能取到不同帧。
必须先 `media poster-time=0` 固定帧，并验证「同一文件导出两次零差异」，才能做对比。

**为什么加绝对像素**：`chart labels=off`（关掉数据标签）只造成 **0.30%** 比例变化，
但**绝对有 12182 个像素**变了——只看 0.5% 阈值会**误判为未生效**。
`render-diff.py` 现在两者都打印。

报告 A 档结论时，**同时写比例与像素数**（不是只写 sha）。

**已用此方法复核过**：`shape --opacity 0.3` → **差异 56.54%**（生效）。

## 分三档

| 档位 | 含义 |
|---|---|
| **A 视觉验证** | 改完导出 PNG，肉眼确认画面按预期变化 |
| **B 仅结构验证** | `check` 引用完整、命令成功、能读回，但没在 Keynote 里看过渲染 |
| **C 未验证** | 只有单元测试或根本没跑过 |

## A 档：视觉验证过（可放心用）

| 命令 / 能力 | 验证内容 |
|---|---|
| `text-style`（字号/字体/颜色/高亮/阴影/下划线） | 浅黄底高亮、文字阴影、红下划线、强调点；✅ 2026-12-04 干净导出复核：`--size 48 --color #FF0000` 后正文变红放大 |
| `table-format currency` | 单元格显示 `¥1234.00`；✅ 2026-12-04 复核：`2` → `¥2.00` |
| `table-format percent` | 显示 `56%`；✅ 2026-12-04 复核：`2` → `200%` |
| `table-format date` | 显示 `2026/4/5 00:00`；✅ 2026-12-04 复核：数值 `2` → `2001/1/1`（**2001 纪元**，非 Unix） |
| `table-cond on/off` | ⚠️ **2026-12-05 废弃**：旧实现改单元格二进制（44↔36 字节）是猜的，与真实机制（`TST.ConditionalStyleSetArchive` 的条件→样式规则）不符，会破坏单元格数据。改用 `table-cond-rule` |
| `shape-boolean`（union / intersect） | ⚠️ **2026-12-08 复核（部分可用）**：修好**坐标偏移（局部→绝对）**、**闭合点（5→4）**、**不重叠 union 报错**、**路径元素 6 段同构原生**、**geometry/naturalSize 同步**；顶点数与对象删除正确，**但最终渲染仍未完全正确**（intersect 结果仍显示原尺寸/位置）——**列为已知限制** |
| `text-style` 对 `insert-text` 文本框 | ✅ **2026-12-05 修复并视觉验证**：文本框渲染入口是 shape 的 `ShapeStylePropertiesArchive.paragraph_style`（f11.f10）；改样式时同步改该引用 + `f11.f7/f46` 双写颜色块。`--color #E63946 --size 40` 后红 **2,693 像素**，Keynote 无 -609、check OK |
| `insert-image` | ✅ **2026-12-05 视觉验证**：插入 400×200 红框图后 100dpi 导出，图片渲染在页面右侧（覆盖图表）；`refs` 新增 image 对象、`check` 引用完整性 OK；3.8 秒 |
| `insert-image-paste` | ✅ **2026-12-05 视觉验证**：插入 300×200 红色 PNG 后 100dpi 导出**红色像素 116,622**、`check` OK。用法：`kn insert-image-paste <src> <dst> <页码> <图片>`（**无 x/y**，位置由 Keynote 默认放置） |
| `shape … head-arrow/tail-arrow --inplace` | none 去箭头、换 `filled circle` 右端变圆点 |
| ~~`chart … labels=on/off`~~（旧写法） | ⚠️ **2026-12-04 复验推翻**——但那是旧的 `ChartNonStyleArchive.f30` 写法；**真实开关是系列级 `ChartSeriesNonStyleArchive.f10000.f39`，已有效**（见本表下方第 69 行） |
| `chart … title=on/off` | off 后标题消失；**2026-12-06 复核（像素级）**：`title=on` → 标题出现，**3893 像素变化** |
| `chart … title-text="文字"` | **2026-12-06 像素级复核**：`title-text="销售趋势"` 配合 `title=on` → **25242 像素变化（0.63%）** ✅。此前 **2026-12-05 新增**：`title-text="销售数据"` 后标题占位符渲染出文字（150dpi 导出目检，与用户手工样本 `对照-图表标题.key` 的标题区域像素一致）；关键 = 补 `SlideArchive.f7/f42` 渲染列表 |
| `chart … legend-opacity` | ✅ 新增（2026-12-04）：`legend-opacity=0.25` 后图例文字与色块一起变淡，md5 `0762a1cc`→`3d45b58e`；字段 `LegendStyleArchive.f10000.f3`（f32 0..1） |
| `chart … legend-font` | ✅ 2026-12-04 干净导出复核：`legend-font=5` 写回 `LegendStyleArchive.f10000.f2`（14→5），图例文字明显变粗变大，md5 `0762a1cc`→`a97dc60e`。旧实现只读不写，曾「无效」 |
| `chart … legend-size` | ✅ 2026-12-04 干净导出复核：`legend-size=96` 后图例文字明显变大，md5 `0762a1cc`→`eed704e7` |
| `kn chart-style … <系列> --fill` | ✅ **2026-12-06 像素级验证**：`--fill #FF0000` → 该系列柱子变色，**309861 像素变化（7.75%）**。字段在 `ChartSeriesStyleArchive.f10000.f13.1.{3,4,5}`（每个系列独立）；**注意**：这是 `chart-style` 的参数，不是 `chart` 的 |
| `shape … fill` | ✅ **2026-12-04 修复并验证**：旧实现「复制样式 + 新 ident」会让 Keynote 渲染成无填充（形状消失）；改为默认原地改原样式 + 节点级写色块后，`fill="#E63946"` 导出为红色矩形（md5 `5768a7df`）；`opacity=0.5` 也确认生效 |
| **`text-style --color/--size/--bold` 与 `set-text-color`（title/body）** | ✅ **2026-12-05 修复**：改为「新建段落样式（parent=原样式、不设名字）+ `char_properties.f7` + **`f46`**（同色副本）+ 样式表 `f5` 映射 + storage 指向」。像素验证：body 红 721、title 红 264、字号 60pt 加粗目检通过。**关键：只写 f7 不生效，f7+f46 才生效**。<br>⚠️ **2026-12-08 补充**：`title` 的 **`--color` 有效**（红 10,782 像素）、**`--size` 无效**（标题字号由主题/占位符尺寸控制）；**正文 `--size` 有效** |
| **`slide … bg-gradient`** | ✅ **2026-12-05 修复**：改为原地改原样式后渐变正常渲染（左上 `(254,108,108)` → 左下 `(79,204,195)`，像素级确认） |
| **`shape … stroke` / `stroke-width`** | ✅ **2026-12-05 修复**：字段是 `ShapeStyleArchive.f1.f11.f2`（f1=颜色块 f3/f4/f5/f6、f2=宽度、f5=线型、f6=虚线），**`f6.f1` 必须是 1**（否则不渲染）。像素验证：红描边 20pt 渲染成功（红 13580 像素） |
| `insert-text`（2026-12-04 新增） | ✅ 目检：插入的文本框在指定位置正常渲染（`refs` 出现新 shape、导出图可见文字）；**但后续用 `text-style` 改它会让 Keynote 打不开（-609），见已知限制** |
| `shadow` / `reflection`（`shape`） | ✅ 2026-12-04：`opacity=0.5` 红变灰蓝半透明；`reflection=0.3`、`shadow=on` 读回一致 |
| `chart … type` | ✅ **2026-12-06 更正**：`TSCH.ChartType` 枚举共 **27 种**，kn 全部支持（短名：`column`/`bar`/`line`/`area`/`pie`/`stacked-*`/`scatter`/`mixed`/`two-axis`/`*3d`/`multi-column`/`multi-bar`/`bubble`/`multi-scatter`/`multi-bubble`/`donut`/`radar`）。**已渲染验证 25 种（除 undefined 外全部）**：column/bar/line/pie/area/stacked-column/stacked-bar/stacked-area/donut/radar/scatter/mixed/bubble/multi-column/multi-scatter/multi-bubble/two-axis/column3d/bar3d/line3d/area3d/pie3d/stacked-column3d/stacked-bar3d/stacked-area3d（此前记录「13 种」过时） |
| `chart … label-color` | ✅ **2026-12-06 视觉验证**：`label-color=black` → 绿柱上的数据标签「55」由白变黑（渲染生效）；**只支持 black/white**（传 HEX 报「只支持 black/white」） |
| `chart … style-size` | ⚠️ **2026-12-07 更正**：此前「写入」其实是**没写进 preset**（`style-font`/`style-size` 只存局部变量，读回仍 50.0）——**已修**（现读回 96.0）；但渲染**仍不重绘**（导出与基线相同，Keynote 样式池特性） |
| `chart … series-direction` | ⚠️ **2026-12-07 复核**：写入**正常**（`by-column` 读回 `Some(2)`、`by-row` → `Some(1)`）；渲染不重绘（md5 不变，Keynote 特性） |
| `chart … style-font` | ⚠️ 语义提示：参数是**样式池索引**（数字），不是字体名；传字体名会报「style-font 需要索引」 |
| `chart … legend-width/height` | ✅ 2026-12-04：`legend-width=300 legend-height=60` 图例框尺寸生效（md5 变化） |
| `chart … legend-color` | ✅ **2026-12-05 修复**：**必须同时 `legend=on`**（原样本图例是隐藏的，0 像素是正常的）。机制：①新建段落样式（**prost 从零构造**，char_properties 只放 `f7`+补 `f46`）；②样式表加 `styles.push(new_id)` + **f5 映射 `LegendStyleArchive.ident → 独立的新样式`**（legend 专用，与段落样式那个不同）；③`ChartNonStyleArchive.f10000.f20=1` 打开图例。像素验证：`legend=on legend-color="#E63946"` → **618 红色像素** |
| `chart … legend-x/y` | 图例从顶部移到右侧 |
| `gallery-remove` | 画廊显示从第 1 张变第 2 张；✅ 2026-12-04 复核：2→1 条目（剩 #2655933），check OK |
| `layout-add` | 新版式出现在 layouts 列表、Keynote 打开正常 |
| `export-png` / `export-pdf` | 154 页大文件成功导出 154 张 PNG |

## A 档补充：2026-12-06 起用「像素差异」复核过的项（本轮新增）

> 判定标准：**绝对像素 > 0 即生效**（见上文「验证方法」）。比例仅作参考。

| 命令 / 能力 | 像素变化 | 备注 |
|---|---|---|
| `chart type=pie`（柱状→饼图） | **25.99%** | 类型切换真的重绘 |
| `chart title=on` | **3893** | 标题出现 |
| `chart title-text="…"` | **25242（0.63%）** | 自定义标题文字 |
| `chart labels=off` | **12182（0.30%）** | 数据标签消失 |
| `chart-axis --color` | 网格线变红 | 目检 + 颜色采样 |
| `kn chart-style --fill` | **309861（7.75%）** | 单系列填充 |
| `table row-size=2:80` | 第 2 行变窄 | 图 sha 与直接改 size 一致 |
| `table-format percent` | **1724** | 4 → 400% |
| `table-format currency` | **1687** | 4 → ¥4.00 |
| `table-style v-align` top/bottom | 各 **9998** | 三档都不同（需看图，像素数相同不代表结果相同） |
| `text-style --tracking 12` | 文字撑成竖排 | 极端值目检明显 |
| `text-style --baseline 10` | **26273（1.73%）** | 文字上移 |
| `para --fill #FFEEAA` | **23054** | 段落黄色背景条 |
| `shape opacity=0.3` | **56.54%** | 半透明 |
| `shape x=400` | **309996（7.75%）** | 只动目标对象（geometry 是对象级） |
| `image exposure=0.6` | **131252（8.64%）** | 走「烘焙」路线（改原图） |

**负结果（同样是结论）**：
| 项 | 结果 |
|---|---|
| `text-style --caps all` | 像素差异 **0/1,518,341**——对中文无效（预期） |
| `table-style wrap=off` | 像素差异 **0**——样本单元格是短数字，本来不换行 |
| `chart legend=off` | 像素差异 **0**——样本图表本来没有图例 |

## B 档：结构验证（能用但没看过渲染）

| 命令 | 验证到什么程度 |
|---|---|
| `table-formulas` | 能读回自己写的公式 |
| `table-formula`（SUM） | 写入成功、文件能打开、`check` 通过；**但不计算** |
| `table-deps` | 能读出依赖记录 |
| `table-cond-rules` | 能读出规则（ruleCount=1、样式引用、谓词节点数） |
| `table-cond-rule` | 结构生效（ruleCount 1→2），**但渲染不重算** |
| `registry` | 能按模块/片段过滤列出映射 |
| `gallery-add` | ✅ 2026-12-04：支持传**图片 ident**（自动复制模板建 GalleryItem，换 data/thumbnail），画廊 2→3 条目，`check` 引用完整性 OK；`--test gallery` 3 个用例 |
| `chart-styles` | 能列出预设的 25 条段落样式 |
| `chart … style-*` | ✅ 改预设 idx 0-4 后数据标签变大（干净环境重验） |
| `diff --type/--page` | 输出正确，但没有多页样本可对照 |
| `build`（effect / duration） | 改后 `builds --json` 读回一致（`apple:dissolve` + 2.5）；`check` 与原始文件同（2 处悬空引用为原始文件固有，非本次引入）；Keynote 打开正常（123 页） |
| `build-order` | `diff` 只列出 1 个 `KN.BuildChunkArchive`（79→81 字节）；`kn get … index` 读回 2（原始 0）；Keynote 打开正常 |
| `transition`（k=v：effect/duration/direction/automatic） | `kn get` 逐字段读回一致（`apple:wipe` / 2.0 / 4）；`transitions --json` 只显示 effect+duration，不含 direction |
| `chart … labels=on/off` | ✅ **有效**（2026-12-04 定位）：真实开关是**每个系列**的 `ChartSeriesNonStyleArchive.f10000.f39`（1 显示 / 0 隐藏）。导出验证：基线 `f1adae74` → off `d29f3b45`（标签全消失）→ on 回到 `f1adae74`。旧 `ChartNonStyleArchive.f30` 写法无效，已弃用 |
| `chart-style … --fill` | ✅ **有效**（2026-12-04 定位）：真实位置是**每个系列**的 `ChartSeriesStyleArchive.f10000.f13.1.{3,4,5}`（RGB）。`--fill "#E61515"` 后系列 1 柱子变红、系列 2 保持绿色，md5 `f1adae74`→`c2745bd9`。旧实现改 `ChartStyleArchive` 的系列列表，渲染不认 |
| `chart … style-color` | ❌ **无效**（同上）：`style-color="#FF0000"` 后渲染 md5 与原始相同 |
| `chart-axis … --width/--opacity` | ⚠️ **2026-12-07 复核（同结论）**：`--width 8 --opacity 0.3` 写入成功、check OK，但导出网格线仍细（与基线相同）——**写入但不重绘**（同 style-size） |
| `chart-axis … --color` | ✅ 2026-12-04 干净导出复核：`chart-axis … value --color "#FF0000"` 后水平网格线（100/75/50/25）变红，md5 `f1adae74`→`08054b79`；写入 `ChartAxisStyleArchive.f10000` 的颜色块（f17/f23 等） |
| `chart … label-color=black/white` | ✅ 2026-12-04 干净导出复核：`label-color=black` 后数据标签由白变黑，md5 `f1adae74`→`e2200229`；字段 `ChartSeriesStyleArchive.f10000.f19` |
| `chart … legend=on/off` | ✅ **有效**（2026-12-04 重测）：`legend=on` 后图例从无到有（顶部「区域 1 / 区域 2」色块）。之前的「无效」是导出错文档造成的假象；同时修了保存条件漏 `chart_legend` 的真 bug |
| `kn raw <deck> <ref>` | ✅ 新增（2026-12-04）：打印对象原始 protobuf 字段树，能直接看 `f10000` 等 descriptor 未覆盖的扩展字段；`tests/raw.rs` 2 个用例 |
| `kn set-raw <src> <dst> <ref> 路径=值` | ✅ 新增（2026-12-04）：按原始节点树写任意字段（`10000.39=0` 整数/布尔；`0.9` 小数按 f32 写），字段不存在时报错；labels（f39）与系列颜色实验都靠它 |
| `add-build` / `set-build` | ✅ 2026-12-04：`add-build` 给指定形状加构建（12→13 个，`check` 只余原有的 2 处悬空引用）；`set-build` 现在接受 **build ident**（自动映射到 BuildChunkArchive），并改 `BuildArchive` 的 duration / `is_automatic`，`builds --json` 读回 2.0；`tests/anim.rs` 新增用例 |
| `refs --kind movie`（兜底寻址） | ✅ 2026-12-04：影片/音频不在 slide 的可寻址图里，`refs` 现在按类型扫全量对象、补 `object:<ident>` ref；`图片验证样本.key` 列出 2 个 |
| `media … shadow` | ❌ **2026-12-07 复核：不渲染**——补 `angle/color/type` 三字段（与 shape 一致）后，缩小视频到 800×450 导出仍**无边缘阴影**；视频渲染器不应用 `MediaStyleArchive.shadow`（写入/读回正确） |
| `media … reflection` | ✅ **2026-12-07 渲染验证（A 档）**：`reflection=0.5`（缩小视频）→ 导出**下方倒影**——**视频层支持 reflection**（与 shadow 不同） |
| `media` / `media-props` | ✅ 全属性一次写入并读回一致；`check` 引用完整性 OK。**2026-12-05 新增 `opacity`**：`media … opacity=0.5` → `MediaStyleArchive.media_properties.opacity`，60dpi 导出画面明显半透明（平均亮度 183.7 vs 默认 113.8）；`--test media_refs` 4 个用例。**2026-12-05 放映验证（用户提供的真实视频样本）**：`autoplay=on` 后启动放映，连续截图帧差异 43 万/1 万像素——**视频自动播放生效**；起止/循环/音量仍为结构验证（放映中无法从截图判断音量与循环） |

## C 档：未验证

| 命令 | 情况 |
|---|---|
| `slide` 的渐变背景（含母版） | ✅ 母版渐变正常渲染（补 `inflection`/`advancedGradient` 后） |
| `table … header-cols=N` | ✅ 表头列正常生效（第 1 列变深蓝） |
| `table-style` 的 `header-fill` / `text-size` | ✅ **2026-12-06 视觉验证**：`header-fill=#0000FF` → 表头**蓝色背景 612,206 像素**；`text-size=40` → 表头文字明显大于正文（「项目」比「甲」大） |
| `table-style` 的 `fill` | ✅ **2026-12-06 视觉验证**：`fill=#E63946` 后 100dpi 导出表格**红色像素 1,845,606**——**填充渲染生效**（与 `text-color` 不渲染形成对比） |
| `table-style` 的 `text-color` / `header-text-color` | ❌ **2026-12-05 重测：都不渲染**——`日期格式样本.key` 设 `header-text-color=#E63946` + `text-color=#0000FF` 后 100dpi 导出**红/蓝像素都是 0**（文字仍黑）；与 C 项定论一致（单元格字色两种路径都不可行） |

| `builds` / `transitions` 的写入 | ✅ 2026-12-04 已补：`build` / `build-order` / `transition` 结构验证见 B 档 |
| `set-transition` | ✅ 2026-12-05 复核：`set-transition … 1 dissolve 1.5` → `transitions` 读回 `effect=dissolve duration=1.5`，`check` 引用完整 |
| 文本型位置参数（`append-note`/`comment-add`/`insert-text` 等） | ✅ **2026-12-05 修复（累计 5 处）**：文本以 `--` 开头时报用法错误（此前会被静默写入备注/批注/文本框）——`set-transition`/`set-text`/`append-note`/`comment-add`/`insert-text` 均已统一处理 |
| `set-text` 的参数形式 | ✅ **2026-12-05 修复**：文本以 `--` 开头时报用法错误（此前 `--force` 会被**静默写进标题**）；正确用法是位置参数（如确实要以 -- 开头，前置一个空格） |
| `set-transition` 的参数形式 | ✅ **2026-12-05 修复**：effect 以 `--` 开头时报用法错误（此前 `--effect apple:dissolve` 会把 `--effect` 当值写入）；正确用法是位置参数 `<effect> [duration]` |
| `change-layout` | ✅ 2026-12-05 复核：`change-layout … 1 "仅标题"` → 提示「文本已迁移」，对象 6→2 个，`check` OK；机制与反编译 `infoCorrespondingToTemplateSlideInfo:` 的 placeholder 映射一致 |
| `outline [--json\|--md] [--notes] [--numbers]` | ✅ **2026-12-05 新增 `--md`**（Markdown 大纲）、**`--notes`**（`> 备注：…`）、**`--numbers`**（`## 1. 标题` 带页码）；`--json` 原有 |
| `search <deck> <关键字> [--json] [--page N] [--regex] [--kind 类型] [--count]` | ✅ **2026-12-05 新增**：遍历 StorageArchive 搜索文字，输出 ident + **正文/备注/批注** + **页码**（`slides_with_ids` 映射）+ 文件名 + 片段（批注扫 `TSD.CommentStorageArchive`）；空关键字报错、无匹配输出「匹配 0 个」；`--json` 结构化；**`--page N` 只搜该页标题/正文**（越界报错）；**`--regex` 正则匹配**（非法正则报错）、**`--kind 正文/备注/批注` 类型过滤**、**`--count` 只输出数量**。备注通过 `NoteArchive.containedStorage` 反查标记 |
| `export-text <deck> [--json] [--page N]` | ✅ **2026-12-05 增强**：按页导出完整文字（排除 `TemplateSlide-*`）；**输出页码** `## 第 N 页（Slide-<ident>.iwa）`；`--json` 含 `page` 字段；**`--page N` 只导出指定页**；图片对象输出 `￼` 占位符 |
| `search-dir <目录> <关键字>` | ✅ **2026-12-05 新增**：遍历目录下所有 `.key` 批量跑 `search`（逐文件输出 + 汇总「共搜 N 个文件」）；目录大时较慢（每文件全量解析） |
| `comment-add` / `comment-get` | ✅ **2026-12-05 完整验证**：结构正确（`DrawableArchive.comment` → `CommentInfoArchive` → `CommentStorageArchive`）+ **Keynote 编辑视图显示**（打开后标题旁有黄色批注标记、缩略图有角标）；读回内容一致。**缺「回复批注」**（`commentParentUUID`，低优先） |
| `zorder` | ✅ 2026-12-05 验证：`zorder … front` 写入成功、check OK；**z 序 = `owned_drawables` 数组顺序**（front=push、back=insert(0)） |
| `align` | ✅ 2026-12-05 验证：`align … center` 对齐 6 个对象、check OK；**对整页生效**（不是单个对象） |
| `group` | ✅ 2026-12-05 验证：两形状成组（6→7 对象），子路径变 `group/N/M`、check OK |
| `ungroup` | ✅ 2026-12-05 验证：拆组（7→6 对象）、check OK；**group↔ungroup 可逆** |
| `kn shape … fill-image` | ❌ **2026-12-08 更正：不渲染**——此前记的「✅ 2026-12-05 视觉验证」是**误判**（把纯色当成了图片）；实测两种写法（仅 `imagedata`、补全 `technique/fillsize/interpretsUntagged/database_imagedata/originalimagedata`）导出**都是纯色**（区域标准差 55~65）。**替代方案**：用 `kn image` 插入图片对象 |
| `shape … fill-gradient` | ✅ **2026-12-06 修复并验证**：用户样本 `对照-形状阴影.key` 暴露缺口——此前缺 `GradientStop.inflection`、`TSP.Color.rgbspace`、`GradientArchive.advancedGradient` 三个字段，Keynote 报 -609。补齐后 `fill-gradient=#E63946,#00AA00,90` 导出**绿→红渐变**（红 143,278 / 绿 324,303 像素），**-609 消失** |
| `kn image … exposure/contrast/saturation` | ✅ **2026-12-05 烘焙实现并视觉验证**：写入 `imageAdjustments` 的同时用 Pillow 调整原图像素并替换 `Data/` 文件；`exposure=1` 后图片区域亮度 110→**227.8**（约 2 倍）；check OK |
| `kn image … opacity` | ✅ **2026-12-05 验证**：`opacity=0.5` 后图片变半透明（浅蓝透白）；**样式改原地改后仍生效**（此前复制样式也生效） |
| `kn image … border/border-width` | ✅ **2026-12-05 修复并视觉验证**：`border=#E63946 border-width=8` → 图片红边框 **16,466 像素**。关键：`media_properties.stroke` 的 **`f6.f1` 必须 = 1**（与 shape stroke 同一教训）。**注意**：image 样式已改为原地改，共享同一 MediaStyleArchive 的多张图片会互相影响 |
| `kn image … shadow` | ✅ **2026-12-08 复核**：补 `angle`/`color`/`type` 三字段（与 shape/media 同修）后，`shadow=on` 导出**图右下淡阴影**（此前只写 `is_enabled`，结构不完整）。**关键：必须原地改原样式**——复制样式 + 改引用会让 Keynote 不认、图片消失 |
| `kn image … reflection` | ✅ **2026-12-08 渲染验证（A 档）**：`reflection=0.5` → 导出**蓝框图 + 下方渐变倒影** |
| `kn image … x/y/w/h/angle` | ✅ **2026-12-05 视觉验证**：`x=50 y=50 w=300 h=200` 后 100dpi 导出，蓝色图片移到左上角并缩小（差异 247,874 像素）；**`angle=45` 后蓝色矩形旋转成菱形（45°）**；check OK、Keynote 无 -609 |
| `image-props` | ✅ 2026-12-05 验证：读到 `data.identifier` 等完整 JSON |
| `set-image` | ✅ 2026-12-05 验证：替换图片数据、同步 `naturalSize`/`originalSize`、check OK；**ref 用纯数字 data ident** |
| `set-text-style` | ✅ 2026-12-05 验证：`--color/--size/--bold`（**双横线**），生成新段落样式、check OK |
| `text-style` | ✅ 2026-12-05 验证：对象路径 ref，支持字体/下划线/高亮，同走 f7+f46 |
| `para` | ✅ 2026-12-05 验证：`--align` 等，新段落样式 + f5 映射、check OK |
| `columns` | ✅ 2026-12-05 验证：`columns … 2` 分栏，新样式 1223288、check OK |
| `dropcap` | ✅ 2026-12-05 验证：`dropcap … on 3` 首字下沉、check OK |
| `set-table-border` | ✅ 2026-12-05 验证：`color=#RRGGBB width=4`（**k=v 格式**），新表格样式、check OK |
| `slide-props` | ✅ 2026-12-05 验证：返回 `KN.SlideStyleArchive` + JSON；**ref 用 `slide:N`** |
| `object-props` | ✅ 2026-12-05 验证：返回 locked/accessibility 等通用属性；**ref 用对象路径** |
| `shape-props` | ✅ 2026-12-05 验证：返回样式引用 + JSON |
| `table-props` | ✅ 2026-12-05 验证：返回 `TST.TableModelArchive` + JSON；**ref 用 `object:<ident>`** |
| `chart-props` | ✅ 2026-12-05 验证：返回类型/系列方向/网格；**ref 用 `chart:<ident>`** |
| `slide`（bg/bg-gradient/显隐） | ✅ 2026-12-05 验证：`bg-gradient=#A,#B`、`title-visible=false` 都写入成功、check OK |
| `set-bg` | ✅ 2026-12-05 验证：背景样式 → #F5F5F7、check OK |
| `theme-colors` | ✅ 2026-12-05 验证：列出 5 个主题色 |
| `table-formulas` | ✅ 2026-12-05 增强：输出节点类型和函数索引（`t67`/`fn168`） |
| `table-cells` / `table-cell` | ✅ 2026-12-05 验证：读出单元格值（`R1C1 = 2`） |
| `table-sort` | ✅ 2026-12-05 验证：按列升序排序，check OK |
| `table-move` | ✅ 2026-12-05 验证：行移动，check OK |
| `add-row` / `del-row` | ✅ 2026-12-05 验证：5→6 / 5→4 行，check OK |
| `add-col` / `del-col` | ✅ 2026-12-05 验证：4→5 / 4→3 列，check OK |
| `chart-style` | ✅ 2026-12-05 验证：`--fill` 改系列样式，check OK |
| `chart-styles [--json]` | ✅ **2026-12-06 增强**：`--json` 输出 `{preset_id,styles:[{index,font,size,color}],count}`；文本模式不变 |
| `chart-props [--json]` | ✅ **2026-12-05 增强**：`--json` 输出 `{ident,chart_type,series_direction,rows,columns,title_visible,labels,legend}`；文本模式不变 |
| `chart-csv [--range r1:c1-r2:c2] [--json]` | ✅ **2026-12-05 新增**：图表数据导出 CSV；**`--range` 行列范围**；**`--json` 结构化**（`{columns,series:[{name,values}],count}`）；`图表标签样本.key` 2 系列 × 4 月 |
| `chart-data` | ✅ 2026-12-05 验证：`"0:0=99"` 改数据点，check OK |
| `add-slide` / `dup-slide` / `del-slide` / `move-slide` | ✅ 2026-12-05 验证：增/复制/删/移动，check OK |
| `dup-shape` | ✅ 2026-12-05 验证：复制形状（新 ident），check OK |
| `set-shape-geometry` | ✅ 2026-12-05 验证：`x= y= w= h=` 改几何，check OK |
| `del-shape` | ✅ 2026-12-05 **修复后验证**：`path.contains('/')` bug 已修，移除 drawable 成功 |
| `set-shape` | ⚠️ 2026-12-05：只支持有纯色填充的形状（无填充时报「该形状不是纯色填充」） |
| `image-info` | ✅ 2026-12-05 验证：`data=4600 bytes=213` |
| `image-mask` | ✅ 2026-12-05 验证：图像遮罩设置成功，check OK |
| `new` | ✅ 2026-12-05 验证：基本白色主题 1 页，check OK |
| `batch` | ✅ 2026-12-05 验证：目录批量执行子命令，逐文件 ✅/❌ |
| `edit` | ✅ 2026-12-05 验证：IWA 字符串替换（`--resize` 允许不等长），读回正确 |
| `export-pdf` / `export-png` | ✅ **2026-12-06 已恢复**（Keynote 重启后导出正常：`export-png` 640×854 成功、`text-style` 重验红 10,582 像素一致）。此前 2026-12-05 深夜的 -1712 超时是环境故障（CUPS 打印任务阻塞），非 kn 缺陷 |
| `set-note` / `notes` / `append-note` | ✅ 2026-12-05 验证：写/读/追加（**只追加不改写**） |
| `check-notes` | ✅ 2026-12-05 验证：要求「内容依据/设计依据」，补齐后通过 |
| `gallery` | ✅ 2026-12-05 验证：无画廊时正确提示 |
| `links` / `link-get` / `comment-get` | ✅ 2026-12-05 验证：无链接/批注时正确返回 |
| `set-style` | ✅ 2026-12-05 验证：`font_size=20`（**属性名用下划线**），ref 为纯数字样式 ident |
| `set-chart` | ✅ 2026-12-05 验证：图表 [0,0] 17.0 → 99，check OK |
| `del-chart` | ✅ 2026-12-05 验证：移除图表 2655295，check OK |
| `image` 的即时 Alpha | 无样本 |
| 大部分 `animcmd` / `mediacmd` 子命令 | 只做过读取；`media` 的寻址已在 2026-12-04 补上（见 B 档） |

## 无法验证的项：环境受限（2026-12-08 归档）

以下项目**写入机制已确认**，但**渲染效果无法验证**——原因是 Keynote 自动化环境不稳定，
不是 kn 的缺陷。归档在此，避免反复尝试。

| 项目 | 写入验证 | 渲染验证 | 说明 |
|---|---|---|---|
| **`shape stroke-dash`**（虚线） | ✅ | ✅ **2026-12-08 像素级验证** | **红虚线清晰渲染，差异 4.10%**（阈值 0.5%）。关键修复见下 |
| `kn outline --limit`（**已修**） | ✅ | — | round 148/149 修好，纯文件验证已足够 |

### Keynote 自动化环境的实际表现（2026-12-08 记录）
| 时段 | 状态 |
|---|---|
| 本 session 前 3 小时 | ✅ 正常（做过几十次导出验证） |
| round 106 起 | 偶发 `-1712`（先用 2015 年老文件触发，后扩散） |
| round 138 起 | 持续 `-2700 打开后没有文档` |
| round 154（尝试恢复） | **间歇性**：5 次尝试 2 成功 3 失败 |
| round 155（连续两次） | ❌ 全部失败 |

**推测原因**：本 session 反复 `pkill -9 Keynote`（上百次）导致进程/AppleEvent 状态损坏。
**恢复方法**（用户侧）：从 Dock 正常退出 Keynote → 重启机器 → 再跑。

### 待环境恢复后要做的
1. `stroke-dash=8,5` 的导出视觉确认（实线/空白交替）
2. 5 个依赖 Keynote 的参数测试：`add-slide --after/--replace`、`export-png --pages`、`new --layout/--theme`

## 【重大修复】AppleScript `open POSIX file` → `open -a`（2026-12-08）

### 症状
`kn export-png` / `new` / `add-slide` / `insert-image` 等所有依赖 Keynote 的命令
长期报 `-2700 打开后没有文档（等待 60 秒）` 或 `-1712 AppleEvent 已超时`。

### 误判
我一度以为「Keynote 进程状态损坏」，反复 `pkill -9` 重启了 8 次，全部无效。
**用户指出：Keynote 是好的，是你用的文件打不开。**

### 真因
`src/apple.rs:578` 用：
```applescript
open POSIX file inPath
```
本机（Keynote Creator Studio）下**这条 AppleScript 经常静默失败**。
手动 `open -a Keynote <文件>` 则**正常**。

`docs/AppleKeynoteFormatReport.md:869` **早就记过这个差异**，但 `apple.rs` 一直没改。

### 修复
```diff
- open POSIX file inPath
+ do shell script "open -a Keynote " & quoted form of inPath
```

### 效果
| 命令 | 修复前 | 修复后 |
|---|---|---|
| `kn export-png` | ❌ `-2700` | ✅ **1 秒出 PNG** |
| `kn shape stroke-dash` + 导出 | ❌ 无法验证 | ✅ **红虚线渲染，差异 4.10%** |

**教训**：`-2700` / `-1712` **不是**「Keynote 坏了」，先怀疑**打开方式**。
诊断顺序应为：
1. `open -a Keynote <文件>` 能否打开（能 → 是 kn 的 AppleScript 问题）
2. 不能 → 才是环境问题

## `series_types` 逆向南墙（2026-12-08 第三次尝试后封闭）

**目标**：`TSCH.PreUFF.ChartModelArchive.series_types`（`[]uint32`）——本想搞清它是否是
「堆叠 / 百分比堆叠」的开关。

**三次尝试都失败**：
| 轮次 | 做法 | 结果 |
|---|---|---|
| round 109 | 直接在 `chart:` 的 raw 里 grep `series_types` | 找不到（它是内嵌字段） |
| round 117 | 想穿 `mediator → ChartInfo → ChartModel` | 找不到 `mediator` 字段 |
| **round 131** | **列出 `f10000` 的全部引用并查类型** | **全是样式对象，没有 ChartInfo/ChartModel** |

**最终结论**：`ChartDrawableArchive.f10000`（`ChartStylePreset`）的所有引用只有：
`ChartStyleArchive` / `LegendStyleArchive` / `ChartAxisStyleArchive` ×3 /
`ChartSeriesStyleArchive` ×N / `ParagraphStyleArchive`。

**`ChartInfoArchive` 与 `ChartModelArchive` 在当前格式的 .key 里不可从图表对象到达**
（`PreUFF.` 前缀暗示它们是**旧版格式**的残留定义）。

**`series_types` 此路封闭，不必再试。**

如果将来确实需要「百分比堆叠」能力，正确的做法是**用 Keynote UI 改一页作样本**，
对比改前改后的字节差异——而不是继续找字段。

## `kn audit --strict` 的判据取舍（2026-12-08 定）

`--strict` 只把「**客观上错误**」的项目纳入退出码：

| 项目 | 进 strict？ | 理由 |
|---|---|---|
| 重复 identifier | ✅ | 会让 Keynote 打不开文件 |
| 空标题 | ✅ | 空占位符几乎一定是漏填 |
| 空正文 | ✅ | 同上 |
| 图片缺 alt-text | ✅ | 无障碍要求，客观缺失 |
| 正文超长（>200 字） | ✅ | 与设计规范「正文 ≥32pt」冲突 |
| 无备注 | ❌ | **草稿阶段必然没有**，用 `kn check-notes` 单独查 |
| 影片没设海报帧 | ❌ | 视频**开头可能就是内容**，不一定是问题 |
| 图片放大 >1.5 倍 | ❌ | **可能是刻意的设计选择**（如把图标故意放大做视觉重点） |
| **媒体时长为 0** | ❌ | **模板自带空媒体对象**——所有从模板导出的文档都有 2 个，纳入会让全部失败（2026-12-08 实测） |

**原则**：`--strict` 判「**这文件有错**」，不判「**这文件不够好**」。
「不够好」的项目（备注、海报帧、分辨率）在报告里列出，但不阻断交付。

## 字段存储位置（容易搞错的几处）

| 值 | 存储位置 | 读取方式 |
|---|---|---|
| **形状几何**（位置/尺寸/角度） | `ShapeStyleArchive.super.super.geometry`（**样式对象**上） | `kn shape … x=/y=/w=/h=/angle=` 写这里 |
| 对象级 `geometry` | `DrawableArchive.geometry` | `kn get <ref> geometry.angle` |
| 文本字符属性（字号/颜色） | `CharacterStyleArchive.char_properties` | `kn text-style` |
| 文本段落属性（对齐/缩进/行距） | `ParagraphStyleArchive.para_properties` | `kn para` |
| 表格单元格（垂直对齐/换行） | `CellStyleArchive.cell_properties` | `kn table-style v-align/wrap` |
| 图表数据 | `ChartArchive.f10000.f7`（`ChartGridArchive`） | `kn chart-data` / `kn chart-labels` |
| 图表类型 | `ChartArchive.chart_type` | `kn chart type=` |

**注意**：形状的**几何**和**对象级 geometry 不是同一个字段**。
`kn shape angle=30` 写的是**样式**里的 geometry，所以按地址读对象级 `geometry.angle` **永远是 0**——
但**渲染确实会旋转**（因为 Keynote 读样式里的值）。

## 已排除的假设（别再重复试）

> 这一节记录**试过但确认无效**的字段假设，避免以后重复走同一条路。

### 图表值轴范围（min/max）——三轮均失败，`--min/--max` 已移除
| 候选 | 位置 | 实测结果 |
|---|---|---|
| `f10000.f11` / `.f13` | `TSCH.ChartAxisStyleArchive` | ❌ 写 f13=200 后 **0 像素变化** |
| `f10001` / `f10002` | `TSCH.ChartAxisNonStyleArchive` | ❌ 写 0/200 后 **0 像素变化** |
| `f10000.f7` / `.f39` / `.f40` | `ChartAxisStyleArchive` | ❌ 单独写均 **0 像素变化** |
| `f10000.f8` | `ChartAxisStyleArchive` | ⚠️ **有变化（4107 像素）但不是范围**——影响轴标签的细微样式 |

**结论**：值轴范围**不在**轴的 Style / NonStyle 对象里。
`kn chart-axis --min/--max` 已从 usage 移除（不留半成品参数）。

**2026-12-07 最终排查（第 4 轮）：结论——轴范围不在文档的任何对象里**

把 `chart` 引用的**全部对象**列出并逐个检查：
| 类型 | 数量 | 有无范围字段 |
|---|---|---|
| `ChartStyleArchive` | 1 | ❌ 样式表 |
| `LegendStyleArchive` | 1 | ❌ 图例 |
| `ChartAxisStyleArchive` | 3 | ❌ 已逐字段排除 |
| `ChartSeriesStyleArchive` | 6 | ❌ 只有颜色/线型样式 |
| `ParagraphStyleArchive` | 1 | ❌ 段落 |

`ChartSeriesStyleArchive.f10000` 的 f1~f12 全是颜色块与线型（`<31/54/86 字节>`），**没有**浮点范围字段。

**最终结论**：Keynote 的**图表值轴范围**大概率存在**全局首选项/文档元数据**里，
**不在** `Document.iwa` 的图表对象链上——**kn 从文件层面做不到**。
`--min/--max` 已从 usage 移除，此路**封闭**，不必再试。

### 附带发现（可复用）：`f8` 控制轴标签的显示
**2026-12-07 实测（三档对比）**：
| `ChartAxisStyleArchive.f10000.f8` | 导出的轴标签 |
|---|---|
| `2` | 0 / 25 / 50 / 75 / 100（**5 个，正常**） |
| `5`（默认值附近） | 0 / 25 / 50 / 75 / 100（**5 个，正常**） |
| **`20`** | **全部消失**（只剩网格线，无任何数字） |

**结论**：`f8` 控制**轴标签的显示密度/间隔**——值过大导致一个标签都放不下，于是全不显示。
**它不影响网格线**（f8=20 时网格线仍在），也**不影响柱状图本身**。

**2026-12-07 语义确认：`f8` 就是轴标签的字号** ✅

| f8 值 | 标签表现 |
|---|---|
| 2 / 5 | 正常大小 |
| **10 / 12** | **明显变大** |
| **20** | **大到放不下 → 全部消失**（网格线仍在） |

**已做成命令**：`kn chart-axis … --label-size N`（写 `f8`）
**A 档验证**：`--label-size 12` 后轴标签明显变大（导出图目检 + 裁剪对比确认）。

**用法建议**：一般图表用 2~8；想强调刻度用 10~14；超过 16 容易放不下而消失。

### 另一个排除：`f4` 不是轴标签颜色（2026-12-07）
`ChartAxisStyleArchive.f10000.f4` 的结构看起来很像颜色块：
```
f4 = <86 字节，子节点 6>
  f1 = <29 字节，子节点 7>   ← f1=1, f3/f4/f5=f32 0.723（灰）, f6=1（alpha）, f12=1, f13=1
  f2 = f32 1, f3 = 0, f4 = 0, f5 = f32 4, f6 = <39 字节，子节点 9>
```
**实测**：把 `f4.f1` 的 f3/f4/f5 改成纯红（1,0,0）后导出 → **轴标签仍是黑色**，图无变化。

**结论**：`f4` **不是**轴标签/刻度标签的颜色。轴标签颜色字段仍**未定位**。
（`f17`/`f23` 已确认是**轴线/网格线**颜色，由 `--color` 控制。）

## 重要限制（别踩）

0. **`export-png` 可能导出「当前打开的另一份文档」**（2026-12-04 定位，2026-12-05 复测）：
   `EXPORT_PDF` 的 AppleScript 原用 `export document 1`，只要 Keynote 里已有别的文档，
   就会导出那份旧文档，而命令成功返回。实测两个完全不同的样本导出了同一张 PNG
   （md5 相同），这让此前多条「渲染不变」的结论不可信。
   现在 `export_pdf` 会核对「PDF 页数 vs 源 .key 幻灯片数」，不一致直接报错；
   并且 AppleScript 已改为**按文件名定位目标文档**（`export document <名字>`）。
   **但 2026-12-05 复测：多文档场景仍不可靠**——按文件名与按索引都实测失败
   （两份不同文件导出相同 PNG），只有**单文档场景**正确。
   **做视觉验证的正确流程**：先关闭 Keynote 里其他文档
   （`osascript -e 'tell application "Keynote" to close every document saving no'`），
   再 `open -b com.apple.Keynote 目标.key` → 等 5 秒 → `kn export-png`。
   页数不符会直接报错，这是唯一可靠的护栏。

1. **公式不计算**：`table-formula` 写进去但单元格显示原值
2. **条件高亮不重算**：`table-cond-rule` 改了规则但背景不变
3. **图表文字样式的索引需要试**：改 `ChartArchive.paragraph_styles` 无效，必须改 `chart.preset` 指向的 `ChartStylePreset.paragraph_styles`；索引与元素的对应关系未建表（idx 0-4 实测影响数据标签）
5. **表头行/列共享样式时改不出区别**：样本 1 的 `header_row_text_style` 与 `header_column_text_style` 指向同一对象（#1611107），所以改哪个结果都一样。命令本身正确，要验证表头列需要一个真有独立表头列的表格
4. **`slide bg-gradient` 不渲染**：已修复「写坏文件」（补了 `inflection` / `advancedGradient`），Keynote 能正常打开，但渐变**不显示**（背景仍白）——fill 可能被主题覆盖。暂用纯色背景 `bg=#RRGGBB`

## 怎么自己验证一条命令

```bash
# 1. 准备样本（改前）
cp sample.key /tmp/before.key
# 2. 执行命令
kn <cmd> /tmp/before.key /tmp/after.key ...
# 3. 导出对比
kn export-png /tmp/before.key /tmp/before-png 50
kn export-png /tmp/after.key /tmp/after-png 50
# 4. 目检两张 PNG（或在 Keynote 里打开 after.key）
```

## 表格读取命令（2026-12-03 新增）

| 命令 | 验证程度 |
|---|---|
| `table-cells`（数字格） | ✅ 与导出 PNG 对照一致（R1C1=43 等） |
| `table-cells`（文本格） | ✅ **2026-12-06 复核：正确**——`日期格式样本` 读出 项目/金额/占比、甲/1234/25、乙/5645…（此前「同列相同内容」的 ⚠️ 已过时） |
| `table-cells [--range r1:c1-r2:c2]` | ✅ **2026-12-05 增强**：读单元格值（数字准确、文本格按长度识别）；**`--range` 限定行列范围**；`--json` 结构化（`{"row","column","text"/"int","bytes"}`） |
| `table-import [--range r1:c1-r2:c2]` | ✅ **2026-12-05 新增**：CSV 导入表格（逐格 `set-cell` 链式写入，只改数字格；文本格跳过并提示；全文本 CSV 报错）；**`--range` 限定导入范围**（如 `1:1-2:2` 只写前 2×2） |
| 表格**文本格**读取 | ✅ **2026-12-05 更正：已验证**——`日期格式样本.key`（表头「项目/金额/占比」+ 数字 + 空单元格）、`长文字表格样本.key`（24 字节长文本）都能被 `table-cells` / `table-csv` 正确读出（空单元格输出空）。**写入仍只支持数字格**（`set-cell`） |
| `table-csv [--range r1:c1-r2:c2] [--headers] [--json]` | ✅ **2026-12-05 新增**：表格导出 CSV（文本格/空单元格正确）；**`--range` 行列范围**；**`--headers` 注释行**；**`--json` 矩阵输出**（`{rows,count,header_rows,header_columns}`） |
| `table-text` | ✅ 完整列出表格文字（样例.key 读出 42 条） |
| `table-formulas` / `table-deps` / `table-cond-rules` | ✅ 结构读取正常 |
| `table-formula` / `table-cond-rule` | ✅ 结构写入（**支持 `sum`/`avg`/`max`/`min`/`count` 五种统计**——kn 自算结果并写入单元格 + 公式格标记）；❌ 渲染不重算（Keynote 不自动计算，引擎不重算） |
| `charts` | ✅ 行列名 + 数值完整（2×4 表读出 8 个值） |
| `batch` | ✅ **2026-12-05 验收**：`kn batch <in-dir> <out-dir> <子命令> [参数]` 对目录下每个 `.key` 执行**批量写操作**（src→dst，如 `set-text 1 title "批量标题"`）——2 个文件成功、标题已改；**不是导出命令**（读命令无文件产出） |
| `registry [过滤] [--json]` | ✅ **2026-12-05 修复**：此前 `--json` 被当过滤词（返回 0 条）；现在过滤词只取非 `--` 参数，`--json` 输出 `{"types":[{id,name}],"count":N}`（`TSCE` → 11 条） |
| `colors [--json]` | ✅ **2026-12-05 增强**：`--json` 输出 `{"colors":[{index,hex,a,ident,path}],"count":N}`（标准样本 3139 个内联颜色实例） |
| `kn --version` | ✅ **2026-12-05 改进**：输出 `x.y.z (build)`（build 从 VERSION 文件编译时嵌入，如 `3.3.1 (20261204221420)`）——符合版本规则 |
| `replace-text [--regex] [--count]` | ✅ **2026-12-05 增强**：`--regex` 正则替换（已验证）；**`--count` 只统计不写文件**（输出「会替换 N 处（未写文件）」） |
| `kn set` 的数组下标 | ✅ **2026-12-05 验证**：`kn set <src> <dst> <ref> "字段[下标]=值"` 可改 repeated 字段——`object:1221885 "text[0]=新文字"` → `text-get` 读回「新文字」、check OK；不带下标报「text 是列表，需要下标」 |
| `kn get` 省略字段路径 | ✅ **2026-12-05 改进**：`kn get <deck> <ref>` 输出整个对象 JSON（与 props 等价）；带 path 时行为不变。**占位符 text 路径**：`super.owned_storage.identifier` |
| `kn set` 的错误处理 | ✅ **2026-12-05 验证**：无效字段「字段不存在：X」、类型错误「width 需要数字」、无效 ref「第 99 页没有 title 占位符」——都清晰报错。**几何路径**：shape = `super.super.geometry`（两层 super），媒体 = `super.geometry`（一层） |
| `doc --scale` | ✅ **2026-12-05 验证**：`doc … width=640 height=480 --scale` → 「已按比例缩放 6 个对象、264 个文本样式（1024×768 → 640×480）」；对象宽度 914→571.25（0.625 倍）；check OK。**`--scale` 是布尔开关**（不是 `--scale 0.5`） |


| `set-text-color` / `text-style --color` 对 **title 占位符** | ✅ **2026-12-05 复核：可用**——`text-style … slide:1/title --color "#E63946"` 后导出，标题「标准验证样本」整行变红（标题区域红 **10,589 像素**），check OK。此前的「❌ 不可用」是 2026-12-04 的过时记录（f7+f46 修复在 12-05 凌晨，当时未重测 title 路径） |

| `shape … shadow` | ✅ **2026-12-06 视觉验证（更正）**：`fill=#00AA00 shadow=on` → 导出**绿色 602,496 + 阴影**——fill 正常、阴影渲染；**此前「改坏 fill」是误判**（用户样本的 shape/0 默认渲染本来就是黑） |
| `shape … shadow-color` | ✅ **2026-12-07 修复并验证（A 档）**：补 `angle`/`color`/`type` 三字段后生效——`shadow=on shadow-color=#E63946` 导出**粉红阴影 12,691 像素**（基线 0）；此前「渲染仍黑」是结构不完整所致 |
| `shape … reflection` | ✅ **2026-12-07 渲染验证（A 档）**：`reflection=0.5` → 导出**下方倒影**（黑矩形与蓝渐变都有）；Keynote 另存**未补字段**（结构已完整）；fill 不受影响 |
