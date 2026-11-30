# kn 4.0 改造 backlog：命令行改 Keynote 全部对象属性

> 文档版本：1.0
>
> 日期：2026-12-01
>
> 适用：kn 3.0.1（57 条命令）→ kn 4.0
>
> 依据：Mac 版《Keynote 讲演使用手册》目录 ＋ Keynote.app 内 204 个带本地化标签的检查器面板 ＋ 本仓库 proto（1074 个 message / 5780 个字段）
>
> 状态：调研完成，P0 地基已做技术验证

---

## 一、目标与「完成」的定义

### 1.1 目标

用命令行修改 Keynote 演示文稿中**任意组件/对象的任意属性**，且修改后的 `.key` 能被 Keynote 正常打开、正常显示、正常播放。

### 1.2 能力模型：三层

| 层 | 名称 | 回答的问题 | 覆盖面 |
|---|---|---|---|
| L0 | 反射内核 | 任意 protobuf 字段能不能读写 | proto 里的 5780 个字段 |
| L1 | 对象寻址 | 怎么指到某个对象、某个属性 | 所有对象类型 |
| L2 | 语义命令 | 常见操作怎么一行搞定 | 高频场景 |

「全部属性」= L0 可达 **且** L1 可寻址 **且** 写回后 Keynote 认可。三者缺一不算完成。

### 1.3 验收标准（DoD）

| 编号 | 标准 | 验证方式 |
|---|---|---|
| D1 | 任一 proto 字段可读 | `kn props` 输出里能看到该字段当前值 |
| D2 | 任一标量/枚举/结构体字段可写 | 写入 → 重读一致 → Keynote 打开无报错 |
| D3 | 未知字段不丢失 | 写回后文件里 Keynote 新增字段原样保留 |
| D4 | 对象图完整 | `kn check` 通过：引用目标存在、父子关系闭合 |
| D5 | 属性覆盖率 | 检查器面板里每个可编辑控件都有对应操作（逐面板核对） |
| D6 | 幂等 | 同值重复写，输出字节稳定（除时间戳类字段） |

---

## 二、现状盘点

### 2.1 已有能力

57 条命令，分 8 组：查看分析 17、文字/备注 6、颜色/形状 9、表格 9、图表/图片/链接/动画 9、页面结构 5、批量 1、从零创建 1。

单看数量不少，但**属性覆盖的深度很浅**：

| 域 | 现有命令能改的 | 看不到的 |
|---|---|---|
| 文字 | 仅 `title` / `body` 两个占位符的文本、颜色、字号、粗斜 | 任意文本框、字体族、下划线/删除线/描边/高亮/阴影、段落对齐、缩进、行距、制表位、分栏、列表、首字下沉、大小写、基线 |
| 形状 | 填充纯色、x/y/w/h/角度、复制/删除/打组 | 渐变/图像填充、描边（颜色/粗细/线型/端点/箭头）、阴影（4 种）、倒影、透明度、圆角、多边形边数、星形点数、路径顶点、合并/拆分 |
| 图片 | 替换图片数据 | 遮罩/裁剪、圆角、即时 Alpha、图像调整（曝光/对比度/饱和度/色温/锐度/晕影）、画廊 |
| 媒体 | 无 | 起止时间、海报帧、循环、音量、自动播放、跨页播放、播放按钮样式 |
| 表格 | 单元格值、增删行列、尺寸、整体边框、底色、合并 | 单元格数字/日期/货币格式、条件高亮、排序、公式、交替行色、表头表尾行数、标题/题注 |
| 图表 | 改数据值 | 类型、系列、轴（刻度/网格/标签）、图例、数据标签、趋势线、误差线、3D 场景、样式 |
| 页面 | 背景纯色、版式、增删/复制/跳过、转场（效果+时长） | 渐变/图像/动态背景、页面边框、页码显示、占位符显隐、母版对象分层、转场全部参数 |
| 文档 | 新建时选主题/版式 | 幻灯片尺寸、作者、语言、演示设置、密码 |
| 动画 | 添加构件、时长、自动 | 效果、方向、顺序、路径、动作动画 |
| 链接 | 对象 URL | 幻灯片跳转、邮件、退出放映、文字局部链接 |
| 批注 | 无 | 读、写、定位、作者 |

### 2.2 覆盖率估算

Keynote 检查器共 **204 个带本地化标签的面板**（实测），可编辑控件去重后约 **500–600 个语义属性**。

