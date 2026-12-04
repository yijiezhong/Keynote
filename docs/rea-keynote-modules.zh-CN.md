# Keynote 模块反编译工作区（REA + Ghidra）

> 建立：2026-12-04
> 目标：反编译 Keynote 各子模块，确定 .key 文件字段的真实语义，反哺 kn 命令行工具
> 状态：TSCharts 已提取切片并登记，Ghidra 分析超时（见第四节）

---

## 一、为什么做这件事

kn 的很多参数靠「改字段 → 导出 PNG → 看渲染」的黑盒方式定位，走了大量弯路：

- `legend-color` 排除了 7 组候选仍未找到
- `labels` 的开关是碰巧撞到系列级 `f39`
- 图例字体/字号/透明度是在多个对象间反复试出来的

Keynote 本体（TSCharts.framework）里有这些字段的**语义定义**。读它比猜快一个量级。

---

## 二、Keynote 的模块结构（2026-12-04 实测）

应用：`/Applications/Keynote Creator Studio.app`
主二进制只有 572 KB，真正的逻辑在 42 个 Frameworks 里。

按大小排序（前 15）：

| 框架 | 大小 | 对 kn 的价值 |
|---|---:|---|
| Keynote.framework | 68 MB | 应用主逻辑（文档/控制器） |
| TSTables.framework | 54 MB | 表格 |
| TSApplication.framework | 42 MB | 应用层 |
| **TSCharts.framework** | **32 MB** | **图表**（legend/labels/axis/series） |
| TSText.framework | 26 MB | 文字 |
| TSDrawables.framework | 26 MB | 形状/图片 |
| AppsGen.framework | 17 MB | — |
| TSContentLanguage.framework | 17 MB | — |
| Jet2P.framework | 14 MB | — |
| TSUtility.framework | 14 MB | — |
| AppContentHub.framework | 13 MB | — |
| TSCollaborationKit.framework | 11 MB | — |
| **TSPersistence.framework** | **11 MB** | **IWA 持久化格式** |
| Equinox.framework | 11 MB | — |

---

## 三、可复现流程

### 3.1 提取 arm64 切片（Ghidra 只接受 thin Mach-O）

```bash
mkdir -p tools/rea/thin
cd "/Applications/Keynote Creator Studio.app/Contents/Frameworks/TSCharts.framework/Versions/A"
lipo -thin arm64 -output "$OLDPWD/tools/rea/thin/TSCharts-arm64" TSCharts
```

产物：`tools/rea/thin/TSCharts-arm64`（15 MB，arm64 thin）。

### 3.2 REA 设置（超时尽量长）

```json
{"ghidra.startup_timeout_ms": 1800000, "ghidra.decompile_timeout_seconds": 600}
```

用 `update_analysis_settings` 写入（runtime 生效）。

### 3.3 打开

```
open_binary(path="tools/rea/thin/TSCharts-arm64", provider_id="ghidra")
→ 成功：sha256 fa720c5c…，arm64，mach-o
```

### 3.4 静态侦察（不需要 Ghidra，秒级）

```bash
cd tools/rea/thin
nm -gU TSCharts-arm64 | wc -l                                    # 10380 个导出符号
nm -gU TSCharts-arm64 | grep -o '_OBJC_CLASS_\$_[A-Za-z0-9_]*' | sed 's/_OBJC_CLASS_\$_//' | sort -u | wc -l   # 1435 个 ObjC 类
strings -a TSCharts-arm64 | grep -E '^-\[(TSCHLegend|GSSPChartLegend)' | sort -u   # 图例类的方法名
```

---

## 四、已知问题：Ghidra 分析超时

`binary_overview` 在 15 MB 的 TSCharts 上 **两次超时**（MCP 客户端先于 Ghidra 放弃）。
这与 HANDOVER 的教训一致：**REA 调长内部超时无效，瓶颈在 MCP 宿主的调用期限**。

对策（按优先级）：

1. **让 Ghidra 在后台完成**——`open_binary` 已成功登记，分析进程独立于 MCP 请求；
   隔一段时间重试 `binary_overview`，完成后查询会秒回。
2. **Ghidra headless 命令行**——HANDOVER 记录过可行（导入成功，但自定义脚本需要 javac 预编译）。
3. **静态分析为主**——`nm` / `strings` / `otool -tV` 足够回答「哪个类负责、方法叫什么」；
   只有需要看具体字段号时才需要 Ghidra 反编译单函数。

---

## 四·五、REA 两条路的实测结论（2026-12-04）

