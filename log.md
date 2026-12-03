# kn 4.0 实现日志

> 规则：每个对象/属性组完成后追加一条，只追加不修改历史条目。
>
> 字段说明：对象 · 完成内容 · 命令 · 测试 · 验证 · 提交

---

## 2026-12-01 · 基础层：反射内核

- 对象：全部 protobuf 类型（通用地基）
- 完成：descriptor 编译期嵌入（1074 message / 5780 字段）、字段枚举、枚举取值、未知字段保留
- 命令：`kn schema [包|类型] [--json]`
- 测试：`tests/reflect.rs`
- 验证：真实 deck 817 个对象可解码
- 提交：`e48f028`

## 2026-12-01 · 基础层：对象索引

- 对象：幻灯片、占位符、形状、图像、组、表格、图表
- 完成：按页/绘制顺序建立对象索引；`slide:N/title`、`slide:N/shape/P`、`table:IDENT` 寻址与回环
- 命令：`kn refs <deck> [--kind K] [--page N]`
- 测试：`tests/object.rs`
- 验证：LiquidGlass deck 上形状/图像/占位符均可定位
- 提交：`6bc10e3`

## 2026-12-01 · 基础层：属性读写

- 对象：任意对象（反射式）
- 完成：DynamicMessage→JSON、字段路径（嵌套/列表/枚举）、标量解析、`#RRGGBB` 颜色简写、写后自动读回自检
- 命令：`kn props <deck> <ref> [--all]`、`kn get`、`kn set <src> <dst> <ref> path=value...`
- 测试：`tests/props.rs`、`tests/reflect.rs` 颜色/枚举/嵌套用例
- 验证：改写形状宽度后 Keynote 打开正常（14 页）
- 提交：`ad9cee6`

## 2026-12-01 · 基础层：写后自检

- 对象：全文档
- 完成：对象可解码性 + TSP.Reference 悬空引用扫描
- 命令：`kn check <deck> [-v]`
- 测试：`tests/check.rs`
- 验证：LiquidGlass deck 3491 对象，引用完整性 OK
- 提交：本轮提交

## 2026-12-01 · 对象：文本（占位符 / 文本框 / 备注）

- 完成：任意文本对象读写；字符样式（字号/字体/颜色/粗斜/下划线/删除线/基线/字距/大小写/描边）；段落样式（对齐/行距/段距/左右缩进/首行缩进/孤行控制）
- 命令：`kn text-get`、`kn text-set`、`kn text-style`、`kn para`
- 测试：`tests/text.rs`（读写回环、样式新建、子串范围）
- 验证：Keynote 打开 21 页正常；`kn check` 无新增悬空引用
- 提交：本轮提交

## 2026-12-01 00:50 · 对象：形状（填充 / 描边 / 阴影 / 倒影 / 几何）

- 完成：填充（纯色/无）、描边（颜色/宽度/端点/连接）、阴影（开关/颜色/偏移/角度/半径/透明度/类型）、倒影、透明度、几何（x/y/w/h/角度）
- 关键修复：`TSP.Color.model` 是 required 枚举（rgb=1），缺失会让 Keynote 判定「文件已损坏」；颜色简写现在自动补 model/a
- 关键修复：修改样式一律复制新样式对象并注册进 `StylesheetArchive.styles`，共享样式不被污染
- 命令：`kn shape <src> <dst> <ref> k=v...`、`kn shape-props <deck> <ref>`
- 测试：`tests/shape.rs`（填充/描边/透明度、阴影倒影、纯几何不复制、未知属性、共享样式隔离）
- 验证：Keynote 打开 OK（14 页）；新增 `scripts/keynote-open-check.sh` 非阻塞验证（失败自动清理 Keynote，不再卡测试）
- 提交：本轮提交

## 2026-12-01 00:51 · 对象：图像（几何 / 透明度 / 边框 / 阴影 / 图像调整）

- 完成：几何（x/y/w/h/角度）、透明度、边框（颜色/宽度）、阴影、倒影、图像调整（曝光/饱和度/对比度/高光/阴影/锐度/降噪/色温/色调/增强）
- 命令：`kn image <src> <dst> <ref> k=v...`、`kn image-props <deck> <ref>`
- 测试：`tests/image.rs`（样式+调整、非图像报错、几何）
- 验证：Keynote 打开 OK（14 页）
- 提交：本轮提交

## 2026-12-01 00:52 · 对象：表格（结构 / 表头表尾 / 行高列宽 / 交替行色）

- 完成：表头行/列、表尾行、冻结表头、默认行高列宽、表格名称、交替行与交替填充色
- 命令：`kn table <src> <dst> <ref> k=v...`、`kn table-props <deck> <ref>`
- 实现：ref 同时接受 TableInfoArchive 与 TableModelArchive；表格样式复制后改并注册，避免污染共享样式
- 测试：`tests/table.rs`（结构属性、交替行色、未知属性）
- 验证：Keynote 打开 OK（23 页）
- 提交：本轮提交

## 2026-12-01 00:54 · 对象：图表（类型 / 系列方向 / 图例）

- 完成：图表类型切换（27 种：柱/条/折线/面积/饼/环/散点/气泡/雷达/3D 等）、系列方向（按行/按列）、图例位置与尺寸
- 实现：图表数据在 `TSCH.ChartDrawableArchive` 扩展字段 10000 内嵌 ChartArchive，反射看不到，单独读写
- 命令：`kn chart <src> <dst> <ref> k=v...`、`kn chart-props <deck> <ref>`
- 测试：`tests/chart.rs`（类型/方向回读、未知类型、props）
- 验证：Keynote 打开 OK（225 页）
- 提交：本轮提交

## 2026-12-01 00:56 · 对象：幻灯片（背景 / 渐变 / 占位符显隐）

- 完成：纯色背景、两色线性渐变（可带角度）、清空背景、标题/正文/页码/对象占位符显隐
- 实现：背景写在 `KN.SlideStyleArchive.slide_properties.fill`；样式复制后注册，避免污染
- 命令：`kn slide <src> <dst> <slide:N> k=v...`、`kn slide-props <deck> <slide:N>`
- 测试：`tests/slide.rs`（纯色+显隐、渐变、清空/未知属性）
- 验证：Keynote 打开 OK（21 页）
- 提交：本轮提交

## 2026-12-01 00:57 · 对象：文档（尺寸 / 页码 / 循环 / 自动播放 / 语言）

- 完成：幻灯片尺寸（宽高）、页码显示开关、循环播放、自动播放间隔、演示模式、文档语言
- 命令：`kn doc <src> <dst> k=v...`、`kn doc-props <deck>`
- 测试：`tests/doc.rs`（尺寸+开关、语言、未知属性）
- 验证：Keynote 打开 OK（21 页）
- 提交：本轮提交

## 2026-12-01 00:59 · 对象：动画与转场（构建块 / 转场）

- 完成：构建效果、动画类型、时长、延迟、方向、投递方式；转场效果、时长、延迟、方向、自动标志
- 关键：两者属性都在 `animationAttributes`（驼峰字段名），不是 snake_case；反射路径必须按 proto 原名写
- 命令：`kn build <src> <dst> <ident> k=v...`、`kn transition <src> <dst> <slide:N> k=v...`
- 测试：`tests/anim.rs`（效果+时长回读、转场、未知属性）
- 验证：Keynote 打开 OK（123 页）
- 提交：本轮提交

## 2026-12-01 01:02 · 对象：链接与批注

- 完成：对象链接（URL / slide:N 跳页 / mailto / exit 退出放映 / none 清除）读写；已有批注文字读取与修改
- 关键：链接字段在 DrawableArchive.hyperlink_url，层级随对象类型不同（占位符 3 层、形状 2 层、图像 1 层）
- 命令：`kn link`、`kn link-get`、`kn comment-get`、`kn comment-set`
- 测试：`tests/annot.rs`（链接回读、非法链接、无批注）
- 验证：Keynote 打开 OK（21 页）
- 提交：本轮提交

## 2026-12-01 01:02 · 能力：结构化导出与差异（dump / diff）

- 完成：整份 deck 或单页对象的结构化 JSON 导出；两份 deck 的对象级差异（新增/删除/修改，含字段变化）
- 命令：`kn dump <deck> [--page N] [--all]`、`kn diff <a.key> <b.key>`
- 测试：`tests/dump.rs`（JSON 可解析、修改可检出、同文件无差异）
- 用途：写回审计、回归对比、批量验证
- 提交：本轮提交

## 2026-12-01 01:03 · 对象：母版 / 版式

- 完成：列出版式（序号 + ident + 名称）；用 `master:N` 寻址母版页并复用 slide 命令改背景/显隐
- 命令：`kn layouts <deck>`，配合 `kn slide <src> <dst> master:1 k=v...`
- 限制：版式名称多为 "Default"（Keynote 不在文件里存中文版式名），按序号寻址更可靠；新建版式仍需 Keynote 本体
- 测试：`tests/master.rs`（列举、背景修改、越界）
- 验证：Keynote 打开 OK（14 页）
- 提交：本轮提交

## 2026-12-01 01:04 · 对象：影片 / 音频

- 完成：播放起止时间、海报帧、音量、自动播放、跨页播放、纯音频标记、循环方式（none/repeat/back-and-forth）
- 命令：`kn media <src> <dst> <ref> k=v...`、`kn media-props <deck> <ref>`
- 测试：`tests/media.rs`（字段映射 + 枚举名，反射构造验证；无真实影片素材时也能回归）
- 说明：本机样例库暂无含影片的 deck，deck 级写回待有素材时补验证
- 提交：本轮提交

## 2026-12-01 01:05 · 对象：形状（渐变填充补齐）

- 完成：形状两色线性渐变（可带角度），与纯色/无填充并列
- 实现：多级字段路径逐段导航（`super.shape_properties.fill` 不能一次 get_field_by_name）
- 命令：`kn shape <src> <dst> <ref> fill-gradient=#起,#止[,角度]`
- 测试：`tests/shape.rs::gradient_fill`
- 验证：Keynote 打开 OK（14 页）
- 提交：本轮提交

## 2026-12-01 01:07 · 对象：文本（分栏补齐）

- 完成：文本框分栏（列数 + 间距），写入 TSWP.ShapeStyleArchive.shape_properties.columns
- 限制：占位符没有独立形状样式引用（样式来自版式），暂不支持单独分栏
- 命令：`kn columns <src> <dst> <ref> <列数> [间距]`
- 测试：`tests/text.rs::columns_on_text_box`
- 验证：Keynote 打开 OK（14 页）
- 提交：本轮提交

## 2026-12-01 01:08 · 对象：文本（列表样式补齐）

- 完成：给选中文本套用文档内已有列表样式（项目符号/编号等），生成独立段落样式
- 命令：`kn list <src> <dst> <ref> <列表样式ident>`（ident 用 `kn styles` 查）
- 测试：`tests/text.rs::apply_list_style`（自动从 styles 输出取 ident）
- 验证：Keynote 打开 OK（21 页）
- 提交：本轮提交

## 2026-12-01 01:08 · 审计：覆盖率报告

- 产出 `docs/kn-coverage.zh-CN.md`：207 个检查器面板按域归类（图表 70、表格 19、文本 21、幻灯片/文档 27、对象几何 17…），标注已覆盖/部分/未覆盖
- 结论：最大缺口在图表（轴/系列/标签/3D 共 70 面板），其次表格单元格格式与文本排版细节
- 提交：本轮提交

## 2026-12-01 01:10 · 对象：图像（遮罩/裁剪补齐）

