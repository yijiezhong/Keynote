# kn 命令的 ref 与 ident 格式速查表

> 建立：2026-12-05
> 来源：整夜逐命令实测（122 个提交的验证记录，见 `log.md`）
> 用途：**kn 最大的使用障碍是「同一个对象，不同命令要不同格式的引用」**——这张表就是答案

---

## 一、五种格式，一眼分清

kn 的命令共有 **5 种**引用格式，用错就报错（而且报错信息往往不直观）：

| 格式 | 长相 | 典型报错 |
|---|---|---|
| **纯数字 ident** | `7031029` | 「ident 不是整数」（你传了 `object:`）或「无法解析 ref」（你传了路径） |
| **`object:<ident>`** | `object:7031029` | 「无法解析 ref：7031029」 |
| **整数页码** | `1` | 「页码不是整数」（你传了 `slide:1`） |
| **整数页码 + 无前缀路径** | `1 image/3` | 「第 1 页 image 路径不存在：1」 |
| **对象路径** | `slide:1/title` | 「无法解析 ref：1」 |

---

## 二、按命令归类（照抄就行）

### 2.1 纯数字 ident

```bash
kn set-cell      deck.key out.key 7031029 2 1 99
kn add-row       deck.key out.key 7031029 2
kn del-row       deck.key out.key 7031029 2
kn add-col       deck.key out.key 7031029 2
kn del-col       deck.key out.key 7031029 2
kn merge-cells   deck.key out.key 7031029 1 1 1 2
kn set-table-size deck.key out.key 7031029 --row-height 64 --col-width 200
kn set-table-border deck.key out.key 7031029 color=#FF0000 width=4
kn table-move-col deck.key out.key 7031029 2 1
kn image-info    deck.key 1222514
kn set-image     deck.key out.key 1222514 "新图.png"
kn set-color     deck.key out.key 1 "#FF0000"
kn set-style     deck.key out.key 1221163 font_size=48
```

### 2.2 `object:<ident>`

```bash
kn table-format  deck.key out.key object:7031029 2 1 currency
kn table-formula deck.key out.key object:7031029 2 1 sum 1 1 1 2
kn table-style   deck.key out.key object:7031029 text-size=18 text-color="#007AFF"
kn set-table-fill deck.key out.key object:7031029 --body "#E8F0FE"
kn table-move    deck.key out.key object:7031029 2 1
kn table-sort    deck.key out.key object:7031029 1 asc
kn table-props   deck.key object:7031029
```

### 2.3 整数页码

```bash
kn align        deck.key out.key slide:1 center    # ⚠️ 这个是 slide:N，见 2.5
kn para         deck.key out.key 1 --align center
kn list         deck.key out.key 1 1222144
kn set-text-style deck.key out.key 1 title --size 60
kn columns      deck.key out.key 1 2
kn dropcap      deck.key out.key 1 on 3
kn skip         deck.key out.key 1
kn set-bg       deck.key out.key 1 "#F5F5F7"
kn dup-slide    deck.key out.key 1
kn del-slide    deck.key out.key 1
kn move-slide   deck.key out.key 2 1
kn change-layout deck.key out.key 1 "标题与项目符号"
```

### 2.4 整数页码 + 无前缀路径

```bash
kn dup-shape    deck.key out.key 1 image/3
kn del-shape    deck.key out.key 1 image/3
kn group        deck.key out.key 1 image/3,image/4
kn ungroup      deck.key out.key 1 group/3
kn set-shape-geometry deck.key out.key 1 image/3 x=200 y=200
```

### 2.5 对象路径（`slide:N/...` 或 `chart:N`）

```bash
kn object-props deck.key slide:1/title
kn text-get     deck.key slide:1/title
kn text-set     deck.key out.key slide:1/title "新标题"
kn link-get     deck.key slide:1/title
kn comment-add  deck.key out.key slide:1/title "批注"
kn comment-get  deck.key slide:1/title
kn image-props  deck.key slide:1/image/3
kn image-mask   deck.key out.key slide:1/image/3 50 50 200 150
kn align        deck.key out.key slide:1 center
kn zorder       deck.key out.key slide:1/image/4 front
kn chart-data   deck.key out.key chart:2655295 "0:0=12"
kn chart-axis   deck.key out.key chart:2655295 value --color "#FF0000"
kn chart-style  deck.key out.key chart:2655295 0 --fill "#FF0000"
kn chart-styles deck.key chart:2655295
```

### 2.6 页码 + title/body（拼音命令专用）

```bash
kn text-style   deck.key out.key slide:1/body --size 60 --bold
kn set-text-color deck.key out.key 1 title "#E63946"
kn set-note     deck.key out.key 1 "备注"
kn append-note  deck.key out.key 1 "追加"
```

---

## 三、最容易踩的五个坑

### 坑 1：`set-cell` 要数字，`table-format` 要 `object:`

```bash
kn set-cell      … 7031029 2 1 99        # ✅ 数字
kn table-format  … object:7031029 2 1 currency   # ✅ object: 前缀
```

### 坑 2：`set-color` 的序号从 **1** 起，`theme-colors` 的输出从 **0** 起

```bash
kn set-color … 1 "#FF0000"    # 改的是第 0 个颜色
kn theme-colors               # 输出 0  #FF0000
```

### 坑 3：`align` 要 `slide:N`，`para` 要整数页码

```bash
kn align … slide:1 center   # ✅
kn para  … 1 --align center # ✅
```

### 坑 4：`insert-image` 的报错看不出「文件不存在」

```
execution error: 不能将"«class sipo» of missing value"设置为"{100.0, 100.0}"。(-10006)
```

**真正原因**：图片路径不存在。**对策**：先 `ls` 确认。

### 坑 5：`insert-table` / `insert-chart` / `insert-text` 参数个数多

```bash
kn insert-table deck.key out.key 1 3 2 200 400 500 300   # 9 个参数
kn insert-chart deck.key out.key 1 200 400 600 400       # 7 个参数
kn insert-text  deck.key out.key 1 100 500 600 200 "文字" # 8 个参数
```

---

## 四、怎么快速查一个命令该用哪种格式

1. **先跑不带参数**：`kn <命令>` 会打印用法（kn 的用法信息比 help 详细）
2. **看报错信息里的示例**：kn 的报错常带示例，如
   `无法解析 ref：7031029（示例 slide:3/shape:0）`——这就是告诉你该用什么格式
3. **`kn refs` 查对象路径**、**`kn styles` 查样式 ident**、**`kn tables`/`kn charts` 查对象 ident**

```bash
kn refs   deck.key   # → slide:1/title  ident=1221886
kn styles deck.key   # → 1221163  段落  chart-0-paragraphStyle_27
kn tables deck.key   # → ident=1222729  3 行 × 3 列
```

---

## 五、读写不一致的四个已知问题（机制已定位，未修）

| 问题 | 现象 | 反编译定位的真相 |
|---|---|---|
| ~~`set-link` → `links`~~ | ✅ **2026-12-05 已修**：`links` 加路径 2（按对象类型算 depth，走 depth 层 `f1` 后读 `f4`） | — |
| `table-cond` → `table-cond-rules` | 写入成功但读不到 | 条件高亮 = **`ConditionalStyleSetArchive`**（按 cellID），`table-cond` 写了别处 |
| `chart … title="文字"` | 只开关显示，不设文字 | 标题文字是 **属性 `0x464`**，`title=` 只写了可见性 `f10000.f21` |
| `table-text` | 读不到数字单元格 | 只读文本格，数字走 `table-cells` |
