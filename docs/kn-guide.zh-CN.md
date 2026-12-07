# kn 使用与操作指南

> 适用：macOS 26 / Keynote 15.4（v14_5 schema，兼容 M6.5–M15.4）
>
> 状态：Rust 3.3.2，171 条命令（4.0 反射内核）
>
> 原则：普通命令只读源文件、写新文件；需要 Keynote 文档模型的命令会短暂调用 Keynote

`kn` 是 Keynote `.key` 的读写工具。大部分操作直接处理 IWA / Snappy / protobuf 数据；
`new`、`add-slide`、`change-layout`、`insert-image`、`insert-image-paste`、
`del-slide`、`dup-slide` 以及表格底色/合并等操作会调用 Keynote 本体。

---

## 一、安装与运行

```bash
cd 你的项目目录
./bin/kn help
./bin/kn outline 文件.key
```

`./bin/kn` 是薄入口：`target/release/kn` 不存在时，会先执行 `cargo build --release`。

手动构建：

```bash
cargo build --release
./bin/kn verify 文件.key
```

依赖：

- Rust 1.80+（edition 2021）
- `protoc`（生成 Keynote protobuf 类型）
- macOS Keynote（仅 Keynote 路径命令需要）

不依赖外部运行时 schema 包。

### 退出码

| 码 | 含义 |
|---|---|
| 0 | 成功 |
| 1 | 内部错误 / 结构不支持 / 写入校验失败 |
| 2 | 用法错误、文件缺失、页码越界、参数非法 |

---

## 二、5 分钟上手

```bash
# 看结构、文字、页面
./bin/kn outline 文件.key
./bin/kn texts   文件.key
./bin/kn verify  文件.key

# 改标题、正文
./bin/kn set-text 输入.key 输出.key 3 title "新标题"
./bin/kn set-text 输入.key 输出.key 3 body  "新正文"

# 改字色 / 字号
./bin/kn set-text-color 输入.key 输出.key 3 title "#FF00FF"
./bin/kn set-text-style 输入.key 输出.key 3 title --size 48 --bold

# 改表格数字
./bin/kn tables 文件.key
./bin/kn set-cell 输入.key 输出.key 7031011 2 2 777

# 交付前体检
./bin/kn audit 输出.key
```

页码、表格行列均从 1 开始；形状路径与 `merge-cells` 从 0 开始，详见各节。

---

## 三、命令总览

| 域 | 数量 | 命令 |
|---|---:|---|
| 查看与分析 | 20 | `list` `verify` `text` `texts` `search` `search-dir` `export-text` `types` `outline` `tables` `charts` `images` `links` `builds` `builds-list` `transitions` `styles` `colors` `audit` `check-notes` |
| 文字 / 备注 | 6 | `set-text` `set-text-color` `set-text-style` `note` `set-note` `edit` |
| 颜色 / 形状 | 9 | `set-bg` `set-shape` `set-color` `set-style` `set-shape-geometry` `group` `ungroup` `del-shape` `dup-shape` |
| 表格 | 9 | `set-cell` `add-row` `del-row` `add-col` `del-col` `set-table-border` `set-table-fill` `set-table-size` `merge-cells` |
| 图表 / 图片 / 链接 / 动画 | 9 | `set-chart` `set-image` `image-info` `insert-image` `insert-image-paste` `set-link` `add-build` `set-build` `set-transition` |
| 页面结构 | 5 | `add-slide` `change-layout` `del-slide` `dup-slide` `skip` |
| 批量 | 1 | `batch` |
| 从零创建 | 1 | `new` |

补充说明：

- `info` 是 `verify` 的别名；`skip-many` 是 `skip` 的表达式入口；
  `note` 是 `append-note` 的别名；`builds-list` 是 `builds` 的别名。
- 写命令几乎都是 `<src> <dst>`，不会覆盖源文件。
- 使用 ident 的命令，先用对应查看命令查 ident，不要猜。

---

## 四、查看与分析

> **JSON 输出**：多数读命令支持 `--json`（`list` / `outline` / `stats` / `refs` / `verify` / `check` / `builds` / `transitions` / `images` / `charts` / `links` / `tables` / `notes` / `layouts` / `styles`），
> `dump` 本身就是结构化输出。适合脚本处理。

```bash
./bin/kn list     文件.key
./bin/kn verify   文件.key
./bin/kn text     文件.key [关键字]
./bin/kn texts    文件.key [关键字]
./bin/kn types    文件.key
./bin/kn outline  文件.key
./bin/kn tables   文件.key
./bin/kn charts   文件.key
./bin/kn images   文件.key
./bin/kn links    文件.key
./bin/kn builds   文件.key
./bin/kn builds-list 文件.key
./bin/kn transitions 文件.key
./bin/kn styles   文件.key [关键字]
./bin/kn colors   文件.key
./bin/kn audit    文件.key
./bin/kn check-notes 文件.key [--require 文本]
```

说明：

- `text` 是字节层字符串搜索；`texts` 按 `TSWP.StorageArchive` 列真实文字。
- `colors` 列出内联 RGB 颜色实例，序号可直接给 `set-color`。
- `check-notes` 默认检查备注中是否含「内容依据」「设计依据」，也可用
  `--require` 指定一个必需文本。
- `audit` 做结构、identifier 重复、页面与备注的轻量体检。

---

## 五、文字与备注

```bash
# 整段重设标题/正文
./bin/kn set-text 输入.key 输出.key 3 title "新标题"
./bin/kn set-text 输入.key 输出.key 3 body  "新正文"

# 字号、粗体、斜体、颜色；可只作用于某个子串
./bin/kn set-text-style 输入.key 输出.key 3 title --size 48 --bold
./bin/kn set-text-style 输入.key 输出.key 3 title --italic --color "#C82505"
./bin/kn set-text-style 输入.key 输出.key 3 title --substr "关键词" --color "#FF0000"

# 页级精确改字色（整段）
./bin/kn set-text-color 输入.key 输出.key 3 title "#FF00FF"
./bin/kn set-text-color 输入.key 输出.key 3 body  "#00A000"

# 备注：追加 / 整段替换
./bin/kn note     输入.key 输出.key 3 "追加的备注"
./bin/kn set-note 输入.key 输出.key 3 "新的整段备注"

# 字节级替换：iwa 名写 - 表示全部 .iwa
./bin/kn edit 输入.key 输出.key - "旧串" "新串" --resize
```

- `title` / `body` 是页面占位符选择器。
- `set-text-color` 只支持整段，不提供 `--substr` / `--range`。
- `set-note` 是整段替换；需要保留原文时用 `note` 追加。
- `edit` 不加 `--resize` 时只允许等长替换；`--resize` 会重算 protobuf 各层长度。

---

## 六、颜色、样式与形状

```bash
./bin/kn set-bg   输入.key 输出.key 3 "#EEEEEE"
./bin/kn set-shape 输入.key 输出.key 3 2 "#C82505"
./bin/kn set-color 输入.key 输出.key 1943 "#FF00FF" --alpha 0.6
./bin/kn set-style 输入.key 输出.key 7031016 font_size=48
./bin/kn set-style 输入.key 输出.key 7031016 bold=true

./bin/kn set-shape-geometry 输入.key 输出.key 3 2 x=100 y=200 w=600 h=120 angle=15
./bin/kn dup-shape 输入.key 输出.key 3 3 --offset 40,40
./bin/kn del-shape 输入.key 输出.key 3 2

./bin/kn group   输入.key 输出.key 3 "2,3"
./bin/kn ungroup 输入.key 输出.key 3 2
```

