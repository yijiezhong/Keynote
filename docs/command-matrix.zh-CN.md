# kn 命令能力矩阵

> 版本：3.3.1（build 20261204221420）
> 命令数：151（`kn help` 全量）
> 本文档覆盖：76 个主要命令
> 更新：2026-12-04
>
> 完整清单见 `./bin/kn help`；本文档按「对象类型 + 功能」组织，聚焦常用操作。

## 一、按对象类型

### 幻灯片

| 操作 | 命令 |
|---|---|
| 列表 | `kn slides <deck> [--json] [--page N]` |
| 大纲 | `kn outline <deck> [--json]` |
| 增 | `kn add-slide <src> <dst> [--layout L]` |
| 删 | `kn del-slide <src> <dst> <页>` |
| 复制 | `kn dup-slide <src> <dst> <页>` |
| **调整页序** | `kn move-slide <src> <dst> <原页码> <目标页码>`（页序在 `ShowArchive.f3`，重排节点） |
| 改 | `kn slide <src> <dst> <页> k=v...` |
| 跳过 | `kn skip <src> <dst> <页>` / `skip-many` |

### 形状

| 操作 | 命令 |
|---|---|
| 列表 | `kn shapes <deck> [--json] [--page N]` |
| 增 | `kn insert-shape <src> <dst> <页> <x> <y> <宽> <高>` |
| 删 | `kn del-shape <src> <dst> <页> <路径>` |
| 复制 | `kn dup-shape <src> <dst> <页> <路径>` |
| 改 | `kn shape <src> <dst> <ref> k=v...` |
| 属性 | `kn shape-props <deck> <ref>` |
| 几何 | `kn set-shape-geometry <src> <dst> <页> <路径> [x= y= w= h=]` |
| 填充 | `kn set-shape / set-shape-fill` |
| 布尔 | `kn shape-boolean <src> <dst> <ref1> <ref2> <op>` |
| 分组 | `kn group / ungroup` |

### 表格

### 表格类命令的 ident 规则（实测）

| 命令 | 需要的 ident | 说明 |
|---|---|---|
| `table-style` | **TableModelArchive**（7031029） | 文字样式/填充 |
| `set-table-fill` | **TableModelArchive** | 表头/正文/交替行填充 |
| `set-table-border` | **TableModelArchive** | 边框颜色/宽度 |
| `del-table` | TableInfoArchive（7031026） | **会自动转换** |
| `table-cell` / `table-cells` | TableModelArchive | 读单元格 |

**规律**：**样式类用 TableModel，删除类用 TableInfo（自动转）**。

**验证**：
- `set-table-fill … 7031026` → `Error: "在页面上找不到表格 7031026"`
- `set-table-fill … 7031029` → ✅ 成功（表头变红）


| 操作 | 命令 |
|---|---|
| 列表 | `kn tables <deck> [--json]` |
| 增 | `kn insert-table <src> <dst> <页> <行> <列> <x> <y> <宽> <高>` |
| 删 | `kn del-table <src> <dst> <页> <ident>` |
| 结构 | `kn set-table-size` / `kn table` |
| 样式 | `kn set-table-border` / `set-table-fill` / `table-style` |
| 数据 | `kn set-cell` / `table-cell` / `table-cells` / `table-sort` |
| 格式 | `kn table-format` |
| 公式 | `kn table-formula` / `table-formulas` / `table-deps` |
| 条件 | `kn table-cond` / `table-cond-rules` / `table-cond-rule` |
| 行列 | `kn add-row` / `add-col` / `del-row` / `del-col` |
| 合并 | `kn merge-cells` |

### 图片

| 操作 | 命令 |
|---|---|
| 列表 | `kn images <deck> [--json] [--page N]` |
| 增 | `kn insert-image` / `insert-image-paste` |
| 删 | `kn del-image <src> <dst> <页> <ident>` |
| 复制 | `kn dup-image`（`dup-shape` 的别名） |
| 改 | `kn image <src> <dst> <ref> k=v...` |
| 信息 | `kn image-info` |

### 图表

