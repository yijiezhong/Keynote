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

## 所以

| 想改什么 | 可行吗 |
|---|---|
| 正文样式（`slide:1/body`） | ✅ 用 `text-style` |
| 标题样式（`slide:1/title`） | ❌ 本地改动无效，需改母版 |
| 改母版的标题样式 | ❌ `text-style … "master:标题"` 报「不是文本对象」；需要专门命令做三层寻址 |