- **形状路径从 0 开始**：`2` 表示第 3 个顶层对象；`3/1` 表示第 4 个顶层群组里的
  第 2 个子对象。
- `set-shape` 只处理纯色填充；渐变/图片填充会明确报错。
- `dup-shape` 支持图片与普通形状；表格对象请用表格命令，占位符请复制整页。
- `set-style` 一次只改一个属性：`font_size=48`、`bold=true`、`italic=false`、
  `font_color=#FF0000`。
- 打组不要包含标题/正文占位符，否则占位符身份会丢失；先用 `outline` 确认对象。

---

## 七、表格

先用 `tables` 找到表格 ident：

```bash
./bin/kn tables 文件.key
```

### 单元格与行列

```bash
# set-cell / add-row / del-row / add-col / del-col：行列从 1 开始
./bin/kn set-cell 输入.key 输出.key 7031011 2 2 777
./bin/kn add-row  输入.key 输出.key 7031011 1 --at 2
./bin/kn del-row  输入.key 输出.key 7031011 3
./bin/kn add-col  输入.key 输出.key 7031011 --at 3
./bin/kn del-col  输入.key 输出.key 7031011 3

# 行高 / 列宽
./bin/kn set-table-size 输入.key 输出.key 7031011 --row-height 80 --col-width 180
```

`del-col` 结构耦合较多，属于实验性能力；改完务必用 Keynote 打开确认。

### 边框、底色、合并

```bash
./bin/kn set-table-border 输入.key 输出.key 7031011 color="#EE2222" width=4
./bin/kn set-table-fill   输入.key 输出.key 7031011 --body "#FF00FF" --no-band
./bin/kn set-table-fill   输入.key 输出.key 7031011 --header "#EEF2F6" --header-rows 1
./bin/kn set-table-fill   输入.key 输出.key 7031011 --band "#F2F2F7"

# merge-cells：行列从 0 开始，左上到右下
./bin/kn merge-cells 输入.key 输出.key 7031011 0 0 1 1
```

- `set-table-fill` 通过 Keynote 设置单元格背景，需要 Keynote 与自动化权限。
- `set-table-border` 写入表格样式变体；Keynote 打开后复核边框。
- `merge-cells` 的行列从 0 开始，和 `set-cell` 的 1 基不同。


### 读取表格内容（本轮新增）

```bash
# 单元格数值（数字格准确；文本格显示文字，同列可能重复）
./bin/kn table-cells 文件.key table:7031011
./bin/kn table-cells 文件.key table:7031011 --json

# 表格里的所有文字（不带行列位置，全部列出）
./bin/kn table-text 文件.key
./bin/kn table-text 文件.key --json

# 表格里的公式
./bin/kn table-formulas 文件.key table:7031011

# 公式依赖记录（哪些格参与计算、是否循环）
./bin/kn table-deps 文件.key

# 条件高亮规则
> ⚠️ **`table-cond` 已废弃（2026-12-05）**：条件高亮的真实机制是「条件规则 + 样式」，
> 不是给单元格打二进制标记。请用 `table-cond-rule` 加规则、`table-cond-rules` 读规则。

./bin/kn table-cond-rules 文件.key
```

### 写入公式与条件高亮（结构层）

```bash
# 设置 SUM 公式（行/列从 1 开始，范围为左上到右下）
./bin/kn table-formula 输入.key 输出.key table:7031011 5 3 sum 1 2 4 2

# 添加条件高亮规则（阈值 + 运算符，运算符默认 =）
./bin/kn table-cond-rule 输入.key 输出.key 5 ">"
./bin/kn table-cond-rule 输入.key 输出.key 3
```

**重要限制**（都是实测确认的，不是没验过）：

| 命令 | 结构 | 渲染 |
|---|---|---|
| `table-formula` | ✅ 写入成功、文件能打开、能读回 | ❌ 不计算（单元格显示原值） |
| `table-cond-rule` | ✅ ruleCount 增加、规则能读回 | ❌ 不重算（背景不变） |
| `table-cond on/off` | ✅ | ✅ 视觉生效（44↔36 字节） |

公式和条件高亮的渲染都依赖 Keynote 内部的计算引擎重算，而静态改文件不会触发重算。

---



## 八、V9 交付流程（2026-12-04 端到端验证）

做交付 slide 时用自建主题 **V9**（`kn new` 不带 `--theme` 时是 Basic White）：

```bash
# 1. 新建（V9 + 默认内容版式）
kn new deck.key --theme V9 --layout "标题项目符号" --title "标题" --body "正文"

# 2. 加页（版式名用 V9 的，不是 Basic 的「标题与项目符号」）
kn add-slide deck.key deck2.key "标题项目符号" --title "第二页" --body "正文"

# 3. 插表格 / 图表
kn insert-table deck2.key deck3.key 1 3 3 400 400 600 300
kn insert-chart deck3.key deck4.key 1 1100 400 600 400

# 4. 导出验证（只看改动的页）
kn export-png deck4.key /tmp/out 100 --pages 1
```

**页脚与页码由 V9 主题自动处理**（左下「© 测试作者 版权所有」+ 底部居中页码，页码自动递增），
不用手写、也**不要**再手动加。

**注意**：V9 的版式名是 `标题项目符号`（无「与」），Basic White 的是 `标题与项目符号`——
传错会报「找不到版式」并列出当前主题的全部版式名。

## 九、标题变色（2026-12-05 已原生支持，替代方案不再需要）

**现在直接改就行**：

```bash
kn set-text-color deck.key out.key 1 title "#E63946"     # 标题变红
kn text-style out.key out2.key slide:1/body --size 60 --bold   # 正文 60pt 加粗
```

机制（2026-12-05 逆向 + 样本实测确认）：Keynote 只认「**新建段落样式**」这条路——
`text-style` 与 `set-text-color` 对 `slide:N/title|body` 会自动新建段落样式
（parent = 原样式、`char_properties` 写 `f7` + `f46` 两个颜色块、样式表加 `f5` 映射），
所以**标题和正文都能真正改色**。像素验证：body 红 721、title 红 264。

> ⚠️ **历史记录**：2026-12-04 及之前，`text-style` 建的是**字符样式**（CharacterStyleArchive）
> 写 run 覆盖，Keynote 不采用，表现为「写入成功但不渲染」。
> 下面的替代方案（文本框）**已不需要**，保留仅作参考。

**替代做法**（用文本框代替 title）：

```bash
# 1. 隐藏原 title 占位符
kn slide deck.key step1.key slide:1 title-visible=off

# 2. 在原标题位置插入文本框（位置/尺寸按版式调）
kn insert-text step1.key step2.key 1 400 80 1100 150 "彩色标题"

# 3. 给文本框上样式（字号/颜色/加粗）
kn text-style step2.key step3.key slide:1/shape/N --size 60 --color "#E63946" --bold
```

**先 `kn refs step1.key` 查文本框的 ref**（插入后是 `slide:1/shape/N`）。

文本框是原生可编辑对象，后续还能用 `shape` 改位置、用 `text-set` 改文字。