- 完成：矩形遮罩/裁剪（x/y/w/h + 圆角）；无遮罩时新建 MaskArchive，有则改路径源与几何
- 关键修复：读取引用字段时默认值 0 会被误当成有效 ident，需 `filter(id > 0 && map 中存在)`
- 命令：`kn image-mask <src> <dst> <ref> x y w h [圆角]`
- 测试：`tests/image.rs::mask_create_and_update`
- 验证：Keynote 打开 OK（14 页）
- 提交：本轮提交

## 2026-12-01 01:11 · 对象：形状（路径点编辑补齐）

- 完成：编辑形状贝塞尔路径某个顶点的坐标（x/y 可单独改），支持任意带点的元素
- 关键修复：`get_path` 对 repeated 字段在最后一段且未给下标时应返回整个列表，而不是报错
- 命令：`kn path <src> <dst> <ref> <点序号> [x=] [y=]`
- 测试：`tests/shape.rs::edit_path_point`
- 验证：Keynote 打开 OK（14 页）
- 提交：本轮提交

## 2026-12-01 01:12 · 对象：通用属性（锁定 / 无障碍 / 题注 / 翻转）

- 完成：对象锁定、纵横比锁定、无障碍描述、标题/题注显隐、水平/垂直翻转（形状路径源）
- 实现：按对象类型选择 drawable 层路径（占位符 3 层、形状 2 层、图像/图表/表格 1 层）
- 命令：`kn object <src> <dst> <ref> k=v...`、`kn object-props <deck> <ref>`
- 测试：`tests/object.rs`（锁定+无障碍+翻转、未知属性）
- 验证：Keynote 打开 OK（14 页）
- 提交：本轮提交

## 2026-12-01 01:14 · 对象：文本（制表位补齐）

- 完成：段落制表位（位置 + 左/中/右/小数点对齐 + 前导符），写入 TSWP.TabsArchive
- 命令：`kn tabs <src> <dst> <ref> "1.0:left,2.5:right:dot"`
- 测试：`tests/text.rs::set_tab_stops`
- 验证：Keynote 打开 OK（21 页）
- 提交：本轮提交

## 2026-12-01 01:25 · 回滚：竖排文字（会导致 Keynote 崩溃）

- 尝试：写段落 writing_direction + 形状 vertical_text
- 结果：Keynote 打开即崩溃（-609 连接无效），说明竖排需要更多配套字段，单改标志会破坏文档
- 处理：已移除 `kn vertical`；守卫脚本升级为「崩溃自动重启并重试一次」
- 教训：结构性排版特性（竖排）不在本轮做，需完整理解 Keynote 的竖排布局字段
- 提交：本轮提交

## 2026-12-01 01:27 · 收尾：文档与版本

- `docs/kn-guide.zh-CN.md` 新增「4.0 反射命令」章（寻址、命令表、对象语义命令表、写回约定、已知限制）
- 版本 bump：kn 3.0.1 → 3.1.0；插件 dsh-keynote 3.0.0 → 3.1.0
- 全量测试：全部通过（reflect/object/props/check/text/shape/image/table/chart/slide/doc/anim/annot/dump/media/master）
- 提交：本轮提交

## 2026-12-01 01:31 · 对象：表格（文字样式与单元格填充）

- 完成：表格正文/表头文字样式（字号/颜色/字体/粗体）、正文/表头单元格填充色
- 关键决策：直接改表格引用的原样式对象；「复制+注册」路径会让 Keynote 崩溃（表格样式查找机制与形状不同）
- 命令：`kn table-style <src> <dst> <ref> k=v...`
- 测试：`tests/table.rs` 追加 2 个用例
- 验证：Keynote 打开 OK（23 页）；守卫脚本在首次超时后自动重试成功
- 提交：本轮提交

## 2026-12-01 01:32 · 对象：图表（批量数据补齐）

- 完成：按「行:列=值」批量改图表数值，非数值格自动跳过并统计
- 命令：`kn chart-data <src> <dst> <ref> "0:0=12,1:0=34"`
- 测试：`tests/chart.rs` 追加 2 个用例
- 说明：本机样例图表的数值格为文本/空，命令走跳过路径也验证了 Keynote 可打开
- 提交：本轮提交

## 2026-12-01 01:34 · 对象：表格标题 / 幻灯片页码位置

- 完成：表格标题显隐与高度（`name`/`name-visible`/`name-height`）；幻灯片页码占位符位置尺寸（`page-number-x/y/w/h`）
- 命令：`kn table ...`、`kn slide ...` 扩展字段
- 测试：`tests/table.rs::table_name_visible`、`tests/slide.rs::page_number_position`
- 验证：Keynote 打开 OK（23 页 / 21 页）
- 提交：本轮提交

## 2026-12-01 01:35 · 对象：文本（首字下沉补齐）

- 完成：首字下沉开关（DropCapStyleArchive，支持行数/字符数/换行方式）
- 关键：registry 里没有 `TSWP.DropCapArchive` 的 type id，实际要创建的是 `TSWP.DropCapStyleArchive`（内嵌 drop_cap 属性）
- 命令：`kn dropcap <src> <dst> <ref> on|off [行数]`
- 测试：`tests/text.rs::drop_cap_toggle`
- 验证：Keynote 打开 OK（21 页）
- 提交：本轮提交

## 2026-12-01 01:37 · 主题色板（只读）与演示空闲设置

- 完成：`kn theme-colors` 列出主题色板（本机样例 30 色）；`kn doc` 增加空闲计时器开关与延时
- 回滚：`kn theme` 写主题色会让 Keynote 打不开（open 返回 missing value），已移除写命令，保留只读列举
- 测试：`tests/theme.rs`、`tests/doc.rs::idle_timer_settings`
- 教训：主题色被大量对象间接引用，直接改色值破坏一致性
- 提交：本轮提交

## 2026-12-01 01:38 · 对象：批注（新建补齐）

- 完成：给任意对象新建批注（构造 CommentStorageArchive + CommentInfoArchive 并挂到 DrawableArchive.comment）
- 关键：CommentInfoArchive 的几何在 3 层 super 之后（CommentInfo → ShapeInfo → Shape → Drawable）
- 命令：`kn comment-add <src> <dst> <ref> <文本>`
- 测试：`tests/annot.rs::comment_add_and_read`
- 验证：Keynote 打开 OK（21 页），check 无新增悬空
- 提交：本轮提交

## 2026-12-01 01:40 · 调查：表格 Cell 紧凑编码（REA 方向）

- 结论：Keynote 的表格实现位于 `/Applications/Keynote.app/Contents/Frameworks/TSTables.framework`（52 MB，arm64+x86_64）
- 符号可用：`_OBJC_CLASS_$_TSTCell`、`TSTCellStorage`、`cellStorageRefAtCellID:`、`enumerateCellStoragesRowByRowToMaxID:withBlock:` 等
- 文件里的 16–40 字节是 TSTCell/TSTCellStorage 的紧凑序列化，不是 protobuf；要改数字格式需逆向该序列化函数（后续可用 REA 分析 `TSTCell` 的编码/解码方法）
- AppleScript 的 `cell` 无 format 属性，无法用它生成对照样例
- 本轮结论：表格逐格数字格式暂保持「已知限制」，已记录逆向入口

## 2026-12-01 01:41 · 对象：表格（隐藏行列补齐）

- 完成：隐藏行/列数量（number_of_hidden_rows/columns）
- 命令：`kn table ... hidden-rows=N hidden-cols=N`
- 测试：`tests/table.rs::hidden_rows_and_cols`
- 验证：Keynote 打开 OK（23 页）
- 提交：本轮提交

## 2026-12-01 01:53 · 尝试并回滚：AppleScript 新建版式

- 调查：Keynote 的 sdef 确实有 `slide layout` 与 `theme` 类，`make new slide layout` 单步测试返回 OK
- 实测：完整脚本（打开→建版式→保存）在 Keynote Creator Studio 上卡住无返回，90 秒超时
- 判断：版式创建会触发 UI 流程（命名/模板选择），不适合无人值守
- 处理：移除 `layout-add`/`layout-del`，保留 `layouts` 只读列举
- 提交：本轮提交

## 2026-12-01 01:58 · 对象：文档（尺寸缩放 + 端到端验收）

- 完成：`kn doc width= H= --scale`：改画布尺寸时按比例缩放所有对象几何与文本样式字号
- 关键：字号不随几何缩放会导致内容溢出；现在同时缩放 TSWP 文本样式的 font_size
- 端到端验收：组合修改（文本/形状/图像/幻灯片/文档）后 Keynote 打开 14 页、导出 PDF 转 PNG 确认渲染
- 限制：缩放是近似等比，占位符内边距与自动调整未参与计算，交付前仍需在 Keynote 目检
- 测试：`tests/doc.rs::resize_with_scale`
- 提交：本轮提交

## 2026-12-01 01:59 · 测试：端到端组合验收

- 新增 `tests/e2e.rs`：6 步组合编辑（文本/样式/形状/图像/幻灯片/文档缩放）后 check 通过、diff 只报修改不报结构变化
- 另验证改文字后 text-get 可读回
- 覆盖率报告更新：文档 78%（画布缩放）
- 提交：本轮提交

## 2026-12-01 02:00 · 调查：图表样式的真实存储位置

- 发现：`TSCH.ChartStyleArchive` 的样式数据在**扩展字段 10000** 内嵌 protobuf（数百到数千字节），不在已编译的 proto 字段里
- 内容可解析：含命名样式（Default / Fill Center / Directional Key / Soft Light 等）与 f32 颜色分量
- 结论：图表样式并非不可达，而是需要自定义解析该内嵌结构；后续可用「改色前后字节对比」推断字段语义
- 本轮未实现图表样式编辑，记录为下一步逆向入口
- 提交：本轮提交

## 2026-12-01 02:04 · 对象：图表（系列填充色）

- 完成：修改图表系列填充色，写入 `TSCH.ChartStyleArchive` 扩展字段 10000 内嵌样式树
- 实现：递归定位 series 列表（每项 f1=名称、f2=20 字节 RGBA），改第 N 项颜色后逐层重编码
- 命令：`kn chart-style <src> <dst> <ref> <系列序号> <#RRGGBB>`
- 测试：`tests/chart.rs` 追加 2 个用例（成功 + 越界）
- 验证：check 引用完整；Keynote 打开 OK（225 页）
- 限制：样例图表的视觉验证未完成（导出页未见图表实例），颜色写回结构已验证
- 提交：本轮提交

## 2026-12-01 02:05 · 对象：图表（系列填充/描边/透明度）

- 完成：`kn chart-style` 支持 `--fill`（series 项 f2）、`--stroke`（f3）、`--opacity`（f5）
- 实现：递归定位 series 列表，按字段号分别改颜色与透明度后逐层重编码
- 测试：`tests/chart.rs` 更新为参数式调用
- 验证：check 引用完整；Keynote 打开 OK（225 页）
- 提交：本轮提交

## 2026-12-01 02:06 · 调查：40 字节单元格（疑似带格式）

- 扫描 40 份 deck：`长江存储培训-Day4` 有 255 个 40 字节单元格，`自建知识库` 8 个，其余少量
- 结构样例：`05 0a 00 00 | 00 00 00 08 | 41 50 00 00 | 25 00 00 00 | 00 00 00 00 | 00 00 00 00 | 40 30 02 00 | ...`
- 与 28 字节数字格的差异集中在后段（疑似 format/样式位）
- 缺少「改格式前后」对照样本，暂未解码；下一步可用 Keynote UI 改单元格格式生成对照
- 提交：本轮提交

## 2026-12-01 02:08 · 对象：图表（坐标轴/网格线样式）

- 完成：`kn chart-axis <value|category> --color/--width/--opacity`
- 实现：轴样式数据在 `ChartAxisStyleArchive` 扩展字段 10000 的 f17/f23（轴线/网格线），f1 颜色、f2 透明度、f5 宽度
- 关键：顶层字段只有 [1, 10000, 10001]，轴样式藏在 10000 内，需先解包
- 测试：`tests/chart.rs` 追加 2 个用例
- 验证：check 引用完整；Keynote 打开 OK（225 页）
- 提交：本轮提交