现有命令覆盖约 **60 个**，即 **10%–15%**。

### 2.3 真实对象构成（样例实测）

以 `LiquidGlass模板-4C培训设计系统.key` 为例，1856 个对象：

| 数量 | 类型 | 说明 |
|---:|---|---|
| 652 | `TSWP.StorageArchive` | 文本存储（真正的字） |
| 560 | `TSWP.ShapeInfoArchive` | 形状/文本框（新版合一类型） |
| 246 | `TSWP.ParagraphStyleArchive` | 段落样式 |
| 185 | `TSWP.ShapeStyleArchive` | 形状样式 |
| 78 | `KN.PlaceholderArchive` | 占位符 |
| 23 | `KN.SlideArchive` / SlideNode | 幻灯片 |
| 14 | `KN.NoteArchive` | 演讲者备注 |
| 9 | `KN.SlideStyleArchive` | 幻灯片样式 |

**结论**：现代 Keynote 把「形状」和「文本」合并进 `TSWP.ShapeInfoArchive`，所以属性引擎必须按**字段**工作，不能按「对象类名」硬编码。这是选反射路线的直接原因。

---

## 三、架构方案

### 3.1 为什么必须走反射

| 方案 | 覆盖 | 工作量 | 判定 |
|---|---|---|---|
| A. 每属性写一条命令 | 只有写了的才有 | 线性爆炸（500+ 属性） | ✗ |
| B. 每对象类型写解析器 | 中 | 大，且新类型要重写 | ✗ |
| C. 运行时反射（protobuf 描述符） | 全部字段 | 一次投入，后续免费 | ✓ |

方案 C 已验证可行（见第九节）。核心是 `prost-reflect` + 编译期嵌入的 `FileDescriptorSet`。

### 3.2 模块划分

```
src/
├── reflect.rs     新增：DescriptorPool 单例、字段路径解析、DynamicMessage 读写、JSON 序列化
├── addr.rs        新增：对象寻址（slide:3/shape:2 → ident + 类型）
├── object.rs      新增：对象图（父子、引用、页码映射）
├── propcmd.rs     新增：schema / props / get / set / dump / diff / check
├── write.rs       扩展：按 ident 回写单个对象（保留未知字段）
├── schema.rs      保留：type-id ↔ 全名
└── main.rs        扩展：命令分发
```

### 3.3 寻址语法

```
<ref>  ::= doc | slide:N | slide:N/<obj> | master:NAME | layout:NAME | theme
<obj>  ::= shape:P | text:N | image:IDENT | table:IDENT | chart:IDENT
         | movie:IDENT | group:P | comment:IDENT | build:IDENT
<P>    ::= 0 基路径，如 2 或 2/1（沿用现有形状路径约定）
<path> ::= proto 字段路径，snake_case，嵌套用 .，repeated 用 [i]
```

示例：

```bash
kn props deck.key slide:3/shape:2
kn get   deck.key slide:3/shape:2 geometry.position.x
kn set   in.key out.key slide:3/shape:2 geometry.size.width=640
kn set   in.key out.key slide:3/shape:2 fill.color=#FF0000 opacity=0.8
```

### 3.4 写回流水线

```
解析 ref → ident
  → DynamicMessage::decode(类型, 字节)
  → 解析 path（字段名/序号，含 repeated 下标）
  → 值转换（#RRGGBB→TSP.Color，枚举名→整数，"1.2"→float）
  → set_field
  → encode_to_vec（未知字段自动保留）
  → 回写段（iwa::repack）
  → 自检：重解码、比对改动字段、扫描引用完整性
```

### 3.5 命令设计（L0 + L1）

| 命令 | 作用 | 只读 |
|---|---|---|
| `kn schema [--type T] [--json]` | 列类型、字段、枚举值 | ✓ |
| `kn refs <deck>` | 统一对象索引（ref / ident / 类型 / 页码 / 名称） | ✓ |
| `kn props <deck> <ref> [--depth N] [--json]` | 对象全部字段现值 | ✓ |
| `kn get <deck> <ref> <path>` | 单字段 | ✓ |
| `kn set <src> <dst> <ref> <path=value>...` | 批量写 | ✗ |
| `kn patch <src> <dst> <ref> <json>` | JSON 批量写（含嵌套） | ✗ |
| `kn dump <deck> [--json]` | 整份结构化导出 | ✓ |
| `kn diff <a> <b>` | 结构化差异 | ✓ |
| `kn check <deck>` | 对象图/引用完整性 | ✓ |