> ⚠️ **2026-12-04 实测限制**：`text-style` 对 `insert-text` 插入的文本框**暂不兼容**——
> 写入样式后 kn 自己能读（check/verify 通过），但 **Keynote 打不开**（-609）。
> 需要彩色标题时，目前只能在 Keynote 里手动设颜色；或等这个 bug 修复。
---

## 命令速查表（冷门命令，2026-12-08 补）

下面是 `kn help` 里列出、但前面章节没细讲的命令。完整列表见 `kn help`。

| 命令（`kn help` 原文） |
|---|
| `kn export-text <deck.key> [--json] [--page N]  按页导出完整文字` |
| `kn search-dir <目录> <关键字>               跨多个 .key 批量搜索` |
| `kn search <deck.key> <关键字> [--json] [--page N] [--regex] [--kind 类型] [--count]  跨对象搜索文字` |
| `kn move-slide <src> <dst> <原页码> <目标页码>  调整页序` |
| `kn gallery-add <src> <dst> <画廊ident> <图片ident>   往画廊加图` |
| `kn gallery-remove <src> <dst> <画廊ident> <索引>      从画廊删图` |
| `kn guide <src> <dst> <slide:N> [h:100 v:200 …] [--clear]   幻灯片参考线` |
| `kn attribution <src> <dst> <图片ref> k=v...   图片版权署名（title/author/url）` |
| `kn lock <src> <dst> <ref> on|off   锁定/解锁对象` |
| `kn alt-text <src> <dst> <ref> <文字>  设置对象无障碍描述（Accessibility）` |
| `kn notes <deck.key> [页码] [--json]      读取演讲者备注` |
| `kn field-map [关键字] [--json]           .key 字段映射表（属性→对象→字段号）` |
| `kn set-raw <src> <dst> <ref> 路径=值...     按原始字段树写（如 10000.39=0，逆向实验用）` |
| `kn replace-text <src> <dst> <旧> <新> [--regex] [--count]  全文替换（--count 只统计不写）` |
| `kn table-cell-info <deck.key> <表格ref> <行> <列> [--json]  查看单格文字样式` |
| `kn table-cell-style <src> <dst> <表格ref> <行> <列> <#RRGGBB>  单格文字颜色` |
| `kn table-cell <deck> <ref> <行> <列>     读取单个单元格` |
| `kn table-csv <deck> <ref> [--range r1:c1-r2:c2] [--headers] [--json]  表格导出 CSV/JSON` |
| `kn table-import <src> <dst> <ident> <csv> [--range r1:c1-r2:c2]  CSV 导入表格（只改数字格）` |
| `kn chart-labels <src> <dst> <ref> col:0=名,row:1=名  改图表行/列标签` |
| `kn chart-csv <deck> <chart:ident> [--range r1:c1-r2:c2] [--json]  图表数据导出 CSV/JSON` |

## ⚠️ 危险操作黑名单（实测确认，会破坏画面）

这几种操作**数据层面正常**（`check` 通过、字段能读回），但**渲染会坏**。用之前务必先备份。

| 命令 | 症状 | 安全替代 |
|---|---|---|
| `image … border=#RRGGBB` | 图片**不再渲染**（deck 里还在，导出看不见） | 不用边框 |
| `image … shadow=true` | 同上 | 不用阴影 |
| `slide … "master:名" bg-gradient=…` | 曾导致 Keynote 打开卡死 | 用纯色 `bg=#RRGGBB` |

### 不生效（不会坏，但看不到效果）

| 命令 | 情况 |
|---|---|

| `text-style … --outline` | 同上 |
| `table-formula` | 公式写入成功，不参与计算 |
| `table-cond-rule` | 规则写入成功，不触发重算 |

### 生效但渲染有瑕疵

| 命令 | 瑕疵 |
|---|---|
| `text-style … --emphasis dot/circle` | 强调符号渲染成字母（「d d d」/「c c c」） |

### 使用前的三条建议

1. **改图片属性前先 `kn images <deck>`** —— 一个 deck 里可能有母版图、背景图、内容图，改错对象会得出错误结论
2. **破坏性操作在副本上做** —— `cp 原文件.key /tmp/work.key`，改完确认没问题再替换
3. **改完立即 `kn check` + 导出一张 PNG 目检** —— `check` 只能验证结构，验证不了渲染

## 从零创建一个演示文稿（六种基础对象）

```bash
# 1. 新建（默认「基本（白色）」主题 + 「标题与项目符号」版式）
kn new 我的演示.key --title "标题" --body "正文内容"

# 2. 加一页
kn add-slide 我的演示.key 我的演示-2.key "标题与项目符号" --title "第二页"

# 3. 插图片（x/y/宽 可选）
kn insert-image 我的演示-2.key 我的演示-3.key 1 /path/to/pic.png 100 300 400

# 4. 插形状（矩形；位置可用别名或坐标）
kn insert-shape 我的演示-3.key 我的演示-4.key 1 --pos center 300 150
# 等价于 kn insert-shape … 1 362 309 300 150

# 5. 插表格（行列数 + 位置尺寸）
kn insert-table 我的演示-4.key 我的演示-5.key 1 3 3 80 380 400 120

# 6. 插图表（柱状图，自带示例数据）
kn insert-chart 我的演示-5.key 我的演示-6.key 1 80 380 400 200

# 7. 导出预览
kn export-png 我的演示-6.key /tmp/preview 50
```

### 注意事项

| 项 | 说明 |
|---|---|
| **插入类命令需要 Keynote** | `insert-image` / `insert-shape` / `insert-table` / `insert-chart` 内部都走 AppleScript，会启动 Keynote |
| **位置是绝对值** | x/y 从幻灯片左上角算，单位是点（pt）；标准幻灯片 1024×768 |
| **可以用位置别名** | `insert-image` / `insert-shape` / `insert-table` / `insert-chart` 都支持 `--pos`：`center` / `top` / `bottom` / `left` / `right` / `top-left` / `top-right` / `bottom-left` / `bottom-right` |
| **对象会重叠** | 不给坐标时默认位置可能重叠；建议手动指定 x/y |
| **保存后立即导出可能失败** | Keynote 需要几秒写盘，建议 `sleep 2` 再导出 |
| **表格/图表是「带默认内容」的** | 插进来就有 3×3 空表、柱状图带示例数据，后续用 `set-cell` / `set-chart` 改 |

### 一条龙脚本示例

```bash
#!/bin/bash
set -e
OUT=演示.key
kn new "$OUT" --title "季度汇报" --body "2026 年第四季度"
kn add-slide "$OUT" /tmp/s1.key "标题与项目符号" --title "数据概览"
# 图表和表格都插在第 2 页（add-slide 后共 2 页），上下排开避免重叠
kn insert-chart /tmp/s1.key /tmp/s2.key 2 80 200 600 300
kn insert-table /tmp/s2.key /tmp/s3.key 2 80 540 600 180
sleep 2
kn export-png /tmp/s3.key /tmp/preview 50
mv /tmp/s3.key "$OUT"
echo "完成：$OUT"
```

## 七·五、批量排版：一次读写改多页（2026-12-08，**50 页快 215 倍**）

改 100+ 页 deck 的排版时，**不要**用 `kn para` / `kn text-style` 一页一页改——
它们是「读全文档 → 改一页 → 写回」，50 页要 85 秒。用这三个批量命令：