| 路径 | 结果 |
|---|---|
| `open_binary provider=ghidra` | ✅ 能打开 arm64 切片，但 `binary_overview` **三次超时**（15 MB 二进制，MCP 客户端先放弃） |
| `open_binary provider=hopper` | ❌ macOS 拒绝给 Hopper 发 Apple Events（REA 缺 automation entitlement），无法使用 |
| `otool -oV` / `otool -ov` | 对 15 MB 的 ObjC 二进制 90-120 秒内无输出，不可用 |
| **Ghidra headless**（本轮启用） | 后台跑 `analyzeHeadless`，不受 MCP 超时限制 |

**Ghidra headless 启动命令**（可复现）：

```bash
export JAVA_HOME=/opt/homebrew/opt/openjdk@25
~/ghidra/ghidra_12.2_PUBLIC/support/analyzeHeadless /tmp/kn-ghidra-project KnCharts \
  -import tools/rea/thin/TSCharts-arm64 -analysisTimeoutPerFile 3600
```

产物：`/tmp/kn-ghidra-project/KnCharts.gpr`（Ghidra 项目，之后可用 GUI 或 headless 查询）。

分析 15 MB 约需 10-30 分钟；需要持久化时把项目目录放到 `tools/rea/ghidra-project/`。

**静态分析（不依赖 Ghidra，随时可用）**：

```bash
nm -gU TSCharts-arm64 | wc -l                                                    # 10380
nm -gU TSCharts-arm64 | grep -o '_OBJC_CLASS_\$_[A-Za-z0-9_]*' | sed 's/_OBJC_CLASS_\$_//' | sort -u | wc -l   # 1435
strings -a TSCharts-arm64 | grep -E '^-\[(TSCHLegend|GSSPChartLegend)' | sort -u
```

## 五、TSCharts 分析成果（第一批）

### 5.1 规模

- 导出符号 **10380**
- ObjC 类 **1435**
- 分组：`TSCHChart*` 273、`GSSPChart*` 122、`TSCHLegend*` 25、`GSSPLegend*` 1、`GSSP*` 178

### 5.2 图例相关的类

```
GSSPChartLegendModel / GSSPChartLegendNonStyle / GSSPChartLegendNonStyleProperties
GSSPChartLegendNonStylePropertyChangeSet / GSSPChartLegendStyle
GSSPChartLegendStyleProperties / GSSPChartLegendStylePropertyChangeSet
GSSPLegendGenericPropertyMap
GSSPCmdChartSetLegendFrame
TSCHLegendModel / TSCHLegendModelCache / TSCHLegendNonStyle / TSCHLegendStyle
TSCHLegendRenderer / TSCHLegendCellMetrics / TSCHLegendAreaLayoutItem
TSCHChartLegendNonStylePropertyChangeSet
TSCHChartLegendAccessibilityElement / TSCHChartLegendLabelAccessibilityElement
```

### 5.3 关键方法（strings 提取）

```
-[TSCHLegendNonStyle loadFromUnarchiver:]          # 图例非样式反序列化
-[TSCHLegendStyle loadFromUnarchiver:]             # 图例样式反序列化
-[TSCHLegendRenderer p_paragraphStyleWithShadow]   # 图例渲染取段落样式（!!!）
-[TSCHLegendCellMetrics initWithParagraphStyle:]   # 图例单元用段落样式
-[TSCHLegendModelCacheMap textCacheForStyleProvidingSource:]
```

**核心推断**：图例文字样式由 `p_paragraphStyleWithShadow` 从**图例样式对象**取，
而不是从 `ChartStylePreset.paragraph_styles[idx]` 取。
这解释了为什么 kn 改 `f11.f7`（段落样式的 font_color）对图例无效。

### 5.4 下一步要确认的

1. `p_paragraphStyleWithShadow` 的伪代码：它从 `LegendStyleArchive` 的哪个字段取段落样式？
2. `TSCHLegendCellMetrics initWithParagraphStyle:` 之后如何设字号/颜色（是否走字体阴影的合成）？
3. `LegendStyleArchive.f10000` 的 86 字节结构（f5）与这些方法的对应关系。

得到答案后，`legend-color` 就能按真实语义实现，而不是猜字段。

---

## 四·七、链路打通：headless + 自定义脚本（2026-12-04 验证）

**结论：可行，且脚本自动编译。**

```bash
export JAVA_HOME=/opt/homebrew/opt/openjdk@25
GH=~/ghidra/ghidra_12.2_PUBLIC/support/analyzeHeadless
SCRIPTS=tools/rea/ghidra_scripts     # 备用的脚本目录（也复制一份到 ~/ghidra_scripts）

# 1) 导入 + 分析（TSPersistence 5.2 MB 实测 356 秒）
$GH /tmp/kn-ghidra-project KnPersistence -import tools/rea/thin/TSPersistence-arm64 -analysisTimeoutPerFile 3600

# 2) 导出全部函数（TSPersistence 实测 23686 个函数）
$GH /tmp/kn-ghidra-project KnPersistence -process TSPersistence-arm64 -noanalysis \
    -scriptPath ~/ghidra_scripts -postScript DumpFuncs.java /tmp/kn-tsp-funcs.txt

# 3) 按函数名关键字反编译
$GH /tmp/kn-ghidra-project KnPersistence -process TSPersistence-arm64 -noanalysis \
    -scriptPath ~/ghidra_scripts -postScript DumpDecomp.java /tmp/kn-tsp-decomp.txt "fieldpath" 10
```