### 3.6 与现有命令的关系

现有 57 条命令**保留**，作为 L2 语义层。它们内部逐步改走反射内核，行为不变。

---

## 四、对象清单与总览矩阵

### 4.1 对象清单

**文档级**

1. 文档
2. 主题
3. 母版幻灯片
4. 幻灯片版式
5. 演示设置

**幻灯片级**

6. 幻灯片
7. 幻灯片背景
8. 转场
9. 演讲者备注
10. 幻灯片编号
11. 构建顺序

**内容对象**

12. 文本框 / 占位符（标题、正文、题注、说明）
13. 形状（含线条、箭头、连接线、自由绘制、多边形、星形）
14. 图像（含图像画廊）
15. 影片 / 音频
16. 实时视频
17. 3D 对象
18. 网页视频
19. 数学方程
20. 表格
21. 图表（含交互式图表）
22. 组
23. 批注
24. 链接（对象级 / 文字级）
25. 书签

### 4.2 总览矩阵

图例：● 完整　◐ 部分　○ 缺失　— 不适用

| 对象 | 几何 | 填充 | 描边 | 阴影/倒影 | 透明度 | 文字 | 交互 | 专属属性 |
|---|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|
| 文本框 | ◐ | ◐ | ○ | ○ | ○ | ◐ | ◐ | ○ |
| 形状 | ◐ | ◐ | ○ | ○ | ○ | ◐ | ◐ | ○ |
| 线条/箭头 | ◐ | — | ○ | ○ | ○ | — | ○ | ○ |
| 图像 | ◐ | ○ | ○ | ○ | ○ | — | ◐ | ○ |
| 影片/音频 | ◐ | ○ | ○ | ○ | ○ | — | ○ | ○ |
| 实时视频 | ○ | ○ | ○ | ○ | ○ | — | ○ | ○ |
| 3D 对象 | ○ | — | — | ○ | ○ | — | ○ | ○ |
| 表格 | ◐ | ◐ | ◐ | ○ | ○ | ◐ | ○ | ○ |
| 图表 | ◐ | ○ | ○ | ○ | ○ | ○ | ○ | ○ |
| 组 | ◐ | — | — | — | ○ | — | ○ | ○ |
| 幻灯片 | — | ◐ | ○ | — | — | — | ○ | ◐ |
| 文档 | — | — | — | — | — | — | — | ○ |
| 动画/转场 | — | — | — | — | — | — | — | ○ |
| 母版/主题 | — | — | — | — | — | — | — | ○ |

---

## 五、属性矩阵（分对象）

### 5.1 文本框 / 文字（含标题、正文、题注、说明）

| 属性组 | 属性项 | 现状 | 目标路径示例 |
|---|---|---|---|
| 内容 | 任意文本框文本、局部替换 | ◐ 仅 title/body | `text:N.storage.text` |
| 字符 | 字体族 / 字号 / 粗 / 斜 | ◐ | `style.char_properties.font_name`、`font_size`、`bold`、`italic` |
| 字符 | 下划线 / 删除线 / 颜色 / 高亮 | ○ | `underline`、`strikethru`、`font_color`、`background_color` |
| 字符 | 描边（颜色+宽度） / 阴影 | ○ | `outline`、`outline_color`、`shadow` |
| 字符 | 字距 / 基线 / 上标下标 / 大小写 / 连字 | ○ | `tracking`、`baseline_shift`、`superscript`、`capitalization`、`ligatures` |
| 段落 | 对齐 / 行距 / 段前段后 / 缩进 | ○ | `alignment`、`line_spacing`、`space_before`、`left_indent` |
| 段落 | 制表位 / 分栏 / 断行控制 / 孤行控制 | ○ | `tabs`、`columns`、`keep_lines_together`、`widow_control` |
| 列表 | 项目符号 / 编号 / 层级 | ○ | `list_style` |
| 特殊 | 首字下沉 / 竖排 / 拼音 / 文字分栏 | ○ | `drop_cap`、`writing_direction` |
| 对象 | 内边距 / 边框 / 填充 / 自动调整大小 | ○ | `text_inset`、`stroke`、`fill`、`shrink_to_fit` |
| 交互 | 链接 / 无障碍描述 / 批注 | ○ | `hyperlink_url`、`accessibility_description`、`comment` |

