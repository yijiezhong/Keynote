# kn 读取能力清单

> 想读什么，先查这张表。最后更新：2026-12-03

## 文档级

| 想读什么 | 命令 | 备注 |
|---|---|---|
| 文件里有哪些 zip 条目 | `kn list <deck>` | |
| IWA/段/对象/slides 统计 | `kn verify <deck>` | |
| 对象类型计数 | `kn types <deck> [条数]` | 默认全量 |
| IWA 类型注册表 | `kn registry [模块\|关键字]` | 支持 `TSCE` 或 `Formula` |
| protobuf 类型与字段 | `kn schema [包\|类型] [--json]` | |
| 两个 deck 的差异 | `kn diff <a> <b> [--type X] [--page N]` | |
| 文档全字段 | `kn doc-props <deck>` | |

## 页面级

| 想读什么 | 命令 | 备注 |
|---|---|---|
| 每页标题/正文 | `kn outline <deck> [--json]` | |
| 版式/母版列表 | `kn layouts <deck>` | |
| 单页样式属性 | `kn slide-props <deck> <slide:N>` | |
| 转场 | `kn transitions <deck> [--json]` | |
| 构建动画 | `kn builds <deck> [--json]` | |

## 文字

| 想读什么 | 命令 | 备注 |
|---|---|---|
| 文档里所有可见字符串 | `kn text <deck> [关键字]` | 每满足条件的文件只显示前 15 条 |
| 同上（带行号/字段深度） | `kn texts <deck> [关键字]` | |
| 某个文本对象的属性 | `kn props <deck> <ref>` | ref 如 `slide:1/title` |
| 演讲者备注 | `kn notes <deck> [页码] [--json]` | 全部或指定页 |

## 表格

| 想读什么 | 命令 | 备注 |
|---|---|---|
| 表格列表 | `kn tables <deck> [--json]` | 行列数 + 名字 |
| 单元格数值（全部） | `kn table-cells <deck> <ref> [--json]` | 数字准确；文本能读但同列可能重复 |
| 单个单元格 | `kn table-cell <deck> <ref> <行> <列> [--json]` | 行列从 1 开始 |
| 表格所有文字 | `kn table-text <deck> [--json]` | 不带行列位置 |
| 表格全字段 | `kn table-props <deck> <ref>` | |
| 公式 | `kn table-formulas <deck> <ref>` | |
| 公式依赖 | `kn table-deps <deck>` | |
| 条件高亮规则 | `kn table-cond-rules <deck>` | |

## 图表

| 想读什么 | 命令 | 备注 |
|---|---|---|
| 图表列表 + 数据 | `kn charts <deck> [--json]` | 行列名 + 数值都完整 |
| 图表段落样式池 | `kn chart-styles <deck> <ref>` | 25 条预设样式 |

## 图片与形状

| 想读什么 | 命令 | 备注 |
|---|---|---|
| 图片列表 | `kn images <deck> [--json]` | |
| 单张图片信息 | `kn image-info <deck> <ident>` | data 字节 + 编码尺寸 |
| 图片画廊 | `kn gallery <deck>` | 画廊条目 ident |
| 形状全字段 | `kn props <deck> <ref>` | ref 如 `slide:1/shape:0` |

## 链接与备注

| 想读什么 | 命令 | 备注 |
|---|---|---|
| 超链接 | `kn links <deck> [--json]` | |
| 演讲者备注 | `kn notes <deck> [页码] [--json]` | 全部或指定页 |
| 备注完整性检查 | `kn check-notes <deck>` | |

## 已知缺口

| 想读什么 | 现状 |
|---|---|
| 文本格的精确文字 | 能读出文字，但 key→string 映射不精确（同列可能重复）。替代：`table-text` |
| 单元格的「行列位置 → 文字」 | 没有直接命令。可用 `table-cells` 看有哪些格、`table-text` 看有哪些字 |
| 图表文字元素与样式索引的对应 | 需自己试（idx 0-4 实测影响数据标签） |
| **已有 deck 里插入形状** | ❌ **没有 `insert-shape` 命令**（只能插入图片）。需要构造完整的 `TSD.ShapeArchive` + 注册样式表，工程量大 |
| 图片的位置/尺寸 | ⚠️ `image … x=/y=/w=/h=` 写入成功但渲染不认（见 write-capabilities） |

### 列出各类对象

| 想查什么 | 命令 |
|---|---|
| 所有幻灯片 | `kn slides 文件.key [--json]` |
| 所有形状（含位置尺寸） | `kn shapes 文件.key [--json]` |
| 第 N 页的图片 | `kn images 文件.key --page N` |
| 所有图片（含母版/孤儿） | `kn images 文件.key` |
| 所有表格 | `kn tables 文件.key` |
| 所有图表 | `kn charts 文件.key` |