## 2026-12-01 02:09 · 能力：PDF 导出（预览/验证）

- 完成：`kn export-pdf <src.key> <out.pdf>`，经 Keynote 本体导出
- 用途：预览与视觉验证（不是交付格式）；`tests/e2e.rs` 有 #[ignore] 用例，手动验证
- 验证：Karpathy deck 导出成功（462 KB）
- 提交：本轮提交

## 2026-12-01 02:10 · 能力：PNG 逐页导出（验证用）

- 完成：`kn export-png <src.key> <out-dir> [dpi]`，先经 Keynote 导出 PDF，再用 pdftoppm 转 PNG，临时 PDF 自动删除
- 验证：Karpathy deck 导出 21 张 2400×1350 PNG，首页标题清晰
- 用途：本地视觉验证（规则要求验证用 PNG）
- 提交：本轮提交

## 2026-12-01 02:12 · 尝试：UI 生成表格格式对照样本（受阻）

- 目标：用 agent-desktop 在 Keynote 里改单元格数字格式，对比字节差异
- 结果：`agent-desktop snapshot --app Keynote` 返回 APP_NOT_FOUND（进程存在，但应用清单未稳定/显示名不匹配），多次重试未成功
- 判断：UI 自动化路径在当前环境不可靠，未生成对照样本
- 处理：表格逐格格式继续保持「待逆向」状态，不引入不稳定代码
- 提交：本轮提交

## 2026-12-01 02:12 · 调查：Keynote 菜单结构（表格式路径）

- 「格式」菜单包含：字体 / 文本 / 表格 / 图表 / 形状和线条 / 图像 / 影片 / 条件高亮 / 链接 / 高级
- 「格式 → 表格」子菜单只有行列/表头表尾/合并等结构命令，**没有数字格式**
- 结论：单元格数字格式在右侧「格式检查器 → 单元格」面板，不在菜单里；UI 脚本需要遍历检查器控件，成本高且脆弱
- 表格格式对照样本仍需手动生成（在 Keynote 里改一次格式并保存）
- 提交：本轮提交

## 2026-12-01 02:12 · 发现：表格排序规则的存储结构

- `TableModelArchive.sort_order`（field 44）指向 `TST.TableSortOrderArchive`
- 结构：`type`（entire_table / row_range）+ `rules[]`（index=列，direction=ascending/descending）
- 说明：排序规则可读写，但只改规则不重排数据会造成「规则与数据不一致」；实现排序需要重排 tile 数据（与行列移动同级的工程量）
- 本轮不实现排序写入，记录为后续入口
- 提交：本轮提交

## 2026-12-01 02:13 · 对象：表格（按列排序）

- 完成：`kn table-sort <src> <dst> <ref> <列> <asc|desc>`：按某列数字值重排行，并写入 `sort_order` 规则
- 实现：读 tile 各行的数字格值 → 排序 → 重排 row_infos → 重设 tile_row_index → 写 sort_order（entire_table + rule）
- 验证：`tests/table.rs::sort_rows_ascending` 直接解析 tile 校验升序；check 引用完整；Keynote 打开 OK（23 页）
- 限制：非数字格按 -∞ 排后；未重排 UID 映射（Keynote 按 row_infos 顺序显示，实测可接受）
- 提交：本轮提交

## 2026-12-01 02:14 · 调查：40 字节单元格结构（续）

- 定位：`长江存储-Day4` 的多个 18×7 表格含 40 字节格（每个表 11–34 个）
- 结构：`05 02 00 00 | 00 00 00 00 | 41 30 00 00 | 01 00 00 00 | 00 00 00 00 | 00 00 00 00 | 00 00 40 30 | 06 00 00 00 | 01 00 00 00 | 02 00 00 00`
- 与 28 字节数字格相比多 12 字节，末段出现 `40 30` marker 与三个 u32（疑似行号/样式 id/类型）
- 仍未确定格式类型位；无「改格式前后」对照无法定论
- 提交：本轮提交

## 2026-12-01 02:15 · 对象：形状（图像填充）

- 完成：`kn shape ... fill-image=<图片 ref>`，把形状填充设为引用文档内已有图片的数据
- 实现：解析图片对象的 `data.identifier`，写入 `style.fill.image.imagedata.identifier`（不新增 Data/ 文件）
- 测试：`tests/shape.rs::image_fill`
- 验证：check 引用完整；Keynote 打开 OK（14 页）；导出 PNG 未见明显视觉变化（形状被文本覆盖），视觉待确认
- 提交：本轮提交

## 2026-12-01 02:16 · 对象：文本（高亮补齐）

- 完成：`kn text-style --highlight #RRGGBB`，写入 char_properties.background_color
- 验证：Keynote 打开 OK（21 页）；导出 PNG 目检标题背景变浅黄，视觉确认
- 测试：`tests/text.rs::text_highlight`
- 提交：本轮提交

## 2026-12-01 02:17 · 对象：文本（文字阴影补齐）

- 完成：`kn text-style --shadow --shadow-color/--shadow-offset/--shadow-radius/--shadow-opacity`
- 实现：写 char_properties.shadow（TSD.ShadowArchive）
- 验证：Keynote 打开 OK（21 页）；导出 PNG 目检标题出现阴影，视觉确认
- 测试：`tests/text.rs::text_shadow`
- 提交：本轮提交

## 2026-12-01 02:17 · 对象：媒体（替换影片/音频数据）

- 完成：`kn media-set <src> <dst> <媒体ident> <文件>`，替换 Data/ 下的媒体数据，对象引用与播放属性保留
- 实现：复用图片替换的 Data/ 定位逻辑（DataReference identifier → zip 条目）
- 测试：`tests/media.rs::media_set_rejects_non_movie`（无素材时验证错误路径）
- 说明：本机样例库仍无影片素材，deck 级替换待有素材时验证
- 提交：本轮提交

## 2026-12-01 02:18 · 能力：环境自检 `kn doctor`

- 输出：版本、Keynote 安装路径（Creator Studio / 经典）、pdftoppm 可用性、descriptor 类型数
- 测试：`tests/doctor.rs`
- 提交：本轮提交

## 2026-12-01 02:19 · 对象：文本（强调标记）

- 完成：`kn text-style --emphasis <字符>`，写 char_properties.emphasis_marks（`none` 清除）
- 验证：Keynote 打开 OK（21 页）；导出 PNG 目检标题上方出现着重号，视觉确认
- 测试：`tests/text.rs::text_emphasis_marks`
- 提交：本轮提交

## 2026-12-01 02:19 · 对象：文本（下划线/删除线颜色）

- 完成：`--underline-color`、`--underline-width`、`--strike-color`
- 验证：Keynote 打开 OK（21 页）；导出 PNG 目检标题出现红色粗下划线，视觉确认
- 测试：`tests/text.rs::underline_style`
- 提交：本轮提交

## 2026-12-01 02:20 · 对象：文本（语言 / 书写方向）

- 完成：`--language zh-Hans`（char_properties.language）、`--direction ltr|rtl`（writing_direction）
- 验证：Keynote 打开 OK（21 页），check 引用完整
- 测试：`tests/text.rs::text_language_and_direction`
- 注：竖排仍不支持（已验证会崩溃），这里只做 LTR/RTL 横排方向
- 提交：本轮提交

## 2026-12-01 02:21 · 对象：文本（段落分页控制）

- 完成：`kn para --keep-next --page-break --widow --hyphenate`
- 对应字段：keep_with_next / page_break_before / widow_control / hyphenate
- 验证：Keynote 打开 OK（21 页）；check 引用完整
- 测试：`tests/text.rs::paragraph_pagination_controls`
- 提交：本轮提交

## 2026-12-01 02:21 · 对象：形状（描边虚线）

- 完成：`kn shape ... stroke-dash=8,4`，构造 StrokePatternArchive（type=TSDPattern + pattern 数组 + count）
- 验证：check 引用完整；Keynote 打开 OK（14 页）；导出门检可见红色描边
- 测试：`tests/shape.rs::stroke_dash`
- 提交：本轮提交

## 2026-12-01 02:22 · 对象：幻灯片（背景图片）

- 完成：`kn slide ... bg-image=<图片 ref>`，背景填充引用文档内已有图片（technique=ScaleToFill）
- 验证：check 引用完整；Keynote 打开 OK（14 页）；导出第 2 页视觉变化不明显（样例图片接近背景色），视觉待确认
- 测试：`tests/slide.rs::background_image`
- 提交：本轮提交

## 2026-12-01 02:23 · 对象：文本（不等宽分栏）

- 完成：`kn columns <src> <dst> <ref> <列数> [间距] --widths "3,1,1"`
- 实现：构造 ColumnsArchive.NonEqualColumnsArchive（first + following[gap,width]）
- 验证：check 引用完整；Keynote 打开 OK（14 页）
- 测试：`tests/text.rs::unequal_columns`
- 提交：本轮提交

## 2026-12-01 02:26 · 对象：表格（行移动）

- 完成：`kn table-move <src> <dst> <ref> <源行> <目标行>`，行在 row_infos 中重排并重设索引
- 验证：check 引用完整；Keynote 打开 OK（23 页）
- 测试：`tests/table.rs::move_row`
- 提交：本轮提交

## 2026-12-01 02:27 · 对象：表格（列移动）

- 完成：`kn table-move-col <src> <dst> <ident> <源列> <目标列>`
- 实现：逐行 split_cells → 重排列 → rebuild_cells，重建 cell_storage_buffer / offsets
- 验证：check 引用完整；Keynote 打开 OK（23 页）
- 测试：`tests/table.rs::move_col`
- 提交：本轮提交

## 2026-12-01 02:28 · 对象：表格（单元格对齐/换行/内边距）

- 完成：`kn table-style ... v-align=top|middle|bottom wrap=on|off padding=8`
- 实现：改 body_cell_style 的 cell_properties.vertical_alignment/text_wrap/padding（四边）
- 验证：check 引用完整；Keynote 打开 OK（23 页）
- 测试：`tests/table.rs::cell_alignment_and_padding`
- 提交：本轮提交

## 2026-12-01 02:28 · 对象：动画（构建顺序）

- 完成：`kn build-order <src> <dst> <build-ident> <序号>`，遍历 BuildChunkArchive 找到对应块并设 index
- 验证：check 通过（悬空 2 处为原文件自带）；Keynote 打开 OK（123 页）
- 测试：`tests/anim.rs::build_order`
- 提交：本轮提交

## 2026-12-01 02:29 · 对象：表格（表头列 / 表尾样式）

- 完成：`header-col-text-size/color`、`header-col-fill`、`footer-text-size/color`、`footer-fill`
- 实现：分别改 header_column_text_style / header_column_style / footer_row_text_style / footer_row_style
- 验证：check 引用完整；Keynote 打开 OK（23 页）
- 测试：`tests/table.rs::header_column_and_footer_style`
- 提交：本轮提交

## 2026-12-01 02:32 · 改进：`kn types` 显示类型名

- 之前只输出 type id，现在按对象数排序并显示 protobuf 全名（如 TSWP.StorageArchive）
- 测试：`tests/types.rs`
- 提交：本轮提交

## 2026-12-01 02:32 · 改进：`kn refs --json`

- 对象索引支持机器可读输出（ref/ident/kind/page/label），便于脚本化
- 测试：`tests/object.rs::refs_json`
- 提交：本轮提交

## 2026-12-01 02:33 · 改进：`kn audit` 增加内容体检