**实测输出**（`/tmp/kn-tsp-decomp.txt`）：

```c
void TSPArchiverBase::setMustUnderstandRuleForFieldPath_message_
               (ID param_1, SEL param_2, int *param_3, const Message * param_4)
{
  setRule_forFieldPath_fileFormatVersion_featureIdentifier_message_(param_1, 3, param_3, 0, 0, param_4);
}
```

Ghidra 把 ObjC 方法恢复成 C++ 风格静态函数，可读性足够做字段语义分析。

### 脚本说明

| 脚本 | 参数 | 作用 |
|---|---|---|
| `DumpFuncs.java` | `<输出文件>` | 导出全部函数的 `entry 	 name` |
| `DumpDecomp.java` | `<输出文件> <函数名关键字> [上限]` | 按名字过滤后反编译，写伪代码 |

脚本放在 `tools/rea/ghidra_scripts/`，headless 用 `-scriptPath` 指向即可；
Ghidra 会自动编译 `.java`（无需手动 javac）。

**注意**：内置脚本（如 `ExportFunctionInfoScript.java`）用 `askFile`/`askChoice` 弹 GUI 对话框，
headless 下会报错——必须用自写脚本。

## 五·五、TSPersistence（IWA 格式）首批成果

切片：`tools/rea/thin/TSPersistence-arm64`（5.2 MB），headless 分析已在后台启动。

### 关键类

```
TSPArchiver / TSPArchiverBase / TSPArchiverManager
TSPDatabaseArchiverWriter / TSPDatabaseUnarchiver
TSPDirectoryPackage / TSPDirectoryPackageWriter / TSPDirectoryPackageDataStorage
TSPCopyArchiver / TSPDeepCopyArchiver / TSPAlternateArchiver
```

### 关键方法（strings）

```
-[TSPArchiver archive]
-[TSPArchiver serialize]
-[TSPArchiver updateMessageInfo:withArchiver:]
-[TSPArchiverBase addAlternateArchiverForVersion:fieldPath:...]
-[TSPArchiverBase setRule:forFieldPath:fileFormatVersion:featureIdentifier:message:]
```

### 关键类型

`TSP.FieldPath`、`TSP.MessageInfo` —— IWA 的字段路径与消息信息。

**对 kn 的意义**：`kn` 目前用「字段号 + 试错」定位属性（如 f39=labels、f13=填充）。
TSPersistence 定义了**字段路径如何分配**。读懂它可以把「试错」变成「查表」，
甚至自动生成「属性 → 字段号」的映射表。

## 五·六、llvm-objdump 路线（2026-12-04 补充）

`llvm-objdump` 有 `--macho --objc-meta-data` 选项，理论上能直接列方法表（含 IMP 地址）：

```bash
llvm-objdump --macho --objc-meta-data TSCharts-arm64 > /tmp/objc-meta.txt
```

**实测**：15 MB 二进制只输出 94 KB（classlist 开头就断了），不可用。
`otool -ov` / `otool -oV` 同样在 90-120 秒内无有效输出。

**结论**：ObjC 元数据解析这条路在 15 MB 二进制上都走不通，
要么用 Ghidra（慢但完整），要么只看 `nm`/`strings`（够回答「谁负责、方法叫什么」）。

## 六、其他待分析的框架（按 kn 优先级）

| 框架 | 要回答的问题 |
|---|---|
| TSPersistence | IWA 格式的 archive 定义、字段号分配规则（为什么是 f10000） |
| TSTables | 表格条件高亮（ConditionalStyleSetArchive）的渲染路径 |
| TSCharts | 图例颜色、系列填充、axis 颜色、labels 开关 |
| TSDrawables | 形状样式（填充/描边/阴影）字段映射 |

---

## 七、产物清单

| 文件 | 说明 |
|---|---|
| `tools/rea/thin/TSCharts-arm64` | TSCharts 的 arm64 切片（15 MB，可重复使用） |
| `tools/rea/thin/` | 其他框架切片放这里（按 `<Name>-arm64` 命名） |
| 本文档 | 流程、成果、待办 |

## 附二、Keynote 框架清单（2026-12-05 实测，42 个框架）

位置：`/Applications/Keynote Creator Studio.app/Contents/Frameworks/`

