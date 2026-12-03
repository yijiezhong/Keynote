# 120 轮持续工作总结

> 日期：2026-12-04
> 版本：3.3.0
> 轮次：120（用户睡觉期间自动运行）

## 一、总览

| 指标 | 开始 | 结束 | 变化 |
|---|---|---|---|
| 命令数 | 139 | **146** | +7 |
| 测试块 | 56 | **67** | +11 |
| 图表参数可用 | 2/9（22%） | **13/16（81%）** | +11 |
| 文档 | 20 份 | **23 份** | +3 |
| 核心逆向文档 | 0 行 | **465 行** | 新增 |
| 命令矩阵 | 0 行 | **270 行** | 新增 |

## 二、图表参数修复（最大成果）

### 从 2/9 到 13/16

| 参数 | 状态 | 实现 |
|---|---|---|
| `type` / `series-direction` | ✅ 原有 | ChartArchive |
| `legend-x/y/width/height` | ✅ 原有 | ChartArchive |
| **`title=on/off`** | ✅ 修复 | `ChartNonStyleArchive.f10000.f21` |
| **`label-color`** | ✅ 新增 | `ChartSeriesStyleArchive.f10000.f19` |
| **`legend-font=N`** | ✅ 新增 | `LegendStyleArchive.f10000.f2` |
| **`legend-size`** | ✅ 新增 | `ChartStylePreset.f2 → paragraph_styles[N]` |
| **`legend-color`** | ✅ 新增 | 同上 |
| **`chart-axis --color`** | ✅ 修复 | `.f1` 内部 f3/f4/f5（29 字节结构） |
| **`chart-axis --width`** | ✅ 验证 | `.f5` |
| **`chart-axis --opacity`** | ✅ 验证 | `.f2` |
| **`chart-data`** | ✅ 验证 | `行:列=值`（0 基） |
| `labels` | ❌ | 排除 12 处，需对照样本 |
| `legend=on/off` | ❌ | 需对照样本 |
| `style-color` | ❌ | 需正确索引 |
| `chart-style --fill` | ❌ | 需对照样本 |

### 关键方法

1. **nm 找 ObjC 属性**（`GSSP*PropertyMap.m*`）→ 对应 proto 字段
2. **二分法**（改一半字段 → 导出 md5 差异）
3. **strings 找字符串**（如形状类型、函数名）

## 三、新增命令（7 个）

| 命令 | 作用 |
|---|---|
| `kn shapes` | 列出所有形状（含位置/尺寸，`--page` 过滤） |
| `kn slides` | 列出所有幻灯片（`--page` 单页详情） |
| `kn del-image` | 删除页上的图片 |
| `kn del-chart` | 删除页上的图表 |
| `kn del-table` | 删除页上的表格（自动从 model 找 info） |
| `kn replace-text` | 全局文字替换（`--regex` 支持正则） |
| `kn dup-image` / `dup-chart` | 复制图片/图表（`dup-shape` 别名） |

## 四、逆向分析成果

### `docs/keynote-architecture.zh-CN.md`（465 行）

1. 应用结构（686 MB，42 framework）
2. framework 对照表（TSCharts 15MB / TSTables 26MB / TSText 12.7MB / TSDrawables 12.5MB）
3. 字段语义（charts / tables / text / shapes）
4. 公式节点类型（24 种 TSCE*FormulaNode）
5. **TSText 职责**（文字处理在 TSText，不是 TSWP）
6. 形状机制（pathsource，不是枚举）
7. GSSP 属性系统（mBarFill / mDefaultShowLegend 等）
8. 主二进制（290KB，stripped）

### 工具

- **Ghidra 12.2 装好**（brew + openjdk@25）——绕开 MCP 超时
- REA 超时调到最大（24.8 天）——但 MCP 客户端仍是瓶颈
- `nm` + `strings` 最实用（秒级）

## 五、工程改善

| 改进 | 说明 |
|---|---|
| 测试临时目录清理 | 修了 250GB 磁盘满问题 |
| 错误处理统一 | 读/写两方向都带路径 |
| `.tmp` 失败清理 | `rename` 失败删除临时文件 |
| `--json` 全覆盖 | 11 个主要读命令 |
| `find_object` 类型判断 | 加「字段数 > 0」检查 |

## 六、文档体系（23 份）

| 类型 | 数量 |
|---|---|
| 逆向分析 | 1（465 行） |
| 命令参考 | 2（command-matrix 270 行、write-capabilities 149 行） |
| 使用指南 | 2 |
| 阶段总结 | 5（含本份） |
| 格式报告 | 2 |
| 其他 | 11 |

## 七、待用户配合（WAITING.md）

1. **图表对照样本**（4 个）——修 labels / legend
2. **图表系列填充样本**——修 chart-style --fill
3. **表格公式重算样本**（可选）

## 八、经验教训

1. **ident 类型必须确认**：`comment-add` / `link` 的「bug」都是 ident 选错
2. **prost decode 不严格**：任意合法字节都能"解码"成空消息
3. **MCP 客户端超时无法绕过**：REA 调到 24.8 天也没用，只能绕开（命令行工具）
4. **nm + strings 足够**：Ghidra 深分析投入产出比低
5. **二分法有效**：label-color 就是这样找到的

## 九、下一步建议

1. **有对照样本时**：先修 labels / legend / chart-style --fill
2. **继续补命令**：`dup-table`（复制表格子图）
3. **继续逆向**：用 Ghidra 命令行（脚本调通后）看函数伪代码
