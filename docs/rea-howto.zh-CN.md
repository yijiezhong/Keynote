# 用 632K 函数清单查 Keynote 问题的实战指南

> 建立：2026-12-05
> 前置：`docs/rea-summary-20261205.zh-CN.md`（逆向成果总览）
> 用途：**遇到「某功能不生效 / 字段位置不明」时，怎么在 20 分钟内从 63 万函数里找到答案**

---

## 一、先明确「查什么」

三种典型问题，查法不同：

| 问题类型 | 例子 | 查法 |
|---|---|---|
| **A. 某功能写在哪个字段** | 「图例颜色为什么改 f2 没用」 | 找**读写该属性的方法** → 反编译 → 看字段号 |
| **B. 某操作的真实机制** | 「条件高亮是怎么存的」 | 找**该功能的关键词函数** → 反编译调用链 |
| **C. 某个值从哪来** | 「单元格字色为什么改原样式不渲染」 | 找**getter** → 追到存储位置 |

---

## 二、五个步骤（按顺序做，20 分钟内出结果）

### 步骤 1：在清单里搜关键词（1 分钟）

```bash
cd ~/PARA/8.Code/Keynote
# 清单在 tools/rea/out/，每个框架一个文件
grep -iE '关键词1|关键词2' tools/rea/out/*.txt | head -20
```

**关键词怎么选**：
- 用**英文**（符号名是英文），但 Keynote 的方法名是 `camelCase`（`legendColor`、`conditionalStyleSet`）
- 多试几个同义词：`fill` / `color` / `style` / `paragraph` / `text`
- **大类名**常带前缀：`TSWP`（文本）、`TSCH`（图表）、`TST`（表格）、`TSD`（drawable）、`KN`（文档）

**实际例子**（找图例颜色）：
```bash
grep -iE 'legendFill|legendColor|legendStyle' tools/rea/out/TSCharts-funcs.txt
# → 00030b40  legendFillForSeries:
# → 005d9928  saveChartLegendStylePropertyChangeSetToArchive:archiver:
```

### 步骤 2：挑最有希望的 1-2 个函数（1 分钟）

**优先级**：
1. **getter/setter 对**（如 `legendFill` + `setLegendFill:`）——**最直接**
2. **`save...ToArchive:` / `init...WithArchive:`**——**编码/解码**，能看字段
3. **`populateGSSP...`**——GSSP 属性列表（现代 Keynote 的样式都走这个）
4. 避免：`objc_msgSend` stub（无实现）、`p_` 前缀的私有方法（可能太深）

### 步骤 3：反编译（1-2 分钟，程序已导入）

```bash
export JAVA_HOME=/opt/homebrew/opt/openjdk@25/libexec/openjdk.jdk/Contents/Home
cd ~/PARA/8.Code/Keynote
nohup env JAVA_HOME="$JAVA_HOME" \
  ~/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra-<框架> <框架> -process <框架>-arm64 -noanalysis \
  -scriptPath $PWD/tools/rea/ghidra_scripts \
  -postScript DumpDecomp.java /tmp/out.txt <函数名关键字> 3 > /tmp/d.log 2>&1 &
sleep 60 && cat /tmp/out.txt
```

**注意**：
- 大框架（TSTables/Keynote/TSApplication）用 **Ghidra 12.2 + JDK25**
- 小框架（TSText/TSCharts/TSDrawables）用 **Ghidra 12.1.4 + JDK21**
- 项目路径要对应：`/tmp/ghidra-tables2`（12.2 建的）不能给 12.1.4 用

### 步骤 4：读伪代码，找三个东西（5 分钟）

反编译输出里重点看：
1. **`*(long *)(param_1 + offset)`**——**字段偏移**（对应 IWA 字段号）
2. **`objc_stub::xxxMethod_`**——调用了什么（顺着追）
3. **`*(int *)(&PTR__xxx_0xxxx)`**——**偏移表**（多个同类字段）

**实战例子**（`defaultTextStyleForTableStyleArea:`）：
```objc
if (param_3 - 1 < 0x11) {
    return *(ID *)(param_1 + (long)*(int *)(&PTR__bodyTextStyle_01496af8)[param_3 - 1]);
}
```
**读法**：`PTR__bodyTextStyle_01496af8` 是偏移表，`[area-1]` 取第 area 个偏移，
`*(model + offset)` 取 `bodyTextStyle` 字段——**即 TableModel 有 17 个 bodyTextStyle 字段**。

### 步骤 5：用 `kn raw` 验证（5 分钟）

找到字段号后，用 `kn raw` 看真实结构：
```bash
kn raw 文件.key object:<ident> | grep -A5 'f11 = '
kn schema TSWP.ParagraphStyleArchive   # 查字段号与名字的对应
```

**如果 raw 结构与反编译对不上**——**先怀疑 prost 定义的字段号不准**（Keynote 常有 extension 字段）。

---

## 三、四个已踩过的坑

### 坑 1：`objc_msgSend` stub 无实现

