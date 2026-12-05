# kn 文档索引

> 更新：2026-12-05
> 共 37 份文档（含本索引），按用途分七类
> 用法：先看「我要做什么」找到对应类，再读该类的文档

---

## 一、我要开始用 kn（新手入口）

| 文档 | 一句话 | 什么时候读 |
|---|---|---|
| `kn-guide.zh-CN.md` | 完整使用与操作指南（159 条命令） | **第一次用 kn 必读** |
| `kn-guide.en.md` | 同上英文版 | 对外分享时 |
| `kn-ref-formats.zh-CN.md` | ref 与 ident 格式速查表（5 种格式） | **用 kn 时常翻**（最容易踩的坑） |
| `read-capabilities.zh-CN.md` | 读取能力清单（哪些能读） | 想读某个属性先查这里 |
| `write-capabilities.zh-CN.md` | 写入能力清单（哪些能写） | 想改某个属性先查这里 |
| `command-matrix.zh-CN.md` | 命令能力矩阵（命令 × 对象 × 读写） | 找「有没有这个命令」 |
| `示例速查.zh-CN.md` | 常见任务的一行命令示例（读/改/表格/图表/图片/搜索/批量） | **想快速抄一条命令时** |

## 二、我要验证某个命令（验证相关）

| 文档 | 一句话 | 什么时候读 |
|---|---|---|
| `verification-status.zh-CN.md` | **每条命令的实机验证状态**（✅/❌/受限 + 证据） | **交付前必查**（知道自己能用什么） |
| `verification-protocol.zh-CN.md` | 渲染验证规程（怎么判定「生效」） | 要验证新功能时 |
| `kn-coverage.zh-CN.md` | 覆盖率审计（哪些对象类型覆盖了） | 想找缺口 |

## 三、我要改 `.key` 的内部结构（字段相关）

| 文档 | 一句话 | 什么时候读 |
|---|---|---|
| `kn-field-map.zh-CN.md` | **字段映射表**（对象 → 字段号 → 语义） | **改底层字段必读** |
| [kn-parameter-formats](kn-parameter-formats.zh-CN.md) | 参数格式速查（四种格式 + ref 对照 + 常见错误修正） |
| `registry-coverage.zh-CN.md` | IWA 类型注册表覆盖（1074 类型） | 查某类型是否已登记 |
| `AppleKeynoteFormatReport.md` | `.key` 文件格式分析报告（zip + IWA + snappy） | 想理解文件格式 |
| `AppleKeynoteFormatReport.en.md` | 同上英文版 | 对外分享时 |

## 四、我要逆向 Keynote（REA / Ghidra 相关）

| 文档 | 一句话 | 什么时候读 |
|---|---|---|
| `rea-summary-20261205.zh-CN.md` | **逆向成果总结**（10 框架 / 632,700 函数） | 想了解已逆向到什么程度 |
| `rea-function-index.zh-CN.md` | **函数索引**（按主题 → 函数名+地址+kn 落地） | 查某个机制时先翻这张表 |
| `rea-howto.zh-CN.md` | **实战指南**（5 步骤 + 4 坑 + 3 案例 + 速查表） | **想自己查某个机制时必读** |
| `rea-keynote-modules.zh-CN.md` | 模块反编译工作区（Ghidra 项目位置、脚本用法） | 要跑反编译时 |
| `keynote-architecture.zh-CN.md` | Keynote 架构与逆向成果索引 | 想理解整体架构 |
| `text-style-path.zh-CN.md` | 文字样式路径（逆向结果，含 f7+f46 机制） | 改文字样式时 |
| `chart-style-index.zh-CN.md` | 图表样式池索引对照（半成品） | 图表样式相关 |

## 五、我要看历史与总结（阶段记录）

| 文档 | 一句话 |
|---|---|
| `交接文档-20261205.md` | **新 session 接手材料**（状态/成果/两个大坑/未完成项/硬性约束） |
| `夜班简报-20261205.zh-CN.md` | **最新**：2026-12-05 夜班一页总结 |
| `final-summary-20261204.zh-CN.md` | 147 轮持续工作总结（2026-12-04） |
| `stage-summary-20261204.zh-CN.md` | 阶段总结（第四轮）：图表参数突破 |
| `stage-summary-20261203b.zh-CN.md` | 阶段总结（第二轮）：能力验证与缺口补齐 |
| `stage-summary-20261203.zh-CN.md` | 阶段总结：Keynote 逆向与表格能力补齐 |
| `kn-4.0-report.zh-CN.md` | kn 4.0 交付报告 |
| `kn-4.0-acceptance.zh-CN.md` | kn 4.0 验收记录 |
| `kn-4.0-backlog.zh-CN.md` | kn 4.0 改造 backlog |
| `objective-status.zh-CN.md` | 完成度对照（objective 逐项） |

## 六、我要配合某件事（操作类）

| 文档 | 一句话 | 什么时候读 |
|---|---|---|
| `HOWTO-用户操作指导.zh-CN.md` | 需要**你**操作的事（详细步骤） | **用户必看**（当前是「验收三修复」） |
| `samples-request.zh-CN.md` | 对照样本请求清单（缺哪些样本） | 想帮我推进时 |
| `samples-contribution.zh-CN.md` | 两份样本带来的成果（已回馈） | 想了解样本价值 |
| `keynote-user-guide-toc.zh-CN.md` | Keynote 使用手册目录（参考） | 查 Keynote 原生功能 |

## 七、按「我要做什么」快速跳转

| 我想… | 读这些 |
|---|---|
| **第一次用 kn** | `kn-guide` + `kn-ref-formats` |
| **改某个属性** | `write-capabilities` → `kn-field-map` → `verification-status` |
| **读某个属性** | `read-capabilities` → `command-matrix` |
| **查某命令能不能用** | `verification-status` |
| **自己查某个机制** | `rea-howto`（照着 5 步做） |
| **了解逆向到什么程度** | `rea-summary-20261205` |
| **知道还缺什么** | `samples-request` + `verification-status` 的 ❌ 项 |
| **看最新进展** | `夜班简报`（每月一份） |

---

## 附：文档维护规则

1. **每次修复/新增能力** → 更新 `verification-status.zh-CN.md`（✅/❌ + 证据）
2. **每次逆向出新机制** → 更新 `kn-field-map.zh-CN.md` + `rea-summary`（或 log.md）
3. **每次写新文档** → 在本索引里加一行
4. **每 20 轮** → 更新 `HANDOVER.md` + 简报
5. **文档默认只出 Markdown**（不生成 PDF，除非用户当次要求）