- 输出空标题页数、空正文页数、无备注页数，再给结构检查结果
- 测试：`tests/audit.rs`
- 提交：本轮提交

## 2026-12-01 02:35 · 尝试并回滚：备注样式（note-style）

- 目标：改演讲者备注的字号/颜色
- 实测：备注的 StorageArchive 没有 paragraph_style 引用（为空，用主题默认样式）
- 判断：要改备注样式需先创建并注册段落样式，与文本样式路径不同，收益低于成本
- 处理：移除 note-style，记录为「备注样式未支持」
- 提交：本轮提交

## 2026-12-01 02:36 · 能力：`kn stats` 内容统计

- 输出页数、总字数、平均每页字数、单页字数最多/最少
- 统计范围：标题/正文占位符 + 备注
- 性能参考：968 MB 的 deck 上 `kn refs`/`kn check` 各约 0.7 秒
- 测试：`tests/stats.rs`
- 提交：本轮提交

## 2026-12-01 02:36 · 改进：`kn outline --json`

- 大纲输出支持 JSON（page/title/body），便于脚本消费
- 测试：`tests/outline.rs`
- 提交：本轮提交

## 2026-12-01 02:37 · 改进：`kn tables --json`

- 表格清单支持 JSON（ident/rows/columns/name）
- 测试：`tests/tables_json.rs`
- 提交：本轮提交

## 2026-12-01 02:38 · 改进：`kn charts --json`

- 图表清单支持 JSON（ident/rows/columns/row_names/column_names/values）
- 说明：按用户要求不推 NAS/GitHub（第 50 轮本应 push，已遵循用户口径跳过）
- 测试：`tests/charts_json.rs`
- 提交：本轮提交

## 2026-12-01 02:38 · 改进：`kn links --json`

- 超链接清单支持 JSON（ident/kind/url）
- 测试：`tests/links_json.rs`
- 提交：本轮提交

## 2026-12-01 02:39 · 改进：`kn images --json`

- 图片清单支持 JSON（ident/data/natural 尺寸）
- 测试：`tests/images_json.rs`
- 提交：本轮提交

## 2026-12-01 02:39 · 改进：`kn transitions --json`

- 转场清单支持 JSON（page/effect/duration）
- 测试：`tests/transitions_json.rs`
- 提交：本轮提交

## 2026-12-01 02:40 · 改进：`kn builds --json`

- 构建清单支持 JSON（page/ident/drawable/delivery/effect/duration）
- 测试：`tests/builds_json.rs`
- 提交：本轮提交

## 2026-12-01 02:44 · 对象：多对象对齐（TMAAlignDistribute 面板）

- 完成：`kn align <src> <dst> <slide:N> <left|center|right|top|middle|bottom> [--kind K]`
- 实现：读页面所有 drawable 的 geometry，按边计算基准并设置 position
- 验证：check 引用完整；Keynote 打开 OK（14 页）；导出门检可见对齐生效（整页对象堆叠，实际使用需配合 --kind 或先分组）
- 注意：对整页生效，help 已标注「谨慎」
- 测试：`tests/object.rs::align_objects`
- 提交：本轮提交

## 2026-12-01 02:45 · 对象：层级（Z-order）

- 完成：`kn zorder <src> <dst> <ref> <front|back>`，调整 slide.owned_drawables 顺序
- 验证：check 引用完整；Keynote 打开 OK（14 页）
- 测试：`tests/object.rs::zorder_change`
- 覆盖率报告同步：对象通用 92%，TMAZOrder 从「未做」改为「部分支持」
- 提交：本轮提交

## 2026-12-01 05:42 · 调查：表格数字格式的存储位置（有突破）

- 用户提供的「已改格式」样本与原始完全相同（kn diff 修改 0，TSTables.iwa 未变）——说明 Keynote 里没保存成功
- 但拆解样本后发现格式表：`TST.TableDataList` 的 **listType=2（FORMAT）** 条目里存 `TSK.FormatStructArchive`（format_type/decimal_places/currency_code…）
- 样本里：key=1 → format_type=260；key=2 → format_type=256（B 列数字格引用 key=2）
- 已有 deck 扫描：只出现 256 / 257 / 260 三个值
- 试验：把 key=2 改成 258/259/260/261/262 并设 currency_code=CNY，导出 PNG 后显示仍是「1234」——说明 cell 的 32–35 不是唯一的格式引用，或还需要配套字段
- 下一步：需要一次成功保存的「货币格式」样本，或从 TSTables 二进制中定位 FormatStruct 的消费者
- 提交：本轮提交

## 2026-12-01 05:55 · 对象：表格（单元格数字格式，视觉验证通过）

- 用户提供了有效的对照样本：同一单元格改货币格式前后的字节差异
- 机制（对照得出）：
  - 格式定义在 `TST.TableDataList`（list_type=2）的 ListEntry.format（TSK.FormatStructArchive，format_type/currency_code/decimal_places）
  - 单元格尾部 4 字节是该格式的 key
  - 「有格式」单元格还需要头部标记：`05 02`→`05 0a`、字节 6–7 `02 08`、字节 9 `50`、字节 28–31 `02`
  - 同一文档里有多张 list_type=2 表（部分为空），需要在每张表里都登记同 key 条目
- 完成：`kn table-format <src> <dst> <ref> <行> <列> <currency|number|percent|date|text> [--currency CNY] [--decimals N] [--thousands]`
- 验证：B2 单元格导出 PNG 显示 **¥1234.00**（货币格式生效）
- 顺带修复：`export-png`/`export-pdf` 在 Keynote 后台时打不开文档的问题（改为按文件名匹配 + activate）
- 测试：`tests/table.rs::cell_number_format`
- 提交：本轮提交

## 2026-12-01 06:09 · 对象：表格数字格式（补百分比与数字类型）

- 新对照样本揭示类型差异：
  - 货币（type=257）：需同时改头部标记
  - 百分比（type=258，dec=253）：只改尾部 key，头部不变
  - 日期（type=261）：单元格变成完全不同的 29 字节编码（日期序列号），暂不支持
- 调整：`table-format` 仅 currency 改头部，number/percent 只写尾部；date 明确报错
- 验证状态：货币已视觉确认（¥1234.00）；百分比/数字结构正确但本轮 Keynote 导出不稳定，未出图
- 提交：本轮提交

## 2026-12-01 21:23 · 插件同步：dsh-keynote 命令描述

- 插件 DESCRIPTION 从「58 条命令」更新到「120+ 条」，补齐 4.0 反射与全部新命令（table-format/chart-style/chart-axis/align/zorder 等）
- READ_ONLY 集合补齐：refs/props/get/check/dump/diff/audit/stats/doctor/version 及全部 *-props
- 语法检查通过
- 提交：本轮提交

## 2026-12-01 21:25 · 表格百分比格式：视觉验证通过

- `kn table-format … percent` 后 B3（5678）在 Keynote 显示为 **56%**
- 结论：百分比格式只改单元格尾部 key（type=258, dec=253），不需要改头部标记
- 顺带修复：`export-png`/`export-pdf` 对「已打开但文件名不匹配」的文档增加 document 1 兜底
- 提交：本轮提交

## 2026-12-01 21:27 · 工具：形状布尔（Swift 工具完成）

- 环境验证：macOS 27.2.1 + Swift 6.4，`CGPath.union/intersection/subtracting` 可用
- 新增 `tools/shape_bool.swift`：stdin 收 JSON（op/a/b 点列表），stdout 出结果点列表
- 实测：两个矩形 union 输出 8 点多边形
- 下一步：kn 集成——读形状 `super.pathsource.bezier_path_source.path.elements` 的点，调工具，重建路径并删除第二个对象
- 提交：本轮提交

## 2026-12-01 21:29 · 对象：形状布尔（union/intersect/subtract）

- 完成：`kn shape-boolean <src> <dst> <ref1> <ref2> <op>`
- 实现：读两形状路径点 → 调 `tools/bin/shape_bool`（CGPath 布尔）→ 重建 TSP.Path（moveTo/lineTo/closeSubpath）→ 写回 A 并从页面移除 B
- 工具查找：从可执行文件向上找 `tools/bin/shape_bool`
- 验证：union 得 4 顶点，check 引用完整，Keynote 打开 OK（14 页）
- 测试：`tests/shape.rs::shape_boolean_union`
- 提交：本轮提交

## 2026-12-01 21:31 · 调查：母版新建与图表数据标签

- 母版新建：AppleScript `make new slide layout` 返回 ok 但版式数 17→17（静默无效），此路不通
- 图表数据标签：`格式 → 图表` 菜单里有「显示序列数值标签」条目；但 AppleScript 的 `select chart` 不支持，UI 自动化选中图表也失败
- 结论：数据标签需要一次「在 Keynote 里勾选显示序列数值标签并保存」的对照样本，才能定位字段
- 提交：本轮提交

## 2026-12-01 21:33 · 调查：图片画廊（判死，需外部资料）

- `TSA.GalleryItem` 有定义（offset/scale/image_data/caption_storage…），但 `TSA.GalleryInfoArchive` 本身缺 proto
- AppleScript 字典里没有 gallery 类，无法用脚本创建样本定位类型 id
- 本地无 iWork proto 参考；要补定义需要外部资料或手工样本
- 处理：图片画廊暂列「需外部资料」，不引入猜测性字段写入（风险高）
- 提交：本轮提交

## 2026-12-01 21:35 · 对象：母版（新建版式，静态复制）

- 完成：`kn layout-add <src> <dst> <版式名> [--from 源版式]`
- 实现：复制源版式的 SlideArchive（改 name）与 SlideNode，新 ident 追加，挂进 `ThemeArchive.templates`
- 验证：`layouts` 显示 `master:命令行版式A`；check 引用完整；Keynote 打开 OK（21 页、24 个版式）
- 测试：`tests/master.rs::add_layout`
- 限制：复制的是现有版式（视觉相同，只是名字不同），不是空版式；深拷贝未做（共享原版式的对象）。AppleScript 的 make new slide layout 已证实静默无效
- 提交：本轮提交

## 2026-12-01 21:36 · 调查：表格日期格式的单元格编码

- 扫描现有 deck 找到日期格（`TST.TableDataList` type=261）：28 字节
  `05 03 … 48 10 02 00 | 1e 00 00 00 | 03 00 00 00 | 05 00 00 00 | 01 00 00 00`
- 用户样本里改成日期的格是 29 字节：
  `05 05 … 04 90 00 00 | 00 00 80 0d 90 96 c8 41 | 03 00 00 00 | 05 00 00 00`
- 共性：字节 16–19 = `03`（日期类型标记），尾部含格式 key
- 差异：日期值是 8 字节浮点（序列号），单元格长度与数字格不同 → 写入需要重建 buffer/offsets，不是单纯改尾部
- 结论：`table-format date` 需要单独实现「构造日期格」逻辑，本轮先记录结构，未实现写入
- 提交：本轮提交

## 2026-12-01 21:38 · 尝试并回滚：表格日期格式写入

- 按长江存储样本构造 28 字节日期格（type=3 + int32 序列号 + 格式 key）
- 实测：Keynote 打开后该格**显示为空**，说明日期格的编码/格式参数不完整（可能还需要 date_time_format 或不同的值编码）
- 处理：回滚 date 写入（恢复明确报错），保留结构调查结论；货币/数字/百分比不受影响
- 提交：本轮提交

## 2026-12-01 21:38 · 测试：新能力组合（版式新建 + 形状布尔）

- `tests/e2e.rs::new_capabilities_combine`：新建版式 → 校验 layouts → 形状布尔 → check
- 全部通过（3 个 e2e 用例）
- 提交：本轮提交

## 2026-12-01 21:41 · 对象：图片画廊（proto 其实存在）

