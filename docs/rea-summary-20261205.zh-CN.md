# Keynote 逆向成果总结（2026-12-05）

## 一句话

对 Keynote 的 **7 个核心框架**做了完整反编译，得到 **621,952 个函数符号**，
全部存成可 `grep` 的文本清单；并用这些成果定位了 4 个此前"位置不明"的行为。

## 一、反编译成果

| # | 框架 | 切片大小 | 函数数 | 工具链 | 清单文件 |
|---|---|---|---|---|---|
| 1 | TSText | 12 MB | 62,015 | Ghidra 12.1.4 + JDK21 | `TSText-funcs.txt` |
| 2 | TSCharts | 15 MB | 71,931 | Ghidra 12.1.4 + JDK21 | `TSCharts-funcs.txt` |
| 3 | TSDrawables | 12 MB | 67,777 | Ghidra 12.1.4 + JDK21 | `TSDrawables-funcs.txt` |
| 4 | TSTables | 25 MB | 119,122 | **12.2 + JDK25** | `TSTables-funcs.txt` |
| 5 | **Keynote**（主框架） | 31 MB | **165,589** | **12.2 + JDK25** | `Keynote-funcs.txt` |
| 6 | TSApplication | 19 MB | 108,694 | **12.2 + JDK25** | `TSApplication-funcs.txt` |
| 7 | TSCollaborationKit | 5.3 MB | 26,824 | 12.1.4 + JDK21 | `TSCollaborationKit-funcs.txt` |
| | **合计** | — | **621,952** | — | 约 22 MB 文本 |

清单全部在 `tools/rea/out/`，格式是「地址 TAB 符号名」，可直接 `grep`。

## 二、怎么复现

```bash
# 默认（≤15 MB 的框架）
tools/rea/run_headless.sh TSText

# 大框架（≥25 MB）
GHIDRA_VER=12.2 tools/rea/run_headless.sh TSTables

# 反编译特定函数（程序已导入后，秒级）
analyzeHeadless <项目目录> <项目名> -process <程序名> -noanalysis \
  -scriptPath tools/rea/ghidra_scripts \
  -postScript DumpDecomp.java <输出> <函数名关键字> [数量]
```

**环境要求**（本机已装）：
- Ghidra 12.1.4：`/Users/yijiezhong/ghidra/ghidra_12.1.4_PUBLIC`
- Ghidra 12.2：`/Users/yijiezhong/tools/ghidra_12.2_PUBLIC`
- JDK 21：`/opt/homebrew/opt/openjdk@21`
- JDK 25：`/opt/homebrew/opt/openjdk@25`

## 三、用这些成果定位的行为（4 个）

### 3.1 文字颜色为什么要写 f7 + f46

反编译 `TSWPListStyle::p_characterFillByResolvingWithParagraphStyle:`：

```objc
id fill = [self boxedValueForProperty: 0xbb];   // 字符属性优先
if (fill == nil || fill == NSNull) {
    fill = [paragraphStyle boxedValueForProperty: 0x30];  // 回退段落样式
}
```

**结论**：`f7` = 字符属性颜色，`f46` = 段落样式回退值，**两者都有才渲染**。
这解释了 `kn` 之前改字符样式不生效、必须新建段落样式并两个颜色块都写。

### 3.2 图表标题存在哪

反编译 `TSCHChartMainTitleLayoutItem::titleTextForModel:`：

```objc
id chartInfo = [self chartInfo];
return [chartInfo objectValueForProperty: 0x464];   // 0x464 = 1124
```

**结论**：图表标题文字是 **chartInfo 的属性 0x464**，不是 `ChartNonStyleArchive` 的字段。
`kn chart … title="..."` 之所以无效，是因为它只写了可见性（`f10000.f21`）。

### 3.3 图例样式为什么难改（GSSP）

反编译 `TSCHChartLegendStylePropertyChangeSet::saveChartLegendStylePropertyChangeSetToArchive:archiver:`：