### 5.2 形状 / 线条

| 属性组 | 属性项 | 现状 | 路径示例 |
|---|---|---|---|
| 几何 | x / y / w / h / 旋转 / 翻转 | ◐ 无翻转 | `geometry.*`、`flags` |
| 填充 | 无 / 纯色 / 渐变（线性、径向）/ 图像 / 高级 | ◐ 仅纯色 | `style.fill` |
| 描边 | 颜色 / 宽度 / 线型 / 端点 / 箭头 / 边框位置 | ○ | `style.stroke`、`head_line_end`、`tail_line_end` |
| 效果 | 阴影（投影/接触/曲线/简单）/ 倒影 / 透明度 | ○ | `style.shadow`、`style.reflection`、`opacity` |
| 几何参数 | 圆角半径 / 多边形边数 / 星形点数 | ○ | `pathsource` 相关字段 |
| 路径 | 顶点增删改 / 贝塞尔控制点 | ○ | `pathsource.path` |
| 组合 | 打组 / 拆组 / 相交 / 拆分 | ◐ 仅打组/拆组 | `group`、`boolean` |
| 样式 | 27 种对象样式套用 | ○ | `style` → `ShapeStyleArchive` |

### 5.3 图像

| 属性组 | 属性项 | 现状 | 路径示例 |
|---|---|---|---|
| 数据 | 替换 / 原图 / 缩略图 | ● 替换 | `data`、`originalData` |
| 遮罩 | 遮罩形状 / 圆角 / 即时 Alpha | ○ | `mask`、`instantAlphaPath` |
| 调整 | 曝光 / 对比度 / 饱和度 / 色温 / 锐度 / 晕影 / 高光 / 阴影 | ○ | `imageAdjustments` |
| 外观 | 边框 / 阴影 / 倒影 / 透明度 | ○ | `style` |
| 画廊 | 多图列表 / 标题 / 说明 / 每页显示 | ○ | `Gallery` 系列 archive |

### 5.4 影片 / 音频 / 实时视频 / 3D

| 属性组 | 属性项 | 现状 | 路径示例 |
|---|---|---|---|
| 播放 | 开始 / 停止时间 / 海报帧 / 循环 / 音量 | ○ | `startTime`、`endTime`、`posterTime`、`loop_option`、`volume` |
| 播放 | 自动播放 / 跨页播放 / 静音 / 播放中显示控制 | ○ | `autoPlay`、`playsAcrossSlides`、`flags` |
| 媒体 | 替换影片/音频数据 | ○ | `movieData` |
| 实时视频 | 来源 / 缩放 / 遮罩 / 背景填充 | ○ | `LiveVideoInfo`、`LiveVideoSource` |
| 3D | 嵌入动画 / 视角 | ○ | `Object3DEmbeddedAnimation` |

### 5.5 表格

| 属性组 | 属性项 | 现状 | 路径示例 |
|---|---|---|---|
| 结构 | 行列数 / 行列宽高 / 移动行列 | ● | 已有 `add/del-row/col`、`set-table-size` |
| 结构 | 合并 / 取消合并 | ● | `merge-cells` |
| 外观 | 外框 / 网格线 / 交替行色 / 表头表尾填充 | ◐ | `set-table-border`、`set-table-fill` |
| 外观 | 单元格边框（逐边）/ 单元格填充 | ○ | `CellBorderArchive` |
| 数据 | 值 / 公式 | ◐ 仅值 | `CellValueArchive` |
| 格式 | 数字 / 货币 / 百分比 / 分数 / 科学 / 日期 / 时长 / 自定义 | ○ | `CellFormatArchive` |
| 格式 | 小数位 / 千分位 / 前后缀 / 多语言数字 | ○ | 同上 |
| 条件 | 条件高亮（大于/小于/介于/文本包含…） | ○ | `ConditionalStyleArchive` |
| 内容 | 排序（升/降/多列） | ○ | 需重排数据 |
| 文本 | 单元格字体 / 字号 / 颜色 / 对齐 | ◐ | `set-cell` 只改值 |
| 结构 | 标题 / 题注 / 表头行数 / 表尾行数 | ◐ 仅填充参数 | `TST.TableModelArchive` |

### 5.6 图表