- 修正判断：`TSA.GalleryInfo` **本来就在 proto 里**（字段 items[]/caption_mode/caption_storage），之前查 `GalleryInfoArchive` 查错了名字
- 新增：`kn gallery <deck>`（列出画廊与条目）、`gallery-add`（追加图片引用）、`gallery-remove`（按索引删除）
- 验证：样例库中没有画廊对象（扫 60 份 deck 未找到），只验证了「无画廊」路径与参数校验
- 测试：`tests/gallery.rs`
- 限制：写入未在真实画廊上验证（缺样本）
- 提交：本轮提交

## 2026-12-01 21:44 · 工具链：一键自检与依赖检查

- `scripts/check-all.sh`：一键跑全量测试 + 可选渲染回归
- `kn doctor` 增加 Pillow（render-check）与 swiftc（shape-boolean）检查
- 尝试用 AppleScript `set selection to chart` 选图表失败（Keynote 不支持），UI 自动化路径仍不可行
- 提交：本轮提交

## 2026-12-01 21:49 · 日期格式：第二次尝试仍失败（已回滚）

- 找到长江存储 deck 的日期格式条目：`date_time_format = "H:mm"` 或 `""`
- 补上 `date_time_format = "yyyy-MM-dd"` 并重写 28 字节日期格
- 实测：Keynote 打开正常，但该格**仍显示为空**（导出的三张图字节完全相同）
- 对比长江存储的日期格：结构一致（值 28 字节、尾 key 指向 261），差异只在日期格式字符串与值
- 判断：日期格的显示还依赖别的字段（可能是 CalculationEngine 的缓存值），缺对照样本无法确定
- 处理：再次回滚 date 分支（明确报错），货币/数字/百分比不受影响
- 提交：本轮提交

## 2026-12-01 21:58 · 对象：表格日期格式（用户样本打通，视觉验证通过）

- 用户提供 `tests/日期格式样本.key`，找到真实日期格（28 字节）：
  `05 05 00 00 | 00 00 08 00 | 04 90 00 00 | <double> | 03 00 00 00 | <key>`
- 值编码：**double = 2001-01-01 起的秒数**（样本值 797040000.0 → 2026-04-05 00:00）
- 格式条目：`type=261` + `date_time_format="y/M/d HH:mm"`
- 实现 `table-format … date --decimals <秒数>`；导出 PNG 显示 **2026/4/5 00:00**（与真实样本 sha256 一致）
- 之前两次失败原因：头部标记（05 05/08 00/04 90）与值编码（double 秒数）都不对
- 测试：`tests/table.rs::cell_date_format`
- 提交：本轮提交

## 2026-12-01 21:59 · 调查：图表数据标签（样本分析，未定位开关）

- 用户提供 `tests/图表标签样本.key`（图表已显示序列数值标签）
- 该图表 `ChartNonStyleArchive` 扩展字段只有 `f21 v=0`；改 f21=1 后标签仍显示（说明 f21 不是开关）
- `ChartStyleArchive` series 项结构与其他 deck 相同（f1 名称/f2-f6 颜色/f5 透明度/f7-f8 varint/f9-f10 嵌套颜色）
- 需要「同一图表关闭标签」的第二份样本做 A/B 对比，才能定位开关字段
- 提交：本轮提交

## 2026-12-01 22:02 · 对象：图表标题开关（样本副产品）

- 分析图表标签样本时发现：`ChartNonStyleArchive` 扩展字段的 **f21 控制图表标题显示**（删除 f21 → 标题消失）
- 新增 `kn chart … title=on|off`
- 验证：title=off 导出后标题消失（与手动删 f21 一致）
- 数据标签开关仍未定位（改 f21/删 f21/改 series f7 都不影响标签），需要「关闭标签」的对照样本
- 测试：`tests/chart.rs::chart_title_toggle`
- 提交：本轮提交

## 2026-12-01 22:04 · 对象：图表数据标签开关（样本打通）

- 用户图表样本里 `ChartSeriesNonStyleArchive` 的扩展字段 10000 内是 `f39 = 1`
- 试验：f39 改 0 → 导出**标签全部消失**；改回 1 → 标签恢复
- 实现 `kn chart … labels=on|off`（遍历 series_non_styles，改每个系列的 f39）
- 验证：labels=off 无标签、labels=on 显示 17/55/26…（PNG 目检）
- 测试：`tests/chart.rs::chart_value_labels_toggle`
- 提交：本轮提交

## 2026-12-01 22:52 · 四份样本侦察（画廊/线条/条件高亮/图例字体）

- **画廊**：样本里有 2 个 `TSA.GalleryItem`（17 字节），但 **没有 `TSA.GalleryInfo` 容器**；refs 只显示 3 个对象（title/body/image），容器类型未定位
- **线条箭头**：结构确认在 `shape_properties.head_line_end`（identifier="filled arrow"、is_filled、end_point、path）；尝试写入后形状消失（样式复制路径不对），已回滚
- **表格条件高亮**：单元格变成 **44 字节**（普通数字格 36 字节），尾部多出 `01 00 00 00 | 01 00 00 00` 两段，疑似条件高亮标记；规则与颜色实体未定位
- **图表图例字体**：本轮未分析
- 提交：本轮提交

## 2026-12-01 22:53 · 图表图例字体：结构侦察

- `LegendStyleArchive` 有扩展字段 10000（97 字节，含 f1 文本样式引用、f2/f3/f5 等数值）
- 其 f1 内 f5.f1 = 2652414 → 是「样式映射表」（identifier_to_style_map，含 captions-0-shapestyle-Object Caption 等条目）
- `ChartArchive.paragraph_styles` 有 25 个 TSWP.ParagraphStyleArchive（图表内各类文字的样式池）
- 图例文字用哪一条尚未确定；需要比对「改字体前后」或按 identifier 精确匹配
- 提交：本轮提交

## 2026-12-01 22:55 · 线条形状：样式表注册修复（形状仍不显示）

- 发现 `kn shape` 复制样式后**未注册进 StylesheetArchive**（448 条里查不到新 ident）
- 修复：样式表引用层级不固定，改为「找不到路径时退到文档唯一的 StylesheetArchive」
- 验证：新样式 ident 已出现在样式表（含 7031452=true）
- 但线条形状导出后**仍不可见**（与修复前同一张图）——问题不止注册，可能样式对象本身对 TSWP 线条形状另有要求
- 其他形状的回归测试（tests/shape.rs）全部通过
- 提交：本轮提交

## 2026-12-01 22:58 · 线条形状：找到「复制样式失效」的根因并提供 --inplace

- 根因：`kn shape` 复制出的新样式即使注册进样式表，Keynote 对 **TSWP 线条形状**仍不认，形状直接不画
- 验证：**原地改原样式**（不复制）时线条与箭头正常显示（opacity=0.9 目检通过）
- 新增 `kn shape … --inplace`：直接改原样式，不走复制
- 箭头参数 `head-arrow`/`tail-arrow` 改 identifier 生效（`head-arrow=none` 能去掉右端箭头），但**端点几何（end_point/path）没配套**，导致箭头出现在错误的一端
- 样本端点：head_line_end="filled arrow"（右）、tail_line_end="filled circle"（左）
- 结论：箭头要完整支持需按箭头类型同步改写 end_point/path，下一轮做
- 提交：本轮提交

## 2026-12-01 23:00 · 线条箭头：完整实现并视觉验证

- `none`：删掉对应端点的 line_end → 导出后该端无箭头（另一端圆点保留）
- `filled circle` 等：用另一端的完整几何（end_point/path/is_filled）当模板，只换 identifier → 右端正确显示圆点
- 两张导出 PNG 均目检通过（none 右端无箭头；circle 右端圆点）
- 用法：`kn shape <src> <dst> <ref> head-arrow=none|filled\ arrow|filled\ circle --inplace`（线条形状必须 --inplace，否则复制样式会失效）
- 测试：`tests/shape.rs::arrow_endpoints`
- 提交：本轮提交

## 2026-12-01 23:02 · 图片画廊：容器定位成功（ImageArchive 扩展字段 200）

- 画廊不是独立对象：存在 `TSD.ImageArchive` 的 **f200** 里
  `f200 { f1 repeated（每项 f1 = GalleryItem ident）, f2 = 数值 }`
- 重写 `gallery.rs`：list / add / remove 都改 f200
- 验证：样本识别出「图片对象 #2655892，2 个条目」；`gallery-remove 0` 后导出 PNG，画廊显示从第 1 张（花）变为第 2 张（人像）
- 测试：`tests/gallery.rs`（真实样本）
- 提交：本轮提交

## 2026-12-01 23:03 · 表格条件高亮：视觉确认与结构记录

- 样本导出：表格里出现橙色（不满足）与灰色（满足）背景的条件高亮，规则按数值判断
- 该表格**所有单元格都是 44 字节**（普通数字格 36 字节），尾部多出两段 `01 00 00 00`
- 样本里没有 `TST.ConditionalStyleSetArchive` 对象，规则实体未定位（可能内联在 Cell 里，或挂在 TableModel 的 formula owner）
- 结论：条件高亮需要继续逆向 Cell 44 字节的尾部字段，本轮记录未实现
- 提交：本轮提交

## 2026-12-01 23:04 · 图表图例字体：映射表定位（结构推进）

- 样式映射表 `2652414` 的条目里有 `chart-0-legend → LegendStyleArchive #2651480`，以及 `chart-0-paragraphStyle_0..N → ParagraphStyleArchive`
- `ChartArchive.paragraph_styles` 共 25 条，字号分布：50（多数）、34、32、30、0
- 图例**文字**用哪条 paragraphStyle 尚未确定（legend 条目指向的是图例框样式，不是文字样式）
- 本轮未实现图例字体命令；下一步可尝试「按用户实际改动的字号反查对应段落样式」
- 提交：本轮提交

## 2026-12-01 23:05 · 条件高亮：清除 Cell 尾部标记无效

- 试验：把橙色条件格（r2c2）44 字节的尾部 36–43 全清零 → 导出 PNG 与原始**完全相同**（sha256 一致）
- 结论：条件高亮的背景色不在 Cell 尾部的两个 `01` 字段里
- 可能位置：Cell 的 16–25 段、TableStyleArchive 的 conditional 部分，或独立的 ConditionalStyleSetArchive（样本里确实没有该类型对象）
- 条件高亮需要更深的逆向，本轮未突破
- 提交：本轮提交

## 2026-12-01 23:09 · 图表图例字体：试错法定位到 paragraphStyle_8

- 把 34pt 的样式 #2651499 字号改成 60 → 导出后**图例文字（区域 1/区域 2）明显变大**
- 该样式标识 = `chart-0-paragraphStyle_8`（不是 legend 条目）
- `chart-0-legend` 指向的 LegendStyleArchive 只有 style_identifier + stylesheet 引用，**不含字体**
- 结论：图例文字用段落样式池里的 `chart-0-paragraphStyle_8`，但「_8 这个编号」在不同图表不一致，需要进一步确定通用定位规则
- 下一步：提供按索引改图表样式池的命令（`kn chart … style-font=<N> --size`），并记录本样本的图例索引=8
- 提交：本轮提交

## 2026-12-01 23:11 · 图表样式池：按索引改字体（图例字体命令化）

- 新增 `kn chart … style-font=<索引> style-size=<字号> [style-name=<字体>]`：改 `ChartArchive.paragraph_styles[N]`
- 验证：`style-font=8 style-size=60` 后导出，图例文字「区域 1/区域 2」明显变大（与试错法结果一致）
- 说明：索引 8 是本样本的图例款式；其他图表需先读样式池确认（暂未发现通用规则）
- 测试：`tests/chart.rs::chart_style_font_by_index`
- 提交：本轮提交

## 2026-12-01 23:14 · 条件高亮：第三次盲试仍无效

