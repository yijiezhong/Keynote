//! kn 命令入口。
use kn::{animcmd, fieldmap, gallery, annotcmd, apple, audit, batch, build, chart, chartcmd, check, color, doccmd, dumpcmd, imagecmd, inspect2, layoutcmd, legacy, media, mediacmd, object, objcmd, propcmd, reflect, schema, shape, shapecmd, slide, slidecmd, style, table, tablecmd, textcmd, textstyle, themecmd, write};

/// 参数用错命令时给跨命令提示（2026-12-08）。
///
/// 典型：`kn para --size 20` 里的 `--size` 是**字符**属性，属于 `kn text-style`。
/// 只报「未知参数」会让用户以为工具不支持，实际是用错命令。
fn wrong_cmd_hint(arg: &str) -> Option<&'static str> {
    match arg {
        "--size" | "--color" | "--bold" | "--italic" | "--highlight" | "--font"
        | "--baseline" | "--tracking" | "--underline" | "--strikethru" | "--caps" => {
            Some("这是字符属性，请用 kn text-style（批量用 kn char-pages）")
        }
        "--align" | "--line-spacing" | "--first-line-indent" | "--left-indent"
        | "--right-indent" | "--space-before" | "--space-after" | "--keep-together" => {
            Some("这是段落属性，请用 kn para（批量用 kn para-pages）")
        }
        "--min" | "--max" => Some("轴范围字段未定位，请用 Keynote UI 改"),
        "--page" => Some("该命令不支持 --page；用 kn outline 按页看内容"),
        _ => None,
    }
}

/// 全部已知命令名（从 main.rs 的 `Some("...")` 分支提取，2026-12-08）。
/// 用途：命令拼错时给「是否想用 xxx」的建议。
const ALL_COMMANDS: &[&str] = &[
    "add-build", "add-col", "add-row", "add-slide", "align", "alt-text",
    "append-note", "attribution", "audit", "batch", "build", "build-order",
    "builds", "builds-list", "change-layout", "char-pages", "chart", "chart-axis",
    "chart-csv", "chart-data", "chart-labels", "chart-props", "chart-style", "chart-styles",
    "charts", "check", "check-notes", "colors", "columns", "comment-add",
    "comment-get", "comment-set", "del-chart", "del-col", "del-image", "del-row",
    "del-shape", "del-slide", "del-table", "diff", "doc", "doc-props",
    "doctor", "dropcap", "dump", "dup-chart", "dup-image", "dup-shape",
    "dup-slide", "edit", "export-pdf", "export-png", "export-text", "field-map",
    "gallery", "gallery-add", "gallery-remove", "get", "group", "guide",
    "help", "image", "image-info", "image-mask", "image-props", "images",
    "info", "insert-chart", "insert-image", "insert-image-paste", "insert-shape", "insert-table",
    "insert-text", "layout-add", "layouts", "limits", "link", "link-get",
    "links", "list", "lock", "master", "media", "media-props",
    "media-set", "merge-cells", "move-slide", "movies", "new", "note",
    "notes", "object", "object-props", "outline", "para", "para-pages",
    "path", "props", "raw", "refs", "registry", "replace-text",
    "restyle-pages", "schema", "search", "search-dir", "set", "set-bg",
    "set-build", "set-cell", "set-chart", "set-color", "set-image", "set-link",
    "set-note", "set-raw", "set-shape", "set-shape-geometry", "set-style", "set-table-border",
    "set-table-fill", "set-table-size", "set-text", "set-text-color", "set-text-style", "set-transition",
    "shape", "shape-boolean", "shape-props", "shapes", "skip", "skip-many",
    "slide", "slide-props", "slides", "stats", "styles", "table",
    "table-cell", "table-cell-info", "table-cell-style", "table-cells", "table-cond", "table-cond-rule",
    "table-cond-rules", "table-csv", "table-deps", "table-format", "table-formula", "table-formulas",
    "table-import", "table-move", "table-move-col", "table-props", "table-sort", "table-style",
    "table-text", "tables", "tabs", "text", "text-get", "text-set",
    "text-style", "texts", "theme-colors", "transition", "transitions", "types",
    "ungroup", "verify", "version", "zorder",
];

/// 编辑距离（Levenshtein），只用于短字符串（命令名）。
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// 与输入最接近的命令（编辑距离 ≤ 2，或前缀匹配）。
fn suggest_command(input: &str) -> Option<&'static str> {
    let mut best: Option<(usize, &'static str)> = None;
    for c in ALL_COMMANDS {
        let d = if c.starts_with(input) || input.starts_with(c) { 1 } else { edit_distance(input, c) };
        if d <= 2 && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, c));
        }
    }
    best.map(|(_, c)| c)
}

