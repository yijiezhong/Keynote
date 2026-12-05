# 需要你配合的事项

> 最后更新：2026-12-08 05:45（**Keynote.app 缺失，渲染验证受阻**）
> 处理完的条目移到「已解决」

## 待处理

### 🔴 0. 恢复 Apple Keynote（**必需**，2026-12-08）

**现状**：`/Applications/Keynote.app` **已不存在**；`/Applications/` 里只有一个
`Keynote Creator Studio.app`（root 所有，2026-11-19 创建），它的 `CFBundleIdentifier`
**冒用 `com.apple.Keynote`**。`open -b com.apple.Keynote` 打开的是它，AppleScript 报 **-609（连接无效）**。

**影响**：**所有渲染类验证全部受阻**（`export-png` 失败）——包括挂起的 `fill-gradient … radial` 径向渐变、
以及后续任何 A 档像素级验证。

**需要你做**：从 App Store 或原安装源**恢复 Apple Keynote**（或确认 `Keynote Creator Studio` 是你有意装的，
那就需要把它改名/改 bundle id，否则两者会冲突）。

**kn 侧已加固**：`apple.rs` 的 26 处 AppleScript 从 `tell application "Keynote"` 改为**显式 bundle id**，
即使以后再有同名 app 也不会被抢解析（但真 Keynote 不在时仍无法导出）。


### 0. 有纯色填充的形状样本（可选，2026-12-06）

**现状**：`shape … shadow/reflection` 的渲染验证受阻——批量测试样本（图片验证 / 对照-动画 / 对照-求和公式 / 样例 / 长文字表格）的 `shape/1`
**都没有纯色填充**，`kn shape … fill=#E63946` 一律报「样式里没找到颜色块」。

**需要**：一份在 Keynote 里画了**纯色填充矩形**的 `.key`（如 `对照-形状阴影.key`）。

**影响**：只影响 shape 的 `fill` / `shadow` / `reflection` 渲染验证；其他命令不受影响。

### 1. 带阴影的形状样本（可选，2026-12-06）

**现状**：`对照-形状阴影.key` 的两个 shape 都**没有 shadow 结构**（`shadow: {}`）——只提供了「对照」（无阴影）版。

**需要**：在 Keynote 里给某个形状**加上阴影**（如灰色的 drop shadow）并保存的 `.key`——用于逆向 `shadow.color` 为何渲染仍黑。

**其余样本需求已满足。**

### 0. ~~真实影片/音频样本~~ ✅ 已收到（2026-12-05）

- 样本：`tests/samples/对照-媒体-播放.key`（57M，含 114 秒真实视频）
- 结构验证：`kn media … volume=0.5 loop=back-and-forth autoplay=on start-time=5 end-time=30`
  写入后读回一致、`check` 引用完整性 OK
- 渲染验证：60dpi 导出显示真实视频帧（2024-07-02 监控画面）
- **待人工观察**：放映时是否真的循环/静音（导出只能证明帧显示）

## 已解决（2026-12-05 核对）

| 事项 | 结果 |
|---|---|
| 图表标题文字（B 项） | ✅ 已实现并渲染验证：补 `SlideArchive.f7/f42` 渲染列表 |
| 图例颜色 | ✅ 618 红像素（GSSP + 独立样式 + `legend=on`） |
| 图表系列填充 | ✅ `chart-style --fill`（系列级颜色块） |
| 标签显示 | ✅ 系列级 `f39` 开关（`labels=on/off`） |
| 形状描边 | ✅ `ShapeStyleArchive.f1.f11.f2` + `f6.f1=1`（红 20pt 渲染成功） |
| 文字颜色/字号 | ✅ `char_properties.f7` + `f46` 双写（新建段落样式 + f5 映射） |
| 条件高亮 | ✅ `table-cond-rule` 读+加规则（`ConditionalStyleSetArchive`） |
| 求和公式 | ✅ 用户样本纠正误判（`fn168` 就是 SUM，结果 14 = 2+2+4+6） |
| 图表对照样本（4 组） | ✅ 样本已收到并完成分析（`对照-图表标题/动画/媒体/求和公式`） |
| 带描边的形状样本 | ✅ 已收到（`对照-形状描边.key`），描边已修好 |

## 已结论（不需要样本，不再投入）

| 项 | 结论 |
|---|---|
| 单元格文字颜色 | 两种路径都不可行（改原样式不渲染、复制+注册崩溃）；Keynote 机制限制 |
| ~~媒体透明度~~ | ✅ 2026-12-05 已修：`MediaStyleArchive.media_properties.opacity`（不是 MovieArchive 顶层），`kn media … opacity=0.5` 渲染验证通过 |
| `-609` 文本框改样式 | 诊断完整（修复点清楚）但 3 次实现均失败；绕法：颜色在 Keynote 里手工设 |
| `style-color` | 无效；等价能力走 `chart-style --fill` |
| 表格公式自动重算 | Keynote 打开静态文件不跑计算引擎；kn 自算结果 |

## 备注

- 历史条目（2026-12-04 及以前）见 `log-archive.md` 与 `HANDOVER.md`。
- 对照样本仍保留在 `tests/samples/对照-*.key`，作为回归测试的基准。