- 把条件格 44 字节的 32–35（0f）清零 → 导出图与原始**完全相同**
- 至此已试过：尾部 36–43 清零、32–35 清零、检查表格样式层（无 conditional 字段）、确认样本无 ConditionalStyleSet 对象
- 结论：条件高亮的背景建立过程不在 Cell 的这几个可试位置；必须有「关闭条件高亮」的对照样本才能继续
- 提交：本轮提交

## 2026-12-01 23:38 · 表格条件高亮：对照样本打通（44 ↔ 36 字节）

- 用户提供「表格条件高亮原样.key」（无高亮）与「表格条件高亮样本.key」（有高亮）作 A/B 对照
- 同一单元格差异：36 字节（无）↔ 44 字节（有）
  - 无：`05 02 … 01 30 00 00 | 值 | 0(10) | 40 30 | 01 | 01`
  - 有：`05 02 … 81 31 00 00 | 值 | 0(10) | 40 30 | 02 | 0f | 01 | 01`
- 新增 `kn table-cond <src> <dst> <ref> <行> <列> on|off`：在 36/44 字节间转换，保留数值
- 验证：`off` 后导出 PNG，目标格橙色背景消失（值保留），其余格不变
- 测试：`tests/table.rs::conditional_highlight_flag`
- 提交：本轮提交

## 2026-12-01 23:42 · 图例字体：三份样本对比（索引 14 是差异位，但改 font_name 不生效）

- 三份样本（柱状图/面积图/环形图）的 `paragraph_styles` 完全一致，**只有索引 14 的 font_name 不同**：
  - 样本1：FZDBSJW--GB1-0（方正大标宋）
  - 样本2：WeibeiSC-Bold（魏碑）
  - 样本3：FZYANS_DAJW--GB1-0（方正雅宋）
- 三份的图例文字渲染确实不同（魏碑/雅宋），说明索引 14 就是图例文字样式
- 但用 `style-font=14 style-name=FZDBSJW--GB1-0` 改样本2 → 导出图例**仍为魏碑**（sha256 与未改相同）
- 结论：改 `char_properties.font_name` 不足以切换渲染字体，可能还需要 compatibility_font_name / font_features 或字体注册信息
- 提交：本轮提交

## 2026-12-01 23:46 · 图例字体：找到真正的字体字段并验证生效

- 对比两份样本的样式对象字节：差异是 **`char_properties.font_name` 字符串**
  - 样本1：`PingFangSC-Regular`
  - 样本2：`STBoliSC-Regular`（华文隶书）
- 该对象是 `TSWP.ParagraphStyleArchive`（样本1 里是 #2656672，字色红色）
- **验证**：把它的 font_name 改成 `STBoliSC-Regular` → 导出后图例文字**字体明显变化**（生效）
- 之前失败的原因：改的是 `ChartArchive.paragraph_styles[14]`（那是另一个对象，font_name 形如 FZDBSJW），真正的图例字体在样式表里的独立段落样式对象
- 通用定位（哪个对象是图例样式）仍未解决：三份样本的该对象 ident 不同，super.style_identifier 为空
- 提交：本轮提交

## 2026-12-01 23:46 · 图例字体：引用链定位（被样式表引用，无用途标识）

- 图例字体对象 #2656672 的引用者只有 `TSS.StylesheetArchive #2652414`（样式表的 styles 列表）
- 该对象的 `super.style_identifier` 为空 → **没有名字可用于识别用途**
- 扫描三份样本的全部 31 个 ParagraphStyleArchive，font_name 完全相同（说明 #2656672 不在那 31 个之内，或在扫描键上被合并）
- 结论：图例字体能改（已验证生效），但「哪条样式是图例」仍缺通用识别方式；下一步可试用 font_color 红色 + tsd_fill 组合特征
- 提交：本轮提交

## 2026-12-01 23:47 · 图例字体：内容特征定位失败（tsd_fill 太常见）

- 用「有 char_properties.tsd_fill 或 font_name 是纯 ASCII」筛 `TSWP.ParagraphStyleArchive` → 命中几十个，无法唯一识别图例
- `tsd_fill` 是普通字段，红色 font_color 也大量出现
- 结论：图例字体对象没有可用于自动识别的稳定特征（ident 不固定、style_identifier 为空、内容特征不唯一）
- 现状：改 `char_properties.font_name` 生效（已验证），但需要人工知道对象 ident 或用其他方式（如已知样本对照）
- 提交：本轮提交

## 2026-12-01 23:51 · 图例字体：定位规则成立（五份样本验证）

- 五份样本各有一个「font_name 不属于 Helvetica 系」的段落样式，就是图例字体样式：

| 样本 | ident | font_name |
|---|---|---|
| 1 | 2656672 | PingFangSC-Regular |
| 2 | 2656930 | STBaoliSC-Regular |
| 3 | 2656686 | FZYANS_DAJW--GB1-0 |
| 4 | 2656893 | FZLTHJW--GB1-0 |
| 5 | 2656863 | PingFangSC-Semibold |

- 规律：ident 都落在 26566xx–26569xx（正文样式在 26511xx–26514xx），且字体名不是 HelveticaNeue/Helvetica
- 实现 `kn chart … legend-font=<字体名>`：扫全篇 ParagraphStyleArchive，取唯一「非 Helvetica」的那个改 font_name
- 验证：样本 1 改 STBaoliSC-Regular → 导出图例明显变隶书
- 测试：`tests/chart.rs::chart_legend_font`
- 提交：本轮提交

## 2026-12-02 12:24 · 图例字号/颜色：实现但未验证生效

- 新增 `legend-size=<字号>`、`legend-color=#RRGGBB`（改同一图例样式对象的 font_size / font_color）
- 实测：`legend-size=40 legend-color=#1565C0` 导出后图例**仍是原字号与红色**（与只改字体的导出 md5 相同）
- 结论：图例字号/颜色不走 `char_properties.font_size/font_color`，可能绑在别处（如 ChartStyleArchive 的 legend 段）或渲染时被图表样式覆盖
- 保留命令但标为实验性；下一轮可对比「脚本改字号」与「Keynote UI 改字号」的样本
- 提交：本轮提交

## 2026-12-02 12:30 · 图例字号/颜色：用新样本验证生效

- 样本 6：图例样式 `font_size = 48`（用户改过字号）；样本 7：`font_color` 为蓝
- 实测：`legend-size=24` → 图例明显变小；`legend-color=#00A000` → 图例由蓝变绿（均目检）
- 之前对样本 1 不生效的原因：它的 `font_size = 0.0`（表示用默认值），改后可能被图表样式覆盖
- 三个参数现已全部验证：`legend-font` / `legend-size` / `legend-color`
- 测试：`tests/chart.rs::chart_legend_size_and_color`
- 提交：本轮提交

## 2026-12-02 12:38 · 环境：磁盘满导致测试失败，已清理

- 全量测试出现 3 个失败（annot 套件报 `No space left on device`），排查为根分区 100% 满
- 清理 `/tmp` 测试残留（多个 923MB 的 key）、`target/release/build`、pip/Homebrew/pnpm 缓存
- 清理后可用空间从 129MB 恢复到 15GB
- 定向测试全部通过：chart 14、table 16、shape 11、gallery 2
- 备注：以后不主动跑全量（按用户规则只跑定向），测试后清理临时 key
- 提交：本轮提交

## 2026-12-02 22:01 · 图表图例位置：验证生效

- `legend-x=200 legend-y=60` 后导出：图例从顶部移到图表右侧中部（目检）
- 注意：该图表的图例原本在顶部，坐标是图表内坐标系，200/60 会让图例偏出边界
- 标题样式试验：当前几个样本的图表标题都处于隐藏状态（title=on 未让标题出现），标题字体待有标题样本再推进
- 测试：`tests/chart.rs::chart_legend_position`
- 提交：本轮提交

## 2026-12-02 22:05 · 图表字体：样式池列举 + 颜色参数

- 新增 `kn chart-styles <deck> <ref>`：列出图表 25 条段落样式的索引 / 字体 / 字号 / 颜色
- `kn chart … style-color=#RRGGBB`：配合 style-font 指定索引后改文字颜色
- 现有字体能力盘点：文本/表格/形状走 text-style 系；图表图例走 legend-*（已三项验证）；图表其他文字走 style-font/size/name/color（需用 chart-styles 查索引）
- 限制：style-font 的索引与「标题/轴标签/数据标签」的对应关系仍需逐个试验（当前样本标题隐藏）
- 测试：`tests/chart.rs::chart_styles_list`
- 提交：本轮提交

## 2026-12-02 22:11 · 图表样式池索引对应：样本 8 试验（未完成对应表）

- 样本 8 有可见的标题「标题」、轴标签「数值轴/类别轴」、图例、数据标签，适合做对应试验
- 样式池：索引 14 = 图例（FZLTHJW--GB1-0 / 48pt / #00A1FE）；其余均为 HelveticaNeue（50 / 34 / 32 / 30pt）
- 试验 `style-font=18 style-size=100`：导出后**图例反而变小**，无法确定 18 对应哪个元素
- 结论：逐索引试验（25 次 × 1 分钟）成本高且互相干扰（可能多个索引共享同一渲染路径），对应表暂缓
- 现有能力：`chart-styles` 列索引 + `style-font/size/name/color` 按索引改；图例另有专用 `legend-*`
- 提交：本轮提交

## 2026-12-03 17:13 · 图表样式池修复尝试失败

- 改映射表 `chart-0-paragraphStyle_14 → 2651505` 的 font_size=100 → 导出画面仍与原图完全一致
- 结合此前 25 条全改色无变化：图表非图例文字的样式是运行时从模板克隆生成，静态文件里改不生效
- `style-*` 与 `chart-styles` 保留（按用户要求不删），但实测无效，无法修复到生效
- 真实可用的仍是 `legend-*`（改的是样式表里实际被引用的段落样式）

## 2026-12-03 17:16 · 图表样式池修复：数据源改为 ChartStylePreset（渲染实际使用）

- 找到关键：`ChartArchive.preset`（字段 4）→ `TSCH.ChartStylePreset.paragraph_styles`（字段 6）才是渲染用样式
- 证据：把样本 8 所有 preset 的 150 条段落样式字号改成 100 → 导出后**标题/轴标签/数据标签/类别标签全部变大**
- 修复：`chart-styles` 改为列 `chart.preset` 指向预设的段落样式；`style-font/size/name/color` 改为改这些对象
- 单索引验证：改索引 3 未观察到变化（该槽位可能未被使用），需逐个试；机制已验证正确

## 2026-12-03 17:16 · 图表样式池修复成功（预设路线验证）

- 二分试验：把 6 个预设的 idx<13 段落样式字号改 100 → 导出后**数据标签全部变大**（17/55/26/43/53/70/96/58）
- 说明 `ChartStylePreset.paragraph_styles` 就是渲染数据源，且不同索引对应不同图表文字
- 修复后 `style-font=N style-size=S` 走这条路径：索引 N 对 → 生效；索引 N 不对 → 无变化（需试）
- 与之前失败的区别：旧实现改 `ChartArchive.paragraph_styles`（模板，不参与渲染）

## 2026-12-03 17:19 · 图表预设索引：多个索引各自生效

- 二分结果：改 idx 0 → 画面变化 A（md5 3da7617c）；改 idx 1-2 → 变化 B（deacdefe，数据标签变大）
- 说明预设段落样式里多个索引都参与渲染，各自对应不同元素，不是「一个索引对应全部文字」
- 结论：`style-font=N` 能生效（N 对时），但「N 对应哪个元素」需逐个试；`chart-styles` 可列出候选
- 提交：本轮提交

## 2026-12-03 17:20 · 图表预设索引分组（网格试验）