```bash
# 只改段落（缩进/行距/对齐/背景）
kn para-pages <src> <dst> 1-50 --first-line-indent 40 --line-spacing 1.6

# 只改字符（字号/颜色/加粗/高亮）
kn char-pages <src> <dst> 1-50 --size 20 --bold

# 段落 + 字符一起改（最快，50 页 0.39 秒）
kn restyle-pages <src> <dst> 1-50 \
  --first-line-indent 40 --line-spacing 1.5 \
  --size 20 --color "#333333"
```

| 命令 | 50 页耗时 | 相对逐个改 |
|---|---|---|
| `kn para` × 50 | 42.5 秒 | 1× |
| `kn para-pages` + `kn char-pages` | 0.86 秒 | **99×** |
| **`kn restyle-pages`** | **0.39 秒** | **215×** |

**限制**：批量命令的 `--color` 对占位符（title/body）**不生效**（已加明确警告）；
需要改颜色时用单页 `kn text-style`。**字号、缩进、行距、对齐、背景全部正常。**

---

## 七·六、页码定位：五个 list 命令都带页码（2026-12-08）

多页 deck 里找「这个形状/表格/图片在哪一页」时：

```bash
kn shapes  deck.key --page 5     # 只看第 5 页的形状
kn tables  deck.key --page 5
kn images  deck.key --page 5
kn charts  deck.key --page 5
kn texts   deck.key --page 5
kn movies  deck.key              # 影片/音频（页/时长/循环/音量/自动播放）
```

**全部输出页码**（文本显示「第N页」，`--json` 有 `page` 字段）。
五个命令都支持 `--page N` 过滤。

**注意**：不在任何页 `owned_drawables` 里的对象（模板残留）不显示页码——
例如 `kn movies` 里页为 `null` 的影片是主题自带的，不是文档内容。

---

## 七·六·四、2026-12-08 新增参数速查

| 参数 | 命令 | 用途 |
|---|---|---|
| `--md` | `kn audit` | 输出 Markdown 表格报告（可直接 `md2pdf` 成 PDF） |
| `--summary` | `kn diff` | 只看统计（新增/删除/修改数），不列每个对象 |
| `--dry-run` | `kn restyle-pages` | 只统计会改多少页，**不写文件** |
| `--dry-run` | `kn batch` | 只列会处理哪些文件，**不建目录、不执行** |
| `--audio-only` / `--video-only` | `kn movies` | 只看音频 / 只看视频 |
| `--copy-style` | `kn shape` / `kn slide` | **复制**样式而非原地改（保护共享样式） |

### `kn audit --json` 的 summary 结构

```json
"summary": {
  "errors": 196,          // 客观错误数（= --strict 判据）
  "warnings": 37,         // 建议数（不阻断交付）
  "ok": false,            // errors == 0
  "checks": ["structure:duplicate-identifier", …],   // 实际跑过的 11 类检查
  "by_category": {        // 按类别明细，看哪类最多
    "structure": 0, "content": 89, "layout": 5,
    "a11y": 103, "media": 1, "resolution": 29, "image": 6
  }
}
```

**脚本用法**：
```bash
kn audit deck.key --json | jq -e '.summary.ok'      # 判断能否交付
kn audit deck.key --json | jq '.summary.by_category | to_entries | sort_by(-.value)'  # 按数量排序
```

### `--dry-run` 的语义

**除了读，什么都不做**——不只是「不执行主操作」，连「顺手创建输出目录」这类副作用也排除。
（round 133 修过一个 bug：`batch --dry-run` 第一版还会创建空目录。）

---

## 七·六·五、看差异：`kn diff`（2026-12-08 补）

```bash
kn diff a.key b.key                    # 对象级差异（新增/删除/修改）
kn diff a.key b.key --summary          # 只看统计
kn diff a.key b.key --type Paragraph   # 只看某类型
kn diff a.key b.key --page 5           # 只看第 5 页（文档级对象始终显示）
```

**输出示例**：
```
~ #1221897 TSWP.StorageArchive（字节 253 → 253，共同前缀 198）
+ #1223288 TSWP.ParagraphStyleArchive（仅右侧存在）
差异：新增 1，仅左侧 0，修改 1
```

**用途**：
- 确认改动真的写进去了（比 sha 更细）
- 对比两个 deck 的结构差异
- `--summary` 在脚本里判断「改没改」

**注意**：`--page` 对**文档级对象**（page=0，如段落样式、样式表）不生效——
它们不属于任何页，换页过滤结果仍相同。**这是设计，不是 bug。**

---

## 七·七、体检体系：交付前该查什么（2026-12-08）

```bash
kn audit deck.key            # 五类体检（人看）
kn audit deck.key --strict   # 问题进退出码（CI 用）
kn check deck.key            # 结构可解码性 + 引用完整性
kn check-notes deck.key      # 备注完备性（默认要求「内容依据/设计依据」）
```

`kn audit` 的五类体检，**按严重程度排序**：

| 类别 | 检查项 |
|---|---|
| **结构** | 重复 identifier（会让 Keynote 打不开，**最严重**） |
| **内容** | 空标题 / 空正文 / **重复标题**（复制页忘改）/ 无备注 |
| **排版** | 正文超长（>200 字，演讲时看不清） |
| **无障碍** | 图片缺 alt-text |
| **媒体** | 影片没设海报帧（开头黑屏会翻车） |
| **分辨率** | 图片放大 >1.5 倍（投影会糊，实测样例 29/131 超标、最大 6.1 倍） |

`--strict` 的判据（进退出码的）：结构 / 空标题 / 空正文 / 缺 alt-text / 正文超长。
**故意不含**：无备注（草稿必然没有）、海报帧（视频开头可能是内容）。

---

## 八、图表 / 图片 / 链接 / 动画 / 转场

```bash
# 图表：行列从 0 开始
./bin/kn charts    文件.key
./bin/kn set-chart 输入.key 输出.key 7031018 0 0 100

# 图表完整参数（key=value 格式）
./bin/kn chart 输入.key 输出.key chart:7031018 \
  type=bar title=on title-text="销售数据" labels=on legend=on \
  legend-font=5 legend-size=72 legend-color="#E63946" legend-opacity=0.5

# 图片：列出、查看、替换、插入
./bin/kn images 文件.key
./bin/kn image-info 文件.key 7034153
./bin/kn set-image 输入.key 输出.key 7031019 新图片.png
./bin/kn insert-image 输入.key 输出.key 3 新图片.png
./bin/kn insert-image-paste 输入.key 输出.key 3 新图片.png

# 超链接
./bin/kn links    文件.key
./bin/kn set-link 输入.key 输出.key 7031020 "https://example.com"

# 动画 / 转场
./bin/kn builds-list 文件.key
./bin/kn add-build   输入.key 输出.key 3 2
./bin/kn set-build   输入.key 输出.key 7035366 duration=2.5 automatic=true
./bin/kn transitions 文件.key
./bin/kn set-transition 输入.key 输出.key 3 apple:dissolve 1.5
```

- `insert-image` 与 `insert-image-paste` 都由 Keynote 完成；后者走剪贴板与 Command-V，
  需要「辅助功能」和「自动化 Keynote」权限。
- `set-image` 替换已有图片的 `Data/` 素材，并同步 natural/original 尺寸。
- **`shape … fill-image=<图片对象的 ref>`**（如 `slide:1/image/3`）可把图片设为形状填充；
  实测写入成功但**渲染无变化**（B 档），暂建议用 `set-image` + 图片形状代替。
