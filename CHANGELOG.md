# 变更日志

## 3.1.0（2026-12-01）

### 新增：反射内核与任意属性读写

- 编译期嵌入 protobuf descriptor（1074 个 message / 5780 个字段）
- `kn schema`：列出类型、字段、枚举取值
- `kn refs`：统一对象索引（`slide:N/shape:P`、`table:IDENT`、`master:N`）
- `kn props` / `kn get` / `kn set`：任意字段读写，写后自动读回自检
- `kn check`：对象可解码性 + 引用完整性（`--strict` 严格模式）
- `kn dump` / `kn diff`：结构化导出与对象级差异

### 新增：对象语义命令

| 对象 | 命令 |
|---|---|
| 文本 | `text-get` `text-set` `text-style` `para` `columns` `list` `tabs` `dropcap` |
| 形状 | `shape` `shape-props` `path` |
| 图像 | `image` `image-props` `image-mask` |
| 表格 | `table` `table-props` `table-style` |
| 图表 | `chart` `chart-props` `chart-data` |
| 幻灯片 | `slide` `slide-props` |
| 文档 | `doc` `doc-props` |
| 动画/转场 | `build` `transition` |
| 链接/批注 | `link` `link-get` `comment-add` `comment-get` `comment-set` |
| 对象通用 | `object` `object-props` |
| 媒体 | `media` `media-props` |
| 母版/主题 | `layouts` `theme-colors` |

### 修复

- `TSP.Color.model` 缺失导致 Keynote 判定文件损坏：颜色简写现在自动补 `model=rgb`
- 样式复制后未注册进 `StylesheetArchive` 导致 Keynote 崩溃：改为复制+注册（形状/文本/图像），表格样式改为直接改原对象
- `get_path` 对 repeated 字段整列表读取报错
- 引用字段默认值 0 被误当成有效 ident

### 回滚（已验证不可行）

- 竖排文字：单改标志位会让 Keynote 崩溃
- 主题色写入：改色值导致文件打不开

### 测试与文档

- `tests/` 15 个测试文件，覆盖反射、对象、文本、形状、图像、表格、图表、幻灯片、文档、动画、链接、批注、媒体、母版、主题、导出
- `scripts/keynote-open-check.sh`：非阻塞 Keynote 验证（崩溃自动重启重试）
- `docs/kn-coverage.zh-CN.md`：207 个检查器面板 → 能力映射与不可达边界
- `log.md`：按对象追加的实现日志

### 已知限制

图表坐标轴/数据标签/系列样式/3D、表格逐格数字格式、条件高亮、排序、公式、3D 对象、实时视频、新建版式、换主题。详见覆盖率审计的「技术边界」章节。