同时把 25 条样式按五档字号改（idx 0-4=20pt、5-9=40pt、10-14=60pt、15-19=80pt、20-24=100pt），导出后观察：

| 索引区间 | 影响到的元素 |
|---|---|
| idx 0-4 | 标题、图例、数据标签（都变小） |
| idx 20-24 | 数值轴刻度、轴标题「数值轴」、类别标签（都变巨大） |
| idx 5-19 | 本次未观察到明显变化 |

附带发现：字体变大后图例与类别标签区出现文字重叠（Keynote 不做自动换行/避让）。

## 2026-12-03 17:31 · 图表预设索引：自动化扫描不可靠，止于分组结论

- 逐条扫描脚本的导出结果全部相同（daa66cda），但手工单张导出（idx 0）能得到不同画面（3da7617c）——说明脚本里 Keynote 打开/导出时机不可靠
- 单条验证需要人工逐次打开+导出，25 条约 25 分钟，且每张图只能看出「有没有变」，看不出「哪个元素变」
- 决定：停在已确认的分组结论（idx 0-4 → 标题/图例/数据标签；idx 20-24 → 轴刻度/轴标题/类别标签），不再逐条建表
- 清理：删除扫描脚本与临时产物

## 2026-12-03 17:35 · 修复：export-png 的 Keynote 打开逻辑

- 问题：`export-png` 对未打开的文档报「无法打开（-2700）」，但手工 osascript open 同一文件可以成功
- 根因：旧脚本「按名匹配 → open + delay 3 → 再匹配」，Keynote 激活未完成时 open 失败且不重试
- 修复：改为「先关闭同名残留文档 → open → delay 4 → 确认文档数 > 0 → 导出 document 1」
- 验证：`export-png /tmp/e1.key` 成功导出 1 张 PNG
- 测试：`tests/e2e.rs::export_png_with_retry`（#[ignore]，需 Keynote）

## 2026-12-03 17:37 · 复核：之前的「预设索引生效」结论不可靠

用修好的 export-png 重跑网格试验（idx 0-4=20pt / 5-9=40 / 10-14=60 / 15-19=80 / 20-24=100）：

- **画面与原始样本完全相同**（sha256 cab4a79b = 原图）
- 说明改 `ChartStylePreset.paragraph_styles` 并不生效，之前那次「所有文字变大」应是把旧图当成新图（导出不可靠导致的误判）

另测：改样式表里唯一的非 Helvetica 段落样式（图例样式）的 font_size → 画面也不变；但改同一对象的 font_name 确实生效（图例变隶书）

结论：图表字体的可靠能力只有 `legend-font`（字体名）；`legend-size`/`legend-color` 在样本 6/7 上验证过，但在样本 8 的图例样式上不生效，情况依样本而异。`style-*` 仍无效。

## 2026-12-03 17:38 · 表格公式：结构调研（缺样本）

- `TSCE.FormulaArchive`：AST_node_array（公式语法树）+ host_column/host_row（宿主单元格）
- `TSCE.FormulaOwnerDependenciesArchive`：依赖记录（16 字段），样本里出现过 13 个，但那是依赖关系不是公式本体
- `TST.TableModelArchive` 无直接的 formula 字段（只有 hidden_state_formula_owner 与 conditional_style_formula_owner_id）
- 扫了 80 份 AIDoc deck：**没有一个含 `TSCE.FormulaArchive`**，样例库没有公式表格
- 结论：要实现表格公式，需要一份「单元格里设了公式（如 =SUM(B2:B4)）」的 .key 样本

## 2026-12-03 17:45 · 重大修复：export-png/-pdf 的相对路径 bug

- 根因：`osascript` 的工作目录与 shell 不同，传相对路径（如 tests/样例.key）时 `open POSIX file` 必然失败（-2700）
- 之前的「无法打开」大半是这个原因，不是 Keynote 状态问题
- 修复：`export_pdf` 先把源文件 `canonicalize` 成绝对路径、目标路径也转绝对，再交给 osascript
- 验证：`export-png tests/样例.key`（163MB / 154 页）成功导出 154 张 PNG

## 样例.key 情况

- 154 页，长江存储敏捷培训 D1；11 个表格
- 有 123 个 `FormulaOwnerDependenciesArchive`、36 个 `CellRecordTileArchive`，但**没有 `TSCE.FormulaArchive`**
- 说明这份样例里也没有「公式本体」对象，表格公式仍需一份真正设了公式的样本

## 2026-12-03 17:50 · 表格公式：止步（类型 id 未分配）

- `proto/TSCEArchives.proto:854` 有 `message FormulaArchive`（AST_node_array / host_row / host_column）
- 但 `proto/registry.json` 里 TSCE 只有 10 个类型，**没有 FormulaArchive 的 type-id 映射**
- 三份样本（表格样本1 / 样例 / 条件高亮样本）都只有 `FormulaOwnerDependenciesArchive`，没有 FormulaArchive 对象
- 推断：Keynote 不把公式存成独立 IWA 对象（而是内联在表格的某个未在 proto 里定义的字段），因此 kn 无法定位
- 结论：表格公式暂停，需要 iWork 格式的额外公开资料或逆向 Keynote 本体才能继续

## 2026-12-03 18:07 · 逆向 Keynote 本体：第一轮（Ghidra 超时，策略调整）

### 已确认事实

- Keynote 主二进制仅 585KB（启动器），实际代码在 301MB 的 Frameworks 里
- 核心框架：TSCharts 97M / Keynote 29M / TSTables 23M / TSDrawables 19M / TSApplication 18M / TSPersistence
- `TSCE::FormulaArchive` 的 protobuf 方法确实在 TSTables 里（_InternalParse / default_instance / _InternalSerialize）
- TSPersistence 里有 `TSP::ArchiveInfo`（IWA 包装头，含 type 字段）
- **没有任何 `archiveType()` / `archiveTypeId` 符号**——类型 id 不在被符号化的 C++ 方法里
- `proto/registry.json` 里 TSCE 只有 4000-4011 共 10 个，FormulaArchive 无 id；TST 在 6000-6384

### 障碍

- Hopper：需要 Apple Events 授权（DSH 里被系统拒绝）
- Ghidra：26MB arm64 切片导入+分析超过 330 秒默认超时；已把 `ghidra.startup_timeout_ms` 调到 1800000（30 分钟）
- 网络：github.com / npm 可达，raw.githubusercontent 超时；拿不到 cupertino-files 的公开 type-registry.json

### 下一轮策略

1. 用 Frida 动态插桩（REA instrument_with_frida）：hook IWA 写入路径，记录 (type_id, 类名) 对
2. 或先逆向 `TSP::ArchiveInfo` 的 setter 调用方，找静态类型表
3. 拿到 FormulaArchive 的 id 后：补 registry + 补 proto + 实现 table-formulas / table-formula

## 2026-12-03 18:11 · 逆向第二轮：Frida 可注入，但写路径未命中

### 进展

- Frida 17.25 可以 attach Keynote（pid 63185），ObjC bridge 可用（94934 个类）
- REA 的 Frida 会话报 `ObjC is not defined`（其 runtime 配置问题），改用 `frida` CLI 直接注入
- 找到 IWA 写入相关的类与方法：
  - `TSPComponentWriter`：
    `- writeArchiver:forObjectIdentifier:`
    `- archiveInfoMessage:archiver:packageWriter:`
  - `TSPArchiver`：
    `- updateMessageInfo:withArchiver:` / `- beginWrite` / `- serialize` / `- archive`

### 未成功

- hook `updateMessageInfo:withArchiver:` / `writeArchiver:forObjectIdentifier:` / `beginWrite` 后触发「另存为」，三者都**没有被调用**
- 推测：Keynote 的另存走的是复制/快照路径，没有对每个对象重新归档；需要换成「修改后保存」或专门的导出命令才能触发

### 下一轮

1. 试 hook `TSPPackageWriter` / `TSPArchiverManager` 层
2. 或改为 hook protobuf 层：`TSP::ArchiveInfo` 的字段赋值（需先定位符号）
3. 或换目标：先不追 type-id 全表，改为「用已知的 633 个 id + 猜测 4002/4006」直接实现公式命令，再用 Keynote 打开验证

## 2026-12-03 18:12 · 逆向第三轮：写路径 hook 仍不触发；转请用户提供公式样本

- hook `TSPArchiver beginWrite` 后「另存为」和「修改后保存」都不触发
- 推测：Keynote 的保存走快照/复制路径，不经过逐对象归档；或方法被子类 override（hook 父类无效）
- 已把「提供公式样本」写入 WAITING.md，这是当前最省时的解法
- 已把「给 DSH 开 Hopper 自动化权限」也写入 WAITING.md（可选，能大幅加速静态逆向）

## 2026-12-03 18:17 · 逆向第四轮：读取路径 hook 也不触发，动态法暂不可行

已尝试的 hook 点（全部挂上但调用时无输出）：

| 类 | 方法 | 结果 |
|---|---|---|
| TSPComponentWriter | writeArchiver:forObjectIdentifier: | 无调用 |
| TSPArchiver | updateMessageInfo:withArchiver: | 无调用 |
| TSPArchiver | beginWrite | 无调用 |
| TSPPackageWriteCoordinator | archiveComponent / writeComponent / writeRootObject | 无调用 |
| TSPComponentReader | componentParser:didReadArchiveInfo:stream:error: | 无调用 |

触发方式覆盖了：另存为、修改后保存、关闭保存、打开文件。

结论：Keynote 的这些 ObjC 方法可能被 Swift 层替换/封装，或者实际走的是不经过这些 selector 的路径。动态法在当前工具链（Frida 17.25 + hardened runtime）下无法拿到 type-id ↔ 类名 的对应。

下一步：转纯静态。用 Ghidra（已把超时调到 30 分钟）分析 TSTables 的 arm64 切片，重点看 `TSE`/`TSP` 里与 Archive 类型注册有关的数据段。

## 2026-12-03 18:17 · 公式 AST 结构确认；静态逆向无符号可用，转「猜测 + 试验」

### AST 结构（proto/TSCEArchives.proto:795）

```proto
message ASTNodeArchive {
  required ASTNodeType AST_node_type = 1;
  optional uint32 AST_function_node_index = 2;
  optional uint32 AST_function_node_numArgs = 3;
  optional double AST_number_node_number = 4;
  optional bool AST_boolean_node_boolean = 5;
  optional string AST_string_node_string = 6;
  optional double AST_date_node_dateNum = 7;
  optional uint32 AST_array_node_numCol = 11;
  ...
}
```

- `FormulaArchive.ast_node_array.ast_node` 是节点数组（后序/前序待验证）
- 构造简单公式（常量、单元格引用、四则运算）是可行的，但需要先知道 FormulaArchive 的 type-id

### 静态逆向结论

- TSPersistence / Keynote.framework 都**没有 Swift 符号**（nm 显示 0 个 $s 符号）
- 也没有 `archiveType` / `typeRegistry` 之类的字符串
- TSCE 的 type-id 段是 4000–4011，**空缺 4002 和 4006**，FormulaArchive 大概率是其中之一

### 下轮计划

1. 在 `proto/registry.json` 里把 4002 映射到 `TSCE.FormulaArchive`，重新生成 registry
2. 构造一个只有 `=1+2` 常量公式的最小 .key，用 Keynote 打开看它认不认
3. 认了 → 继续补函数/引用节点；不认 → 换 4006 再试

## 2026-12-03 18:26 · 表格公式：registry 补 4002 + 读写命令，但渲染未生效

### 已完成