- `image-info` 显示单张图片的 data 字节数与编码尺寸，换图前先用它确认目标。
- `add-build` 的对象路径从 0 开始，需要文件里已有可复制的构建模板。
- **`title-text`（2026-12-05 新增，已渲染验证）**：写目标页的**标题占位符**并把占位符补进
  `SlideArchive` 的 `f7`/`f42` 渲染列表；目标页必须已有标题占位符（模板标题），否则报错。
- **以下参数只写入不重绘**（命令会打印 ⚠️ 警告）：
  `series-direction` / `style-size` / `style-color`（图表），`exposure` / `contrast` / `saturation` 等（图片）。
  图片要真正改画面：先用图像工具调好，再 `kn set-image` 替换。

---

## 九、页面结构与新建

```bash
# 新增页（由 Keynote 生成）
./bin/kn add-slide 输入.key 输出.key "标题与项目符号" \
  --title "标题" --body "正文" --after 3

# 换版式 / 删页 / 复制页
./bin/kn change-layout 输入.key 输出.key 5 "标题与项目符号"
./bin/kn del-slide 输入.key 输出.key "3,7-9"
./bin/kn dup-slide 输入.key 输出.key 5

# 跳过放映：支持 3 / 1-3,7 / all
./bin/kn skip 输入.key 输出.key "2,4"
./bin/kn skip 输入.key 输出.key "2,4" --off
```

`add-slide` 的 `--replace N` 会把第 N 页换成目标版式并迁移标题/正文。
版式名必须存在于当前主题；V9 等自定义主题请使用主题里实际的版式名。

### 从零创建

```bash
./bin/kn new 新文件.key --title "标题" --body "第一条"
./bin/kn new 新文件.key --theme "Basic White" --layout "Title & Bullets"
./bin/kn new 新文件.key --force
```

默认主题为「基本（白色）」、首屏版式为「标题与项目符号」。创建由 Keynote 完成，
保存后自动关闭；默认不覆盖已有文件。

### 批量

```bash
./bin/kn batch 输入目录 输出目录 set-text 1 title "统一标题"
./bin/kn batch 输入目录 输出目录 set-text-style 1 title --color "#C82505"
./bin/kn batch 输入目录 输出目录 skip 3
```

对目录下每个 `.key` 执行同一子命令，结果写入输出目录并保持文件名。

---

## 十、典型场景

### 1. 批量改标题并统一字色

```bash
for f in *.key; do
  ./bin/kn set-text "$f" "out/$f" 1 title "课程标题"
  ./bin/kn set-text-color "out/$f" "out2/$f" 1 title "#1D4ED8"
done
```

### 2. 改表格数字

```bash
./bin/kn tables 报表.key
./bin/kn set-cell 报表.key out.key 7031011 2 2 777
```

### 3. 换图

```bash
./bin/kn images 图册.key
./bin/kn set-image 图册.key out.key 7034303 新图.jpg
```

### 4. 给对象加入场动画

```bash
./bin/kn builds-list 动画.key
./bin/kn add-build 动画.key out.key 2 0 apple:bc-appear
```

### 5. 表格底色与合并

```bash
./bin/kn set-table-fill report.key out.key 7031011 \
  --header "#1F3864" --body "#FFFFFF" --header-rows 1
./bin/kn merge-cells out.key out2.key 7031011 0 0 1 1
```

> 先用 `tables` 查表格 ident；写入后跑 `verify`，再在 Keynote 中打开输出确认，并保留中间副本。

---

## 十一、验证与排错

```bash
./bin/kn verify 文件.key
./bin/kn audit  文件.key
./bin/kn check-notes 文件.key --require "内容依据"
```

结构正确不等于渲染正确。交付前必须用 Keynote 打开输出；涉及颜色、图片、表格样式时，
以 Keynote 导出的 PNG / PDF 页数与像素为准。

| 现象 | 可能原因 | 处理 |
|---|---|---|
| 打不开输出 | 结构被未知字段影响 | 用 `verify` 检查，回退上一版，退出 Keynote 后重开 |
| `insert-image-paste` 失败 | 缺辅助功能 / 自动化权限 | 在系统设置给终端或 DSH 授权 |
| `add-slide` / `new` 失败 | Keynote 未安装、权限被拒、主题/版式名不存在 | 打开 Keynote，核对主题与版式名 |
| 加密文件报错 | 文档带密码 | 在 Keynote 里移除密码后另存 |
| iWork '09 被拒 | 旧格式 `index.apxl` | 在 Keynote 中另存为当前格式 |
| 输出已存在 | `new` 默认不覆盖 | 加 `--force` 或换输出路径 |

---

## 十一、渲染回归

改动 deck 后，用渲染回归确认没有意外破坏：

```bash
# 建立基线（第一次）
scripts/render-check.sh deck.key ./baseline --update

# 之后每次改完比较
scripts/render-check.sh deck.key ./baseline
# 输出：每张差异比例 + PASS/FAIL（默认阈值 0.5%）
```

依赖：`kn export-png`、Keynote、`pdftoppm`、`python3` + Pillow。导出用 72 dpi，比较用的是像素差比例。

## 十一、4.0 反射命令（任意对象属性）

4.0 引入 protobuf 反射内核：不必为每个属性写一条命令，任意字段都能通过统一寻址读写。

### 11.1 寻址

```text
doc
slide:N                     第 N 页（1 基）
slide:N/title|body          标题/正文占位符
slide:N/shape:P             形状，P 是 0 基路径（组内 2/1）
slide:N/image:P  slide:N/table:P  slide:N/chart:P  slide:N/group:P
table:IDENT  chart:IDENT  image:IDENT  movie:IDENT
master:N                    母版/版式（kn layouts 查）
```

字段路径用 proto 字段名，嵌套用 `.`，数组用 `[i]`：

```bash
./bin/kn get 文件.key slide:1/shape/0 super.super.geometry.size.width
./bin/kn set in.key out.key slide:1/shape/0 opacity=0.8
```

### 11.2 反射命令

| 命令 | 用途 |
|---|---|
| `kn schema [包\|类型] [--json]` | 列 protobuf 类型与字段（1074 类型 / 5780 字段） |
| `kn refs <deck> [--kind K] [--page N]` | 对象索引（ref / ident / 类型 / 文字摘要） |
| `kn props <deck> <ref> [--all]` | 对象全部字段（JSON） |
| `kn raw <deck> <ref>` | 对象原始 protobuf 字段树（含 `f10000` 等扩展字段，逆向用） |
| `kn get <deck> <ref> <path>` | 读单个字段 |
| `kn set <src> <dst> <ref> path=值...` | 写字段（写后自动读回自检） |
| `kn check <deck> [-v] [--strict]` | 可解码性 + 引用完整性 |
| `kn dump <deck> [--page N] [--all]` | 结构化导出 |
| `kn diff <a.key> <b.key>` | 对象级差异 |

### 11.3 对象语义命令