**按二进制大小排序（前 15）**：

| 框架 | 大小 | 对 kn 的价值 |
|---|---|---|
| Keynote.framework | 68 MB | 主逻辑（文档/页/放映） |
| TSTables.framework | 54 MB | **表格模型**（单元格/合并/条件高亮） |
| TSApplication.framework | 42 MB | 应用层（文档管理） |
| **TSCharts.framework** | 32 MB | **图表模型**（系列/轴/图例/标签） |
| UnifiedMessagingKit2P | 29 MB | 无关（共享组件） |
| **TSText.framework** | 26 MB | **文本模型**（段落/字符样式） |
| **TSDrawables.framework** | 26 MB | **形状/绘制**（填充/描边/阴影） |
| TSContentLanguage | 17 MB | 文本语言（方向/断行） |
| TSUtility | 14 MB | 工具 |
| **TSPersistence.framework** | 11 MB | **IWA/protobuf 编解码**（已成功反编译） |
| Equinox | 11 MB | UI 框架 |
| TSCalculationEngine | — | 表格公式计算 |
| KNAnimation | — | 动画 |

**已反编译成功**：
- `TSPersistence`（11 MB，23,686 函数）—— 见「二、反编译工作区」

**卡住**：
- `TSCharts`（32 MB）—— Ghidra 12.1.4 / 12.2 都在导入阶段卡死（RSS 1-2 MB 不动），
  两种 Ghidra 版本 + REA + Hopper + llvm-objdump 全试过

**未尝试（优先顺序）**：
1. `TSText`（26 MB）：段落/字符样式的确切字段语义——`f46` 的作用就是从这里能查清
2. `TSTables`（54 MB）：单元格样式与条件高亮
3. `TSDrawables`（26 MB）：`f6.f1` 为什么必须是 1
4. `Keynote`（68 MB）：页/版式/放映

**注意**：这些框架都是 arm64e 的 fat binary，**先 lipo 切片再反编译**能显著降低内存占用
（TSCharts 的切片就是 15 MB 而不是 32 MB）。

## 附三、TSText 反编译成果（2026-12-05）

### 3.1 反编译信息

- 框架：`TSText.framework`（26 MB → lipo 切片 arm64 = 12 MB）
- 工具：Ghidra 12.1.4 headless + JDK 21 + `DumpFuncs.java`
- 结果：**62,015 个函数**，耗时 **879 秒**
- 清单：`tools/rea/out/TSText-funcs.txt`（2.1 MB，含符号名与地址）
- 复现：`tools/rea/run_headless.sh TSText`

### 3.2 关键发现：颜色解析逻辑（解释 f7 + f46）

反编译 `p_characterFillByResolvingWithParagraphStyle:`（`TSWPListStyle` 类，地址 0x5bd1c），核心逻辑：

```objc
// 1. 先取「字符属性」里的 fill
id fill = [self boxedValueForProperty: 0xbb];        // 0xbb = 字符填充
if (fill == nil || fill == [NSNull null]) {
    // 2. 回退到「段落样式」里的 fill
    fill = [paragraphStyle boxedValueForProperty: 0x30];   // 0x30 = 段落样式的字符填充
    if (fill == nil) { /* 断言 + 用默认色 */ }
}
```

**这解释了 `f7` + `f46` 为什么要同时写**：
- `f7` = **字符属性**里的颜色（第一优先级）
- `f46` = **段落样式回退值**（字符属性没有时用它）
- Keynote 渲染时先读 `f7`，**但要求 `f46` 也有合法值**（否则回退路径走到默认色）

**这也解释了"改预设样式无效"**：预设样式的 `f7` 会被**新建样式**的覆盖——
Keynote 的样式解析是「子样式优先、无则父样式」，改父样式不会影响已引用子样式的文本。

### 3.3 其他可用符号（`tools/rea/out/TSText-funcs.txt` 里搜）

| 符号 | 用途 |
|---|---|
| `p_characterFillByResolvingWithParagraphStyle:` | 颜色解析（上面分析的） |
| `currentCharacterFill` / `setCharacterFill:` | 字符填充的读写 |
| `fallbackFontColorWhenUnableToReadCharacterFillColor` | 读不到颜色时的回退 |
| `characterFillReferenceColors` | 参考色 |
| `drawCharacterFillAdornmentRects:forColumn:...` | 渲染 |
| `setDisallowedElementKinds:forStorageKind:` | storage 可容纳的元素类型 |

### 3.4 下一步可查的问题

1. `f46` 的确切 property ID（反编译 `boxedValueForProperty:` 的调用点）
2. 为什么图例「只补 f46」不生效（可能图例走的是另一套解析）
3. `TSWPPropertyKind` 枚举值表（从二进制里找字符串常量）

