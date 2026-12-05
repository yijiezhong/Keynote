# 需要你操作的事（2026-12-05 更新）

> 更新时间：2026-12-05 12:50
> 说明：所有样本已收到，**当前没有需要你操作的事**。

---

## 当前待办：无

媒体样本 `对照-媒体-播放.key` 已收到（57M，含 114 秒真实视频），
`kn media` 的写入/读回/导出显示均已验证；只剩「放映行为」需要你看一眼（可选）。

---

## 已全部完成（历史记录）

| 事项 | 状态 |
|---|---|
| 图表标题样本 | ✅ 已收到并破解——B 项完成，`title-text` 渲染验证通过 |
| 动画样本（`对照-动画.key`） | ✅ 已收到——4 条动画命令验证通过 |
| 媒体样本（`对照-媒体.key`，57M） | ✅ 已收到——`media-set` 结构验证通过 |
| 求和公式样本 | ✅ 已收到——纠正了 `table-formula sum` 的误判 |
| 形状描边样本 | ✅ 已收到——描边已修好（红 20pt 渲染成功） |
| 图例红字 / 标题红字样本 | ✅ 已收到——图例颜色、标题颜色均已修好 |
| 正文红字样本 | ✅ 已不需要——机制已由逆向 + 实现验证覆盖 |
| 授 Hopper 自动化权限 | ❌ 已放弃——改用 Ghidra 12.2 + JDK25 |

---

## 想顺手验收的话（可选）

现在 kn 的核心能力都可用，想自己试可以：

```bash
cd ~/PARA/8.Code/Keynote

# 1. V9 新建 + 标题改色
./bin/kn new /tmp/demo.key --theme V9 --layout "标题项目符号" --title "标题" --body "正文"
./bin/kn text-style /tmp/demo.key /tmp/demo2.key slide:1/title --color "#E63946"
open /tmp/demo2.key

# 2. 图表标题文字（B 项）
./bin/kn chart 你的图表.key 输出.key chart:1 title-text="销售数据"
```

- 完整命令见 [`docs/kn-guide.zh-CN.md`](kn-guide.zh-CN.md)
- 每条命令的验证状态见 [`docs/verification-status.zh-CN.md`](verification-status.zh-CN.md)
- 当前还剩什么见 [`WAITING.md`](../WAITING.md)