| 对象 | 命令 | 覆盖属性 |
|---|---|---|
| 文本 | `text-get` `text-set` `text-style` `para` `columns` `list` `tabs` `dropcap` | 文字、字体字号颜色、粗斜下划删除线、基线字距大小写、描边、高亮、阴影、强调标记、语言方向、对齐行距缩进、分页控制、分栏、列表、制表位、首字下沉 |
| 形状 | `shape` `shape-props` `path` `shape-boolean` | 填充/描边/虚线/阴影/倒影/透明度/几何/路径顶点/布尔（union/intersect/subtract）/线条端点（head-arrow、tail-arrow，需 --inplace） |
| 图像 | `image` `image-props` `image-mask` | 几何、透明度、边框、阴影、8 项调整、矩形遮罩/裁剪 |
| 表格 | `table` `table-props` `table-style` `table-sort` `table-move` `table-move-col` `table-format` | 表头表尾、冻结、行高列宽、名称、隐藏行列、交替行色、文字样式、单元格填充/对齐/换行/内边距、排序、行列移动、数字格式（货币/数字/百分比/日期）、条件高亮标记（table-cond） |
| 图表 | `chart` `chart-props` `chart-data` `chart-style` `chart-axis` | 27 种类型、系列方向、图例框、批量数据、系列填充/描边/透明度、坐标轴颜色线宽、标题显示（title）、数据标签（labels）、样式池字体（style-font/style-size）、图例字体/字号/颜色/位置（legend-*）、样式池字体（chart-styles 查索引 + style-font/size/name/color） |
| 幻灯片 | `slide` `slide-props` | 背景（纯色/渐变/图片/无）、占位符显隐、页码位置 |
| 文档 | `doc` `doc-props` | 尺寸（`--scale` 等比缩放）、页码、循环、自动播放、语言、空闲计时 |
| 工具 | `doctor` `export-pdf` `export-png` `types` `audit` `refs --json` | 环境自检、PDF/PNG 导出、类型统计、交付体检、机器可读索引 |
| 动画 | `build` | 构建效果、动画类型、时长、延迟、方向、投递 |
| 转场 | `transition` | 效果、时长、延迟、方向、自动标志 |
| 链接/批注 | `link` `link-get` `comment-add` `comment-get` `comment-set` | URL/跳页/邮件/退出、批注新建与读写 |
| 对象通用 | `object` `object-props` | 锁定、纵横比、无障碍描述、题注显隐、翻转 |
| 媒体 | `media` `media-props` `media-set` | 起止时间、海报帧、音量、自动播放、跨页、循环、替换媒体数据 |
| 母版/主题 | `layouts` `layout-add` `theme-colors` | 版式列举、新建版式（静态复制）、主题色板只读 |
| 图片画廊 | `gallery` `gallery-add` `gallery-remove` | 列举、追加/移除条目（存在 ImageArchive 的 f200 扩展字段） |

### 11.4 写回约定

- 写命令一律 `<src> <dst>`，源文件不动。
- 改样式时先复制样式对象并注册进 `StylesheetArchive`，共享样式不被污染。
- 颜色自动补 `TSP.Color.model=rgb`（缺失会让 Keynote 判定文件损坏）。
- `set` 写后自动读回比对，不一致直接报错。
- 交付前仍须用 Keynote 打开抽查；`scripts/keynote-open-check.sh` 可做非阻塞验证
  （自动处理崩溃/损坏对话框，崩溃自动重启重试）。

### 11.5 已知限制

| 能力 | 状态 |
|---|---|
| 表格单元格数字/货币/日期格式、条件高亮、排序、公式 | 未实现（单元格为紧凑二进制编码） |
| 图表坐标轴 / 数据标签 / 系列样式 / 3D 场景 | 未实现（样式在预设与专用 archive） |
| 竖排文字 | 已回滚：单改标志会让 Keynote 崩溃 |
| 首字下沉 | 未实现（需 DropCapArchive 配套） |
| 3D 对象 / 实时视频 / 网页视频 | 未实现（依赖运行时资源） |
| 新建版式 / 换主题 | 未实现（需 Keynote 本体重建） |

---

## 十二、安全边界

- **源文件只读**：写命令使用 `<src> <dst>`；交付前保留原件。
- **Keynote 路径**：`new`、`add-slide`、`change-layout`、`insert-image`、
  `insert-image-paste`、`del-slide`、`dup-slide`、表格底色/合并会短暂打开 Keynote。
- **实验性**：`del-col`、`set-table-border`、`set-table-fill` 涉及结构/样式改写，
  必须用 Keynote 复核；`set-shape` 只支持纯色填充。
- **版本**：主要在 macOS 26 / Keynote 15.4 验证；更旧版本未逐一验证。
- **并发 / 撤销**：多人同时改写同一文件、Keynote 的逐页撤销行为未做专项验证。
- **发布**：公开仓库不包含真实 `.key` 样本或个人路径。

---

## 十三、附：格式分析报告

`docs/AppleKeynoteFormatReport.pdf` 是 24 页的 `.key` 文件格式分析报告。报告中的示例
文件名为通用样例名。

## 许可证

MIT。详见仓库根目录 [MIT 许可证](../LICENSE)。





### 列出与删除对象（2026-12 新增）

```bash
# 列出所有对象
kn slides 文件.key              # 页号 / 对象数 / 备注 / 标题
kn shapes 文件.key              # 形状（含位置/尺寸）
kn images 文件.key --page 1     # 第 1 页的图片（不加 --page 列全部）
kn tables 文件.key              # 表格
kn charts 文件.key              # 图表

# 删除页上的对象（对象本身保留在文件里，只是从页上移除）
kn del-table 文件.key 输出.key 1 7031029    # 删表格（ident 可从 tables 拿）
kn del-chart 文件.key 输出.key 1 2655295    # 删图表
kn del-image 文件.key 输出.key 1 1222514    # 删图片
kn del-shape 文件.key 输出.key 1 3          # 删形状（路径是索引，如 3）

# 复制对象
kn dup-slide 文件.key 输出.key 2            # 复制第 2 页
kn dup-shape 文件.key 输出.key 1 3          # 复制形状/图片（路径索引）
kn dup-image 文件.key 输出.key 1 3          # 同上（别名）
```

**注意**：删除命令只从 `SlideArchive.owned_drawables` 移除，
对象本身仍留在文件里（孤儿，不影响渲染，也不释放空间）。

### 图表标题与数据标签颜色（2026-12 新增）

```bash
# 显示/隐藏标题
kn chart 文件.key 输出.key chart:ident title=on
kn chart 文件.key 输出.key chart:ident title=off

# 数据标签颜色
kn chart 文件.key 输出.key chart:ident label-color=black
kn chart 文件.key 输出.key chart:ident label-color=white
```

**原理**：
- `title` → 改 `ChartNonStyleArchive.f10000.f21`（0=隐藏 1=显示）
- `label-color` → 改每个 `ChartSeriesStyleArchive.f10000.f19`（0=黑 1=白）

**注意**：改这两个参数时内部会改**多个 IWA 对象**，所以用 `save_docs` 全量写
（不是 `save_rewrite`）——这是实现细节，用户不用管。

### 渐变背景（目前唯一可行的方法）

`kn slide … bg-gradient=` 写出来的渐变**Keynote 不渲染**（已排除 10 个方向，原因未明）。

**要用渐变背景，用「样本作底」的方法**：

```bash
# 1. 从渐变样本复制一份
cp tests/samples/渐变背景样本.key 我的演示.key

# 2. 用 kn 改内容（文字/表格/图片都行，渐变会保留）
kn set-text 我的演示.key 我的演示-2.key 1 title "新标题"
kn set-text 我的演示-2.key 我的演示-3.key 1 body "新正文"
```