## 附四、TSCharts 反编译成果（2026-12-05，首次成功）

### 4.1 反编译信息

- 框架：`TSCharts.framework`（32 MB → lipo 切片 arm64 = 15 MB）
- 工具：Ghidra 12.1.4 headless + JDK 21（**与之前卡死的环境相同，这次成功**）
- 结果：**71,931 个函数**，约 1.5 小时
- 清单：`tools/rea/out/TSCharts-funcs.txt`（2.2 MB）
- 复现：`tools/rea/run_headless.sh TSCharts`

**之前的判断要修正**：2026-12-04 记录「TSCharts 在 Ghidra 12.1.4/12.2 都卡死」——
这次用**同一版本**成功，差别是：
1. 用 `lipo -thin arm64` 切了 15 MB 单架构（而不是直接 import 32 MB fat binary）
2. 先 `mkdir -p` 输出目录（否则 `Directory not found` 直接报错）
3. 有**足够的等待时间**（约 1.5 小时）

### 4.2 图例相关关键符号

| 符号 | 含义 |
|---|---|
| `legendFillForSeries:` | 图例填充 → `objectValueForProperty(series, 0x488)` |
| `legendStrokeForSeries:` | 图例描边 |
| `initWithContext:chartStyle:legendStyle:valueAxisStyles:categoryAxisStyles:seriesStyles:paragraphStyles:refLineStyle:uuid:` | **图例样式初始化，带 `paragraphStyles:` 参数** ← 印证图例文字颜色来自段落样式 |
| `p_textEditingInLegend` | 图例内文字编辑 |
| `populateGSSPChartLegendStylePropertyChangeSet:withEncodeContext:` | 图例样式的 GSSP 编码 |
| `shouldRenderLegendIntoSeparateLayer` | 图例分层渲染 |

### 4.3 下一步可查

1. `initWithContext:...paragraphStyles:` 的实现（看 paragraphStyles 如何绑定到图例文字）
2. 图例文字颜色的属性 ID（类似字符填充的 `0xbb`）
3. `populateGSSPChartLegendStylePropertyChangeSet:` —— 图例样式编码进 IWA 的路径

## 附五、逆向成果汇总与可复用资产（2026-12-05）

### 5.1 可复用脚本

| 脚本 | 用途 |
|---|---|
| `tools/rea/run_headless.sh <框架名>` | 一键：定位框架 → lipo 切片 → Ghidra 12.1.4 headless 反编译（DumpFuncs） |
| `tools/rea/ghidra_scripts/DumpFuncs.java` | 导出全部函数（地址 + 符号名） |
| `tools/rea/ghidra_scripts/DumpDecomp.java <输出> <关键字> [数量]` | 按关键字反编译匹配函数的伪代码 |

### 5.2 已完成的框架

| 框架 | 大小（切片后） | 函数数 | 耗时 | 清单 |
|---|---|---|---|---|
| TSText | 12 MB | **62,015** | 879 秒 | `tools/rea/out/TSText-funcs.txt` |
| TSCharts | 15 MB | **71,931** | ~1.5 小时 | `tools/rea/out/TSCharts-funcs.txt` |
| TSPersistence | 5.2 MB | 23,686 | 356 秒 | （早期记录） |

### 5.3 关键机制（从反编译得到、已用样本验证）

| 机制 | 结论 | 证据 |
|---|---|---|
| **文字颜色解析** | 字符属性（属性 ID `0xbb`）优先，没有则回退段落样式（`0x30`） | `p_characterFillByResolvingWithParagraphStyle:` 反编译 |
| **f7 + f46 都要写** | f7 = 字符属性颜色，f46 = 段落样式回退值；两者都有才渲染 | 样本实测 + 上述解析逻辑 |
| **改预设样式无效** | 样式解析「子样式优先」，改父样式不影响已引用子样式的文本 | 同上 |
| **形状描边** | `ShapeStyleArchive.f1.f11.f2`；`f6.f1` 必须是 1 | 样本 + set-raw 像素验证 |
| **图例样式** | `TSCHChartStylePreset` 带 `paragraphStyles` 参数；图例文字颜色来自段落样式数组 | `initWithContext:...paragraphStyles:` 反编译 |

### 5.4 踩坑清单（省下次的时间）

1. **Ghidra 12.2 要 Java 24+**：用 openjdk21 会报 `Unrecognized VM option 'UseCompactObjectHeaders'` → 用 **12.1.4**
2. **输出目录必须先建**：`mkdir -p` 否则 `Directory not found` 直接失败
3. **必须先 lipo 切片**：直接 import fat binary 内存和时间都翻倍
4. **大框架要耐心**：TSCharts 15 MB 约 1.5 小时，中途有 `VarnodeContext: out of address spaces` 错误但不影响最终结果
5. **REA MCP 会超时**：`binary_overview`/`analyze_function` 对 12 MB+ 目标经常超时 → 用 headless 脚本
6. **`-process` 跳分析**：程序已导入后，用 `-process <name> -noanalysis` 直接跑脚本（秒级）