| 操作 | 命令 |
|---|---|
| 列表 | `kn charts <deck> [--json]` |
| 增 | `kn insert-chart` |
| 删 | `kn del-chart <src> <dst> <页> <ident>` |
| 复制 | `kn dup-chart`（`dup-shape` 的别名） |
| 改 | `kn chart <src> <dst> <ref> k=v...` |
| 属性 | `kn chart-props` |
| 样式 | `kn chart-styles` |

### 文字

| 操作 | 命令 |
|---|---|
| 读 | `kn text` / `texts` / `text-get` |
| 写 | `kn set-text` / `text-set` |
| 样式 | `kn set-text-style` / `text-style` |
| 段落 | `kn para`（对齐/行距/缩进） |
| 替换 | `kn replace-text` |

### 演讲者备注

| 操作 | 命令 |
|---|---|
| 读 | `kn notes <deck> [页码] [--json]` |
| 写 | `kn set-note` / `append-note` |
| 检查 | `kn check-notes` |

### 构建/转场

| 操作 | 命令 |
|---|---|
| 列表 | `kn builds` / `transitions` |
| 增 | `kn add-build` |
| 改 | `kn set-build` / `build` |
| 顺序 | `kn build-order` |

### 画廊

| 操作 | 命令 |
|---|---|
| 列表 | `kn gallery` |
| 增 | `kn gallery-add` |
| 删 | `kn gallery-remove` |

## 二、按功能

### 文档

| 操作 | 命令 |
|---|---|
| 新建 | `kn new` |
| 属性 | `kn doc` |
| 主题色 | `kn theme-colors` |
| 样式 | `kn styles` / `set-style` |

### 验证/检查

| 命令 | 作用 |
|---|---|
| `kn verify [--json]` | IWA/段/对象统计 |
| `kn check [--json]` | 可解码性 + 引用完整性 |
| `kn diff [--json]` | 对象级差异 |
| `kn types [--json]` | 类型计数 |
| `kn stats [--json]` | 页数/字数 |
| `kn doctor` | 环境自检 |

### 导出

| 命令 | 作用 |
|---|---|
| `kn export-pdf` | 导出 PDF |
| `kn export-png` | 导出每页 PNG |

### 底层

| 命令 | 作用 |
|---|---|
| `kn list` | zip 条目 |
| `kn props` / `get` / `set` | 反射读写 |
| `kn schema` | proto 类型 |
| `kn edit` | IWA 字节替换 |
| `kn batch` | 批量处理 |

## 三、其他命令（矩阵补充）

### 对象操作

| 命令 | 作用 |
|---|---|
| `kn align` | 多对象对齐（左/右/上/下/居中） |
| `kn object` / `object-props` | 对象通用属性/锁定/题注 |
| `kn path` | 形状路径编辑 |
| `kn media` / `media-props` / `media-set` | 媒体对象 |
| `kn image-mask` | 图片遮罩 |
| `kn image-props` | 图片属性 |

### 文字进阶

| 命令 | 作用 |
|---|---|
| `kn columns` | 分栏 |
| `kn dropcap` | 首字下沉 |
| `kn tabs` | 制表位 |
| `kn list` | 列表（项目符号） |
| `kn comment-*` | 批注（get/set/add） |

### 图表进阶

| 命令 | 作用 |
|---|---|
| `kn chart-data` | 图表数据 |
| `kn chart-axis` | 坐标轴 |
| `kn chart-style` | 图表样式 |

### 幻灯片/母版

| 命令 | 作用 |
|---|---|
| `kn layouts` | 列出所有版式 |
| `kn layout-add` | 新建版式 |
| `kn change-layout` | 换版式 |
| `kn master` | 母版 |
| `kn change-layout` | 改版式 |

### 构建/动画

| 命令 | 作用 |
|---|---|
| `kn build` | 构建动画 |
| `kn builds-list` | 列出构建（`builds` 别名） |

### 链接/备注

| 命令 | 作用 |
|---|---|
| `kn link` / `link-get` / `links` | 链接 |
| `kn note` / `append-note` | 备注（`set-note` 别名） |

### 调试/底层

