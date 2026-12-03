# 文字样式路径（逆向结果）

> 用来解释「为什么 `text-style` 有时改不动」。最后更新：2026-12-03

## 对象寻址的三个层次

```
slide:1/title          → KN.PlaceholderArchive（占位符壳）
  └─ super.owned_storage → TSWP.StorageArchive（文字内容 + 段落样式）
       └─ table_para_style → []TSWP.TableParaStyleArchive（每段一个，样式在这里）
```

## 实测结论

| 寻址方式 | 结果 |
|---|---|
| `kn props … "slide:1/title"` | 返回 PlaceholderArchive，字段只有 `kind` + `super`（`char_properties` 是空的） |
| `kn text-style … "slide:1/title" --size 120` | **不生效**（标题字号不变） |
| `kn text-style … "text:1221885" --size 120` | **也不生效**（改的是 storage 层，不是段落样式） |

## 真正的样式位置

`StorageArchive` 的字段：

```
in_document
style_sheet
table_drop_cap_style
table_list_style
table_para_bidi
table_para_data
table_para_starts
table_para_style     ← 每段的段落样式（这里才是字号等）
text                 ← 纯文本内容
```

## 目前能改文字样式的场景

`text-style` 对**正文占位符**（`slide:1/body`）有效（之前验证过下划线/删除线/字距）。

对**标题占位符**（`slide:1/title`）无效——原因可能是标题用的是 `table_para_style`，而 `text-style` 改的是别的路径。

## 进一步发现（本轮）

查 `text-style` 源码，它改的是 `st.table_char_style`（字符样式表）；标题的真实样式在 `st.table_para_style`：
`entries[0].object.identifier = 1220771`（TSWP.ParagraphStyleArchive）。

**直接改 #1220771 的 `char_properties.font_size = 120`**：
- `kn props` 读回确认 `font_size: 120.0`
- 但导出 PNG **标题字号仍然不变**

**结论：标题字号由母版控制**，改幻灯片本地样式（无论 char 还是 para 层）都会被母版覆盖。

## 三层寻址也不通（本轮）

母版 `master:标题` 的结构：

```
SlideArchive
  owned_drawables:
    #1221432  kKindTitlePlaceholder   ← 标题占位符
      super.owned_storage = #1221431
        table_para_style.entries[0].object = #1220770  (ParagraphStyleArchive)
```

把 #1220770 的 `char_properties.font_size` 改成 140：
- `kn props` 读回确认 140
- 导出 PNG **标题字号仍然不变**

**说明字号还有更深一层来源**（可能是 `SlideArchive.bodyParagraphStyles` 或 `titlePlaceholder` 字段）。

## 对比法揭示的真相（本轮）

用「Keynote 手动改标题字号 → 保存 → diff」的方法，看清了 Keynote 实际做了什么：

| 项 | 改前（A） | 改后（B） |
|---|---|---|
| storage #1221885 的 `table_para_style.entries[0].object` | **#1220771** | **#1223471**（新建） |
| 对应 ParagraphStyleArchive 的 `font_size` | 60 | 140 |

**Keynote 不是修改原样式，而是新建一个样式对象，再改引用。**

这解释了为什么我之前「直接把 #1220771 改成 140」无效——原样式可能被多处共享，静态改动会被渲染忽略。

## 修正实现（本轮已生效）

按 Keynote 的做法改了 `text-style`：当目标有 `table_para_style` 时，

1. 复制原 StyleArchive（带原属性）
2. 应用新的字号/字体/粗体/描边
3. 改 storage 的 `table_para_style.entries[0].object` 指向新样式
4. 新样式注册进文件

**实测：`kn text-style 标准验证样本.key /tmp/nt.key "slide:1/title" --size 140` → 导出标题明显变大。**

之前失败是因为「直接改原样式对象」，而原样式是共享的，静态改动被渲染忽略。

## 母版样式也能改了（本轮）

关键：不要用 `master:标题`（那是 SlideArchive），要用**母版里的占位符 ident**：

```bash
# 1. 查母版的 drawables
kn props deck.key "master:标题"
# owned_drawables: [1221449, 1221432, 1221437]
#   #1221432 = kKindTitlePlaceholder（标题）
#   #1221437 = kKindBodyPlaceholder（正文）

# 2. 直接改占位符
kn text-style deck.key out.key "object:1221432" --size 140
```

`storage_of` 支持 `KN.PlaceholderArchive`（取 `super.owned_storage`），所以这条路能通。

**实测：母版标题字号 140 → 导出后所有用这个母版的页面标题都变大。**

## 所以

| 想改什么 | 可行吗 |
|---|---|
| 正文样式（`slide:1/body`） | ✅ 用 `text-style` |
| 标题样式（`slide:1/title`） | ❌ 本地改动无效，需改母版 |
| 改母版的标题样式 | ✅ 用占位符 ident（`object:1221432`）+ 新的「新建样式+改引用」逻辑，实测生效 |