| 属性组 | 属性项 | 现状 | 路径示例 |
|---|---|---|---|
| 数据 | 系列值 / 类别名 | ◐ 仅值 | `set-chart` |
| 类型 | 柱 / 条 / 折线 / 面积 / 饼 / 环 / 散点 / 气泡 / 雷达 / 股价 | ○ | `chart_type`、`preset` |
| 轴 | 值轴 / 类别轴 / 次轴；刻度 / 最小最大 / 网格线 / 标签角度 | ○ | `axis` 系列 archive |
| 图例 | 位置 / 样式 / 字体 | ○ | `legend` |
| 标签 | 数据标签位置 / 格式 / 小数 / 前后缀 / 科学计数 | ○ | `series` 内 label 配置 |
| 系列 | 填充 / 描边 / 数据符号 / 连线 / 堆叠 | ○ | `series` |
| 高级 | 趋势线 / 误差线 / 参考线 / 3D 场景 / 圆角 / 气泡选项 | ○ | 各自 archive |
| 外观 | 背景 / 边框 / 阴影 / 字体 / 样式 | ○ | `style` |
| 交互 | 放映时按系列/类别显示 | ○ | `InteractiveChart` |

### 5.7 幻灯片 / 文档 / 母版

| 对象 | 属性组 | 现状 | 路径示例 |
|---|---|---|---|
| 幻灯片 | 背景：无 / 纯色 / 渐变 / 图像 / 动态 | ◐ 仅纯色 | `SlideStylePropertiesArchive.background` |
| 幻灯片 | 边框 / 页码显示 / 占位符显隐 / 跳过 | ◐ | `show_slide_number`、`skip` |
| 幻灯片 | 版式 / 母版对象分层 | ◐ | `change-layout` |
| 幻灯片 | 演讲者备注 / 构建顺序 | ◐ | `NoteArchive`、`BuildOrder` |
| 转场 | 效果 / 时长 / 自动 / 方向 / 自定义参数 | ◐ | `TransitionAttributesArchive`（17 个字段） |
| 文档 | 主题 / 尺寸（16:9、4:3、自定义）/ 页边距 | ○ | `DocumentArchive`、`ShowArchive` |
| 文档 | 作者 / 语言 / 自动校正 / 密码 | ○ | `DocumentArchive` |
| 文档 | 演示设置（自动播放、循环、退出密码） | ○ | `ShowArchive` |
| 母版 | 背景 / 占位符 / 对象 / 新建版式 | ○ | 需 Keynote 本体 |
| 主题 | 主题色 / 字体 / 样式集 | ○ | `ThemeArchive` |

### 5.8 动画 / 链接 / 批注

| 对象 | 属性组 | 现状 | 路径示例 |
|---|---|---|---|
| 构件 | 进入 / 退出 / 动作类型 | ○ | `BuildArchive` |
| 构件 | 效果 / 方向 / 时长 / 延迟 / 自动或点击 | ◐ 时长、自动 | `BuildAttributesArchive` |
| 构件 | 顺序 / 分组 / 路径 | ○ | `BuildChunkArchive` |
| 链接 | 对象 URL / 幻灯片跳转 / 邮件 / 退出放映 | ◐ 仅 URL | `hyperlink_url` |
| 链接 | 文字局部链接 | ○ | `TSWP.HyperlinkArchive` |
| 批注 | 内容 / 作者 / 颜色 / 定位 | ○ | `Comment` 系列 |

---

## 六、Backlog（分阶段）

> 估算口径：**AI 工时**（agent 实际执行时间，已含约 30% 返工）。人类部分单列。
>
> 每轮 = 一次提交 + 定向冒烟，不跑全量回归。

### P0 反射内核（1 轮，6–9 AI 小时）

| 编号 | 任务 | 产出 | 验收 | 工时 |
|---|---|---|---|---:|
| P0-1 | 反射内核 `reflect.rs` | descriptor 单例、路径解析、DynamicMessage 读写、JSON 序列化 | 单测：字段读写往返一致 | 1.5–2 h |
| P0-2 | `kn schema` | 类型/字段/枚举列表，支持 `--type`、`--json` | 能列出 `TSD.ShapeArchive` 全部字段 | 0.5–1 h |
| P0-3 | 对象图 `object.rs` | ident → 类型/页码/名称；父子与引用索引 | 样例 deck 上对象数与 `verify` 一致 | 1.5–2 h |
| P0-4 | `kn refs` | 统一索引输出 | 每类对象都有稳定 ref | 0.5–1 h |
| P0-5 | `kn props` / `kn get` | 任意对象全部字段现值 | 输出 JSON 可解析 | 1–1.5 h |
| P0-6 | `kn set` | `path=value` 批量写 | 改 3 个不同类型字段，Keynote 打开正常 | 1.5–2 h |
| P0-7 | `kn check` | 引用完整性/可解码性自检 | 坏引用能报出对象与字段 | 0.5–1 h |
| P0-8 | `kn dump` / `kn diff` | 整份导出与差异 | 两份 deck 差异可读 | 0.5–1 h |