| 命令 | 作用 |
|---|---|
| `kn dump` | 导出对象字节 |
| `kn refs` | 引用关系 |
| `kn registry` | 类型注册表 |
| `kn get` | 按路径读字段 |
| `kn audit` | 审计 |
| `kn doc-props` | 文档属性 |
| `kn colors` | 颜色列表 |
| `kn info` | `verify` 别名 |
| `kn insert-image-paste` | 粘贴图片 |

## 四、依赖 Keynote 的命令（需要打开文件）

这些命令用 **AppleScript** 实现，需要 Keynote 打开源文件才能工作：

| 命令 | 原因 |
|---|---|
| `kn new` | 新建文档（Keynote 生成模板） |
| `kn add-slide` | 新页（Keynote 版式系统） |
| `kn change-layout` | 换版式（Keynote 版式系统） |
| `kn insert-image-paste` | 粘贴图片（剪贴板） |
| `kn insert-shape` | 插形状（AppleScript） |
| `kn export-pdf` / `export-png` | 导出（Keynote 渲染） |
| `kn dup-slide` | 复制页（AppleScript） |

**正确用法**：先 `open -a Keynote <文件>`，再跑命令。

**其余命令都是纯 IWA 操作**（不需要 Keynote 打开），例如：
- 读：`texts` / `shapes` / `tables` / `charts` / `slides` / `verify` / `check`
- 写：`set-text` / `chart` / `del-*` / `replace-text` / `shape` / `table-*`

## 五、ident 类型速查（避免选错）

**教训**：`comment-add` / `link` 都因为 ident 选错（用了 SlideArchive）而报「字段不存在」。

| 对象类型 | 典型 ident | 用途 |
|---|---|---|
| `KN.SlideArchive` | 1221862 | **页**（有 bodyPlaceholder / drawables_z_order） |
| `KN.PlaceholderArchive` | 1221895 | 占位符（标题/正文） |
| `TSWP.ShapeInfoArchive` | 1222502 | 形状 |
| `TSD.ImageArchive` | 1222514 | 图片 |
| `TST.TableInfoArchive` | 7031026 | 表格（drawable） |
| `TST.TableModelArchive` | 7031029 | 表格模型（`kn tables` 列的是这个） |
| `TSCH.ChartDrawableArchive` | 2655295 | 图表 |

**确认类型的方法**：
```bash
kn props deck.key object:<ident>       # 看字段名（bodyPlaceholder = SlideArchive）
kn shapes deck.key --page 1            # 列形状（带类型）
kn tables deck.key                     # 表格 ident
```

**哪些命令要什么类型**：

| 命令 | 需要的类型 |
|---|---|
| `comment-add` / `link` | **形状 / 占位符 / 图片**（不是 SlideArchive） |
| `chart` / `chart-props` | `ChartDrawableArchive` |
| `table-*` | `TableInfoArchive` 或 `TableModelArchive` |
| `shape` / `shape-props` | `ShapeInfoArchive` |
| `text-get` / `text-style` | 文本存储 / 形状 |

### 表格命令的参数格式（实测汇总）

| 格式 | 命令 |
|---|---|
| **裸 ident**（7031029） | `table-style` / `set-table-fill` / `set-table-border` / `set-table-size` |
| **ref 字符串**（object:7031029） | `table-sort` / `table-cell` / `table-cells` / `table-formula` / `table-formulas` |
| **自动转换** | `del-table`（TableModel → TableInfo） |

**实测验证**：
- `table-sort … 7031029` → `Error: "无法解析 ref"`
- `table-sort … object:7031029` → ✅ 成功
- `table-formula … object:7031029 5 2 sum 1 1 4 1` → ✅ R5C2 = 69


## 附：字段映射与逆向

| 命令 | 说明 |
|---|---|
| `kn raw <deck> <ref>` | 对象原始 protobuf 字段树 |
| `kn set-raw <deck> <out> <ref> <路径>=<值>` | 直接改原始字段（支持 `--all`、`[n]`、f32） |
| `kn field-map [关键字] [--json]` | **字段映射表**：属性 → 对象 → 字段号（含已排除位置） |

详细字段说明见 `docs/kn-field-map.zh-CN.md`；Keynote 模块反编译见 `docs/rea-keynote-modules.zh-CN.md`。