fn usage() {
    println!("kn (Rust) — Apple Keynote .key 工具");
    println!();
    // 2026-12-08：常用命令速查（新手 90% 的需求都在这里，不用翻完整列表）
    println!("最常用（90% 的场景）：");
    println!("  kn outline  <deck.key>                    看每页标题/正文/备注");
    println!("  kn audit    <deck.key> [--strict]         体检：结构/内容/排版/无障碍/媒体/分辨率");
    println!("  kn texts    <deck.key> [关键字] [--page N] 列出所有文字对象");
    println!("  kn set-text <src> <dst> <页> <title|body> <文本>   改文字");
    println!("  kn para     <src> <dst> <ref> [--line-spacing F] [--align X]   改段落");
    println!("  kn text-style <src> <dst> <ref> [--size N] [--color HEX]       改字号/颜色");
    println!("  kn restyle-pages <src> <dst> <页范围> [选项]   批量改 100+ 页的排版（快 200 倍）");
    println!("  kn export-png <deck.key> <目录> [dpi]     导出 PNG");
    println!("  kn new      <dst.key> [--title T] [--body B]   新建文档");
    println!();
    println!("完整命令列表（{} 条）：", ALL_COMMANDS.len());
    println!("  kn list   <deck.key>             列出 zip 条目");    println!("  kn list-style <src> <dst> <ref> <样式ident>  套用列表样式（与 kn list 区分）");

    println!("  kn verify <deck.key> [--json]    IWA / 段 / 对象 / slides 统计");
    println!("  kn text   <deck.key> [关键字]    按对象提取可见字符串");
    println!("  kn texts  <deck.key> [关键字] [--json] [--page N]  按文本对象列出文字（kind/页码/文件/内容）
  kn export-text <deck.key> [--json] [--page N]  按页导出完整文字
  kn search-dir <目录> <关键字>               跨多个 .key 批量搜索
  kn search <deck.key> <关键字> [--json] [--page N] [--regex] [--kind 类型] [--count]  跨对象搜索文字");
    println!("  kn types  <deck.key> [条数] [--json]  对象类型计数（默认全量）
  kn registry [模块前缀] [--json] [--limit N]   IWA 类型注册表（632 个）");
    println!("  kn slides  <deck.key> [--json] [--page N]  列出幻灯片（加 --page 看单页详情）");
    println!("  kn outline <deck.key> [--json|--md] [--notes] [--numbers] [--limit N]  按页导出标题/正文");
    println!("  kn set-text <src> <dst> <页> <title|body> <文本>");
    println!("  kn skip <src> <dst> <页码|1-3,7> [--off]");
    println!("  kn skip-many <src> <dst> <表达式> [--off]");
    println!("  kn del-table <src> <dst> <页> <ident>   删除页上的表格
  kn tables <deck.key> [--json] [--limit N] [--page N]  列出表格");
    println!("  kn del-col <src> <dst> <ident> <列>");
    println!("  kn add-col <src> <dst> <ident> [--at N]");
    println!("  kn add-row <src> <dst> <ident> <源行> [--at N]");
    println!("  kn del-row <src> <dst> <ident> <行>");
    println!("  kn set-table-size <src> <dst> <ident> [--row-height H] [--col-width W]");
    println!("  kn set-cell <src> <dst> <ident> <行> <列> <新值>");
    println!("  kn del-slide <src> <dst> <页码>");
    println!("  kn move-slide <src> <dst> <原页码> <目标页码>  调整页序");
    println!("  kn dup-slide <src> <dst> <页码>");
    println!("  kn insert-text <src> <dst> <页> <x> <y> <宽> <高> <文字>  插入文本框\n  kn insert-shape <src> <dst> <页> <x> <y> <宽> <高>  插入矩形形状
  kn insert-table <src> <dst> <页> <行> <列> <x> <y> <宽> <高>  插入表格
  kn insert-chart <src> <dst> <页> <x> <y> <宽> <高>  插入图表
  kn insert-image <src> <dst> <页> <图片> [x] [y] [width]");
    println!("  kn set-image <src> <dst> <图片ident> <新图片>");
    println!("  kn edit <src> <dst> <iwa名|-> <旧串> <新串> [--resize]");
    println!("  kn set-text-color <src> <dst> <页> <title|body> <#RRGGBB>");
    println!("  kn set-text-style <src> <dst> <页> <title|body> [--size] [--bold] [--italic] [--color] [--substr]");
    println!("  kn set-table-border <src> <dst> <ident> [color=#RRGGBB width=4]");
    println!("  kn merge-cells <src> <dst> <ident> <r1> <c1> <r2> <c2>");
    println!("  kn set-table-fill <src> <dst> <ident> [--body C] [--header C] [--band C]");
    println!("  kn set-shape <src> <dst> <页> <路径> <#RRGGBB>");
    println!("  kn dup-shape <src> <dst> <页> <路径> [--offset dx,dy]   复制形状（也支持图片，别名 dup-image/dup-chart）");
    println!("  kn group <src> <dst> <页> <路径1,路径2>");
    println!("  kn ungroup <src> <dst> <页> <组路径>");
    println!("  kn del-shape <src> <dst> <页> <路径>");
    println!("  kn set-bg <src> <dst> <页码> <#RRGGBB>");
    println!("  kn set-shape-geometry <src> <dst> <页> <路径> [x= y= w= h=]");
    println!("  kn styles <deck.key> [关键字]");
    println!("  kn set-style <src> <dst> <样式ident> <属性=值>");
    println!("  kn chart-styles <deck> <图表引用> [--json]  列出图表段落样式池");
    println!("  kn del-chart <src> <dst> <页> <ident>   删除页上的图表
  kn charts <deck.key> [--json] [--limit N] [--page N]  列出图表结构与数据");
    println!("  kn set-chart <src> <dst> <图表ident> <行> <列> <新值>");
    println!("  kn colors <deck.key> [--json] [--limit N] [--used]   内联 RGB 颜色（--used 去重计数）");
    println!("  kn set-color <src> <dst> <序号> <#RRGGBB> [--alpha a]");
    println!("  kn batch <in-dir> <out-dir> <子命令> [参数...]");
    println!("  kn gallery-add <src> <dst> <画廊ident> <图片ident>   往画廊加图");
    println!("  kn gallery-remove <src> <dst> <画廊ident> <索引>      从画廊删图");
    println!("  kn gallery <deck.key> [--limit N]              列出图片画廊");
    println!("  kn del-image <src> <dst> <页> <ident>   删除页上的图片");
    println!("  kn images <deck.key> [--json] [--page N] [--limit N]  列出图片");
    println!("  kn movies <deck.key> [--json] [--page N] [--audio-only|--video-only]  列出影片/音频");
    println!("  kn image-info <deck.key> <图片ident>   单张图片的 data 字节与编码尺寸");
    println!("  kn links <deck.key> [--json] [--limit N]");
    println!("  kn builds <deck.key> [--json] [--limit N]   列出构建块");
    println!("  kn builds-list <deck.key>       builds 的别名");
    println!("  kn guide <src> <dst> <slide:N> [h:100 v:200 …] [--clear]   幻灯片参考线");
    println!("  kn attribution <src> <dst> <图片ref> k=v...   图片版权署名（title/author/url）");
    println!("  kn lock <src> <dst> <ref> on|off   锁定/解锁对象");
    println!("  kn alt-text <src> <dst> <ref> <文字>  设置对象无障碍描述（Accessibility）");
    println!("  kn set-link <src> <dst> <ident> <url>");
    println!("  kn set-transition <src> <dst> <页> <effect> [duration]   转场（也支持 effect=/duration=/timing=1..5/delivery=1..4）");
    println!("  kn add-build <src> <dst> <页> <路径> [effect]   加构建（effect=… 或位置参数）");
    println!("  kn set-build <src> <dst> <块ident> [duration=2.5] [automatic=true] [effect=…] [animation-type=…] [delay=…] [direction=…] [delivery=…]");
    println!("  kn transitions <deck.key> [--json] [--limit N]  列出转场");
    println!("  kn audit <deck.key> [--json] [--strict] [--md]  文档体检（空标题/空正文/无备注/alt-text/重复 identifier）
  kn stats <deck.key> [--json]             页数/字数统计");
    println!("  kn notes <deck.key> [页码] [--json]      读取演讲者备注
  kn check-notes <deck.key> [--require 文本]");
    println!("  kn insert-image-paste <src> <dst> <页码> <图片>");
    println!("  kn change-layout <src> <dst> <页码> <版式>");
    println!("  kn add-slide <src> <dst> <版式> [--title T] [--body B] [--after N] [--replace N]");
    println!("  kn new <输出.key> [--theme T] [--layout L] [--title T] [--body B] [--force]");
    println!("  kn set-note <src> <dst> <页> <文本>");
    println!("  kn append-note <src> <dst> <页> <文本>（note 是别名）");
    println!("  kn note <src> <dst> <页> <文本>");
    println!("  kn schema [包|类型] [--json]     列出 protobuf 类型与字段（可写属性参考）
  kn refs   <deck.key> [--kind K] [--page N] [--json]  列出可寻址对象
  kn props  <deck.key> <ref> [--all]        对象全部字段（JSON）
  kn raw    <deck.key> <ref>                对象原始 protobuf 字段树（逆向用）
  kn field-map [关键字] [--json]           .key 字段映射表（属性→对象→字段号）
  kn set-raw <src> <dst> <ref> 路径=值...     按原始字段树写（如 10000.39=0，逆向实验用）
  kn get    <deck.key> <ref> <path>        读单个字段
  kn set    <src> <dst> <ref> <path=值>... 写字段（自动自检）
  kn check  <deck.key> [-v] [--strict] [--json]  对象可解码性 + 引用完整性
  kn text-get <deck.key> <ref>              读任意文本对象
  kn text-set <src> <dst> <ref> <文字>      写任意文本对象
  kn replace-text <src> <dst> <旧> <新> [--regex] [--count]  全文替换（--count 只统计不写）
  kn text-style <src> <dst> <ref> [选项]    字符样式（字号/字体/颜色/下划线/高亮…）
  kn para     <src> <dst> <ref> [选项]      段落样式（对齐/行距/缩进…）
  kn para-pages <src> <dst> <页范围> [选项]  批量改多页段落（一次读写，快 40+ 倍）
  kn char-pages <src> <dst> <页范围> [选项]  批量改多页字符样式（一次读写）
  kn restyle-pages <src> <dst> <页范围> [选项]  一次读写改段落+字符（最全）
  kn shapes   <deck.key> [--json] [--page N]  列出形状（加 --page 只看该页）
  kn shape    <src> <dst> <ref> k=v...      形状填充/描边/阴影/透明度/几何（默认改共享样式，影响所有用它的形状；加 --copy-style 只改当前对象）
  kn shape-props <deck.key> <ref> [--json]           查看形状样式全字段
  kn image    <src> <dst> <ref> k=v...      图像几何/透明度/边框/阴影/调整
  kn image-props <deck.key> <ref> [--json]  查看图像全字段
  kn image-mask <src> <dst> <ref> x y w h [r] 图像矩形遮罩/裁剪
  kn path     <src> <dst> <ref> <点序号> [x=] [y=] 编辑形状路径点
  kn object   <src> <dst> <ref> k=v...      锁定/无障碍/题注显隐/翻转
  kn align    <src> <dst> <slide:N> <边> [--kind K] 多对象对齐（谨慎：对整页生效）
  kn shape-boolean <src> <dst> <ref1> <ref2> <op> 形状布尔（union/intersect/subtract）
  kn zorder   <src> <dst> <ref> <front|back> 调整对象层级
  kn object-props <deck.key> <ref> [--json]  查看对象通用属性
  kn export-pdf <src.key> <out.pdf>         导出 PDF（预览/验证用）
  kn export-png <src.key> <out-dir> [dpi] [--pages N-M]   导出 PNG（可只导出指定页）
  kn doctor [--json]                         环境自检（Keynote/pdftoppm/Pillow/swiftc/descriptor）
  kn limits [--json|--md] [--command N]  列出已知限制（--json 机器可读 / --md 表格 / --command 按命令过滤）
  kn version [--json]                        显示版本（--json 机器可读）
  kn tabs     <src> <dst> <ref> 制表位列表      段落制表位（坑位:对齐）
  kn dropcap  <src> <dst> <ref> on|off [行数] 首字下沉
  kn theme-colors <deck.key> [--json]       列出主题色板
  kn table    <src> <dst> <ref> k=v...      表格结构/表头表尾/行高列宽（含单行 row-size=行:高、单列 col-size=列:宽）/交替行色
  kn table-props <deck.key> <ref> [--json]  查看表格模型全字段
  kn table-cell-info <deck.key> <表格ref> <行> <列> [--json]  查看单格文字样式
  kn table-cell-style <src> <dst> <表格ref> <行> <列> <#RRGGBB>  单格文字颜色
  kn table-style <src> <dst> <ref> k=v...   表格文字样式/单元格填充
  kn table-sort <src> <dst> <ref> <列> <asc|desc> 表格按列排序
  kn table-format <src> <dst> <ref> <行> <列> <格式> 单元格数字格式
  kn table-cell <deck> <ref> <行> <列>     读取单个单元格
  kn table-cells <deck> <ref> [--json]     读取单元格数值
  kn table-text <deck> [--json]
  kn table-csv <deck> <ref> [--range r1:c1-r2:c2] [--headers] [--json]  表格导出 CSV/JSON
  kn table-import <src> <dst> <ident> <csv> [--range r1:c1-r2:c2]  CSV 导入表格（只改数字格）
  kn table-formulas <deck> <ref>           列出表格里的公式
  kn table-formula <src> <dst> <ref> <行> <列> <sum|avg|max|min|count> <r1> <c1> <r2> <c2>  设置公式（kn 自算结果）
  kn table-deps <deck>                     列出公式依赖记录
  kn table-cond <src> <dst> <ref> <行> <列> on|off   单元格条件高亮标记（已废弃：会破坏单元格数据，改用 table-cond-rule）
  kn table-cond-rules <deck>               列出条件高亮规则
  kn table-cond-rule <src> <dst> <阈值> [运算符]  添加条件高亮规则
  kn table-move <src> <dst> <ref> <源行> <目标行> 移动表格行
  kn table-move-col <src> <dst> <ident> <源列> <目标列> 移动表格列
  kn chart    <src> <dst> <ref> k=v...      图表类型/方向/标题/标签/图例/样式/多数据索引
  kn chart-props <deck.key> <ref> [--json]   查看图表字段
  kn chart-data <src> <dst> <ref> 数据列表  批量改图表数值
  kn chart-labels <src> <dst> <ref> col:0=名,row:1=名  改图表行/列标签
  kn chart-csv <deck> <chart:ident> [--range r1:c1-r2:c2] [--json]  图表数据导出 CSV/JSON
  kn chart-style <src> <dst> <ref> <序号> [--fill HEX] [--opacity F] 图表系列样式
  kn chart-axis <src> <dst> <ref> <value|category> [--color HEX] [--width F] 图表轴/网格线
  kn slide    <src> <dst> <slide:N> k=v...  幻灯片背景/渐变/显隐/页名（默认原地改，--copy-style 才复制）
  kn slide-props <deck.key> <slide:N> [--json]       查看幻灯片样式
  kn doc      <src> <dst> k=v... [--scale]  文档尺寸/页码/循环/自动播放/语言（--scale 等比缩放对象）
  kn doc-props <deck.key> [--json]                   查看演示设置
  kn build    <src> <dst> <ident> k=v...    构建动画效果/时长/延迟/方向
  kn build-order <src> <dst> <ident> <序号>  设置构建顺序
  kn transition <src> <dst> <slide:N> k=v... 转场参数
  kn link     <src> <dst> <ref> <目标>      对象链接（URL/跳页/邮件/退出）
  kn link-get <deck.key> <ref>              读链接
  kn comment-get <deck.key> <ref>           读批注
  kn comment-set <src> <dst> <ref> <文本>   改批注
  kn comment-add <src> <dst> <ref> <文本>   新建批注
  kn dump     <deck.key> [--page N] [--all]  结构化导出（JSON）
  kn diff     <a.key> <b.key> [--json] [--summary]  对象级差异（--summary 只看统计）
  kn layout-add <src> <dst> <名字>    新建版式（复制现有）
  kn layouts  <deck.key>                   列出版式/母版（master:名字）
  kn master   <deck.key> <母版名> [--json]  查看单个母版全字段
  kn media    <src> <dst> <ref> k=v...      影片/音频播放属性
  kn media-props <deck.key> <ref>           查看媒体字段
  kn media-set <src> <dst> <ident> <文件>    替换影片/音频数据
  kn columns  <src> <dst> <ref> <列数> [间距] 文本分栏
  kn list     <src> <dst> <ref> <列表样式ident> 套用列表样式
  kn info   <deck.key>             verify 的别名");
    println!("  kn help                          显示本帮助");
    println!();
    println!("写回/编辑命令与只读命令均可用；完整说明见 docs/kn-guide.zh-CN.md。");
}



fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("text-get") => {
            if args.len() < 3 { eprintln!("用法: kn text-get <deck.key> <ref>"); std::process::exit(2); }
            let t = textcmd::get_text(&args[1], &args[2]).map_err(|e| e.to_string())?;
            println!("{t}");
            Ok(())
        }
        Some("text-set") => {
            if args.len() < 5 { eprintln!("用法: kn text-set <src> <dst> <ref> <文字>"); std::process::exit(2); }
            textcmd::set_text(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（文字已更新）", args[2]);
            Ok(())
        }
        Some("text-style") => {
            if args.len() < 4 { eprintln!("用法: kn text-style <src> <dst> <ref> [--size N] [--font F] [--bold] [--italic] [--color HEX] [--underline T] [--strike T] [--baseline F] [--tracking F] [--caps T] [--outline F] [--outline-color HEX] [--substr S]"); std::process::exit(2); }
            let mut o = textcmd::CharOpts::default();
            let mut substr: Option<String> = None;
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--size" if i + 1 < args.len() => { o.size = Some(args[i+1].parse().map_err(|_| "--size 不是数字")?); i += 2; }
                    "--font" if i + 1 < args.len() => { o.font = Some(args[i+1].clone()); i += 2; }
                    "--bold" => { o.bold = Some(true); i += 1; }
                    "--not-bold" => { o.bold = Some(false); i += 1; }
                    "--italic" => { o.italic = Some(true); i += 1; }
                    "--color" if i + 1 < args.len() => { o.color = Some(textcmd::rgb(&args[i+1]).map_err(|e| e.to_string())?); i += 2; }
                    "--outline-color" if i + 1 < args.len() => { o.outline_color = Some(textcmd::rgb(&args[i+1]).map_err(|e| e.to_string())?); i += 2; }
                    "--highlight" if i + 1 < args.len() => { o.highlight = Some(textcmd::rgb(&args[i+1]).map_err(|e| e.to_string())?); i += 2; }
                    "--shadow" => { o.shadow = Some(true); i += 1; }
                    "--no-shadow" => { o.shadow = Some(false); i += 1; }
                    "--shadow-color" if i + 1 < args.len() => { o.shadow_color = Some(textcmd::rgb(&args[i+1]).map_err(|e| e.to_string())?); i += 2; }
                    "--shadow-offset" if i + 1 < args.len() => { o.shadow_offset = Some(args[i+1].parse().map_err(|_| "--shadow-offset 不是数字")?); i += 2; }
                    "--shadow-radius" if i + 1 < args.len() => { o.shadow_radius = Some(args[i+1].parse().map_err(|_| "--shadow-radius 不是整数")?); i += 2; }
                    "--shadow-opacity" if i + 1 < args.len() => { o.shadow_opacity = Some(args[i+1].parse().map_err(|_| "--shadow-opacity 不是数字")?); i += 2; }
                    "--emphasis" if i + 1 < args.len() => { o.emphasis = Some(args[i+1].clone()); i += 2; }
                    "--underline-color" if i + 1 < args.len() => { o.underline_color = Some(textcmd::rgb(&args[i+1]).map_err(|e| e.to_string())?); i += 2; }
                    "--underline-width" if i + 1 < args.len() => { o.underline_width = Some(args[i+1].parse().map_err(|_| "--underline-width 不是数字")?); i += 2; }
                    "--strike-color" if i + 1 < args.len() => { o.strike_color = Some(textcmd::rgb(&args[i+1]).map_err(|e| e.to_string())?); i += 2; }
                    "--language" if i + 1 < args.len() => { o.language = Some(args[i+1].clone()); i += 2; }
                    "--direction" if i + 1 < args.len() => { o.direction = Some(args[i+1].clone()); i += 2; }
                    "--underline" if i + 1 < args.len() => { o.underline = Some(args[i+1].clone()); i += 2; }
                    "--strike" if i + 1 < args.len() => { o.strikethru = Some(args[i+1].clone()); i += 2; }
                    "--baseline" if i + 1 < args.len() => { o.baseline = Some(args[i+1].parse().map_err(|_| "--baseline 不是数字")?); i += 2; }
                    "--tracking" if i + 1 < args.len() => { o.tracking = Some(args[i+1].parse().map_err(|_| "--tracking 不是数字")?); i += 2; }
                    "--caps" if i + 1 < args.len() => { o.caps = Some(args[i+1].clone()); i += 2; }
                    "--outline" if i + 1 < args.len() => { o.outline = Some(args[i+1].parse().map_err(|_| "--outline 不是数字")?); i += 2; }
                    "--substr" if i + 1 < args.len() => { substr = Some(args[i+1].clone()); i += 2; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            // 若 ref 是 slide:N/title|body，走「新建段落样式 + f46」的新实现（Keynote 只认这条）
            let mut routed = false;
            if let Some((page_s, which)) = args[3].split_once('/') {
                if let Some(num) = page_s.strip_prefix("slide:") {
                    if (which == "title" || which == "body") && o.font.is_none() && o.underline.is_none()
                        && o.strikethru.is_none() && o.baseline.is_none() && o.tracking.is_none()
                        && o.caps.is_none() && o.outline.is_none() && o.shadow.is_none()
                        && o.emphasis.is_none() && o.highlight.is_none() && o.language.is_none()
                        && o.direction.is_none() && o.underline_color.is_none() && o.strike_color.is_none()
                    {
                        if let Ok(page) = num.parse::<usize>() {
                            textstyle::apply(&args[1], &args[2], page, which, o.size, o.bold, o.italic, o.color, substr.as_deref())
                                .map_err(|e| e.to_string())?;
                            routed = true;
                        }
                    }
                }
            }
            if !routed {
                let id = textcmd::style_text(&args[1], &args[2], &args[3], &o, substr.as_deref()).map_err(|e| e.to_string())?;
                println!("已写出 {}（新字符样式 ident={id}）", args[2]);
            }
            Ok(())
        }
        Some("para") => {
            if args.len() < 4 { eprintln!("用法: kn para <src> <dst> <ref> [--align left|center|right|justify] [--line-spacing F] [--line-mode M] [--space-before F] [--space-after F] [--left-indent F] [--right-indent F] [--first-line-indent F] [--keep-together] [--keep-next] [--fill #RRGGBB] [--substr S]"); std::process::exit(2); }
            let mut o = textcmd::ParaOpts::default();
            let mut substr: Option<String> = None;
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--align" if i + 1 < args.len() => { o.align = Some(args[i+1].clone()); i += 2; }
                    "--line-spacing" if i + 1 < args.len() => { o.line_spacing = Some(args[i+1].parse().map_err(|_| "--line-spacing 不是数字")?); i += 2; }
                    "--line-mode" if i + 1 < args.len() => { o.line_spacing_mode = Some(args[i+1].clone()); i += 2; }
                    "--space-before" if i + 1 < args.len() => { o.space_before = Some(args[i+1].parse().map_err(|_| "--space-before 不是数字")?); i += 2; }
                    "--space-after" if i + 1 < args.len() => { o.space_after = Some(args[i+1].parse().map_err(|_| "--space-after 不是数字")?); i += 2; }
                    "--left-indent" if i + 1 < args.len() => { o.left_indent = Some(args[i+1].parse().map_err(|_| "--left-indent 不是数字")?); i += 2; }
                    "--right-indent" if i + 1 < args.len() => { o.right_indent = Some(args[i+1].parse().map_err(|_| "--right-indent 不是数字")?); i += 2; }
                    "--first-line-indent" if i + 1 < args.len() => { o.first_line_indent = Some(args[i+1].parse().map_err(|_| "--first-line-indent 不是数字")?); i += 2; }
                    "--fill" if i + 1 < args.len() => { o.fill = Some(args[i+1].clone()); i += 2; }
                    "--keep-together" => { o.keep_together = Some(true); i += 1; }
                    "--keep-next" => { o.keep_with_next = Some(true); i += 1; }
                    "--page-break" => { o.page_break_before = Some(true); i += 1; }
                    "--widow" => { o.widow_control = Some(true); i += 1; }
                    "--hyphenate" => { o.hyphenate = Some(true); i += 1; }
                    "--substr" if i + 1 < args.len() => { substr = Some(args[i+1].clone()); i += 2; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            let id = textcmd::style_para(&args[1], &args[2], &args[3], &o, substr.as_deref()).map_err(|e| e.to_string())?;
            println!("已写出 {}（新段落样式 ident={id}）", args[2]);
            Ok(())
        }
        Some("para-pages") => {
            if args.len() < 5 { eprintln!("用法: kn para-pages <src> <dst> <页范围如 1-20> [--first-line-indent F] [--line-spacing F] [--align ...] [--fill HEX] [--space-before F] [--right-indent F]"); std::process::exit(2); }
            let range = args[3].clone();
            let (a, b) = range.split_once('-').ok_or("页范围格式应为 起-止，如 1-20")?;
            let (a, b): (usize, usize) = (a.trim().parse().map_err(|_| "起始页不是整数")?, b.trim().parse().map_err(|_| "结束页不是整数")?);
            if a == 0 || b < a { return Err("页范围无效".into()) }
            let mut o = textcmd::ParaOpts::default();
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--first-line-indent" if i + 1 < args.len() => { o.first_line_indent = Some(args[i+1].parse().map_err(|_| "--first-line-indent 不是数字")?); i += 2; }
                    "--line-spacing" if i + 1 < args.len() => { o.line_spacing = Some(args[i+1].parse().map_err(|_| "--line-spacing 不是数字")?); i += 2; }
                    "--left-indent" if i + 1 < args.len() => { o.left_indent = Some(args[i+1].parse().map_err(|_| "--left-indent 不是数字")?); i += 2; }
                    "--align" if i + 1 < args.len() => { o.align = Some(args[i+1].clone()); i += 2; }
                    "--fill" if i + 1 < args.len() => { o.fill = Some(args[i+1].clone()); i += 2; }
                    "--space-before" if i + 1 < args.len() => { o.space_before = Some(args[i+1].parse().map_err(|_| "--space-before 不是数字")?); i += 2; }
                    "--right-indent" if i + 1 < args.len() => { o.right_indent = Some(args[i+1].parse().map_err(|_| "--right-indent 不是数字")?); i += 2; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            let pages: Vec<usize> = (a..=b).collect();
            let n = textcmd::para_pages(&args[1], &args[2], &pages, &o).map_err(|e| e.to_string())?;
            println!("已写出 {}（{n} 页段落样式已更新）", args[2]);
            Ok(())
        }
        Some("char-pages") => {
            if args.len() < 5 { eprintln!("用法: kn char-pages <src> <dst> <页范围如 1-20> --size N [--bold] [--color HEX] [--highlight HEX]"); std::process::exit(2); }
            let (a, b) = args[3].split_once('-').ok_or("页范围格式应为 起-止，如 1-20")?;
            let (a, b): (usize, usize) = (a.trim().parse().map_err(|_| "起始页不是整数")?, b.trim().parse().map_err(|_| "结束页不是整数")?);
            if a == 0 || b < a { return Err("页范围无效".into()) }
            let mut o = textcmd::CharOpts::default();
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--size" if i + 1 < args.len() => { o.size = Some(args[i+1].parse().map_err(|_| "--size 不是数字")?); i += 2; }
                    "--color" if i + 1 < args.len() => { o.color = Some(textcmd::rgb(&args[i+1])?); i += 2; }
                    "--highlight" if i + 1 < args.len() => { o.highlight = Some(textcmd::rgb(&args[i+1])?); i += 2; }
                    "--font" if i + 1 < args.len() => { o.font = Some(args[i+1].clone()); i += 2; }
                    "--baseline" if i + 1 < args.len() => { o.baseline = Some(args[i+1].parse().map_err(|_| "--baseline 不是数字")?); i += 2; }
                    "--tracking" if i + 1 < args.len() => { o.tracking = Some(args[i+1].parse().map_err(|_| "--tracking 不是数字")?); i += 2; }
                    "--bold" => { o.bold = Some(true); i += 1; }
                    "--italic" => { o.italic = Some(true); i += 1; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            if o.color.is_some() {
                eprintln!("⚠️  --color 对占位符（title/body）不生效；改颜色请用 kn text-style（--size/--bold/--highlight 正常）");
            }
            let pages: Vec<usize> = (a..=b).collect();
            let n = textcmd::char_pages(&args[1], &args[2], &pages, &o).map_err(|e| e.to_string())?;
            println!("已写出 {}（{n} 页字符样式已更新）", args[2]);
            Ok(())
        }
        Some("restyle-pages") => {
            if args.len() < 5 { eprintln!("用法: kn restyle-pages <src> <dst> <页范围> [--size N] [--color HEX] [--highlight HEX] [--first-line-indent F] [--line-spacing F] [--align ...] [--fill HEX] [--bold]"); std::process::exit(2); }
            let (a, b) = args[3].split_once('-').ok_or("页范围格式应为 起-止，如 1-20")?;
            let (a, b): (usize, usize) = (a.trim().parse().map_err(|_| "起始页不是整数")?, b.trim().parse().map_err(|_| "结束页不是整数")?);
            if a == 0 || b < a { return Err("页范围无效".into()) }
            let mut po = textcmd::ParaOpts::default();
            let mut co = textcmd::CharOpts::default();
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    // 段落
                    "--first-line-indent" if i + 1 < args.len() => { po.first_line_indent = Some(args[i+1].parse().map_err(|_| "--first-line-indent 不是数字")?); i += 2; }
                    "--line-spacing" if i + 1 < args.len() => { po.line_spacing = Some(args[i+1].parse().map_err(|_| "--line-spacing 不是数字")?); i += 2; }
                    "--left-indent" if i + 1 < args.len() => { po.left_indent = Some(args[i+1].parse().map_err(|_| "--left-indent 不是数字")?); i += 2; }
                    "--right-indent" if i + 1 < args.len() => { po.right_indent = Some(args[i+1].parse().map_err(|_| "--right-indent 不是数字")?); i += 2; }
                    "--align" if i + 1 < args.len() => { po.align = Some(args[i+1].clone()); i += 2; }
                    "--fill" if i + 1 < args.len() => { po.fill = Some(args[i+1].clone()); i += 2; }
                    // 字符
                    "--size" if i + 1 < args.len() => { co.size = Some(args[i+1].parse().map_err(|_| "--size 不是数字")?); i += 2; }
                    "--color" if i + 1 < args.len() => { co.color = Some(textcmd::rgb(&args[i+1])?); i += 2; }
                    "--highlight" if i + 1 < args.len() => { co.highlight = Some(textcmd::rgb(&args[i+1])?); i += 2; }
                    "--font" if i + 1 < args.len() => { co.font = Some(args[i+1].clone()); i += 2; }
                    "--baseline" if i + 1 < args.len() => { co.baseline = Some(args[i+1].parse().map_err(|_| "--baseline 不是数字")?); i += 2; }
                    "--tracking" if i + 1 < args.len() => { co.tracking = Some(args[i+1].parse().map_err(|_| "--tracking 不是数字")?); i += 2; }
                    "--bold" => { co.bold = Some(true); i += 1; }
                    "--italic" => { co.italic = Some(true); i += 1; }
                    "--dry-run" => { i += 1; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            if co.color.is_some() {
                eprintln!("⚠️  --color 对占位符（title/body）可能不生效（已试 3 种写法仍未成功）；改颜色请用 kn text-style");
            }
            let dry = args.iter().any(|x| x == "--dry-run");
            let pages: Vec<usize> = (a..=b).collect();
            let (np, nc) = textcmd::restyle_pages(&args[1], &args[2], &pages, &po, &co, dry).map_err(|e| e.to_string())?;
            if dry {
                println!("[dry-run] 会改 {np} 页段落 + {nc} 页字符（未写文件）");
            } else {
                println!("已写出 {}（{np} 页段落 + {nc} 页字符已更新）", args[2]);
            }
            Ok(())
        }
        Some("shape") => {
            if args.len() < 5 { eprintln!("用法: kn shape <src> <dst> <ref> key=value...（fill/fill-gradient/opacity/stroke/stroke-width/stroke-cap/stroke-join/stroke-miter-limit/stroke-dash/shadow-*/reflection/x/y/w/h/angle）"); std::process::exit(2); }
            // 默认原地改原样式：复制样式（新 ident）会让 Keynote 渲染成「无填充」（形状消失，2026-12-04 实测）。
            // 需要保留原样式时显式加 --copy-style。
            let inplace = !args.iter().any(|a| a == "--copy-style");
            let pairs: Vec<String> = args[4..].iter().filter(|a| !a.starts_with("--")).cloned().collect();
            let id = shapecmd::apply(&args[1], &args[2], &args[3], &pairs, inplace).map_err(|e| e.to_string())?;
            println!("已写出 {}（形状属性已更新{}）", args[2], if id > 0 { format!("，新样式 ident={id}") } else { String::new() });
            Ok(())
        }
        Some("shape-props") => {
            if args.len() < 3 { eprintln!("用法: kn shape-props <deck.key> <ref> [--json]"); std::process::exit(2); }
            shapecmd::list_props(&args[1], &args[2], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("image") => {
            if args.len() < 5 { eprintln!("用法: kn image <src> <dst> <ref> key=value...（x/y/w/h/width/height/angle/rotation/opacity/border/border-width/shadow*/reflection/exposure/contrast/saturation/highlights/denoise/enhance/sharpness/temperature/tint/bottom-level/top-level）"); std::process::exit(2); }
            let id = imagecmd::apply(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（图像属性已更新{}）", args[2], if id > 0 { format!("，新样式 ident={id}") } else { String::new() });
            Ok(())
        }
        Some("image-props") => {
            if args.len() < 3 { eprintln!("用法: kn image-props <deck.key> <ref>"); std::process::exit(2); }
            imagecmd::list_props(&args[1], &args[2], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table") => {
            if args.len() < 5 { eprintln!("用法: kn table <src> <dst> <ref> key=value...（header-rows/header-cols/footer-rows/header-rows-frozen/header-cols-frozen/row-height/col-width/name/name-visible/name-height/hidden-rows/hidden-cols/banded-rows/banded-fill）"); std::process::exit(2); }
            let id = tablecmd::apply(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（表格模型 ident={id}）", args[2]);
            Ok(())
        }
        Some("table-props") => {
            if args.len() < 3 { eprintln!("用法: kn table-props <deck.key> <ref>"); std::process::exit(2); }
            tablecmd::props(&args[1], &args[2], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("chart") => {
            if args.len() < 5 { eprintln!("用法: kn chart <src> <dst> <ref> key=value...（type/series-direction/title/title-text/labels/value-labels/legend/legend-color/legend-font/legend-size/legend-opacity/legend-x/y/legend-width/legend-height/style-font/style-size/style-color/style-name/multidataset）"); std::process::exit(2); }
            chartcmd::apply(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（图表属性已更新）", args[2]);
            Ok(())
        }
        Some("chart-props") => {
            if args.len() < 3 { eprintln!("用法: kn chart-props <deck.key> <ref>"); std::process::exit(2); }
            chartcmd::props(&args[1], &args[2], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("slide") => {
            if args.len() < 5 { eprintln!("用法: kn slide <src> <dst> <slide:N> key=value...（bg/bg-gradient/bg-image/none/name/title-visible/body-visible/number-visible/object-visible/page-number-x/page-number-y/page-number-w/page-number-h）"); std::process::exit(2); }
            // 默认原地改原样式：复制样式（新 ident）Keynote 不认，背景/渐变改不动（与 shape fill 同类）
            let inplace = !args.iter().any(|a| a == "--copy-style");
            let pairs: Vec<String> = args[4..].iter().filter(|a| !a.starts_with("--")).cloned().collect();
            let id = slidecmd::apply(&args[1], &args[2], &args[3], &pairs, inplace).map_err(|e| e.to_string())?;
            println!("已写出 {}（幻灯片背景/显隐已更新，新样式 ident={id}）", args[2]);
            Ok(())
        }
        Some("slide-props") => {
            if args.len() < 3 { eprintln!("用法: kn slide-props <deck.key> <slide:N> [--json]"); std::process::exit(2); }
            slidecmd::props(&args[1], &args[2], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("doc") => {
            if args.len() < 4 { eprintln!("用法: kn doc <src> <dst> key=value...（width/height/slide-numbers/loop/autoplay/autoplay-delay/mode/language/hyperlinks/idle-timer/idle-delay）"); std::process::exit(2); }
            let scale = args.iter().any(|a| a == "--scale");
            let pairs: Vec<String> = args[3..].iter().filter(|a| !a.starts_with("--")).cloned().collect();
            doccmd::apply(&args[1], &args[2], &pairs, scale).map_err(|e| e.to_string())?;
            println!("已写出 {}（文档设置已更新）", args[2]);
            Ok(())
        }
        Some("doc-props") => {
            let p = args.get(1).ok_or("缺少文件")?;
            doccmd::props(p, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("build") => {
            if args.len() < 5 { eprintln!("用法: kn build <src> <dst> <build-ident> k=v...（effect/animation-type/duration/delay/direction/delivery/delivery-option/repeat/scale/jiggle/motion-blur/travel/acceleration/curve-style/shine/bounce/motion-path/rotation-angle/rotation-direction/scale-size/color-alpha/decay/include-endpoints/start-offset/end-offset/event-trigger/random-seed/automatic）"); std::process::exit(2); }
            let id: u64 = args[3].parse().map_err(|_| "build ident 不是整数")?;
            animcmd::build_apply(&args[1], &args[2], id, &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（构建块 {} 已更新）", args[2], id);
            Ok(())
        }
        Some("transition") => {
            if args.len() < 5 { eprintln!("用法: kn transition <src> <dst> <slide:N> k=v...（effect/duration/delay/direction/automatic）"); std::process::exit(2); }
            animcmd::transition_apply(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（转场已更新）", args[2]);
            Ok(())
        }
        Some("link") => {
            if args.len() < 5 { eprintln!("用法: kn link <src> <dst> <ref> <目标>（https://… / slide:N / mailto:… / exit / none）"); std::process::exit(2); }
            annotcmd::link_set(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（链接已设置）", args[2]);
            Ok(())
        }
        Some("link-get") => {
            if args.len() < 3 { eprintln!("用法: kn link-get <deck.key> <ref>"); std::process::exit(2); }
            println!("{}", annotcmd::link_get(&args[1], &args[2]).map_err(|e| e.to_string())?);
            Ok(())
        }
        Some("comment-get") => {
            if args.len() < 3 { eprintln!("用法: kn comment-get <deck.key> <ref>"); std::process::exit(2); }
            match annotcmd::comment_get(&args[1], &args[2]).map_err(|e| e.to_string())? {
                Some(t) => println!("{t}"),
                None => println!("(无批注)"),
            }
            Ok(())
        }
        Some("comment-set") => {
            if args.len() < 5 { eprintln!("用法: kn comment-set <src> <dst> <ref> <文本>"); std::process::exit(2); }
            annotcmd::comment_set(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（批注已更新）", args[2]);
            Ok(())
        }
        Some("dump") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let mut page = None;
            let mut all = false;
            let mut i = 2usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--page" if i + 1 < args.len() => { page = Some(args[i + 1].parse().map_err(|_| "--page 不是整数")?); i += 2; }
                    "--all" => { all = true; i += 1; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            dumpcmd::dump(p, page, all).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("diff") => {
            if args.len() < 3 { eprintln!("用法: kn diff <a.key> <b.key> [--type T] [--page N] [--json]"); std::process::exit(2); }
            let tf = args.iter().position(|a| a == "--type").and_then(|i| args.get(i + 1)).map(|s| s.as_str());
            let pf = args.iter().position(|a| a == "--page").and_then(|i| args.get(i + 1)).and_then(|s| s.parse::<usize>().ok());
            let json = args.iter().any(|a| a == "--json");
            let summary = args.iter().any(|a| a == "--summary");
            if json { dumpcmd::diff_json_out(&args[1], &args[2], tf, pf, summary).map_err(|e| e.to_string())?; }
            else { dumpcmd::diff(&args[1], &args[2], tf, pf, summary).map_err(|e| e.to_string())?; }
            Ok(())
        }
        Some("layouts") => {
            let p = args.get(1).ok_or("缺少文件")?;
            object::list_masters(p, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("media") => {
            if args.len() < 5 { eprintln!("用法: kn media <src> <dst> <ref> k=v...（start-time/end-time/poster-time/volume/autoplay/plays-across-slides/audio-only/loop/opacity/shadow/shadow-color/shadow-offset/shadow-radius/shadow-angle/shadow-opacity/reflection）"); std::process::exit(2); }
            mediacmd::apply(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（媒体属性已更新）", args[2]);
            Ok(())
        }
        Some("media-props") => {
            if args.len() < 3 { eprintln!("用法: kn media-props <deck.key> <ref>"); std::process::exit(2); }
            mediacmd::props(&args[1], &args[2]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("columns") => {
            if args.len() < 5 { eprintln!("用法: kn columns <src> <dst> <ref> <列数> [间距] [--widths 3,1,1]"); std::process::exit(2); }
            let count: u32 = args[4].parse().map_err(|_| "列数不是整数")?;
            let gap: Option<f32> = args.get(5).and_then(|v| v.parse().ok());
            let mut widths: Option<Vec<f32>> = None;
            let mut i = 5usize;
            while i < args.len() {
                if args[i] == "--widths" && i + 1 < args.len() {
                    let ws: Result<Vec<f32>, _> = args[i+1].split(',').map(|v| v.trim().parse::<f32>()).collect();
                    widths = Some(ws.map_err(|_| "--widths 里有非数字")?);
                    i += 2;
                } else { i += 1; }
            }
            let id = textcmd::set_columns(&args[1], &args[2], &args[3], count, gap, widths.as_deref()).map_err(|e| e.to_string())?;
            println!("已写出 {}（分栏已设置，新样式 ident={id}）", args[2]);
            Ok(())
        }
        Some("list") | Some("list-style") => {
            // 同名双语义（help 里并列两条说明）：
            //   kn list <deck.key>                    列出 zip 条目（legacy）
            //   kn list <src> <dst> <ref> <列表样式ident> 套用列表样式
            // 按参数个数分派，避免「列条目」被「套样式」分支拦死。
            // 2026-12-08：`list-style` 是「套用列表样式」的清晰别名（避免与「列 zip 条目」混淆）
            if args[0] == "list-style" {
                if args.len() < 5 {
                    eprintln!("用法: kn list-style <src> <dst> <ref> <列表样式ident>   （ident 用 kn styles 查）");
                    std::process::exit(2);
                }
                let id: u64 = args[4].parse().map_err(|_| "列表样式 ident 不是整数")?;
                let new_id = textcmd::set_list(&args[1], &args[2], &args[3], id).map_err(|e| e.to_string())?;
                println!("已写出 {}（新段落样式 ident={new_id}，列表样式 {id}）", args[2]);
                return Ok(());
            }
            if args.len() == 2 {
                return legacy::list(&args[1]);
            }
            if args.len() == 3 && args[2] == "--json" {
                return legacy::list_json(&args[1], true);
            }
            if args.len() < 5 {
                eprintln!("用法: kn list <deck.key>                    列出 zip 条目");
                eprintln!("      kn list <src> <dst> <ref> <列表样式ident> 套用列表样式（ident 用 kn styles 查）");
                std::process::exit(2);
            }
            let id: u64 = args[4].parse().map_err(|_| "列表样式 ident 不是整数")?;
            let new_id = textcmd::set_list(&args[1], &args[2], &args[3], id).map_err(|e| e.to_string())?;
            println!("已写出 {}（新段落样式 ident={new_id}，列表样式 {id}）", args[2]);
            Ok(())
        }
        Some("image-mask") => {
            if args.len() < 8 { eprintln!("用法: kn image-mask <src> <dst> <ref> <x> <y> <w> <h> [圆角]"); std::process::exit(2); }
            let parse = |i: usize| args[i].parse::<f32>().map_err(|_| "参数不是数字".to_string());
            let x = parse(4)?; let y = parse(5)?; let w = parse(6)?; let h = parse(7)?;
            let r = if args.len() > 8 { Some(parse(8)?) } else { None };
            imagecmd::set_mask(&args[1], &args[2], &args[3], x, y, w, h, r).map_err(|e| e.to_string())?;
            println!("已写出 {}（图像遮罩已设置）", args[2]);
            Ok(())
        }
        Some("path") => {
            if args.len() < 5 { eprintln!("用法: kn path <src> <dst> <ref> <点序号> [x=..] [y=..]"); std::process::exit(2); }
            let idx: usize = args[4].parse().map_err(|_| "点序号不是整数")?;
            let mut x = None; let mut y = None;
            for a in &args[5..] {
                if let Some(v) = a.strip_prefix("x=") { x = Some(v.parse().map_err(|_| "x 不是数字")?); }
                else if let Some(v) = a.strip_prefix("y=") { y = Some(v.parse().map_err(|_| "y 不是数字")?); }
                else { return Err(format!("未知参数：{a}").into()); }
            }
            let (ox, oy) = shapecmd::set_path_point(&args[1], &args[2], &args[3], idx, x, y).map_err(|e| e.to_string())?;
            println!("已写出 {}（点 {idx}：({ox}, {oy}) → ({}, {})）", args[2], x.unwrap_or(ox), y.unwrap_or(oy));
            Ok(())
        }
        Some("object") => {
            if args.len() < 5 { eprintln!("用法: kn object <src> <dst> <ref> k=v...（lock/aspect-locked/accessibility/title-hidden/caption-hidden/flip-h/flip-v）"); std::process::exit(2); }
            objcmd::apply(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（对象通用属性已更新）", args[2]);
            Ok(())
        }
        Some("object-props") => {
            if args.len() < 3 { eprintln!("用法: kn object-props <deck.key> <ref>"); std::process::exit(2); }
            objcmd::props(&args[1], &args[2], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("tabs") => {
            if args.len() < 5 { eprintln!("用法: kn tabs <src> <dst> <ref> \"1.0:left,2.5:right:dot\""); std::process::exit(2); }
            let id = textcmd::set_tabs(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（制表位已设置，新段落样式 ident={id}）", args[2]);
            Ok(())
        }
        Some("table-cell-info") => {
            if args.len() < 5 { eprintln!("用法: kn table-cell-info <deck.key> <表格ref> <行> <列> [--json]"); std::process::exit(2); }
            let row: u32 = args[3].parse().map_err(|_| "行号不是整数")?;
            let col: u32 = args[4].parse().map_err(|_| "列号不是整数")?;
            tablecmd::cell_info(&args[1], &args[2], row, col, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-cell-style") => {
            if args.len() < 7 { eprintln!("用法: kn table-cell-style <src> <dst> <表格ref> <行> <列> k=v...（color/size/bold/italic/font）"); std::process::exit(2); }
            let row: u32 = args[4].parse().map_err(|_| "行号不是整数")?;
            let col: u32 = args[5].parse().map_err(|_| "列号不是整数")?;
            tablecmd::set_cell_style(&args[1], &args[2], &args[3], row, col, &args[6..]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-style") => {
            if args.len() < 5 { eprintln!("用法: kn table-style <src> <dst> <ref> k=v...（文字：text-size/-color/-bold/-font、header-text-*、header-col-text-*、footer-text-*；填充：fill/header-fill/header-col-fill/footer-fill；单元格：v-align=top|middle|bottom、wrap=on|off、padding=上,右,下,左）"); std::process::exit(2); }
            tablecmd::apply_style(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            println!("已写出 {}（表格文字/填充样式已更新）", args[2]);
            Ok(())
        }
        Some("chart-csv") => {
            if args.len() < 3 { eprintln!("用法: kn chart-csv <deck> <chart:ident>"); std::process::exit(2); }
            let range = args.iter().position(|a| a == "--range")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| parse_range(v));
            let json_out = args.iter().any(|a| a == "--json");
            let n = chartcmd::chart_csv(&args[1], &args[2], range, json_out).map_err(|e| e.to_string())?;
            if !json_out { eprintln!("已导出 {n} 行 CSV"); }
            Ok(())
        }
        Some("chart-labels") => {
            if args.len() < 5 { eprintln!("用法: kn chart-labels <src> <dst> <ref> col:0=名,row:1=名"); std::process::exit(2); }
            let n = chartcmd::set_labels(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（{n} 个标签已更新）", args[2]);
            Ok(())
        }
        Some("chart-data") => {
            if args.len() < 5 { eprintln!("用法: kn chart-data <src> <dst> <ref> \"0:0=12,0:1=34\""); std::process::exit(2); }
            let n = chartcmd::set_data(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（{n} 个数据点已更新）", args[2]);
            Ok(())
        }
        Some("dropcap") => {
            if args.len() < 4 { eprintln!("用法: kn dropcap <src> <dst> <ref> on|off [行数]"); std::process::exit(2); }
            let on = matches!(args[4].as_str(), "on" | "true" | "1" | "yes");
            let lines: u32 = match args.get(5) {
                Some(v) => v.parse().map_err(|_| format!("行数不是整数：{v}"))?,
                None => 3,
            };
            let id = textcmd::set_dropcap(&args[1], &args[2], &args[3], on, lines).map_err(|e| e.to_string())?;
            println!("已写出 {}（首字下沉 {}，对象 ident={id}）", args[2], if on { "已开启" } else { "已关闭" });
            Ok(())
        }
        Some("theme-colors") => {
            let p = args.get(1).ok_or("缺少文件")?;
            themecmd::list(p, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("comment-add") => {
            if args.len() < 5 { eprintln!("用法: kn comment-add <src> <dst> <ref> <文本>"); std::process::exit(2); }
            if args[4].starts_with("--") {
                eprintln!("用法: kn comment-add <src> <dst> <ref> <文本>（文本是位置参数，不能以 -- 开头）");
                std::process::exit(2);
            }
            annotcmd::comment_add(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（批注已新建）", args[2]);
            Ok(())
        }
        Some("chart-style") => {
            if args.len() < 5 { eprintln!("用法: kn chart-style <src> <dst> <ref> <系列序号(0基)> [--fill #RRGGBB] [--stroke #RRGGBB] [--opacity F]"); std::process::exit(2); }
            let idx: usize = args[4].parse().map_err(|_| "系列序号不是整数")?;
            let mut fill = None; let mut stroke = None; let mut opacity = None;
            let mut i = 5usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--fill" if i + 1 < args.len() => { fill = Some(args[i+1].clone()); i += 2; }
                    "--stroke" if i + 1 < args.len() => { stroke = Some(args[i+1].clone()); i += 2; }
                    "--opacity" if i + 1 < args.len() => { opacity = Some(args[i+1].parse().map_err(|_| "--opacity 不是数字")?); i += 2; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            let n = chartcmd::set_series_fill(&args[1], &args[2], &args[3], idx, fill.as_deref(), stroke.as_deref(), opacity).map_err(|e| e.to_string())?;
            println!("已写出 {}（系列 {n} 样式已修改）", args[2]);
            Ok(())
        }
        Some("chart-axis") => {
            if args.len() < 6 { eprintln!("用法: kn chart-axis <src> <dst> <ref> <value|category> [--color HEX] [--width F] [--opacity F] [--label-size N]"); std::process::exit(2); }
            let mut color = None; let mut width = None; let mut opacity = None;
            let mut label_size: Option<u32> = None;
            let mut i = 5usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--color" if i + 1 < args.len() => { color = Some(args[i+1].clone()); i += 2; }
                    "--width" if i + 1 < args.len() => { width = Some(args[i+1].parse().map_err(|_| "--width 不是数字")?); i += 2; }
                    "--opacity" if i + 1 < args.len() => { opacity = Some(args[i+1].parse().map_err(|_| "--opacity 不是数字")?); i += 2; }
                    "--label-size" if i + 1 < args.len() => { label_size = Some(args[i+1].parse().map_err(|_| "--label-size 不是整数")?); i += 2; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            chartcmd::set_axis_style(&args[1], &args[2], &args[3], &args[4], color.as_deref(), width, opacity, label_size).map_err(|e| e.to_string())?;
            println!("已写出 {}（坐标轴样式已更新）", args[2]);
            Ok(())
        }
        Some("export-pdf") => {
            if args.len() < 3 { eprintln!("用法: kn export-pdf <src.key> <out.pdf>"); std::process::exit(2); }
            apple::export_pdf(&args[1], &args[2]).map_err(|e| e.to_string())?;
            println!("已导出 {}", args[2]);
            Ok(())
        }
        Some("export-png") => {
            if args.len() < 3 { eprintln!("用法: kn export-png <src.key> <out-dir> [dpi] [--pages N-M]"); std::process::exit(2); }
            let dpi: u32 = match args.iter().filter(|a| !a.starts_with("--")).nth(3) {
                Some(v) => v.parse().map_err(|_| format!("dpi 不是整数：{v}"))?,
                None => 120,
            };
            let mut pages: Option<(u32, u32)> = None;
            if let Some(p) = args.iter().position(|a| a == "--pages") {
                if let Some(spec) = args.get(p + 1) {
                    let parts: Vec<&str> = spec.split('-').collect();
                    if parts.len() == 2 {
                        let f: u32 = parts[0].parse().map_err(|_| "--pages 格式应为 N-M")?;
                        let l: u32 = parts[1].parse().map_err(|_| "--pages 格式应为 N-M")?;
                        pages = Some((f, l));
                    }
                }
            }
            let n = apple::export_png(&args[1], &args[2], dpi, pages).map_err(|e| e.to_string())?;
            println!("已导出 {n} 张 PNG 到 {}", args[2]);
            Ok(())
        }
        Some("table-sort") => {
            if args.len() < 6 { eprintln!("用法: kn table-sort <src> <dst> <ref> <列号(1基)> <asc|desc>"); std::process::exit(2); }
            let col: u32 = args[4].parse().map_err(|_| "列号不是整数")?;
            let desc = args[5] == "desc" || args[5] == "降序";
            let n = tablecmd::sort_rows(&args[1], &args[2], &args[3], col, desc).map_err(|e| e.to_string())?;
            println!("已写出 {}（表格按第 {col} 列{}排序，共 {n} 行）", args[2], if desc { "降序" } else { "升序" });
            Ok(())
        }
        Some("media-set") => {
            if args.len() < 5 { eprintln!("用法: kn media-set <src> <dst> <媒体ident> <新文件>"); std::process::exit(2); }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            media::set_movie(&args[1], &args[2], ident, &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("limits") => {
            // --command <名>：只看某个命令的限制
            let cmd_filter: Option<String> = args.iter().position(|a| a == "--command")
                .and_then(|i| args.get(i + 1)).map(|s| s.to_string());
            // 校验 --command：没有该命令的限制时给出可行动的错误（而不是输出空表）
            const LIMIT_CMDS: [&str; 10] = ["shape", "shape-boolean", "text-style", "table", "table-style", "chart", "chart-style", "chart-axis", "media", "set-build"];
            if let Some(k) = &cmd_filter {
                if !LIMIT_CMDS.contains(&k.as_str()) {
                    return Err(format!("没有该命令的限制：{k}\n现有命令：{}", LIMIT_CMDS.join(" / ")).into());
                }
            }
            // --md：输出 Markdown 表格（写交付文档时直接贴）
            if args.iter().any(|a| a == "--md") {
                let items = [
                    ("shape", "fill-image", "❌ 不渲染", "用 kn image 插入图片对象"),
                    ("shape", "fill-gradient radial", "⚠️ 纯色", "用 linear + 角度"),
                    ("text-style", "title --size", "❌ 不生效", "标题用 Keynote UI；正文可用"),
                    ("shape-boolean", "渲染", "⚠️ 部分可用", "用 Keynote UI 做布尔"),
                    ("shape", "fill（继承 fill）", "⚠️ 部分可用", "先给形状写自身 fill"),
                    ("table", "table-cell-style（普通格）", "⚠️ 需先有样式", "先用 Keynote 给该格设格式"),
                    ("shape", "stroke（无描边块）", "⚠️ 需先有描边", "先在 Keynote 里加描边"),
                    ("chart", "style-size", "⚠️ 写入不重绘", "改主题或用 Keynote UI"),
                    ("chart", "series-direction", "⚠️ 写入不重绘", "用 Keynote UI 改"),
                    ("chart", "style-color", "❌ 不重绘", "改主题或用 Keynote UI"),
                    ("chart-style", "--stroke", "❌ 未实现", "用 Keynote UI 改描边"),
                    ("chart", "style-font", "⚠️ 参数是索引", "先 kn chart-styles 查索引"),
                    ("chart-axis", "--width / --opacity", "⚠️ 写入不重绘", "颜色可用；宽度/透明度用 UI"),
                    ("text-style", "批量颜色", "broken", "--color 对占位符不生效（char/restyle-pages 同）；单页正常，用单页改色"),
                    ("chart-axis", "--min / --max", "❌ 未定位", "用 Keynote UI 改轴范围"),
                    ("media", "shadow", "❌ 不渲染", "用 Keynote UI（reflection 对视频也无效）"),
                    ("table-style", "text-color", "❌ 不渲染（根因待查）", "用 Keynote UI 改单元格字色"),
                    ("table-style", "h-align", "⚠️ 写入不重绘", "用 Keynote UI 改水平对齐"),
                ];
                println!("| 命令 | 功能 | 状态 | 替代方案 |");
                println!("|---|---|---|---|");
                for (c, f, st, alt) in items {
                    if let Some(k) = &cmd_filter { if c != k.as_str() { continue } }
                    println!("| `{c}` | {f} | {st} | {alt} |");
                }
                return Ok(());
            }
            // --json：机器可读（供 agent/脚本消费）
            if args.iter().any(|a| a == "--json") {
                let items = [
                    ("shape", "fill-image", "broken", "图片填充不渲染", "用 kn image 插入图片对象"),
                    ("shape", "fill-gradient-radial", "partial", "径向渐变成纯色（形状不再消失，但颜色不生效）", "用 linear + 角度"),
                    ("text-style", "title-size", "broken", "标题字号不生效（主题控制）", "标题用 Keynote UI；正文可用"),
                    ("shape-boolean", "render", "partial", "坐标/顶点/合并已修，渲染未完全正确", "用 Keynote UI 做布尔"),
                    ("shape", "fill-inherited", "partial", "对没有自己 fill 块的形状不生效", "先给形状写自身 fill"),
                    ("table", "cell-style-no-variant", "partial", "table-cell-style 只能改已有 variation 样式的格", "先用 Keynote 给该格设一次格式，再改色"),
                    ("shape", "stroke-no-block", "partial", "形状没有 stroke 块时，写 stroke 颜色会报「样式里没找到颜色块」", "先在 Keynote 里给该形状加描边，再改色/虚线"),
                    ("chart", "style-size", "partial", "写入生效但 Keynote 不重绘", "改主题或用 Keynote UI"),
                    ("chart", "series-direction", "partial", "写入生效但不重绘", "用 Keynote UI 改"),
                    ("chart-axis", "width-opacity", "partial", "写入生效但不重绘（--color 正常）", "颜色可用；宽度/透明度用 UI"),
                    ("chart-axis", "min-max", "broken", "轴范围字段未定位（已排除 Style.f11/f13/f8、NonStyle.f10001/f10002）", "用 Keynote UI 改轴范围"),
                    ("text-style", "batch-color", "broken", "--color 对占位符不生效（char/restyle-pages 同）；单页正常", "改颜色用单页 kn text-style"),
                    ("media", "shadow", "broken", "视频层不应用（shadow 与 reflection 都不渲染）", "用 Keynote UI"),
                    ("table-style", "text-color", "broken", "写入不渲染（根因待查：样本无逐格富文本，非简单覆盖）", "用 Keynote UI 改单元格字色"),
                    ("table-style", "h-align", "broken", "写入 para_properties.alignment 后 Keynote 不重绘（与 text-color 同类）", "用 Keynote UI 改水平对齐"),
                    ("chart", "style-color", "broken", "与 style-size 同：写入生效但 Keynote 不重绘", "改主题或用 Keynote UI"),
                    ("chart-style", "--stroke", "broken", "系列描边字段结构未确认，调用会明确报错", "用 Keynote UI 改描边"),
                    ("chart", "style-font", "partial", "参数是样式池索引（数字），不是字体名", "先 kn chart-styles 查索引"),
                ];
                let arr: Vec<serde_json::Value> = items.iter()
                    .filter(|(cmd, _, _, _, _)| cmd_filter.as_deref().map(|k| *cmd == k).unwrap_or(true))
                    .map(|(cmd, feat, state, why, alt)| serde_json::json!({
                    "command": cmd, "feature": feat, "state": state, "reason": why, "workaround": alt
                })).collect();
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({"limits": arr}))?);
                return Ok(());
            }
            println!("kn 已知限制（这些能力写入成功但 Keynote 不渲染，或部分可用）");
            println!();
            let rows: [(&str, &str); 18] = [
                ("shape", "❌ shape fill-image            图片填充不渲染 —— 替代：kn image 插入图片对象"),
                ("shape", "⚠️  shape fill-gradient radial  径向渐变成纯色（不再消失，颜色不生效）—— 用 linear + 角度"),
                ("text-style", "❌ text-style title --size     标题字号不生效（由主题控制）—— 正文有效，标题请用 Keynote UI"),
                ("shape-boolean", "⚠️  shape-boolean               坐标/顶点/合并已修好，最终渲染仍不完全正确"),
                ("shape", "⚠️  shape fill（继承 fill 的形状） 对没有自己 fill 块的形状不生效"),
                ("table", "⚠️  table-cell-style（普通格） 只能改已有 variation 样式的格 —— 先在 Keynote 里设一次格式"),
                ("shape", "⚠️  shape stroke（无描边块）     没有 stroke 块时写颜色会报错 —— 先在 Keynote 里加描边"),
                ("chart", "⚠️  chart style-size             写入生效但 Keynote 不重绘"),
                ("chart-style", "❌ chart-style --stroke          未实现（字段结构未确认），调用会报错 —— 用 Keynote UI"),
                ("chart", "⚠️  chart series-direction       写入生效但 Keynote 不重绘"),
                ("chart-axis", "⚠️  chart-axis --width/--opacity        同上传写不重绘（--color 正常）"),
                ("media", "❌ media shadow / reflection    视频层都不应用 —— 用 Keynote UI（图片的 reflection 可正常用）"),
                ("table-style", "❌ table-style text-color       写入不渲染（根因待查：样本无逐格富文本，非简单覆盖）"),
                ("chart", "❌ chart style-color            与 style-size 同：写入生效但 Keynote 不重绘"),
                ("chart", "⚠️  chart style-font             参数是样式池索引（数字），不是字体名"),
                ("chart-axis", "❌ chart-axis --min/--max        轴范围字段未定位，调用会报错 —— 用 Keynote UI"),
                ("table-style", "⚠️  table-style h-align           写入不重绘（与 text-color 同类）—— 用 Keynote UI"),
                ("text-style", "⚠️  批量改色（char/restyle-pages）  --color 对占位符不生效 —— 用单页 kn text-style"),
            ];
            for (cmd, line) in rows {
                if let Some(k) = &cmd_filter { if cmd != k.as_str() { continue } }
                println!("  {line}");
            }
            println!();
            println!("详细证据见 docs/verification-status.zh-CN.md");
            Ok(())
        }
        Some("doctor") => {
            let json_mode = args.iter().any(|a| a == "--json");
            let keynotes = [
                "/Applications/Keynote Creator Studio.app",
                "/Applications/Keynote.app",
            ];
            let kn_path = keynotes.iter().find(|k| std::path::Path::new(**k).exists()).map(|k| k.to_string());
            let pdftoppm_ok = std::process::Command::new("pdftoppm").arg("-v").output().map(|o| o.status.success()).unwrap_or(false);
            let pdfinfo_ok = std::process::Command::new("pdfinfo").arg("-v").output().map(|o| o.status.success()).unwrap_or(false);
            let pillow_ok = std::process::Command::new("python3").args(["-c", "import PIL"]).output().map(|o| o.status.success()).unwrap_or(false);
            let swift_ok = std::process::Command::new("swiftc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false);
            let desc_types = reflect::pool().all_messages().count();
            // shape_bool 工具（shape-boolean 依赖，从可执行文件位置向上找）
            let shape_bool = std::env::current_exe().ok().and_then(|exe| {
                let mut dir = exe.parent().map(|p| p.to_path_buf());
                while let Some(d) = dir {
                    let c = d.join("tools/bin/shape_bool");
                    if c.exists() { return Some(c.display().to_string()); }
                    dir = d.parent().map(|p| p.to_path_buf());
                }
                None
            });
            if json_mode {
                let out = serde_json::json!({
                    "version": env!("CARGO_PKG_VERSION"),
                    "keynote_app": kn_path,
                    "pdftoppm": pdftoppm_ok,
                    "pdfinfo": pdfinfo_ok,
                    "pillow": pillow_ok,
                    "swiftc": swift_ok,
                    "descriptor_types": desc_types,
                    "shape_bool": shape_bool,
                });
                println!("{}", serde_json::to_string_pretty(&out)?);
                return Ok(());
            }
            println!("kn {}", env!("CARGO_PKG_VERSION"));
            for k in keynotes {
                // 只列实际存在的 Keynote（旧版被删掉后不再显示 ❌，避免噪音）
                if !std::path::Path::new(k).exists() { continue }
                println!("  Keynote：✅ {k}");
            }
            let pdftoppm = std::process::Command::new("pdftoppm").arg("-v").output();
            println!("  pdftoppm（export-png）：{}", match pdftoppm { Ok(_) => "✅", Err(_) => "❌（brew install poppler）" });
            println!("  pdfinfo（导出检查）：{}", match pdfinfo_ok { true => "✅", false => "❌（brew install poppler）" });
            let pillow = std::process::Command::new("python3").args(["-c", "import PIL"]).output();
            println!("  Pillow（render-check）：{}", match pillow { Ok(o) if o.status.success() => "✅", _ => "❌（python3 -m pip install pillow）" });
            let swift = std::process::Command::new("swiftc").arg("--version").output();
            println!("  swiftc（shape-boolean）：{}", match swift { Ok(o) if o.status.success() => "✅", _ => "❌（brew install swift）" });
            println!("  descriptor：{} 类型", match reflect::pool().all_messages().count() { n if n > 0 => format!("✅ {n}"), _ => "❌".into() });
            println!("  shape_bool（shape-boolean）：{}", match &shape_bool { Some(p) => format!("✅ {p}"), None => "❌（swiftc -O tools/shape_bool.swift -o tools/bin/shape_bool）".into() });
            Ok(())
        }
        Some("table-move") => {
            if args.len() < 6 { eprintln!("用法: kn table-move <src> <dst> <ref> <源行> <目标行>"); std::process::exit(2); }
            let from: u32 = args[4].parse().map_err(|_| "源行不是整数")?;
            let to: u32 = args[5].parse().map_err(|_| "目标行不是整数")?;
            tablecmd::move_row(&args[1], &args[2], &args[3], from, to).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {from} 行移到第 {to} 行）", args[2]);
            Ok(())
        }
        Some("table-move-col") => {
            if args.len() < 6 { eprintln!("用法: kn table-move-col <src> <dst> <ident> <源列> <目标列>"); std::process::exit(2); }
            // ident 支持纯数字或 object:<id> / table:<id>（与 table-move 一致）
            let ident: u64 = match args[3].parse() {
                Ok(n) => n,
                Err(_) => {
                    let docs = write::load_docs(&args[1]).map_err(|e| e.to_string())?;
                    let map = write::ident_map(&docs);
                    object::resolve(&map, &args[3]).map_err(|e| e.to_string())?.ident
                }
            };
            let from: u32 = args[4].parse().map_err(|_| "源列不是整数")?;
            let to: u32 = args[5].parse().map_err(|_| "目标列不是整数")?;
            table::move_col(&args[1], &args[2], ident, from, to).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {from} 列移到第 {to} 列）", args[2]);
            Ok(())
        }
        Some("build-order") => {
            if args.len() < 5 { eprintln!("用法: kn build-order <src> <dst> <build-ident> <序号>"); std::process::exit(2); }
            let id: u64 = args[3].parse().map_err(|_| "build ident 不是整数")?;
            let idx: u32 = args[4].parse().map_err(|_| "序号不是整数")?;
            animcmd::set_build_order(&args[1], &args[2], id, idx).map_err(|e| e.to_string())?;
            println!("已写出 {}（build {id} 顺序设为 {idx}）", args[2]);
            Ok(())
        }
        Some("stats") => {
            if args.len() < 2 { eprintln!("用法: kn stats <deck.key> [--json]"); std::process::exit(2); }
            let json = args.iter().any(|a| a == "--json");
            if json { audit::stats_json(&args[1]).map_err(|e| e.to_string())?; } else { audit::stats(&args[1]).map_err(|e| e.to_string())?; }
            Ok(())
        }
        Some("align") => {
            if args.len() < 5 { eprintln!("用法: kn align <src> <dst> <slide:N> <left|center|right|top|middle|bottom> [--kind 类型片段]"); std::process::exit(2); }
            let kind = args.iter().position(|a| a == "--kind").and_then(|i| args.get(i + 1)).cloned();
            let n = objcmd::align(&args[1], &args[2], &args[3], &args[4], kind.as_deref()).map_err(|e| e.to_string())?;
            println!("已写出 {}（{n} 个对象已对齐）", args[2]);
            Ok(())
        }
        Some("zorder") => {
            if args.len() < 5 { eprintln!("用法: kn zorder <src> <dst> <ref> <front|back>"); std::process::exit(2); }
            let page = objcmd::zorder(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {page} 页对象层级已调整）", args[2]);
            Ok(())
        }
        Some("table-format") => {
            if args.len() < 7 { eprintln!("用法: kn table-format <src> <dst> <ref> <行> <列> <currency|number|percent|date|text> [--currency CNY] [--decimals N] [--thousands] [--date-format y/M/d]"); std::process::exit(2); }
            let row: u32 = args[4].parse().map_err(|_| "行不是整数")?;
            let col: u32 = args[5].parse().map_err(|_| "列不是整数")?;
            let mut currency = None; let mut decimals = None; let mut thousands = false; let mut date_format: Option<String> = None;
            let mut i = 7usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--currency" if i + 1 < args.len() => { currency = Some(args[i+1].clone()); i += 2; }
                    "--decimals" if i + 1 < args.len() => { decimals = Some(args[i+1].parse().map_err(|_| "--decimals 不是数字")?); i += 2; }
                    "--thousands" => { thousands = true; i += 1; }
                    "--date-format" if i + 1 < args.len() => { date_format = Some(args[i+1].clone()); i += 2; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            let key = tablecmd::set_cell_format(&args[1], &args[2], &args[3], row, col, &args[6], currency.as_deref(), decimals, thousands, date_format.as_deref()).map_err(|e| e.to_string())?;
            println!("已写出 {}（R{row}C{col} 格式已设为 {}，格式 key={key}）", args[2], args[6]);
            Ok(())
        }
        Some("shape-boolean") => {
            if args.len() < 6 { eprintln!("用法: kn shape-boolean <src> <dst> <ref1> <ref2> <union|intersect|subtract|subtract_reverse>"); std::process::exit(2); }
            let n = shapecmd::boolean(&args[1], &args[2], &args[3], &args[4], &args[5]).map_err(|e| e.to_string())?;
            println!("已写出 {}（布尔结果 {n} 个顶点，第二个对象已合并删除）", args[2]);
            Ok(())
        }
        Some("layout-add") => {
            if args.len() < 4 { eprintln!("用法: kn layout-add <src> <dst> <版式名> [--from 源版式]"); std::process::exit(2); }
            let from = args.iter().position(|a| a == "--from").and_then(|i| args.get(i + 1)).cloned();
            let id = layoutcmd::add_layout(&args[1], &args[2], &args[3], from.as_deref()).map_err(|e| e.to_string())?;
            println!("已写出 {}（新版式「{}」已创建，节点 ident={id}）", args[2], args[3]);
            Ok(())
        }
        Some("gallery") => {
            if args.len() < 2 { eprintln!("用法: kn gallery <deck.key> [--limit N]"); std::process::exit(2); }
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            gallery::list(&args[1], limit).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("gallery-add") => {
            if args.len() < 5 { eprintln!("用法: kn gallery-add <src> <dst> <画廊ident> <图片ident>"); std::process::exit(2); }
            let gid: u64 = args[3].parse().map_err(|_| "画廊 ident 不是整数")?;
            let iid: u64 = args[4].parse().map_err(|_| "图片 ident 不是整数")?;
            let n = gallery::add_item(&args[1], &args[2], gid, iid).map_err(|e| e.to_string())?;
            println!("已写出 {}（画廊现有 {n} 个条目）", args[2]);
            Ok(())
        }
        Some("gallery-remove") => {
            if args.len() < 5 { eprintln!("用法: kn gallery-remove <src> <dst> <画廊ident> <条目索引>"); std::process::exit(2); }
            let gid: u64 = args[3].parse().map_err(|_| "画廊 ident 不是整数")?;
            let idx: usize = args[4].parse().map_err(|_| "索引不是整数")?;
            let n = gallery::remove_item(&args[1], &args[2], gid, idx).map_err(|e| e.to_string())?;
            println!("已写出 {}（画廊现有 {n} 个条目）", args[2]);
            Ok(())
        }
        Some("table-cond") => {
            if args.len() < 7 { eprintln!("用法: kn table-cond <src> <dst> <ref> <行> <列> <on|off>"); std::process::exit(2); }
            let row: u32 = args[4].parse().map_err(|_| "行不是整数")?;
            let col: u32 = args[5].parse().map_err(|_| "列不是整数")?;
            let on = matches!(args[6].as_str(), "on" | "yes" | "true" | "1");
            tablecmd::set_cond_flag(&args[1], &args[2], &args[3], row, col, on).map_err(|e| e.to_string())?;
            println!("已写出 {}（R{row}C{col} 条件高亮标记 = {}）", args[2], if on { "on" } else { "off" });
            Ok(())
        }
        Some("chart-styles") => {
            if args.len() < 3 { eprintln!("用法: kn chart-styles <deck> <图表引用>"); std::process::exit(2); }
            chartcmd::list_styles(&args[1], &args[2], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-formulas") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.len() < 2 { eprintln!("用法: kn table-formulas <deck> <表格引用> [--json]"); std::process::exit(2); }
            tablecmd::list_formulas(pos[0], pos[1], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-formula") => {
            if args.len() < 10 { eprintln!("用法: kn table-formula <src> <dst> <ref> <行> <列> <sum|avg|max|min|count> <r1> <c1> <r2> <c2>"); std::process::exit(2); }
            let row: u32 = args[4].parse().map_err(|_| "行不是整数")?;
            let col: u32 = args[5].parse().map_err(|_| "列不是整数")?;
            let calc = args[6].as_str();
            if !matches!(calc, "sum" | "avg" | "max" | "min" | "count") {
                eprintln!("不支持的算法：{calc}（可用 sum/avg/max/min/count）");
                std::process::exit(2)
            }
            let r1: u32 = args[7].parse().map_err(|_| "r1 不是整数")?;
            let c1: u32 = args[8].parse().map_err(|_| "c1 不是整数")?;
            let r2: u32 = args[9].parse().map_err(|_| "r2 不是整数")?;
            let c2: u32 = args[10].parse().map_err(|_| "c2 不是整数")?;
            let key = tablecmd::set_sum_formula(&args[1], &args[2], &args[3], row, col, calc, r1, c1, r2, c2).map_err(|e| e.to_string())?;
            println!("已写出 {}（R{row}C{col} = {}({r1},{c1}:{r2},{c2})，公式 key={key}）", args[2], calc.to_uppercase());
            Ok(())
        }
        Some("registry") => {
            // 列出 IWA 类型注册表（可选按模块前缀过滤，如 TSCE / TST / KN）
            // 注意：跳过 `--limit` 的数值参数，别把它当过滤词（2026-12-06）
            let mut positional: Vec<String> = Vec::new();
            let mut ai = 1usize;
            while ai < args.len() {
                let a = &args[ai];
                if a == "--limit" {
                    ai += 2;
                    continue;
                }
                if !a.starts_with("--") {
                    positional.push(a.clone());
                }
                ai += 1;
            }
            let filter = positional.first().cloned().unwrap_or_default();
            let json_out = args.iter().any(|a| a == "--json");
            let json: serde_json::Value = serde_json::from_str(include_str!("../proto/registry.json"))
                .map_err(|e| format!("registry.json 解析失败：{e}"))?;
            let mut rows: Vec<(u32, String)> = Vec::new();
            if let Some(obj) = json.as_object() {
                for (k, v) in obj {
                    let Ok(id) = k.parse::<u32>() else { continue };
                    let Some(name) = v.as_str() else { continue };
                    // 过滤词既可以是模块前缀（TSCE），也可以是类型名片段（Formula）
                    if filter.is_empty()
                        || name.starts_with(&format!("{filter}."))
                        || name.to_lowercase().contains(&filter.to_lowercase())
                    {
                        rows.push((id, name.to_string()));
                    }
                }
            }
            rows.sort();
            // --limit N：只输出前 N 条（632 个类型便于浏览，2026-12-06）
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(rows.len());
            if json_out {
                let arr: Vec<_> = rows.iter().take(limit).map(|(id, name)| serde_json::json!({"id": id, "name": name})).collect();
                println!("{}", serde_json::json!({"types": arr, "count": rows.len()}));
                return Ok(());
            }
            for (id, name) in rows.iter().take(limit) {
                println!("{id:>6}  {name}");
            }
            println!("共 {} 条{}", rows.len(), if filter.is_empty() { String::new() } else { format!("（模块 {filter}）") });
            Ok(())
        }
        Some("table-deps") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.is_empty() { eprintln!("用法: kn table-deps <deck> [--json]"); std::process::exit(2); }
            let ref_str = pos.get(1).map(|s| s.to_string()).unwrap_or_default();
            tablecmd::list_dependencies(pos[0], &ref_str, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-cond-rules") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.is_empty() { eprintln!("用法: kn table-cond-rules <deck> [--json]"); std::process::exit(2); }
            let ref_str = pos.get(1).map(|s| s.to_string()).unwrap_or_default();
            tablecmd::list_cond_rules(pos[0], &ref_str, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-cond-rule") => {
            if args.len() < 4 { eprintln!("用法: kn table-cond-rule <src> <dst> <阈值> <运算符，默认 =>"); std::process::exit(2); }
            let th: f64 = args[3].parse().map_err(|_| "阈值需要数字")?;
            let op = args.get(4).cloned().unwrap_or_else(|| "=".to_string());
            let n = tablecmd::add_cond_rule(&args[1], &args[2], th, &op).map_err(|e| e.to_string())?;
            println!("已写出 {}（新增规则：单元格 {op} {th}，改动 {n} 组）", args[2]);
            Ok(())
        }
        Some("table-cells") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.len() < 2 { eprintln!("用法: kn table-cells <deck> <ref> [--json]"); std::process::exit(2); }
            let range = args.iter().position(|a| a == "--range")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| parse_range(v));
            tablecmd::list_cells(pos[0], pos[1], args.iter().any(|a| a == "--json"), range).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-import") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.len() < 4 { eprintln!("用法: kn table-import <src> <dst> <表格ident> <csv文件>"); std::process::exit(2); }
            let ident: u64 = pos[2].parse().map_err(|_| "表格 ident 不是整数")?;
            let range = args.iter().position(|a| a == "--range")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| parse_range(v));
            let (w, s) = tablecmd::import_csv(pos[0], pos[1], ident, pos[3], range).map_err(|e| e.to_string())?;
            println!("已写出 {}（{w} 格写入、{s} 格跳过）", pos[1]);
            Ok(())
        }
        Some("table-csv") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.len() < 2 { eprintln!("用法: kn table-csv <deck> <ref>"); std::process::exit(2); }
            let range = args.iter().position(|a| a == "--range")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| parse_range(v));
            let headers = args.iter().any(|a| a == "--headers");
            let json_out = args.iter().any(|a| a == "--json");
            let n = tablecmd::table_csv(pos[0], pos[1], range, headers, json_out).map_err(|e| e.to_string())?;
            if !json_out { eprintln!("已导出 {n} 行 CSV"); }
            Ok(())
        }
        Some("table-text") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.is_empty() { eprintln!("用法: kn table-text <deck> [--json]"); std::process::exit(2); }
            tablecmd::list_texts(pos[0], args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("table-cell") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.len() < 4 { eprintln!("用法: kn table-cell <deck> <ref> <行> <列> [--json]"); std::process::exit(2); }
            let row: u32 = pos[2].parse().map_err(|_| "行不是整数")?;
            let col: u32 = pos[3].parse().map_err(|_| "列不是整数")?;
            tablecmd::get_cell(pos[0], pos[1], row, col, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("notes") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.is_empty() { eprintln!("用法: kn notes <deck> [页码] [--json]"); std::process::exit(2); }
            let page = pos.get(1).and_then(|p| p.parse::<usize>().ok());
            audit::read_notes(pos[0], page, args.iter().any(|a| a == "--json")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("master") => {
            if args.len() < 3 { eprintln!("用法: kn master <deck.key> <母版名，如 master:标题项目符号>"); std::process::exit(2); }
            let docs = write::load_docs(&args[1]).map_err(|e| e.to_string())?;
            let map = write::ident_map(&docs);
            // 允许省略 master: 前缀（`kn master deck "标题与项目符号"` 也能用）
            let ref_str = if args[2].starts_with("master:") {
                args[2].clone()
            } else {
                format!("master:{}", args[2])
            };
            let o = object::resolve(&map, &ref_str).map_err(|e| e.to_string())?;
            let (tn, msg) = reflect::decode_ident(&map, o.ident).map_err(|e| e.to_string())?;
            let json_flag = args.iter().any(|a| a == "--json");
            // 占位符列表（文本与 JSON 共用）
            let mut placeholders: Vec<serde_json::Value> = Vec::new();
            if tn == "KN.SlideArchive" {
                let j0 = reflect::message_to_json(&msg, false);
                if let Some(arr) = j0.get("owned_drawables").and_then(|x| x.as_array()) {
                    for it in arr {
                        let Some(id) = it.get("identifier").and_then(|x| x.as_u64()) else { continue };
                        let Some((t2, _b2)) = map.get(&id) else { continue };
                        if schema::type_name(*t2) != Some("KN.PlaceholderArchive") { continue }
                        let kind = reflect::decode_ident(&map, id).ok()
                            .and_then(|(_, m)| reflect::message_to_json(&m, false).get("kind").and_then(|x| x.as_str().map(|s| s.to_string())));
                        let label = match kind.as_deref() {
                            Some("kKindTitlePlaceholder") => "标题",
                            Some("kKindBodyPlaceholder") => "正文",
                            Some("kKindSlideNumberPlaceholder") => "页码",
                            Some("kKindObjectPlaceholder") => "对象",
                            _ => "其它",
                        };
                        placeholders.push(serde_json::json!({"ident": id, "kind": label}));
                    }
                }
            }
            if json_flag {
                let j = reflect::message_to_json(&msg, false);
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "type": tn, "ident": o.ident, "placeholders": placeholders, "archive": j
                })).unwrap_or_default());
                return Ok(());
            }
            println!("{tn}  ident={}", o.ident);
            if !placeholders.is_empty() {
                println!("占位符（改样式时用 object:<ident>）：");
                for p in &placeholders {
                    println!("  object:{}  {}", p["ident"].as_u64().unwrap_or(0), p["kind"].as_str().unwrap_or(""));
                }
            }
            let j = reflect::message_to_json(&msg, false);
            println!("{}", serde_json::to_string_pretty(&j).unwrap_or_default());
            Ok(())
        }
        Some("insert-text") => {
            if args.len() < 9 { eprintln!("用法: kn insert-text <src> <dst> <页> <x> <y> <宽> <高> <文字>"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let px: i32 = args[4].parse().map_err(|_| "x 不是整数")?;
            let py: i32 = args[5].parse().map_err(|_| "y 不是整数")?;
            let pw: i32 = args[6].parse().map_err(|_| "宽不是整数")?;
            let ph: i32 = args[7].parse().map_err(|_| "高不是整数")?;
            if args[8].starts_with("--") {
                eprintln!("用法: kn insert-text <src> <dst> <页> <x> <y> <宽> <高> <文字>（文字是位置参数，不能以 -- 开头）");
                std::process::exit(2);
            }
            let txt = args[8..].join(" ");
            apple::insert_text(&args[1], &args[2], page, px, py, pw, ph, &txt).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {page} 页已插入文本框）", args[2]);
            Ok(())
        }
        Some("insert-shape") => {
            if args.len() < 6 { eprintln!("用法: kn insert-shape <src> <dst> <页> <x> <y>|--pos 别名 <宽> <高>"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let (x, y) = if args[4] == "--pos" {
                let w: i32 = args[6].parse().map_err(|_| "宽不是整数")?;
                let h: i32 = args[7].parse().map_err(|_| "高不是整数")?;
                apple::resolve_position(&args[5], w, h)
            } else {
                (args[4].parse().map_err(|_| "x 不是整数")?, args[5].parse().map_err(|_| "y 不是整数")?)
            };
            let w: i32 = if args[4] == "--pos" { args[6].parse().map_err(|_| "宽不是整数")? } else { args[6].parse().map_err(|_| "宽不是整数")? };
            let h: i32 = if args[4] == "--pos" { args[7].parse().map_err(|_| "高不是整数")? } else { args[7].parse().map_err(|_| "高不是整数")? };
            let n = apple::insert_shape(&args[1], &args[2], page, x, y, w, h).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {page} 页现有 {n} 个形状）", args[2]);
            Ok(())
        }
        Some("insert-table") => {
            if args.len() < 9 { eprintln!("用法: kn insert-table <src> <dst> <页> <行> <列> <x> <y>|--pos 别名 <宽> <高>"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let rows: i32 = args[4].parse().map_err(|_| "行数不是整数")?;
            let cols: i32 = args[5].parse().map_err(|_| "列数不是整数")?;
            let (x, y, wi, hi) = if args[6] == "--pos" {
                let w: i32 = args[8].parse().map_err(|_| "宽不是整数")?;
                let h: i32 = args[9].parse().map_err(|_| "高不是整数")?;
                let (px, py) = apple::resolve_position(&args[7], w, h);
                (px, py, w, h)
            } else {
                (args[6].parse().map_err(|_| "x 不是整数")?, args[7].parse().map_err(|_| "y 不是整数")?,
                 args[8].parse().map_err(|_| "宽不是整数")?, args[9].parse().map_err(|_| "高不是整数")?)
            };
            let (x, y, w, h) = (x, y, wi, hi);
            let n = apple::insert_table(&args[1], &args[2], page, rows, cols, x, y, w, h).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {page} 页现有 {n} 个表格）", args[2]);
            Ok(())
        }
        Some("insert-chart") => {
            if args.len() < 8 { eprintln!("用法: kn insert-chart <src> <dst> <页> <x> <y>|--pos 别名 <宽> <高>"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let (x, y, w, h) = if args[4] == "--pos" {
                let w: i32 = args[6].parse().map_err(|_| "宽不是整数")?;
                let h: i32 = args[7].parse().map_err(|_| "高不是整数")?;
                let (px, py) = apple::resolve_position(&args[5], w, h);
                (px, py, w, h)
            } else {
                (args[4].parse().map_err(|_| "x 不是整数")?, args[5].parse().map_err(|_| "y 不是整数")?,
                 args[6].parse().map_err(|_| "宽不是整数")?, args[7].parse().map_err(|_| "高不是整数")?)
            };
            let n = apple::insert_chart(&args[1], &args[2], page, x, y, w, h).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {page} 页现有 {n} 个图表）", args[2]);
            Ok(())
        }
        Some("check") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let verbose = args.iter().any(|a| a == "-v" || a == "--verbose");
            let strict = args.iter().any(|a| a == "--strict");
            let json = args.iter().any(|a| a == "--json");
            if json { check::check_json(p, verbose, strict).map_err(|e| e.to_string())?; } else { check::check(p, verbose, strict).map_err(|e| e.to_string())?; }
            Ok(())
        }
        Some("props") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let r = args.get(2).ok_or("缺少对象 ref")?;
            let all = args.iter().any(|a| a == "--all");
            propcmd::props(p, r, all).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("field-map") => {
            let filter = args.get(1).map(|s| s.as_str()).filter(|s| !s.starts_with("--"));
            let json = args.iter().any(|a| a == "--json");
            fieldmap::list(filter, json).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("raw") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let r = args.get(2).ok_or("缺少对象 ref")?;
            propcmd::raw(p, r).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-raw") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-raw <src> <dst> <ref> <字段路径>=值...（如 10000.39=0）");
                std::process::exit(2);
            }
            propcmd::set_raw(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("get") => {
            // 无字段路径时输出整个对象（与 props 等价）
            if args.len() == 3 {
                propcmd::props(&args[1], &args[2], false).map_err(|e| e.to_string())?;
                return Ok(());
            }
            if args.len() < 4 {
                eprintln!("用法: kn get <deck.key> <ref> [字段路径]");
                std::process::exit(2);
            }
            propcmd::get(&args[1], &args[2], &args[3]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set") => {
            if args.len() < 5 {
                eprintln!("用法: kn set <src> <dst> <ref> <path=value>...");
                std::process::exit(2);
            }
            propcmd::set(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("refs") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let mut kind = None;
            let mut page = None;
            let mut json = false;
            let mut limit: Option<usize> = None;
            let mut i = 2usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--kind" if i + 1 < args.len() => { kind = Some(args[i + 1].as_str()); i += 2; }
                    "--page" if i + 1 < args.len() => { page = Some(args[i + 1].parse().map_err(|_| "--page 不是整数")?); i += 2; }
                    "--json" => { json = true; i += 1; }
                    "--limit" if i + 1 < args.len() => { limit = Some(args[i + 1].parse().map_err(|_| "--limit 不是整数")?); i += 2; }
                    other => {
                        let hint = wrong_cmd_hint(other).map(|h| format!("；{h}")).unwrap_or_default();
                        return Err(format!("未知参数：{other}{hint}").into())
                    }
                }
            }
            object::list(p, kind, page, json, limit).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("schema") => {
            let filter = args.get(1).map(|s| s.as_str()).filter(|s| !s.starts_with("--"));
            let json = args.iter().any(|a| a == "--json");
            reflect::schema(filter, json).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("version") | Some("--version") | Some("-V") => {
            // 2026-12-08：命令数（这个版本有多少能力）
            let n_cmds = ALL_COMMANDS.len();
            let desc = reflect::pool().all_messages().count();
            if args.iter().any(|a| a == "--json") {
                let out = serde_json::json!({
                    "name": "kn",
                    "version": env!("CARGO_PKG_VERSION"),
                    "build": build_number(),
                    "commands": n_cmds,
                    "descriptor_types": desc,
                });
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else {
                println!("kn {} ({})（{} 条命令 · descriptor {} 类型）", env!("CARGO_PKG_VERSION"), build_number(), n_cmds, desc);
            }
            Ok(())
        }
        None | Some("help") | Some("--help") | Some("-h") => {
            usage();
            Ok(())
        }
        Some("verify") | Some("info") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            if json {
                legacy::verify_json(p).map_err(|e| e.to_string())?;
                Ok(())
            } else {
                legacy::verify(p).map_err(|e| e.to_string()).map_err(|e| e.into())
            }
        }
        Some("text") => {
            let p = args.get(1).ok_or("缺少文件")?;
            // `--xxx` 不是关键字（避免 --json 等被当关键字导致 0 结果；2026-12-06）
            let kw = args.get(2).map(|s| s.as_str()).filter(|s| !s.starts_with("--"));
            legacy::text(p, kw)
        }
        Some("search") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let kw = args.get(2).ok_or("缺少关键字")?;
            let json = args.iter().any(|a| a == "--json");
            let page = args.iter().position(|a| a == "--page")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            let regex_mode = args.iter().any(|a| a == "--regex");
            let kind = args.iter().position(|a| a == "--kind")
                .and_then(|i| args.get(i + 1))
                .map(|s| s.as_str());
            let count_only = args.iter().any(|a| a == "--count");
            legacy::search(p, kw, json, page, regex_mode, kind, count_only).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("search-dir") => {
            let pos: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with("--")).collect();
            if pos.len() < 2 { eprintln!("用法: kn search-dir <目录> <关键字>"); std::process::exit(2); }
            legacy::search_dir(pos[0], pos[1]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("export-text") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let only_page = args.iter().position(|a| a == "--page")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            legacy::export_text(p, args.iter().any(|a| a == "--json"), only_page).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("texts") => {
            let p = args.get(1).ok_or("缺少文件")?;
            // `--json` 不是关键字（过滤掉），并按 JSON 输出（2026-12-06）
            let json = args.iter().any(|a| a == "--json");
            let kw = args.get(2).map(|s| s.as_str()).filter(|s| !s.starts_with("--"));
            legacy::texts(p, kw, json, args.iter().position(|a| a == "--page").and_then(|i| args.get(i+1)).and_then(|v| v.parse::<usize>().ok()))
        }
        Some("types") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let lim: Option<usize> = args.iter().filter(|a| !a.starts_with("--")).nth(2).and_then(|a| a.parse().ok());
            let json = args.iter().any(|a| a == "--json");
            if json { legacy::types_json(p, lim).map_err(|e| e.to_string())?; } else { legacy::types(p, lim).map_err(|e| e.to_string())?; }
            Ok(())
        }
        Some("slides") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let mut page: Option<usize> = None;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--page" && i + 1 < args.len() {
                    page = Some(args[i+1].parse().map_err(|_| "--page 不是整数")?);
                    i += 2;
                } else { i += 1; }
            }
            legacy::slides(p, json, page).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("outline") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            legacy::outline(p, args.iter().any(|a| a == "--json"), args.iter().any(|a| a == "--md"),
                args.iter().any(|a| a == "--notes"), args.iter().any(|a| a == "--numbers"), limit)
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("del-col") => {
            if args.len() < 5 {
                eprintln!("用法: kn del-col <src> <dst> <ident> <列>");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let col: u32 = args[4].parse().map_err(|_| "列不是整数")?;
            table::del_col(&args[1], &args[2], ident, col).map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("add-col") => {
            if args.len() < 4 {
                eprintln!("用法: kn add-col <src> <dst> <ident> [--at N]");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let at = if args.len() >= 6 && args[4] == "--at" { Some(args[5].parse().map_err(|_| "--at 不是整数")?) } else { None };
            table::add_col(&args[1], &args[2], ident, at).map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("add-row") | Some("del-row") => {
            if args.len() < 5 {
                eprintln!("用法: kn add-row <src> <dst> <ident> <源行> [--at N] / kn del-row <src> <dst> <ident> <行>");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            if args[0] == "del-row" {
                let row: u32 = args[4].parse().map_err(|_| "行不是整数")?;
                table::del_row(&args[1], &args[2], ident, row).map_err(|e| e.to_string())?;
            } else {
                let source_row: u32 = args[4].parse().map_err(|_| "源行不是整数")?;
                let at = if args.len() >= 7 && args[5] == "--at" { Some(args[6].parse().map_err(|_| "--at 不是整数")?) } else { None };
                table::add_row(&args[1], &args[2], ident, source_row, at).map_err(|e| e.to_string())?;
            }
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("set-table-size") => {
            if args.len() < 4 {
                eprintln!("用法: kn set-table-size <src> <dst> <ident> [--row-height H] [--col-width W]");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let mut rh: Option<f32> = None;
            let mut cw: Option<f32> = None;
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--row-height" if i + 1 < args.len() => { rh = Some(args[i + 1].parse().map_err(|_| "行高不是数字")?); i += 2; }
                    "--col-width" if i + 1 < args.len() => { cw = Some(args[i + 1].parse().map_err(|_| "列宽不是数字")?); i += 2; }
                    _ => { eprintln!("未知参数：{}", args[i]); std::process::exit(2); }
                }
            }
            table::set_size(&args[1], &args[2], ident, rh, cw).map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("skip") | Some("skip-many") => {
            if args.len() < 4 {
                eprintln!("用法: kn skip <src> <dst> <页码|表达式> [--off]");
                std::process::exit(2);
            }
            let skip = !args.iter().any(|a| a == "--off");
            let msg = slide::set_skip(&args[1], &args[2], &args[3], skip).map_err(|e| e.to_string())?;
            println!("{msg}");
            Ok(())
        }
        Some("del-table") => {
            if args.len() < 5 { eprintln!("用法: kn del-table <src> <dst> <页> <ident>"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let ident: u64 = args[4].parse().map_err(|_| "ident 不是整数")?;
            tablecmd::delete_table(&args[1], &args[2], page, ident).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("movies") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let pg = args.iter().position(|a| a == "--page").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<usize>().ok());
            let kind = if args.iter().any(|a| a == "--audio-only") { inspect2::MovieKind::AudioOnly }
                else if args.iter().any(|a| a == "--video-only") { inspect2::MovieKind::VideoOnly }
                else { inspect2::MovieKind::All };
            inspect2::movies(p, json, pg, kind).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("tables") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            table::list(p, json, limit, args.iter().position(|a| a == "--page").and_then(|i| args.get(i+1)).and_then(|v| v.parse::<usize>().ok())).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-cell") => {
            if args.len() < 7 {
                eprintln!("用法: kn set-cell <src.key> <dst.key> <表格ident> <行> <列> <新值>");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let row: u32 = args[4].parse().map_err(|_| "行不是整数")?;
            let col: u32 = args[5].parse().map_err(|_| "列不是整数")?;
            table::set_cell(&args[1], &args[2], ident, row, col, &args[6])
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("move-slide") => {
            if args.len() < 5 { eprintln!("用法: kn move-slide <src> <dst> <原页码> <目标页码>"); std::process::exit(2); }
            let from: usize = args[3].parse().map_err(|_| "原页码不是整数")?;
            let to: usize = args[4].parse().map_err(|_| "目标页码不是整数")?;
            slidecmd::move_slide(&args[1], &args[2], from, to).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {from} 页移到第 {to} 位）", args[2]);
            Ok(())
        }
        Some("del-slide") | Some("dup-slide") => {
            if args.len() < 4 {
                eprintln!("用法: kn del-slide <src> <dst> <页码> / kn dup-slide <src> <dst> <页码>");
                std::process::exit(2);
            }
            let n = if args[0] == "del-slide" {
                let docs = write::load_docs(&args[1]).map_err(|e| e.to_string())?;
                let map = write::ident_map(&docs);
                let total = write::slides(&map).len();
                let pages = slide::parse_pages(&args[3], total);
                if pages.is_empty() {
                    return Err(format!("页码表达式无有效页：{}（共 {total} 页）", args[3]).into());
                }
                let mut cur = args[1].clone();
                let mut last = 0usize;
                for (i, page) in pages.iter().rev().enumerate() {
                    let next = if i + 1 == pages.len() { args[2].clone() } else { format!("{}.del{i}.key", args[2].trim_end_matches(".key")) };
                    last = apple::delete_slide(&cur, &next, *page).map_err(|e| e.to_string())?;
                    if cur != args[1] { let _ = std::fs::remove_file(&cur); }
                    cur = next;
                }
                last
            } else {
                let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
                apple::duplicate_slide(&args[1], &args[2], page).map_err(|e| e.to_string())?
            };
            println!("已写出 {}（共 {n} 页）", args[2]);
            Ok(())
        }
        Some("insert-image") => {
            if args.len() < 5 { eprintln!("用法: kn insert-image <src> <dst> <页> <图片> [x y [宽]] 或 [--pos 别名 [宽]]"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let (x, y, w) = if args.get(5).map(|a| a == "--pos").unwrap_or(false) {
                let width: Option<f64> = args.get(7).and_then(|v| v.parse().ok());
                let (px, py) = apple::resolve_position(&args[6], width.unwrap_or(400.0) as i32, 300);
                (Some(px as f64), Some(py as f64), width)
            } else {
                (args.get(5).and_then(|v| v.parse().ok()),
                 args.get(6).and_then(|v| v.parse().ok()),
                 args.get(7).and_then(|v| v.parse().ok()))
            };
            let n = apple::insert_image(&args[1], &args[2], page, &args[4], x, y, w).map_err(|e| e.to_string())?;
            println!("已写出 {}（第 {page} 页现有 {n} 张图片）", args[2]);
            Ok(())
        }
        Some("set-image") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-image <src> <dst> <图片ident> <新图片>");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            media::set_image(&args[1], &args[2], ident, &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("image-info") => {
            if args.len() < 3 { eprintln!("用法: kn image-info <deck.key> <ident>（ident 从 kn images 拿）"); std::process::exit(2); }
            let p = &args[1];
            let ident: u64 = args[2].parse().map_err(|_| "ident 不是整数")?;
            media::image_info(p, ident).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("edit") => {
            if args.len() < 6 {
                eprintln!("用法: kn edit <src> <dst> <iwa名|-> <旧串> <新串> [--resize]");
                std::process::exit(2);
            }
            let resize = args.iter().any(|a| a == "--resize");
            let hits = write::edit_text(&args[1], &args[2], &args[3], &args[4], &args[5], resize)
                .map_err(|e| e.to_string())?;
            println!("已替换 {hits} 处，写出 {}", args[2]);
            Ok(())
        }
        Some("set-text-color") => {
            if args.len() < 6 {
                eprintln!("用法: kn set-text-color <src> <dst> <页> <title|body> <#RRGGBB>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            textstyle::set_color(&args[1], &args[2], page, &args[4], &args[5]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-text-style") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-text-style <src> <dst> <页> <title|body> [--size N] [--bold] [--italic] [--color #RRGGBB] [--substr 文字]");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            let mut size = None; let mut bold = None; let mut italic = None; let mut color = None; let mut substr = None;
            let mut i = 5usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--size" if i + 1 < args.len() => { size = args[i + 1].parse().ok(); i += 2; }
                    "--bold" => { bold = Some(true); i += 1; }
                    "--italic" => { italic = Some(true); i += 1; }
                    "--color" if i + 1 < args.len() => { color = Some(textstyle::rgb_pub(&args[i + 1])?); i += 2; }
                    "--substr" if i + 1 < args.len() => { substr = Some(args[i + 1].clone()); i += 2; }
                    _ => { eprintln!("未知参数：{}", args[i]); std::process::exit(2); }
                }
            }
            textstyle::apply(&args[1], &args[2], page, &args[4], size, bold, italic, color, substr.as_deref()).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-table-border") => {
            if args.len() < 4 {
                eprintln!("用法: kn set-table-border <src> <dst> <ident> [color=#RRGGBB width=4]");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let mut color = None; let mut width = None;
            for a in &args[4..] {
                if let Some(v) = a.strip_prefix("color=") { color = Some(v); }
                if let Some(v) = a.strip_prefix("width=") { width = v.parse().ok(); }
            }
            table::set_border(&args[1], &args[2], ident, color, width, true, true, true).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("merge-cells") => {
            if args.len() < 8 {
                eprintln!("用法: kn merge-cells <src> <dst> <ident> <r1> <c1> <r2> <c2>");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let r1: u32 = args[4].parse().map_err(|_| "r1 不是整数")?;
            let c1: u32 = args[5].parse().map_err(|_| "c1 不是整数")?;
            let r2: u32 = args[6].parse().map_err(|_| "r2 不是整数")?;
            let c2: u32 = args[7].parse().map_err(|_| "c2 不是整数")?;
            table::merge_cells(&args[1], &args[2], ident, r1, c1, r2, c2).map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("set-table-fill") => {
            if args.len() < 4 {
                eprintln!("用法: kn set-table-fill <src> <dst> <ident> [--body C] [--header C] [--footer C] [--header-col C] [--band C] [--header-rows N]");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let mut body; let mut header; let mut footer; let mut hc; let mut band;
            body = None; header = None; footer = None; hc = None; band = None;
            let mut hr = 0i64;
            let mut no_band = false;
            let mut i = 4usize;
            while i < args.len() {
                let key = args[i].as_str();
                if key == "--no-band" {
                    no_band = true;
                    i += 1;
                    continue;
                }
                if i + 1 >= args.len() { return Err("参数缺值".into()); }
                let v = args[i + 1].clone();
                match key {
                    "--body" => body = Some(v), "--header" => header = Some(v), "--footer" => footer = Some(v),
                    "--header-col" => hc = Some(v), "--band" => band = Some(v),
                    "--header-rows" => hr = v.parse().map_err(|_| "行数不是整数")?,
                    _ => return Err(format!("未知参数 {key}").into()),
                }
                i += 2;
            }
            if no_band { band = None; }
            apple::set_table_fill(&args[1], &args[2], ident, body.as_deref(), header.as_deref(), footer.as_deref(), hc.as_deref(), band.as_deref(), hr).map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("set-shape") => {
            if args.len() < 6 {
                eprintln!("用法: kn set-shape <src> <dst> <页> <路径> <#RRGGBB>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            shape::set_fill(&args[1], &args[2], page, &args[4], &args[5]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("dup-image") | Some("dup-chart") | Some("dup-shape") => {
            // 三个名字共用 dup-shape 的实现（它支持 ImageArchive / ShapeInfoArchive）
            if args.len() < 5 {
                eprintln!("用法: kn dup-shape <src> <dst> <页> <路径> [--offset dx,dy]");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            let mut dx = 50.0f32; let mut dy = 50.0f32;
            if let Some(pos) = args.iter().position(|a| a == "--offset") {
                if let Some(v) = args.get(pos + 1) {
                    let (a, b) = v.split_once(',').ok_or("--offset 格式应为 dx,dy")?;
                    dx = a.trim().parse().map_err(|_| format!("--offset 的 dx 不是数字：{a}"))?;
                    dy = b.trim().parse().map_err(|_| format!("--offset 的 dy 不是数字：{b}"))?;
                }
            }
            shape::duplicate_shape(&args[1], &args[2], page, &args[4], dx, dy).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("group") => {
            if args.len() < 5 {
                eprintln!("用法: kn group <src> <dst> <页> <路径1,路径2,...>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            shape::group(&args[1], &args[2], page, &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("ungroup") => {
            if args.len() < 5 {
                eprintln!("用法: kn ungroup <src> <dst> <页> <组路径>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            shape::ungroup(&args[1], &args[2], page, &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("del-shape") => {
            if args.len() < 5 {
                eprintln!("用法: kn del-shape <src> <dst> <页> <路径>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            shape::delete_shape(&args[1], &args[2], page, &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-bg") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-bg <src> <dst> <页码> <#RRGGBB>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            shape::set_bg(&args[1], &args[2], page, &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-shape-geometry") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-shape-geometry <src> <dst> <页> <路径> [x= y= w= h= angle=]");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            let (mut x, mut y, mut w, mut h, mut a) = (None, None, None, None, None);
            for arg in &args[5..] {
                let (k, v) = arg.split_once('=').ok_or("参数应为 x=...")?;
                let val: f32 = v.parse().map_err(|_| "几何值不是数字")?;
                match k { "x" => x = Some(val), "y" => y = Some(val), "w" => w = Some(val), "h" => h = Some(val), "angle" => a = Some(val), _ => return Err(format!("未知参数 {k}").into()) }
            }
            shape::set_geometry(&args[1], &args[2], page, &args[4], x, y, w, h, a).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("styles") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let kw = args.iter().skip(2).find(|a| !a.starts_with("--")).map(|s| s.as_str());
            style::styles(p, kw, json).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-style") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-style <src> <dst> <样式ident> <font_size=48|bold=true|font_color=#RRGGBB>");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            style::set_style(&args[1], &args[2], ident, &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("del-chart") => {
            if args.len() < 5 { eprintln!("用法: kn del-chart <src> <dst> <页> <ident>"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let ident: u64 = args[4].parse().map_err(|_| "ident 不是整数")?;
            chartcmd::delete_chart(&args[1], &args[2], page, ident).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("charts") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            chart::list(p, json, limit, args.iter().position(|a| a == "--page").and_then(|i| args.get(i+1)).and_then(|v| v.parse::<usize>().ok())).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-chart") => {
            if args.len() < 7 {
                eprintln!("用法: kn set-chart <src> <dst> <图表ident> <行> <列> <新值>");
                std::process::exit(2);
            }
            let id: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let row: usize = args[4].parse().map_err(|_| "行不是整数")?;
            let col: usize = args[5].parse().map_err(|_| "列不是整数")?;
            let value: f64 = args[6].parse().map_err(|_| "值不是数字")?;
            chart::set_chart(&args[1], &args[2], id, row, col, value).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("colors") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            let used = args.iter().any(|a| a == "--used");
            color::colors(p, args.iter().any(|a| a == "--json"), limit, used).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-color") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-color <src> <dst> <序号> <#RRGGBB> [--alpha a]");
                std::process::exit(2);
            }
            let idx: usize = args[3].parse().map_err(|_| "序号不是整数")?;
            let alpha = args.iter().position(|a| a == "--alpha").and_then(|i| args.get(i + 1)).and_then(|s| s.parse::<f32>().ok());
            color::set_color(&args[1], &args[2], idx, &args[4], alpha).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("batch") => {
            if args.len() < 4 {
                eprintln!("用法: kn batch <输入目录> <输出目录> <子命令> [子命令参数...]");
                std::process::exit(2);
            }
            batch::run(&args[1], &args[2], &args[3], &args[4..], args.iter().any(|x| x == "--dry-run")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("shapes") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            let mut page: Option<usize> = None;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--page" && i + 1 < args.len() {
                    page = Some(args[i+1].parse().map_err(|_| "--page 不是整数")?);
                    i += 2;
                } else { i += 1; }
            }
            shapecmd::list(p, json, page, limit).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("del-image") => {
            if args.len() < 5 { eprintln!("用法: kn del-image <src> <dst> <页> <ident>"); std::process::exit(2); }
            let page: usize = args[3].parse().map_err(|_| "页不是整数")?;
            let ident: u64 = args[4].parse().map_err(|_| "ident 不是整数")?;
            imagecmd::delete_image(&args[1], &args[2], page, ident).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("images") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            let mut page: Option<usize> = None;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--page" && i + 1 < args.len() {
                    page = Some(args[i+1].parse().map_err(|_| "--page 不是整数")?);
                    i += 2;
                } else { i += 1; }
            }
            inspect2::images(p, json, page, limit).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("links") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            inspect2::links(p, json, limit).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("attribution") => {
            if args.len() < 5 { eprintln!("用法: kn attribution <src> <dst> <图片ref> k=v...（title/description/url/author/author-url）"); std::process::exit(2); }
            object::set_attribution(&args[1], &args[2], &args[3], &args[4..]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("guide") => {
            if args.len() < 4 { eprintln!("用法: kn guide <src> <dst> <slide:N> [h:100 v:200 …] [--clear]"); std::process::exit(2); }
            let pairs: Vec<String> = args[4..].iter().filter(|a| !a.starts_with("--")).cloned().collect();
            let clear = args.iter().any(|a| a == "--clear");
            let n = slidecmd::set_guides(&args[1], &args[2], &args[3], &pairs, clear).map_err(|e| e.to_string())?;
            println!("已写出 {}（参考线共 {n} 条）", args[2]);
            Ok(())
        }
        Some("lock") => {
            if args.len() < 5 { eprintln!("用法: kn lock <src> <dst> <ref> on|off"); std::process::exit(2); }
            let on = matches!(args[4].as_str(), "on" | "true" | "1" | "yes");
            object::set_locked(&args[1], &args[2], &args[3], on).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("alt-text") => {
            if args.len() < 5 { eprintln!("用法: kn alt-text <src> <dst> <ref> <描述文字（空串=清除）>"); std::process::exit(2); }
            object::set_alt_text(&args[1], &args[2], &args[3], &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-link") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-link <src> <dst> <ident> <url>");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            inspect2::set_link(&args[1], &args[2], ident, &args[4]).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-transition") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-transition <src> <dst> <页> <effect> [duration]");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            // 既支持位置参数（<effect> [duration]），也支持 k=v 形式（effect=… duration=…）
            let mut effect: Option<String> = None;
            let mut dur: Option<f64> = None;
            let mut timing: Option<i32> = None;
            let mut delivery: Option<i32> = None;
            for a in &args[4..] {
                if let Some(v) = a.strip_prefix("effect=") {
                    effect = Some(v.to_string());
                } else if let Some(v) = a.strip_prefix("duration=") {
                    dur = v.parse::<f64>().ok();
                } else if let Some(v) = a.strip_prefix("timing=") {
                    timing = Some(v.parse::<i32>().map_err(|_| "timing 不是整数")?);
                } else if let Some(v) = a.strip_prefix("delivery=") {
                    delivery = Some(v.parse::<i32>().map_err(|_| "delivery 不是整数")?);
                } else if a.starts_with("--") {
                    eprintln!("用法: kn set-transition <src> <dst> <页> <effect> [duration]（或 effect=… duration=… timing=1..5 delivery=1..4）");
                    std::process::exit(2);
                } else if effect.is_none() {
                    effect = Some(a.clone());
                } else if dur.is_none() {
                    dur = a.parse::<f64>().ok();
                }
            }
            let effect = effect.ok_or("缺少 effect")?;
            inspect2::set_transition(&args[1], &args[2], page, &effect, dur, timing, delivery).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("add-build") => {
            if args.len() < 5 {
                eprintln!("用法: kn add-build <src> <dst> <页> <路径> [effect]");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            // 支持 `effect=…`（与其他命令一致）和原位置参数写法
            let mut eff: Option<String> = None;
            for a in &args[5..] {
                if let Some(v) = a.strip_prefix("effect=") {
                    eff = Some(v.to_string());
                } else if eff.is_none() {
                    eff = Some(a.clone());
                }
            }
            let effect = eff.as_deref().unwrap_or("apple:bc-appear");
            build::add_build(&args[1], &args[2], page, &args[4], effect).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("set-build") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-build <src> <dst> <块ident> [duration=2.5] [automatic=true] [effect=…] [animation-type=…] [delay=…] [direction=…] [delivery=…]");
                std::process::exit(2);
            }
            let ident: u64 = args[3].parse().map_err(|_| "ident 不是整数")?;
            let mut dur = None;
            let mut auto = None;
            let mut eff: Option<String> = None;
            let mut dir: Option<u32> = None;
            let mut dly: Option<f64> = None;
            let mut aty: Option<String> = None;
            let mut div: Option<String> = None;
            let mut rseed: Option<u32> = None;
            for a in &args[4..] {
                if let Some(v) = a.strip_prefix("duration=") { dur = v.parse().ok(); }
                else if let Some(v) = a.strip_prefix("automatic=") { auto = Some(v == "true" || v == "1"); }
                else if let Some(v) = a.strip_prefix("effect=") { eff = Some(v.to_string()); }
                else if let Some(v) = a.strip_prefix("direction=") { dir = v.parse().ok(); }
                else if let Some(v) = a.strip_prefix("delay=") { dly = v.parse().ok(); }
                else if let Some(v) = a.strip_prefix("animation-type=") { aty = Some(v.to_string()); }
                else if let Some(v) = a.strip_prefix("delivery=") { div = Some(v.to_string()); }
                else if let Some(v) = a.strip_prefix("random-seed=") { rseed = v.parse().ok(); }
            }
            inspect2::set_build(&args[1], &args[2], ident, dur, auto,
                eff.as_deref(), dir, dly, aty.as_deref(), div.as_deref(), rseed).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("transitions") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            inspect2::transitions(p, json, limit).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("builds") | Some("builds-list") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let limit = args.iter().position(|a| a == "--limit")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<usize>().ok());
            inspect2::builds(p, args[0] == "builds-list", args.iter().any(|a| a == "--json"), limit).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("audit") => {
            let p = args.get(1).ok_or("缺少文件")?;
            let json = args.iter().any(|a| a == "--json");
            let strict = args.iter().any(|a| a == "--strict");
            audit::audit(p, json, strict, args.iter().any(|a| a == "--md")).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("check-notes") => {
            if args.len() < 2 { eprintln!("用法: kn check-notes <deck.key> [--require 文本]"); std::process::exit(2); }
            let mut requires = vec!["内容依据".to_string(), "设计依据".to_string()];
            if let Some(pos) = args.iter().position(|a| a == "--require") {
                if pos + 1 < args.len() { requires = vec![args[pos + 1].clone()]; }
            }
            audit::check_notes(&args[1], &requires).map_err(|e| e.to_string())?;
            Ok(())
        }
        Some("insert-image-paste") => {
            if args.len() < 5 {
                eprintln!("用法: kn insert-image-paste <src> <dst> <页码> <图片>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            let n = apple::insert_image_paste(&args[1], &args[2], page, &args[4])
                .map_err(|e| e.to_string())?;
            println!("已写出 {}（本页图片 {n} 张）", args[2]);
            Ok(())
        }
        Some("change-layout") => {
            if args.len() < 5 {
                eprintln!("用法: kn change-layout <src> <dst> <页码> <版式>");
                std::process::exit(2);
            }
            let page: i64 = args[3].parse().map_err(|_| "页码不是整数")?;
            let n = apple::add_slide(&args[1], &args[2], &args[4], "", "", 0, page)
                .map_err(|e| e.to_string())?;
            println!("已把第 {page} 页换成版式「{}」（文本已迁移），共 {n} 页", args[4]);
            Ok(())
        }
        Some("add-slide") => {
            if args.len() < 4 {
                eprintln!("用法: kn add-slide <src> <dst> <版式> [--title T] [--body B] [--after N] [--replace N]");
                std::process::exit(2);
            }
            let mut title = String::new();
            let mut body = String::new();
            let mut after = 0i64;
            let mut replace = 0i64;
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--title" if i + 1 < args.len() => { title = args[i + 1].clone(); i += 2; }
                    "--body" if i + 1 < args.len() => { body = args[i + 1].clone(); i += 2; }
                    "--after" if i + 1 < args.len() => { after = args[i + 1].parse().map_err(|_| "--after 不是整数")?; i += 2; }
                    "--replace" if i + 1 < args.len() => { replace = args[i + 1].parse().map_err(|_| "--replace 不是整数")?; i += 2; }
                    _ => { eprintln!("未知参数：{}", args[i]); std::process::exit(2); }
                }
            }
            let n = apple::add_slide(&args[1], &args[2], &args[3], &title, &body, after, replace)
                .map_err(|e| e.to_string())?;
            println!("已写出 {}（共 {} 页）", args[2], n);
            Ok(())
        }
        Some("new") => {
            let mut path: Option<String> = None;
            let mut theme: Option<String> = None;
            let mut layout: Option<String> = None;
            let mut title = String::new();
            let mut body = String::new();
            let mut force = false;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--theme" if i + 1 < args.len() => { theme = Some(args[i + 1].clone()); i += 2; }
                    "--layout" if i + 1 < args.len() => { layout = Some(args[i + 1].clone()); i += 2; }
                    "--title" if i + 1 < args.len() => { title = args[i + 1].clone(); i += 2; }
                    "--body" if i + 1 < args.len() => { body = args[i + 1].clone(); i += 2; }
                    "--force" => { force = true; i += 1; }
                    other => { path = Some(other.to_string()); i += 1; }
                }
            }
            let Some(path) = path else {
                eprintln!("用法: kn new <输出.key> [--theme T] [--layout L] [--title T] [--body B] [--force]");
                std::process::exit(2);
            };
            let (t, l) = apple::new_deck(&path, theme.as_deref(), layout.as_deref(), &title, &body, force)
                .map_err(|e| e.to_string())?;
            println!("已创建 {path}");
            println!("  主题：{t}");
            println!("  版式：{l}（1 页）");
            Ok(())
        }
        Some("set-note") | Some("append-note") | Some("note") => {
            if args.len() < 5 {
                eprintln!("用法: kn set-note <src.key> <dst.key> <页码> <文本>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            if args[4].starts_with("--") {
                eprintln!("用法: kn set-note <src> <dst> <页码> <文本>（文本是位置参数，不能以 -- 开头）");
                std::process::exit(2);
            }
            let append = matches!(args[0].as_str(), "append-note" | "note");
            write::set_note_text(&args[1], &args[2], page, &args[4], append)
                .map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        Some("replace-text") => {
            if args.len() < 5 { eprintln!("用法: kn replace-text <src> <dst> <旧文字> <新文字>"); std::process::exit(2); }
            let use_regex = args.iter().any(|a| a == "--regex");
            let n = if use_regex {
                legacy::replace_text_regex(&args[1], &args[2], &args[3], &args[4], args.iter().any(|a| a == "--count")).map_err(|e| e.to_string())?
            } else {
                legacy::replace_text(&args[1], &args[2], &args[3], &args[4], args.iter().any(|a| a == "--count")).map_err(|e| e.to_string())?
            };
            let count_only = args.iter().any(|a| a == "--count");
            if n == 0 { println!("没有找到「{}」", args[3]); }
            else if count_only { println!("会替换 {n} 处（未写文件）"); }
            else { println!("已替换 {n} 处（{}）", args[2]); }
            Ok(())
        }
        Some("set-text") => {
            if args.len() < 6 {
                eprintln!("用法: kn set-text <src.key> <dst.key> <页码> <title|body> <新文本>");
                std::process::exit(2);
            }
            let page: usize = args[3].parse().map_err(|_| "页码不是整数")?;
            if args[5].starts_with("--") {
                eprintln!("用法: kn set-text <src> <dst> <页码> <title|body> <新文本>（文本是位置参数；如确实要以 -- 开头，前置一个空格）");
                std::process::exit(2);
            }
            write::set_storage_text(&args[1], &args[2], page, &args[4], &args[5]).map_err(|e| e.to_string())?;
            println!("已写出 {}", args[2]);
            Ok(())
        }
        _ => {
            let unknown = &args[0];
            if let Some(s) = suggest_command(unknown) {
                eprintln!("未知命令：{unknown}——是否想用 `kn {s}`？");
                eprintln!("（完整命令见 kn help）");
            } else {
                usage();
            }
            std::process::exit(2);
        }
    }
}

/// 解析 `r1:c1-r2:c2` 行列范围。
fn parse_range(s: &str) -> Option<(u32, u32, u32, u32)> {
    let (a, b) = s.split_once('-')?;
    let (r1, c1) = a.split_once(':')?;
    let (r2, c2) = b.split_once(':')?;
    Some((r1.parse().ok()?, c1.parse().ok()?, r2.parse().ok()?, c2.parse().ok()?))
}

/// VERSION 文件第二行的构建号（编译时嵌入）。
fn build_number() -> &'static str {
    const V: &str = include_str!("../VERSION");
    V.lines().nth(1).unwrap_or("").trim()
}