```objc
ID objc_stub::p_colorForShapeFills(ID self,...)
{
  ID IVar1;
  IVar1 = (*(code *)PTR__objc_msgSend_009e2310)(self,PTR_s_p_colorForShapeFills_00a5e418);
  return IVar1;
}
```

**这是跳板**（转发到别处），**没有信息**。换 `save...ToArchive:` 这类真实现。

### 坑 2：Ghidra 版本与项目不匹配

```
ERROR: this file was created with a newer version of Ghidra
```

**解决**：`12.2` 建的项目只能用 `12.2` 打开，反之亦然。**换版本必须重新导入**。

### 坑 3：`DumpDecomp` 的关键字匹配是 `contains`（小写）

```bash
# 找不到（大小写敏感的是 pattern，但内部 toLowerCase）
-postScript DumpDecomp.java /tmp/o.txt LegendFill 3   # ❌ 找不到
-postScript DumpDecomp.java /tmp/o.txt legendfill 3   # ✅ 小写
```

### 坑 4：大文件反编译要等

| 框架 | 切片 | 反编译（全量函数）耗时 |
|---|---|---|
| TSText | 12 MB | 879 秒 |
| TSCharts | 15 MB | ~1.5 小时 |
| TSDrawables | 12 MB | ~1 小时 |
| TSTables | 25 MB | ~1 小时（12.2+JDK25） |
| Keynote | 31 MB | ~1 小时 |
| TSApplication | 19 MB | ~1.5 小时 |

**只反编译 1-2 个函数时**（`-process` + `-noanalysis`）**只需 60-90 秒**。

---

## 四、三个真实案例（照着做）

### 案例 1：图例颜色改 f2 为什么没用（20 分钟出结果）

1. 搜 `legendFill|legendColor` → 找到 `saveChartLegendStylePropertyChangeSetToArchive:`
2. 反编译 → 看到 GSSP 属性：`_defaultFill` / `_defaultLabelParagraphStyleIndex` / …
3. 结论：图例不是简单字段，是 **GSSP 编码**（int + defined 标志）
4. **最终修复**：改色要「新建段落样式 + f5 映射 LegendStyleArchive → 新样式」+ **必须 legend=on**

### 案例 2：条件高亮存在哪（15 分钟）

1. 搜 `conditionalStyleSet` → 找到 `conditionalStyleSetAtBaseCellCoord:`
2. 反编译 → `→ conditionalStyleSetAtCellID: → dataStore 的条件样式集表`
3. 结论：不是「单元格标记」，是 **按 cellID 的条件→样式规则**
4. **验证**：`table-cond-rules` 能读出规则（但 `table-cond` 旧实现写别处，已废弃）

### 案例 3：单元格字色为什么改不渲染（30 分钟）

1. 搜 `textStyleForCell` → `p_resolvedTextStyleForCell:`
2. 反编译 → `textStyle(自己的) 优先 → defaultTextStyleForCellID:(默认)`
3. 继续追 → `TSTCategoryTranslator → 4 个 block → defaultTextStyleForTableStyleArea:`
4. 最后：`TableModel 有 17 个 bodyTextStyle 字段`（偏移表）
5. **结论**：机制清楚但**两种实现路径都不可行**（改原样式不渲染，复制+注册崩溃）

---

## 五、速查表：关键词 → 框架

| 想查的 | 去哪个清单搜 | 关键词 |
|---|---|---|
| 文字颜色/字号 | `TSText-funcs.txt` | `charProperties` `fontColor` `paragraphStyle` |
| 图表样式/图例 | `TSCharts-funcs.txt` | `legend` `ChartStylePreset` `populateGSSP` |
| 形状/描边/填充 | `TSDrawables-funcs.txt` | `stroke` `fill` `paintPath` |
| 表格/单元格/条件高亮 | `TSTables-funcs.txt` | `conditionalStyle` `textStyleForCell` `TableStylePreset` |
| 幻灯片/版式/文档 | `Keynote-funcs.txt` | `slideLayout` `placeholder` `SlideNode` |
| 文档管理/保存 | `TSApplication-funcs.txt` | `DocumentArchive` `saveTo` `loadFrom` |
| 协作/批注 | `TSCollaborationKit-funcs.txt` | `comment` `annotation` |
| 样式体系基础 | `TSStyles-funcs.txt` | `StyleArchive` `Stylesheet` |

**注意**：同一机制可能跨框架（如表格文字样式涉及 TSTables + TSText），
**先在主框架找，找不到再去关联框架搜**。

---

## 六、什么时候该放弃

**以下情况建议放弃**（记录结论即可）：

1. **反编译结果只有 objc_msgSend stub**（跳板，没信息）
2. **调用链超过 4 层**（如单元格字色的 4 层 block 回调）
3. **需要对照样本才能继续**（如 chart title、条件高亮的完整语义）
4. **投入产出比低**（如 shape fill，用户不常用）

**放弃前必须做**：在 `log.md` 和 `docs/` 里记录**已经查到哪一步** + **缺什么才能继续**
（这样下次不会重复劳动）。