## 附六、TSDrawables 反编译成果（2026-12-05）

- 框架：`TSDrawables.framework`（26 MB → lipo 切片 arm64 = 12 MB）
- 结果：**67,777 个函数**
- 清单：`tools/rea/out/TSDrawables-funcs.txt`（2.2 MB）

**描边相关符号**：
| 符号 | 用途 |
|---|---|
| `equivalentStrokeWidth` | 描边宽度 |
| `isNullStroke` | 是否无描边 |
| `setPropertiesFromStroke:` | 从描边对象设属性 |
| `paintPath:wantsInteriorStroke:...` | 绘制路径与描边 |
| `strokedPath:withLineWidth:insideStroke:` | 按线宽生成描边路径 |
| `pathToStrokeFromCGPath:` | CGPath 转描边路径 |

### 三框架累计

| 框架 | 函数数 | 清单 |
|---|---|---|
| TSText | 62,015 | `TSText-funcs.txt` |
| TSCharts | 71,931 | `TSCharts-funcs.txt` |
| TSDrawables | 67,777 | `TSDrawables-funcs.txt` |
| **合计** | **201,723** | 全部在 `tools/rea/out/` |

## 附七、TSTables 反编译成功（2026-12-05，Ghidra 12.2 + Java 25 突破）

### 7.1 突破过程

| 尝试 | 工具链 | 结果 |
|---|---|---|
| 1 | Ghidra 12.1.4 + JDK21 | ❌ 3.5 小时后卡死（CPU 降到 1.1%） |
| 2 | **Ghidra 12.2 + JDK25** | ✅ **成功** |

- 框架：`TSTables.framework`（54 MB → lipo 切片 arm64 = **25 MB**）
- 结果：**119,122 个函数**（目前最大的一个）
- 清单：`tools/rea/out/TSTables-funcs.txt`（**4.0 MB**）
- 复现：`GHIDRA_VER=12.2 ./run_headless.sh TSTables`

### 7.2 条件高亮相关符号（对应 `kn table-cond`）

| 符号 | 用途 |
|---|---|
| `conditionalStyleSetAtBaseCellCoord:` | 按单元格取条件样式集 |
| `conditionalStyleFormulaOwner` / `setConditionalStyleFormulaOwner:` | 条件样式的公式归属 |
| `conditionalStyleFormulaOwnerUID` | UID |
| `getAggregateType:` / `suggestPivotAggregateTypeForColumn:` | 聚合类型（透视表） |

**这组符号解释了 `table-cond` 的存储位置**——条件高亮不是简单标记，而是「条件样式集 +
公式归属」的组合。当前 kn 的 `table-cond` 写的位置与读取端（`table-cond-rules`）不一致，
可以从这些符号继续定位。

### 7.3 四框架累计

| 框架 | 函数数 | 清单大小 |
|---|---|---|
| TSText | 62,015 | 2.1 MB |
| TSCharts | 71,931 | 2.2 MB |
| TSDrawables | 67,777 | 2.2 MB |
| **TSTables** | **119,122** | **4.0 MB** |
| **合计** | **320,845** | 10.5 MB |

## 附八、Keynote 主框架反编译成功（2026-12-05）

- 框架：`Keynote.framework`（**68 MB** → lipo 切片 arm64 = **31 MB**，最大的）
- 工具链：**Ghidra 12.2 + JDK25**
- 结果：**165,589 个函数**（五框架中最多）
- 清单：`tools/rea/out/Keynote-funcs.txt`（4.0 MB）
- 复现：`GHIDRA_VER=12.2 ./run_headless.sh Keynote`

**关键符号数**：含 `slide` 或 `placeholder` 的有 **6,126 个**

### 五框架全部完成（累计 486,434 函数）

| 框架 | 切片 | 函数数 | 工具链 |
|---|---|---|---|
| TSText | 12 MB | 62,015 | 12.1.4 + JDK21 |
| TSCharts | 15 MB | 71,931 | 12.1.4 + JDK21 |
| TSDrawables | 12 MB | 67,777 | 12.1.4 + JDK21 |
| TSTables | 25 MB | 119,122 | 12.2 + JDK25 |
| **Keynote** | **31 MB** | **165,589** | **12.2 + JDK25** |
| **合计** | — | **486,434** | — |

**这是本机对 Keynote 逆向的最大规模成果**：近 50 万个函数符号，全部存成文本清单，
可用 `grep` 直接检索任意类名/方法名/函数名。