**P0 完成标志**：用 `kn set` 改一个形状的颜色、一个文本框的字号、一张幻灯片的跳过状态，三份输出 Keynote 全部能打开。

### P1 对象属性补全（2–3 轮，12–18 AI 小时）

| 编号 | 任务 | 关键属性 | 工时 |
|---|---|---|---:|
| P1-1 | 文本全属性 | 字符 47 字段 + 段落 30 字段 + 列表/分栏/制表位/首字下沉 | 3–4 h |
| P1-2 | 形状全属性 | 填充 5 种 + 描边 3 种 + 阴影 4 种 + 倒影 + 圆角/多边形/星形 | 3–4 h |
| P1-3 | 图像 | 遮罩、调整（8 项）、画廊 | 1.5–2 h |
| P1-4 | 媒体 | 影片/音频播放属性、海报帧、循环、音量 | 1–1.5 h |
| P1-5 | 表格 | 单元格格式（8 类）、条件高亮、排序、公式、交替行色 | 2–3 h |
| P1-6 | 图表 | 类型切换、轴、图例、数据标签、系列样式 | 2–3 h |
| P1-7 | 幻灯片/文档 | 背景 4 种、边框、页码、尺寸、作者、演示设置 | 1.5–2 h |
| P1-8 | 动画/转场 | 构件全参数、转场 17 字段、顺序 | 1.5–2 h |
| P1-9 | 链接/批注 | 跳转/邮件/退出放映、批注读写 | 1 h |

### P2 语义命令与批量（1–2 轮，8–12 AI 小时）

| 编号 | 任务 | 说明 | 工时 |
|---|---|---|---:|
| P2-1 | 对齐/分布 | 多对象对齐、等距分布 | 1–1.5 h |
| P2-2 | 形状布尔 | 相交/联合/拆分（若 proto 支持） | 1.5–2 h |
| P2-3 | 填充简写 | `kn fill` 支持渐变/图像/高级 | 1–1.5 h |
| P2-4 | 表格 DSL | 条件高亮规则、批量格式化 | 1.5–2 h |
| P2-5 | 图表数据替换 | 整表替换系列数据、切换类型 | 1.5–2 h |
| P2-6 | JSON patch 与模板 | `kn patch`、变量填充模板 | 1–1.5 h |
| P2-7 | 批量与审计 | `batch` 支持新命令、`audit` 扩到属性级 | 0.5–1 h |

### P3 Keynote 本体桥（1–2 轮，8–12 AI 小时）

静态文件改不了的部分，走 AppleScript/Keynote 文档模型：

| 编号 | 任务 | 原因 | 工时 |
|---|---|---|---:|
| P3-1 | 母版/版式编辑 | 版式是文档结构，需 Keynote 重建 | 3–4 h |
| P3-2 | 主题创建/换主题 | 换主题会破坏直接格式（已有教训） | 1.5–2 h |
| P3-3 | 实时视频 / 3D 嵌入 | 依赖运行时资源 | 1.5–2 h |
| P3-4 | 导出（PDF/图片/影片） | 复用现有 AppleScript 路径 | 1–1.5 h |
| P3-5 | 录制 / 协作状态 | 运行时行为，只读 | 0.5–1 h |

### P4 质量与发布（1 轮，6–8 AI 小时）

| 编号 | 任务 | 工时 |
|---|---|---:|
| P4-1 | Keynote 回环验证套件（写→开→存→读回） | 2–2.5 h |
| P4-2 | 文档：`kn-guide` 4.0 + 属性参考（自动生成） | 1.5–2 h |
| P4-3 | 插件层更新（DESCRIPTION、只读集合、README、locale） | 0.5–1 h |
| P4-4 | 版本发布 4.0.0 + brew 资产 | 1–1.5 h |
| P4-5 | 性能与体积（descriptor 嵌入影响） | 0.5–1 h |