- `proto/registry.json` 新增 `"4002": "TSCE.FormulaArchive"`（TSCE 段 4000-4011 里空缺的两个之一）
- `src/table.rs` 里发现 **`merge_formula()` 早已实现**（COLON_TRACT 范围 + FUNCTION 节点，函数索引 168 = SUM），复用它做 `sum_formula()`
- 新增 `kn table-formulas <deck> <ref>`：列出 TableDataList 里带 formula 的条目（能读回自己写的公式）
- 新增 `kn table-formula <src> <dst> <ref> <行> <列> sum <r1> <c1> <r2> <c2>`
- 测试 `tests/table.rs::formula_read_write`

### 未生效

- 写出的文件 Keynote 能正常打开（不崩），`check` 引用完整
- 但导出 PNG 后目标单元格**仍显示原值**（R5C3=6，没有变成 SUM 结果 83）
- 推测：只改了 Cell 尾部的「格式 key」，公式格还需要把 Cell 的**值类型**改成 formula、并配套计算引擎的记录

### 结论

需要一份真实公式样本才能确定 Cell 编码（已写入 WAITING.md）

## 2026-12-03 18:28 · 公式：Keynote 另存不修正我的写入，但仍然不计算

### 关键试验：让 Keynote 另存我写的文件，对比差异

- 我写的 `/tmp/f2.key`（489104 字节）→ Keynote 打开后另存 `/tmp/f2-resaved.key`（489245 字节）
- 解压对比：**Tile.iwa / DataList 都没有差异**
  - 说明 Keynote 接受了我写的单元格和公式表结构，没有「修正」它们
- CalculationEngine / Document / Metadata 有差异（常规保存差异）
- 两边 `FormulaOwnerDependenciesArchive` 都是 13 个——Keynote **没有为我写的公式新增计算记录**

### 另一试验：改 Cell 头类型

- 把 R5C3 的 Cell 头 `05 02` 改成 `05 03`（猜测公式类型）→ 导出仍显示原值 6

### 结论

- 公式 entry 写进去了但处于「游离」状态：Cell 没有真正引用它，计算引擎也不认
- 缺的是「公式格 Cell 的完整编码」——必须对照真实公式样本才能确定
- 这条路已经试了 5 种方案（改尾部 key、改头部类型、改 host、让 Keynote 重存），都没有让公式算出来

### 下轮

- 转做其他能力（不再在公式上盲试）
- 候选：`TSCE.CellRecordTileArchive` 的读、`TST.HiddenStateFormulaOwnerArchive` 的结构、或者 kn 现有命令的空白点

## 2026-12-03 18:29 · 新增 kt registry 命令 + IWA 类型覆盖报告

- `kn registry [模块前缀]`：列出 IWA 类型注册表（如 `kn registry TSCE` 列出 11 条）
- 新增 `docs/registry-coverage.zh-CN.md`：记录 proto 1349 消息 vs registry 632 映射的差异
- **重要发现**：TSCE 有 101 个 proto 消息，但只有 11 个有 type-id——其余 90 个是内联消息（作为父消息字段存在，不独立存储）
- 这解释了公式命令的方向是对的（FormulaArchive 内联在 ListEntry 里），缺的只是 Cell 引用方式
- 测试：`tests/registry.rs`

### 本轮补充（2026-12-03 18:30）

- 已实现 `kn registry`（列出/过滤 IWA 类型映射）
- 新增 `docs/registry-coverage.zh-CN.md`
- 发现：`TSCE` 101 个 proto 消息中只有 11 个独立存储，其余是内联——这解释了为什么公式难做

## 2026-12-03 18:30 · 新增 kn table-deps（公式依赖读取）

- `kn table-deps <deck>`：列出 `TSCE.CellRecordTileArchive` 里的依赖记录（哪些格参与计算、是否循环、脏计数）
- 样本 1 读出的依赖块：3 个（R5C2 单条、R2C1/R2C2、R1C1/R1C2…）
- 用途：查看公式的依赖关系图，也为将来打通公式计算提供观测手段
- 测试：`tests/tabledeps.rs`

## 2026-12-03 18:32 · 找到 CellType 枚举（formula=4），但改 Cell 头仍不计算

### 发现

`TST.CellType` 枚举（proto/TSTArchives.proto:14）：

| 值 | 类型 |
|---|---|
| 2 | numberCellType（普通数字格，与观察到的 `05 02` 吻合） |
| 3 | textCellType |
| **4** | **formulaCellType** |
| 5 | dateCellType |
| 6 | boolCellType |
| 8 | formulaErrorCellType |

### 试验

- 把 R5C3 的 Cell 头从 `05 02` 改成 `05 04`（formula 类型）→ 导出仍显示原值 6，没有计算
- 说明「Cell 头第二字节 = CellType」这个假设也不成立，或者公式格还需要更多配套

### 其他确认

- `TST.FormulaStoreArchive`（next_formula_index + formulas 列表）在 proto 里有定义，但 registry 无 id、样本里也没有该对象 → 同样是内联
- `TST.HiddenStateFormulaOwnerArchive` 是「隐藏行列/过滤」的所有者，与公式计算无关（22 个样本里字段只有 owner_id + flag）

### 下一步

公式这条路已经试了 7 种组合（尾部 key、head 类型 3/4、host、另存对比、FormulaStore、HiddenStateOwner）。除非有真实样本，否则不再盲试。

## 2026-12-03 18:33 · 文档整合：交付报告补逆向章节

- `docs/kn-4.0-report.zh-CN.md` 新增「十一、Keynote 本体逆向」：目标、已确认事实表、注册表覆盖、补的 4002、Frida 尝试清单、公式当前状态、未完成路径
- 顺带确认：`KN.SlideStylePropertiesArchive` 只有 fill/transition/占位符可见性，**没有页面边框字段**（页面边框不是幻灯片级属性）
- `kn slide` 已覆盖 bg/bg-gradient/占位符显隐

## 2026-12-03 18:34 · 增强 kn diff（对象级字节差异）

- 原实现按 (类型#页) 匹配，两份文件 ident 不同时匹配失败 → 报「0 差异」
- 改为**按 ident 匹配 + 对象字节比较**，输出：`- 仅左 / + 仅右 / ~ 字节差异（含共同前缀长度）`
- 实测两份条件高亮样本：新增 11、仅左 7、修改 8（含 Tile 6172→6332 字节）
- **附带发现**：条件高亮样本里有一个 `TST.ConditionalStyleSetArchive`（之前扫 types 时没注意到）——这才是条件高亮的规则对象
- 测试：`tests/diff.rs`

## 2026-12-03 18:35 · 重大发现：条件高亮有独立的规则对象（之前漏看了）

- 用增强后的 `kn diff` 发现条件高亮样本里有一个 `TST.ConditionalStyleSetArchive`（#7033485）
- 之前 `kn types | grep conditional` 返回 0，是因为 types 只输出前 20 条类型（被截断），漏看了
- 结构：`ruleCount` + `rules.rule[]`（每条含 `cell_style` 引用 + `predicate`（含 formula AST））
- 样本内容：1 条规则，样式 #7033487，谓词 3 个 AST 节点（LINKED_CELL_REF_NODE + 比较）
- 新增 `kn table-cond-rules <deck>`：列出条件高亮规则
- 测试：`tests/condrules.rs`

## 2026-12-03 18:37 · 条件高亮规则写入（结构生效，渲染未变）

- 新增 `kn table-cond-rule <src> <dst> <阈值>`：复制现有规则、改谓词里的 NUMBER 节点值、追加到 rules
- 实测：ruleCount 从 1 变 2，`table-cond-rules` 能读回两条（样式同为 #7033487，谓词各 3 节点）
- 但导出 PNG 与原始**完全相同**——新规则没有改变渲染（可能规则优先级/重新计算机制）
- 测试：`tests/condrule.rs`

## 2026-12-03 18:37 · 条件高亮规则：可读写结构，但渲染不重算

- 改**现有规则**的阈值（NUMBER 节点 6.0 → 3.0）→ 导出 PNG 与原始完全相同
- 说明条件高亮的渲染由计算引擎的**缓存结果**驱动；改规则对象不会触发重算
- 与表格公式是同一类问题：静态结构改了，引擎缓存不动

### 当前能力

| 命令 | 状态 |
|---|---|
| `table-cond-rules` 读取规则 | ✅ |
| `table-cond-rule` 添加规则 | ✅ 结构生效（ruleCount 1→2），渲染未变 |
| `table-cond` 开关高亮标记 | ✅ 视觉验证过（44↔36 字节） |

## 2026-12-03 18:38 · 修复 kn types 的截断问题

- 根因：`types` 里写死了 `take(30)`，排后面的类型（如 `TST.ConditionalStyleSetArchive`）看不到
- 上一轮就是这样漏看了条件高亮规则对象
- 改为：默认输出**全部**类型（78 条），可选第二个参数限制条数（`kn types <deck> 5`）
- 测试：`tests/types.rs`（全量含 Conditional / 限制条数两条）

## 2026-12-03 18:38 · 其他截断检查

- `check` 有 `take(20/50)`（解码失败/悬空引用摘要），属于检查摘要的正常显示，但会漏掉超过 50 条的悬空引用
- `dump` 有 `take(15/3)`（字段/字符串预览），同样是摘要性质
- 判断：这些是「摘要型输出」，与 `types` 那种「唯一清单被截断」不同，暂不改

## 2026-12-03 18:39 · check --verbose 不再截断引用明细

- 原实现 verbose 模式下也只显示前 50 条悬空引用明细，解码失败固定前 20 条
- 改为：verbose 时**全部显示**（默认仍摘要）
- 验证：线条形状样本默认 10 行摘要 vs verbose 30 行（含 20 条完整明细）
- 测试：`tests/check.rs::check_verbose_lists_all`

## 2026-12-03 18:40 · 条件高亮规则支持比较运算符

- 解析出比较运算符在 **AST 节点类型**里（不在 qualifier 字段）：
  `GREATER_THAN_NODE=7 / GE=8 / LESS_THAN=9 / LE=10 / EQUAL_TO=11 / NOT_EQUAL=12`
- 样本规则用的是 11（等于），predicate_type=5、qualifier1/2 都是 0
- `table-cond-rule` 新增第 4 个参数（运算符，默认 `=`）：支持 `= == > >= < <= != `
- 实测 `> 5` 写入成功（ruleCount 1→2），渲染仍不重算（已知限制）
- 测试：`tests/condrule.rs` 新增 2 条（运算符生效 / 非法运算符报错）

## 2026-12-03 18:41 · registry 支持类型名片段搜索 + 文档补枚举

- `kn registry` 的过滤参数现在两种都认：模块前缀（`TSCE`）或类型名片段（`Formula`，大小写不敏感）
- `kn registry Formula` 能同时列出 TSCE 和 TST 里所有含 Formula 的类型
- `docs/registry-coverage.zh-CN.md` 补了 `TST.CellType` 与 `TSCE.ASTNodeType` 两个枚举表，以及条件高亮规则的完整结构
- 测试：`tests/registry.rs` 新增 2 条

## 2026-12-03 18:41 · diff 支持 --type 类型过滤

- `kn diff <a> <b> --type Table` 只显示类型名含 `Table` 的对象差异
- 实测两份条件高亮样本：过滤后只剩 `TST.TableDataList（字节 4 → 17）`
- 测试：`tests/diff.rs::diff_type_filter`

## 2026-12-03 18:42 · diff 支持 --page 页过滤

- `kn diff <a> <b> --page N`：只显示第 N 页的对象差异（页码 1 基；文档级对象 page=0，不受过滤影响）
- 实现：用 `object::index` 建 ident→page 映射，两侧任一侧能定位到页即可
- 测试：`tests/diff.rs` 新增 2 条（page 1 有输出 / page 9 排除第 1 页对象）

- 补充：页过滤只对「能定位到具体页」的对象生效；文档级对象（page=0）始终显示，这是当前实现的已知边界
