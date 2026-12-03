# kn 渲染验证规程

> 由来：2026-12-03 连续三轮误判（渐变、表头列、图表样式池都被错判成「无效」）。
> 根因是 Keynote 进程残留状态 + 导出错文件。这份规程就是为了不再犯。

## 一、每次验证前必须做的三件事

```bash
# 1. 彻底杀掉 Keynote（不能只 Cmd+Q）
pkill -9 -f "Keynote Creator Studio"
sleep 5

# 2. 重新启动并等它准备好
open -a "/Applications/Keynote Creator Studio.app"
sleep 12

# 3. 确认没有残留文档
osascript -e 'tell application "Keynote"
close every document saving no
delay 2
return (count documents)
end tell'
# 期望输出：0
```

**为什么**：Keynote 卡过一次（AppleEvent 超时 -1712）之后，进程会停留在坏状态，后续所有验证都返回超时。不重启就会把「进程卡住」误判成「文件损坏」。

## 二、生成与导出

```bash
# 生成
kn <cmd> src.key /tmp/out.key ...

# 检查结构（必要但不充分）
kn check /tmp/out.key        # 引用完整性必须 OK

# 导出（用绝对路径！相对路径在 osascript 里会 -2700）
kn export-png /tmp/out.key /tmp/out-png 50
```

**关键**：`export_png` 内部会把路径转绝对；如果手工调 osascript，记得自己转。

## 三、确认导出的是当次产物

导出后检查：

```bash
ls -la /tmp/out-png/
# 文件时间应是刚刚
```

如果画面「没变化」，**先怀疑导出的是旧文件**，再怀疑代码：

1. 删掉旧输出目录再导出
2. 或换一个全新的输出路径
3. 对比文件 md5 与预期是否一致

## 四、判定规则

| 现象 | 结论 |
|---|---|
| 画面按预期变化 | ✅ 生效 |
| 画面完全没变 | 先查导出产物时间戳 → 再查 Keynote 是否卡过 → 最后才判「无效」 |
| Keynote 打不开（-1712） | 先 `pkill -9` 重启再试，不要立刻判「文件损坏」 |
| Keynote 打不开（-2700） | 检查路径是否相对路径 |

## 五、三次误判的教训

| 误判项 | 当时结论 | 真相 |
|---|---|---|
| `slide … bg-gradient` | 写坏文件 | 缺 `inflection`/`advancedGradient`，补上后正常渲染 |
| `table … header-cols=1` | 写坏文件 | 文件没问题，是 Keynote 卡住后的残留状态 |
| `chart … style-*` | 改了无效 | 改预设有效，之前导出的是旧图 |

共同点：**都没在干净环境下验证**。

## 六、一次完整的验证模板

```bash
# 1. 清理
pkill -9 -f "Keynote Creator Studio"; sleep 5
open -a "/Applications/Keynote Creator Studio.app"; sleep 12
osascript -e 'tell application "Keynote" to close every document saving no'

# 2. 生成
rm -rf /tmp/v-out /tmp/v-out-png
kn <cmd> sample.key /tmp/v-out.key ...

# 3. 结构检查
kn check /tmp/v-out.key | grep 引用完整性

# 4. 导出（全新目录）
kn export-png /tmp/v-out.key /tmp/v-out-png 50
ls -la /tmp/v-out-png/   # 确认时间戳

# 5. 目检 PNG
```