### 汇总

| 阶段 | AI 工时 | 轮次 |
|---|---:|---:|
| P0 | 6–9 h | 1 |
| P1 | 12–18 h | 2–3 |
| P2 | 8–12 h | 1–2 |
| P3 | 8–12 h | 1–2 |
| P4 | 6–8 h | 1 |
| **合计** | **40–59 h** | **6–9 轮** |

人工部分（单列）：每阶段结束需真人用 Keynote 打开抽查 1–2 份输出，约 5–10 分钟/阶段。

---

## 七、关键风险与边界

### 7.1 风险

| 风险 | 影响 | 应对 |
|---|---|---|
| 引用完整性被破坏 | Keynote 打开报错或丢对象 | 写后 `kn check` 扫描引用；结构变更走专用路径 |
| 属性被 Keynote 规范化 | 写入值读回不同（样式继承覆盖） | 写后读回比对，不一致时改写到 override 层 |
| 未知字段丢失 | 新版 Keynote 特性被抹掉 | 已验证保留；每次写回都跑未知字段计数 |
| proto 版本漂移 | 新版本字段缺失 | 保留 `proto/` 与 registry 再生成脚本；`kn schema --diff` |
| required 字段语义 | 某些字段缺失导致解码失败 | 写前先完整解码，失败即拒绝 |
| 组合属性跨多个对象 | 如「渐变填充」要同时改样式引用与填充体 | 语义命令封装，不暴露半成品状态 |
| 大文件性能 | descriptor + 反射解码变慢 | 懒加载类型、按需解码；基准测试 |

### 7.2 明确不做（或只读）

| 范围 | 原因 |
|---|---|
| 放映运行时状态（当前页、计时） | 非文件内容 |
| 协作/共享/iCloud 会话 | 服务端状态 |
| 字体文件嵌入与替换 | Keynote 不把字体存进 .key |
| 录制内容（视频流本身） | 二进制媒体，工具不生成 |
| 需要 Keynote 重建的结构（新建版式、换主题） | 归 P3，走本体桥 |
| 图片像素级编辑（修图） | 超出「改属性」范围，只做替换/遮罩 |

### 7.3 「全部属性」的可达性承诺

- **可达**：proto 中存在的字段（约 5780 个），含嵌套与数组。
- **语义可达**：检查器里 500–600 个可编辑控件，P1/P2 完成后逐项核对。
- **不可达**：7.2 列出的运行时/外部状态，会在文档里显式标注。

---

## 八、与 Keynote 用户手册的映射

手册章节 → 能力域 → backlog 阶段：

| 手册章节 | 能力域 | 阶段 |
|---|---|---|
| 创建演示文稿 / 更改幻灯片大小 / 更改主题 | 文档级 | P1-7、P3-2 |
| 添加、编辑和整理幻灯片 / 更改背景 / 边框 / 页码 / 占位符 | 幻灯片 | P1-7 |
| 图像 / 图像画廊 / 编辑图像 | 图像 | P1-3 |
| 形状 / 合并拆分 / 绘制 / 3D / 线条箭头 | 形状 | P1-2、P2-2 |
| 视频和音频 / 录制 / 实时视频 / 影片格式 | 媒体 | P1-4、P3-3 |
| 放置对象 / 对齐 / 分层 / 分组 / 锁定 / 透明度 / 填充 / 边框 / 阴影 / 倒影 / 样式 / 大小旋转翻转 | 对象通用 | P1-2、P2-1、P2-3 |
| 添加、编辑和格式化文本（字体、颜色、大小写、阴影、首字下沉、间距、制表位、分栏、列表、高亮、方程、链接、边框） | 文字 | P1-1 |
| 表格（行列、合并、外观、文本、网格、样式、格式、条件高亮、排序、公式） | 表格 | P1-5、P2-4 |
| 图表（类型、数据、外观、系列、图例、标签、边框背景、样式） | 图表 | P1-6、P2-5 |
| 动画处理幻灯片 / 构件顺序 / 过渡 | 动画/转场 | P1-8 |
| 添加链接 / 交互式演示文稿 | 链接 | P1-9 |
| 添加和打印批注 | 批注 | P1-9 |
| 自定义主题 / 幻灯片布局 | 母版 | P3-1、P3-2 |
| 导出 / 共享 / 协作 / 录制 | 运行时 | P3-4、P3-5 |

