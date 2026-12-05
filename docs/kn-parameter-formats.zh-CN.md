# kn 参数格式速查表

> 用途：kn 各命令的参数风格不统一，本文按「格式类型」归类，避免每次试错。
>
> 日期：2026-12-05
>
> 依据：今天逐条实测（75 条命令），踩坑记录见 `log.md`

---

## 一、四种格式类型（最容易踩的坑）

| 类型 | 长相 | 代表命令 |
|---|---|---|
| **① 双横线 flag** | `--color "#E63946"` | `set-text-style` / `text-style` / `para` / `columns` / `dropcap` / `set-table-fill` / `chart-style` / `chart-axis` |
| **② k=v 对（连字符）** | `text-color=#E63946` | `table-style` / `chart` / `set-table-border` / `set-shape-geometry` / `slide`（`bg=`） |
| **③ k=v 对（下划线）** | `font_size=20` | `set-style` |
| **④ 位置参数** | `7031029 1 1` | `set-table-fill` / `set-table-border` / `image-info` / `image-mask` / `table-cell` 等 |

**记忆口诀**：**文字类走双横线，表格/图表走连字符，样式池走了下划线，ident 类走位置。**

---

## 二、ref（对象引用）格式对照

| 格式 | 长相 | 用在哪些命令 |
|---|---|---|
| **纯数字 ident** | `7031029` | `set-table-fill` / `set-table-border` / `image-info` / `set-image` / `del-shape`（数字版） |
| **对象路径** | `slide:1/shape/1` | `text-style` / `para` / `columns` / `dropcap` / `shape-props` / `del-shape` / `image-mask` / `align` / `zorder` / `group` / `ungroup` |
| **`object:<ident>`** | `object:7031029` | `table-props` / `table-formulas` / `table-sort` / `table-move` / `raw` |
| **`chart:<ident>`** | `chart:2655295` | `chart-props` / `chart-style` / `chart-data` / `chart` |
| **`slide:N`** | `slide:1` | `slide-props` / `slide` |
| **页码（纯数字）** | `1` | `set-text-style` / `set-bg` / `dup-slide` / `del-slide` / `move-slide` / `change-layout` / `set-transition` / `add-build` |

---

## 三、常见错误与修正（实测记录）

| 错误写法 | 错误信息 | 正确写法 |
|---|---|---|
| `set-text-style … color=#E63946` | 未知参数 | `set-text-style … --color "#E63946"` |
| `set-style … "font-size=20"` | 不支持的属性 | `set-style … "font_size=20"` |
| `set-table-fill … object:7031029` | ident 不是整数 | `set-table-fill … 7031029` |
| `set-table-fill … 7031029 "#FFF2CC"` | 参数缺值 | `set-table-fill … 7031029 --body "#FFF2CC"` |
| `set-shape-geometry … 100 100 400 300` | 参数应为 x=... | `set-shape-geometry … x=100 y=100 w=400 h=300` |
| `add-slide … 2` | 用法（缺版式） | `add-slide … "仅标题"` |
| `del-shape … 1 slide:1/shape/1` | （2026-12-05 前）暂只支持顶层路径 | 已修复，现在可用 |
| `slide … hidden=false` | 未知幻灯片属性 | `slide … title-visible=false`（显隐属性名是 `title-visible`） |
| `chart-axis showLabels=on` | 用法 | `chart-axis` 只接受 `--color/--width/--opacity` |

---

## 四、特殊说明

### 4.1 `chart` 命令不在 `kn help` 里

`chart` 的用法提示只在**参数不足时**打印，`help` 列表里只有 `insert-chart`/`del-chart`/`set-chart`。

### 4.2 `build` 的 ref 是纯数字

`kn build <src> <dst> <build ident 纯数字> key=value...`（不是 `build:2653006`）。

### 4.3 `set-image` 用 data ident

`kn set-image … 1222514 图片路径`——`1222514` 是**图片 data 的 ident**（`kn images` 输出的），不是 drawable ident。

### 4.4 `media-set` 是替换不是改属性

`kn media-set <src> <dst> <ident> <文件>`——替换影片/音频数据，不改透明度/循环等。

---

## 五、维护说明

- 本文档随命令验证更新；新增命令时同步补表。
- 实测依据在 `log.md`（搜「验证通过」）。
- 字段级映射见 `docs/kn-field-map.zh-CN.md`。
