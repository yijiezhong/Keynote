# 图表样式池索引对照（半成品）

> 数据源：`ChartStylePreset.paragraph_styles` 的 25 条。
> 修改用 `kn chart … style-font=<idx> style-size=<字号>`。
> 最后更新：2026-12-03

## 实测确认的

| 索引 | 影响元素 | 依据 |
|---|---|---|
| 0–4 | **数据标签**（柱子上的数字） | 改这 5 条字号为 100 后，17/55/26/43/53/70/96/58 全部变大 |
| 8–11 | **无效果** | 改成 99 后导出画面完全不变（轴标签、图例、标题都没动） |

**教训**：25 条样式里只有少数真正被渲染使用，改错索引不会报错，只会「没变化」。

## 样式池现状（`图表图例字体8.key`）

| 索引 | 字体 | 字号 | 颜色 | 推测用途 |
|---|---|---|---|---|
| 0 | HelveticaNeue | 50 | 黑 | 数据标签（深色底） |
| 1 | HelveticaNeue | 50 | 白 | 数据标签（浅色底） |
| 2 | HelveticaNeue | 50 | 白 | 数据标签（浅色底） |
| 3 | HelveticaNeue | 30 | 黑 | 数据标签 |
| 4 | HelveticaNeue | 50 | 白 | 数据标签 |
| 5–7 | HelveticaNeue | 50 | 黑/白 | 未知 |
| 8–11 | HelveticaNeue | 34 | 黑 | **实测改了无效果**（不是轴标签） |
| 12 | HelveticaNeue | 50 | 白 | 未知 |
| 13 | HelveticaNeue | 50 | 黑 | 未知 |
| 14 | HelveticaNeue | 34 | 黑 | 未知 |
| 15–17 | HelveticaNeue | 50 | 白/黑 | 未知 |
| 18 | HelveticaNeue | 32 | 黑 | 未知 |
| 19–20 | HelveticaNeue | 34 | 黑 | 未知 |
| 21 | HelveticaNeue | 50 | 黑 | 未知 |
| 22 | HelveticaNeue | 30 | 黑 | 未知 |
| 23–24 | HelveticaNeue | 34 | 黑 | 未知 |

**注意**：所有 25 条字体都是 HelveticaNeue，所以「图例字体」用的是另一处（唯一的非 Helvetica 样式），不在这个池里。

## 怎么自己验证某个索引

```bash
pkill -9 -f "Keynote Creator Studio"; sleep 5
open -a "/Applications/Keynote Creator Studio.app"; sleep 12

kn chart 输入.key /tmp/cs.key chart:2656386 style-size=99
# 注意：style-size 默认改哪个索引要看实现，需要一次只改一个
kn export-png /tmp/cs.key /tmp/cs-png 50
```

然后看导出的 PNG 里哪个元素变大了。

## 为什么要记这个

`chart … style-*` 命令能改，但**索引与元素的对应关系没有官方文档**。改错索引不会有报错，只是「画面没变化」，很容易误判成「命令无效」。

（之前就误判过一次——见 `verification-protocol.zh-CN.md`。）