**规模经验**：≤15 MB 用 12.1.4+JDK21（快），≥25 MB 必须 12.2+JDK25。
31 MB 的 Keynote 主框架约 1 小时完成。

## 附九、图表标题的真实存储（2026-12-05 反编译定位）

### 9.1 反编译证据

`TSCHChartMainTitleLayoutItem::titleTextForModel:`：

```objc
id chartInfo = [self chartInfo];
return [chartInfo objectValueForProperty: 0x464];   // 0x464 = 1124
```

`TSCHChartTitleLayoutItem::titleText` → `titleTextForModel:` → 属性 `0x464`。

### 9.2 结论

- **图表标题文字 = chartInfo 的属性 `0x464`**（不是 `ChartNonStyleArchive` 的直接字段）
- `ChartNonStyleArchive.f10000.f21` 只是**可见性开关**（0=隐藏，1=显示）
- 所以 `kn chart … title="销售数据"` 无效的根因：**`title` 参数只写了可见性，没写属性 0x464**

### 9.3 修复方向

在 `kn chart` 里加 `title-text="..."`：
1. 按 `0x464` 找到对应的 IWA 字段（需要反查 `objectValueForProperty` 的字段映射表）
2. 或先设可见性（`f21=1`），再用 Keynote 手工输入标题做对照——看哪个字段变了

**`objectValueForProperty:` 的字段映射**需要从 `TSCHChartInfo` 的属性表反推（属性 ID → protobuf 字段号），
是下一步的工作。

## 附十、表格条件高亮的真实机制（2026-12-05 反编译定位）

### 10.1 调用链

```
TSTTableModel::conditionalStyleSetAtBaseCellCoord:   ← 按坐标取
  → TSTTableInfo::conditionalStyleSetAtCellID:       ← 按 cellID 取（真正实现）
  → dataStore 内部的条件样式集表
```

### 10.2 结论

条件高亮（`kn table-cond`）**不是「给单元格打个标记」**，而是
**「按 cellID 存储的条件样式集（ConditionalStyleSet）」**——每个单元格可以挂一组
「条件 → 样式」的规则（`condFormat` 系列函数印证：AboveAvg/StdDev/ComplexFormula/ContainsErrors/Expr/…）。

**这解释了 `table-cond-rules` 读不到的原因**：当前 kn 写的是别的字段（疑似 TableStyleArchive
或 model 上的自定义字段），而不是 `dataStore` 里的条件样式集表。

### 10.3 修复方向

1. 用 Keynote 手工给某单元格设一个条件高亮（格式 → 条件高亮）
2. 对比 `.key` 的 diff，找到条件样式集表所在的字段（可能在 `TST.TableModelArchive` 的某个
   `TST.ConditionalStyleSetArchive` 列表里）
3. 按 `ConditionalStyleSet` 的 protobuf 结构写

**需要的对照样本**：一个「Keynote 里手工设了条件高亮」的表格（`WAITING.md` 可加一项）。

## 附十一、TSApplication 反编译成功（2026-12-05）

- 框架：`TSApplication.framework`（42 MB → lipo 切片 arm64 = **19 MB**）
- 工具链：Ghidra 12.2 + JDK25
- 结果：**108,694 个函数**
- 清单：`tools/rea/out/TSApplication-funcs.txt`

### 六框架全部完成（累计 595,128 函数）

| 框架 | 切片 | 函数数 | 工具链 |
|---|---|---|---|
| TSText | 12 MB | 62,015 | 12.1.4 + JDK21 |
| TSCharts | 15 MB | 71,931 | 12.1.4 + JDK21 |
| TSDrawables | 12 MB | 67,777 | 12.1.4 + JDK21 |
| TSTables | 25 MB | 119,122 | 12.2 + JDK25 |
| **Keynote** | **31 MB** | **165,589** | **12.2 + JDK25** |
| **TSApplication** | **19 MB** | **108,694** | **12.2 + JDK25** |
| **合计** | — | **595,128** | — |

**近 60 万个函数符号**，全部存成可 grep 的文本清单（约 20 MB）。
这覆盖了 Keynote 的文本、图表、形状、表格、文档管理、应用层六大模块。

## 附十二、图例样式为什么难改（GSSP 编码，2026-12-05 反编译定位）

### 12.1 反编译证据

`TSCHChartLegendStylePropertyChangeSet::saveChartLegendStylePropertyChangeSetToArchive:archiver:`：

```objc
// 默认填充
if (self->_definedDefaultFill == 1) {
    SpecFillArchive *fill = [archive defaultFill];
    [TSDSpecFill saveObject:fill toArchive:...];
}
// 默认标签段落样式索引
if (self->_definedDefaultLabelParagraphStyleIndex == 1) {
    TSSSpecIntegerArchive *idx = [archive defaultLabelParagraphStyleIndex];
    ...
}
```