**已实测**：在渐变样本上做 `set-text`、`add-slide`、`insert-*` 等操作，**渐变不会丢失**。

**原理推测**：渐变渲染依赖文件里某个「从创建起就有渐变」的内部状态，
kn 从头构造的 fill 数据 Keynote 不认；但复制整个文件再改内容就不会破坏它。

**限制**：无法给已有文件「新增」渐变——要么从样本开始，要么放弃渐变。

### 改母版（主题）的文字样式

母版的样式不能直接用 `master:名` 改（那是整页对象），要**先查占位符 ident**：

```bash
# 1. 看母版里的占位符
kn master 文件.key "master:标题"
# → 占位符（改样式时用 object:<ident>）：
#     object:1221432  标题
#     object:1221437  正文

# 2. 用占位符 ident 改样式（影响所有用这个母版的页面）
kn text-style 文件.key 输出.key "object:1221432" --size 140
```

**工作原理**：`text-style` 会新建一个 `ParagraphStyleArchive`（复制原样式 + 应用新属性），
再把占位符的 storage 指向它。Keynote 自己也是这么做的——直接改原样式会被忽略（共享对象）。

### 幻灯片标题 vs 母版标题

| 想改哪一层 | 命令 |
|---|---|
| 单页标题 | `kn text-style … "slide:N/title" --size 140` |
| 所有页标题（母版） | `kn master …` 查 ident → `kn text-style … "object:<ident>"` |
| 正文 | `kn text-style … "slide:N/body"` |

## 字体能力矩阵

| 对象 | 命令 | 可改属性 |
|---|---|---|
| 文本框 / 占位符 / 形状文字 | `text-style` | 字号、字体、颜色、粗体、斜体、下划线、删除线、基线、字距、大小写、描边、描边色 |
| 表格单元格（正文 / 表头行 / 表头列 / 表尾） | `table-style` | 字号、颜色、粗体、字体 |
| 图表图例 | `chart … legend-font/legend-size/legend-color/legend-opacity` | 字体、字号、颜色（2026-12-05 修复：需同时 `legend=on`）、整体透明度 |
| 图表其他文字 | `chart … style-font=<索引> style-size/style-name/style-color` | 字体、字号、颜色（索引先用 `chart-styles` 查）。**实测：改 `ChartArchive.paragraph_styles` 不生效，改预设（`chart.preset`）才对；但预设里的索引与元素对应关系未建表** |

图例定位规则：图表样式池里「font_name 不属于 Helvetica 系」的那个段落样式。

**已验证生效的**：文本/表格/形状的字体属性、图例的字体/字号/颜色/位置。
**未验证/无效的**：图表标题/轴标签/数据标签的字体（改 `paragraph_styles` 不动画面）。


## 命令索引（全量）

共 166 条命令，按帮助输出顺序排列。