```objc
if (self->_definedDefaultFill == 1) { ... SpecFillArchive ... }
if (self->_definedDefaultLabelParagraphStyleIndex == 1) { ... TSSSpecIntegerArchive ... }
```

**结论**：图例样式是 **GSSP（Generic Style Specification Property）编码**——
每项带 `_definedXxx` 标志位 + 值，不是直接写 IWA 字段。
之前所有「改 f10000 子字段」「只补 f46」的尝试失败，都是因为它走 GSSP。

### 3.4 表格条件高亮是什么

反编译 `TSTTableModel::conditionalStyleSetAtBaseCellCoord:` →
`TSTTableInfo::conditionalStyleSetAtCellID:`：

**结论**：条件高亮不是「打标记」，而是 **「按 cellID 存一组条件→样式规则」**
（`condFormat` 系列函数印证：AboveAvg/StdDev/ContainsErrors/Expr/…）。
`kn table-cond` 写的位置与读取端不一致，需要按 `ConditionalStyleSet` 的结构写。

## 四、工具链踩坑（省下次的时间）

1. **Ghidra 12.2 需要 Java 24+**：用 JDK21 会报 `Unrecognized VM option 'UseCompactObjectHeaders'`
2. **25 MB 以上必须用 12.2**：12.1.4 跑 TSTables（25 MB）3.5 小时后 CPU 降到 1% 卡死
3. **必须先 lipo 切片**：直接 import fat binary 内存和时间都翻倍
4. **输出目录必须先建**：`mkdir -p`，否则 `Directory not found`
5. **换 Ghidra 版本必须重新导入**：12.1.4 建的项目 12.2 打不开（报 `created with a newer version`），反之亦然
6. **REA MCP 会超时**：`binary_overview` / `analyze_function` 对 12 MB+ 目标经常超时 → 用 headless 脚本
7. **`-process` 跳分析**：程序已导入后，`-process <名> -noanalysis` 直接跑脚本，秒级出结果

## 五、还没用上的东西

七框架 62 万函数里，**我们只查了不到 20 个**。剩下可以查的方向：

| 想解决的问题 | 在哪个框架里搜 |
|---|---|
| 图例颜色的 GSSP 字段映射 | TSCharts：`grep -i 'GSSP.*Legend'` |
| 表格条件样式的 IWA 结构 | TSTables：`grep -i 'conditionalStyleSet'` |
| 图表标题 0x464 → protobuf 字段号 | TSCharts：反编译 `objectValueForProperty:` |
| 幻灯片版式/占位符的内部结构 | Keynote：`grep -i 'slideLayout\|placeholder'`（6126 个符号） |
| 单元格文字颜色的存储 | TSTables：`grep -i 'textStyleForCell'` |

**方法**：在清单里 grep 关键字 → 找到函数地址 → 用 `DumpDecomp.java` 反编译那 1-2 个函数 → 读伪代码。
单次操作 2-3 分钟（程序已导入的情况下）。

## 六、补充：小框架批量逆向（2026-12-05 追加）

| 框架 | 大小 | 函数数 | 状态 |
|---|---|---|---|
| **TSStyles** | 2.5 MB | **6,666** | ✅ |
| **EquationKit** | 2.4 MB | **3,166** | ✅ |
| **TSAccessibility** | 462 KB | **916** | ✅ |
| TSCalculationEngine | 117 KB | 1（真实内容） | ✅ **空壳框架**：`nm -gU` 只有 2 个导出符号（`_OBJC_CLASS_$_TSCEArgumentToken` + metaclass），本来就没内容 |
| TSUtility | 14 MB | 待重跑 | ⏸ **根因已定位**：Ghidra 导入时解析 dyld shared cache，2G heap 直接 OOM；8G 时极慢（1 小时未完成）；暂缓 |

**十个框架累计：632,700 个函数符号**

**TSUtility 说明**：导出符号以 CGImage / DataBuffer 等通用工具函数为主，与 kn 核心能力
（文字/表格/图表/形状）无直接关系；失败日志完整栈见 `log.md`（2026-12-05 TSUtility 条）。