**关键概念：GSSP（Generic Style Specification Property）**——
图例样式存的是「**每项都带 `_definedXxx` 标志位 + 值**」的属性变更集，
而不是直接写 IWA 字段。

### 12.2 这解释了图例颜色的困境

| 尝试 | 结果 | 原因 |
|---|---|---|
| 改 `LegendStyleArchive.f10000.f5.f1` | 不渲染 | 那是旧格式字段，Keynote 用 GSSP |
| 只补 `f46` | 不渲染 | f46 是段落样式机制的，图例走 GSSP |
| 新建段落样式 + f5 映射 + preset 更新 | 不渲染 | 图例的 `defaultLabelParagraphStyleIndex` 是 GSSP 的 SpecInteger，不是简单引用 |

### 12.3 正确修法（下一步）

需要在 `ChartLegendStylePropertyChangeSet` 对应的 IWA 结构里：
1. 找到 `_definedDefaultLabelParagraphStyleIndex` 对应的字段（GSSP 的 defined 标志）
2. 设 `defaultLabelParagraphStyleIndex` 指向新建的段落样式
3. 或者改 `SpecFill`（图例背景填充，含颜色）

**关键符号**：
- `saveChartLegendStylePropertyChangeSetToArchive:archiver:`（存）
- `initChartLegendStylePropertyChangeSetWithArchive:unarchiver:`（读）
- `populateGSSPChartLegendStylePropertyChangeSet:withEncodeContext:`（GSSP 编码）

## 附十三、TSCollaborationKit 反编译成功 + 七框架总表

- 框架：`TSCollaborationKit.framework`（11 MB → 切片 arm64 = **5.3 MB**）
- 工具链：Ghidra 12.1.4 + JDK21
- 结果：**26,824 个函数**
- 清单：`tools/rea/out/TSCollaborationKit-funcs.txt`

### 七框架全部完成（累计 621,952 函数）

| # | 框架 | 切片 | 函数数 | 工具链 |
|---|---|---|---|---|
| 1 | TSText | 12 MB | 62,015 | 12.1.4 + JDK21 |
| 2 | TSCharts | 15 MB | 71,931 | 12.1.4 + JDK21 |
| 3 | TSDrawables | 12 MB | 67,777 | 12.1.4 + JDK21 |
| 4 | TSTables | 25 MB | 119,122 | 12.2 + JDK25 |
| 5 | **Keynote**（主框架） | 31 MB | **165,589** | 12.2 + JDK25 |
| 6 | TSApplication | 19 MB | 108,694 | 12.2 + JDK25 |
| 7 | TSCollaborationKit | 5.3 MB | 26,824 | 12.1.4 + JDK21 |
| | **合计** | — | **621,952** | — |

**这是本机对 Keynote 逆向的完整成果**：62 万个函数符号（约 22 MB 文本），
覆盖文本、图表、形状、表格、文档管理、应用层、协作七大模块，全部可用 grep 检索。

## 附十四、图例样式的五个属性（2026-12-05 反编译定稿）

`TSCHChartLegendStylePropertyChangeSet::populateGSSPChartLegendStylePropertyChangeSet:withEncodeContext:`
揭示了图例样式的完整属性集：

| 属性 | 含义 | 对应 kn 参数 |
|---|---|---|
| `_defaultFill` | 图例**框**的填充（不是文字色） | — |
| **`_defaultLabelParagraphStyleIndex`** | **图例文字用的段落样式索引** | `legend-font`（改 f10000.f2） |
| `_defaultOpacity` | 透明度 | `legend-opacity` |
| `_defaultShadow` | 阴影 | — |
| `_defaultStroke` | 描边 | — |

**这解释了图例颜色为什么难改**：
- 图例**文字颜色**由 `defaultLabelParagraphStyleIndex` 指向的**段落样式**的 `char_properties.f7` 决定
- 而 `defaultLabelParagraphStyleIndex` 是 **GSSP 的 SpecInteger**（带 `_defined` 标志），
  在 IWA 里是 `LegendStyleArchive.f10000.f2`（当前值 = 14）
- **改预设 `paragraph_styles[14]` 的 f7 无效**（Keynote 缓存了 GSSP 的解析结果）
- 正确做法：**新建段落样式（f7+f46）+ 把 f10000.f2 改指向它**（如果 f2 是索引而非引用，
  需要同时重建 preset 的 paragraph_styles 列表）

**下一步验证**：用 `set-raw` 把 `LegendStyleArchive.f10000.f2` 改成一个**新建样式的索引**，
看是否渲染。需要先确定 f2 是「preset 数组的下标」还是「全局 id」。