| 命令 | 用法与说明 |
|---|---|
| `kn list` | <deck.key> 列出 zip 条目 |
| `kn list-style <src> <dst> <ref> <样式ident> 套用列表样式（清晰别名）` |
| `kn verify` | <deck.key> IWA / 段 / 对象 / slides 统计 |
| `kn text` | <deck.key> [关键字] 按对象提取可见字符串 |
| `kn texts` | <deck.key> [关键字] 按文本对象列出文字 |
| `kn types` | <deck.key> [条数] 对象类型计数（默认全量） |
| `kn registry` | [模块|关键字] 列出 IWA 类型注册表 |
| `kn outline` | <deck.key> [--json] 按页导出标题/正文 |
| `kn set-text` | <src> <dst> <页> <title|body> <文本> |
| `kn skip` | <src> <dst> <页码|1-3,7> [--off] |
| `kn skip-many` | <src> <dst> <表达式> [--off] |
| `kn tables` | <deck.key> [--json] 列出表格 ident/行列 |
| `kn del-col` | <src> <dst> <ident> <列> |
| `kn add-col` | <src> <dst> <ident> [--at N] |
| `kn add-row` | <src> <dst> <ident> <源行> [--at N] |
| `kn del-row` | <src> <dst> <ident> <行> |
| `kn set-table-size` | <src> <dst> <ident> [--row-height H] [--col-width W] |
| `kn set-cell` | <src> <dst> <ident> <行> <列> <新值> |
| `kn del-slide` | <src> <dst> <页码> |
| `kn dup-slide` | <src> <dst> <页码> |
| `kn insert-image` | <src> <dst> <页> <图片> [x] [y] [width] |
| `kn set-image` | <src> <dst> <图片ident> <新图片> |
| `kn edit` | <src> <dst> <iwa名|-> <旧串> <新串> [--resize] |
| `kn set-text-color` | <src> <dst> <页> <title|body> <#RRGGBB> |
| `kn set-text-style` | <src> <dst> <页> <title|body> [--size] [--bold] [--italic] [--color] [--substr] |
| `kn set-table-border` | <src> <dst> <ident> [color=#RRGGBB width=4] |
| `kn merge-cells` | <src> <dst> <ident> <r1> <c1> <r2> <c2> |
| `kn set-table-fill` | <src> <dst> <ident> [--body C] [--header C] [--band C] |
| `kn set-shape` | <src> <dst> <页> <路径> <#RRGGBB> |
| `kn dup-shape` | <src> <dst> <页> <路径> [--offset dx,dy] |
| `kn group` | <src> <dst> <页> <路径1,路径2> |
| `kn ungroup` | <src> <dst> <页> <组路径> |
| `kn del-shape` | <src> <dst> <页> <路径> |
| `kn set-bg` | <src> <dst> <页码> <#RRGGBB> |
| `kn set-shape-geometry` | <src> <dst> <页> <路径> [x= y= w= h=] |
| `kn styles` | <deck.key> [关键字] |
| `kn set-style` | <src> <dst> <样式ident> <属性=值> |
| `kn chart-styles` | <deck> <图表引用> 列出图表段落样式池 |
| `kn charts` | <deck.key> [--json] |
| `kn set-chart` | <src> <dst> <图表ident> <行> <列> <新值> |
| `kn colors` | <deck.key> |
| `kn set-color` | <src> <dst> <序号> <#RRGGBB> [--alpha a] |
| `kn batch` | <in-dir> <out-dir> <子命令> [参数...] |
| `kn gallery` | <deck.key> 列出图片画廊 |
| `kn images` | <deck.key> [--json] |
| `kn image-info` | <deck.key> <图片ident> 单张图片的 data 字节与编码尺寸 |
| `kn links` | <deck.key> [--json] |
| `kn builds` | <deck.key> [--json] 列出构建块 |
| `kn builds-list` | <deck.key> builds 的别名 |
| `kn set-link` | <src> <dst> <ident> <url> |
| `kn set-transition` | <src> <dst> <页> <effect> [duration] |
| `kn add-build` | <src> <dst> <页> <路径> [effect] |
| `kn set-build` | <src> <dst> <块ident> [duration=2.5] [automatic=true] |
| `kn transitions` | <deck.key> [--json] |
| `kn audit` | <deck.key> |
| `kn stats` | <deck.key> 页数/字数统计 |
| `kn check-notes` | <deck.key> [--require 文本] |
| `kn insert-image-paste` | <src> <dst> <页码> <图片> |
| `kn change-layout` | <src> <dst> <页码> <版式> |
| `kn add-slide` | <src> <dst> <版式> [--title T] [--body B] [--after N] [--replace N] |
| `kn new` | <输出.key> [--theme T] [--layout L] [--title T] [--body B] [--force] |
| `kn set-note` | <src> <dst> <页> <文本> |
| `kn append-note` | <src> <dst> <页> <文本>（note 是别名） |
| `kn note` | <src> <dst> <页> <文本> |
| `kn schema` | [包|类型] [--json] 列出 protobuf 类型与字段（可写属性参考） |
| `kn refs` | <deck.key> [--kind K] [--page N] [--json] 列出可寻址对象 |
| `kn props` | <deck.key> <ref> [--all] 对象全部字段（JSON） |
| `kn raw` | <deck.key> <ref> 原始 protobuf 字段树 |
| `kn get` | <deck.key> <ref> <path> 读单个字段 |
| `kn set` | <src> <dst> <ref> <path=值>... 写字段（自动自检） |
| `kn check` | <deck.key> [-v] [--strict] 对象可解码性 + 引用完整性 |
| `kn text-get` | <deck.key> <ref> 读任意文本对象 |
| `kn text-set` | <src> <dst> <ref> <文字> 写任意文本对象 |
| `kn text-style` | <src> <dst> <ref> [选项] 字符样式（字号/字体/颜色/下划线/高亮…） |
| `kn para` | <src> <dst> <ref> [选项] 段落样式（对齐/行距/缩进…） |
| `kn shape` | <src> <dst> <ref> k=v... 形状填充/描边/阴影/透明度/几何 |
| `kn shape-props` | <deck.key> <ref> 查看形状样式全字段 |
| `kn image` | <src> <dst> <ref> k=v... 图像几何/透明度/边框/阴影/调整 |
| `kn image-props` | <deck.key> <ref> 查看图像全字段 |
| `kn image-mask` | <src> <dst> <ref> x y w h [r] 图像矩形遮罩/裁剪 |
| `kn path` | <src> <dst> <ref> <点序号> [x=] [y=] 编辑形状路径点 |
| `kn object` | <src> <dst> <ref> k=v... 锁定/无障碍/题注显隐/翻转 |
| `kn align` | <src> <dst> <slide:N> <边> [--kind K] 多对象对齐（谨慎：对整页生效） |
| `kn shape-boolean` | <src> <dst> <ref1> <ref2> <op> 形状布尔（union/intersect/subtract） |
| `kn zorder` | <src> <dst> <ref> <front|back> 调整对象层级 |
| `kn object-props` | <deck.key> <ref> 查看对象通用属性 |
| `kn export-pdf` | <src.key> <out.pdf> 导出 PDF（预览/验证用） |
| `kn export-png` | <src.key> <out-dir> [dpi] 导出每页 PNG（验证用） |
| `kn doctor` | 环境自检（Keynote/pdftoppm/descriptor） |
| `kn limits` | `[--json\|--md] [--command N]` 列出已知限制（哪些能力写入但不渲染）+ 替代方案；`--command` 按命令过滤 |
| `kn version` | 显示版本 |
| `kn tabs` | <src> <dst> <ref> 制表位列表 段落制表位（坑位:对齐） |
| `kn dropcap` | <src> <dst> <ref> on|off [行数] 首字下沉 |
| `kn theme-colors` | <deck.key> 列出主题色 |
| `kn table` | <src> <dst> <ref> k=v... 表格结构/表头表尾/行高列宽/交替行色 |
| `kn table-props` | <deck.key> <ref> 查看表格模型全字段 |
| `kn table-style` | <src> <dst> <ref> k=v... 表格文字样式/单元格填充 |
| `kn table-sort` | <src> <dst> <ref> <列> <asc|desc> 表格按列排序 |
| `kn table-format` | <src> <dst> <ref> <行> <列> <格式> 单元格数字格式 |
| `kn table-formulas` | <deck> <ref> 列出表格里的公式 |
| `kn table-formula` | <src> <dst> <ref> <行> <列> sum <r1> <c1> <r2> <c2> 设置 SUM 公式 |
| `kn table-deps` | <deck> 列出公式依赖记录 |
| `kn table-cond` | <src> <dst> <ref> <行> <列> on|off 单元格条件高亮标记 |
| `kn table-cond-rules` | <deck> 列出条件高亮规则 |
| `kn table-cond-rule` | <src> <dst> <阈值> [运算符] 添加条件高亮规则 |
| `kn table-cond` | <src> <dst> <ref> <行> <列> on|off 单元格条件高亮标记 |
| `kn table-move` | <src> <dst> <ref> <源行> <目标行> 移动表格行 |
| `kn table-move-col` | <src> <dst> <ident> <源列> <目标列> 移动表格列 |
| `kn chart` | <src> <dst> <ref> k=v... 图表类型/系列方向/图例 |
| `kn chart-props` | <deck.key> <ref> 查看图表字段 |
| `kn chart-data` | <src> <dst> <ref> 数据列表 批量改图表数值 |
| `kn chart-style` | <src> <dst> <ref> <序号> [--fill HEX] [--stroke HEX] [--opacity F] 图表系列样式 |
| `kn chart-axis` | <src> <dst> <ref> <value|category> [--color HEX] [--width F] 图表轴/网格线 |
| `kn slide` | <src> <dst> <slide:N> k=v... 幻灯片背景/渐变/占位符显隐 |
| `kn slide-props` | <deck.key> <slide:N> 查看幻灯片样式 |
| `kn doc` | <src> <dst> k=v... [--scale] 文档尺寸/页码/循环/自动播放/语言（--scale 等比缩放对象） |
| `kn doc-props` | <deck.key> 查看演示设置 |
| `kn build` | <src> <dst> <ident> k=v... 构建动画效果/时长/延迟/方向 |
| `kn build-order` | <src> <dst> <ident> <序号> 设置构建顺序 |
| `kn transition` | <src> <dst> <slide:N> k=v... 转场参数 |
| `kn link` | <src> <dst> <ref> <目标> 对象链接（URL/跳页/邮件/退出） |
| `kn link-get` | <deck.key> <ref> 读链接 |
| `kn comment-get` | <deck.key> <ref> 读批注 |
| `kn comment-set` | <src> <dst> <ref> <文本> 改批注 |
| `kn comment-add` | <src> <dst> <ref> <文本> 新建批注 |
| `kn dump` | <deck.key> [--page N] [--all] 结构化导出（JSON） |
| `kn diff` | <a.key> <b.key> 对象级差异 |
| `kn layout-add` | <src> <dst> <名字> 新建版式（复制现有） |
| `kn layouts` | <deck.key> 列出版式/母版（master:名字） |
| `kn media` | <src> <dst> <ref> k=v... 影片/音频播放属性 |
| `kn media-props` | <deck.key> <ref> 查看媒体字段 |
| `kn media-set` | <src> <dst> <ident> <文件> 替换影片/音频数据 |
| `kn columns` | <src> <dst> <ref> <列数> [间距] 文本分栏 |
| `kn list` | <src> <dst> <ref> <列表样式ident> 套用列表样式 |
| `kn info` | <deck.key> verify 的别名 |
| `kn help` | 显示本帮助 |
