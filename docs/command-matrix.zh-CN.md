# kn 命令能力矩阵

> 版本：3.3.0
> 命令数：146（`kn help` 全量）
> 本文档覆盖：74 个主要命令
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