---

## 九、技术验证记录（本轮已完成）

| 验证项 | 方法 | 结果 |
|---|---|---|
| descriptor 可加载 | 编译期嵌入 `kn_descriptor.bin`，`DescriptorPool::decode` | ✅ 1074 message / 5780 字段 |
| 字段可枚举 | 列 `KN.SlideArchive`、`TSD.ShapeArchive`、`TSWP.CharacterStylePropertiesArchive`、`TSCH.ChartArchive` | ✅ 41 / 6 / 47 / 24 字段 |
| 未知字段保留 | 构造含字段 9999 的载荷，解码→改字段→重编码 | ✅ 未知字段保留，已知字段往返一致 |
| 真实对象解码 | 解码真实 deck 中 KN./TSD. 对象 | ✅ 817 个对象，44 个 SlideArchive |
| 依赖可编译 | `prost-reflect 0.14` + `prost 0.13` | ✅ release 构建通过 |

已落地的代码改动（本轮）：

- `Cargo.toml`：新增 `prost-reflect = "0.14"`
- `build.rs`：输出 `file_descriptor_set_path`
- `src/reflect.rs`：新增反射内核；`kn schema` 命令可用（P0-2 完成）
- `src/main.rs`：接入 `schema` 分发；新增 `#[cfg(test)] mod reflect_probe`（4 个回归基线测试）
- 插件层：`dsh-keynote` 的 DESCRIPTION / READ_ONLY / README 已同步（只读命令加入 `schema`）

`kn schema` 实测：

```bash
kn schema                        # 15 个 package / 1074 类型 / 5780 字段
kn schema TSD.ShapeArchive       # 6 字段，含基数与类型
kn schema TSWP.CharacterStylePropertiesArchive  # 枚举值一并列出
kn schema TSP.Reference --json   # 机器可读
```

---

## 十、下一步

1. 确认本 backlog 的阶段划分与优先级。
2. 从 P0 继续：`kn refs` → `kn props/get` → `kn set` → `kn check`。
3. 每阶段结束用真实 deck 做「写→Keynote 打开→读回」抽查。

---

## 附录 A：现有 57 条命令清单

```
读：list verify text texts types outline tables charts images links builds transitions styles colors audit check-notes
写：set-text set-note append-note set-text-color set-text-style set-bg set-shape set-color set-style
    set-shape-geometry group ungroup del-shape dup-shape
    set-cell add-row del-row add-col del-col set-table-border set-table-fill set-table-size merge-cells
    set-chart set-image image-info insert-image insert-image-paste set-link add-build set-build set-transition
    add-slide change-layout del-slide dup-slide skip skip-many
    new batch edit
```

## 附录 B：检查器面板 → 属性组对照（节选）

| 检查器面板 | 属性组 |
|---|---|
| `TMAPositionInspector` / `TMASizeInspector` / `TMARotateInspector` | 几何 |
| `TMAFillInspector` + 5 个填充子面板 | 填充 |
| `TMAStrokeInspector` + 3 个子面板 | 描边 |
| `TMAShadowInspector` + 4 个子面板 | 阴影 |
| `TMAReflectionInspector` / `TMAOpacityInspector` | 倒影 / 透明度 |
| `TMACharacterFillInspector` / `TMACharacterStrokeInspector` | 字符填充/描边 |
| `TMATextInspector` / `TMATextAdvancedInspector` / `TMATextAlignmentInspector` | 文本 |
| `TMATextSpacingInspector` / `TMATextIndentsInspector` / `TMATextTabStopsInspector` | 段落 |
| `TMATextListInspector` / `TMATextColumnsInspector` / `TMATextDropCap*` | 列表/分栏/首字下沉 |
| `TMATable*` / `TMACell*` | 表格 / 单元格 |
| `TMAChart*`（40+） | 图表 |
| `TMAImageAdjustmentsInspector` / `TMAImageEditInspector` | 图像 |
| `TMAMovie*`（5） / `TMAWebVideo*` | 媒体 |
| `KNMacSlideBackgroundInspector` / `KNMacShowSizeInspector` / `KNMacThemeChangeInspector` | 幻灯片/文档 |
| `KNMacPresentationSettingsInspector` / `KNMacBuildOrderInspector` | 演示设置 / 构建顺序 |
