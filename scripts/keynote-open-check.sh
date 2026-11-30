#!/bin/bash
# 非阻塞验证：用 Keynote 打开文件，失败时清理对话框/进程，绝不卡住测试。
# 用法: scripts/keynote-open-check.sh <file.key> [超时秒数]
set -u
f="${1:?用法: keynote-open-check.sh <file.key> [超时秒数]}"
t="${2:-25}"

cleanup() {
  pkill -x Keynote 2>/dev/null
  sleep 1
  # 兜底：清掉可能残留的「已损坏」对话框所在进程
  pkill -9 -x Keynote 2>/dev/null
}

cleanup
out=$(osascript -e "with timeout of ${t} seconds
tell application \"Keynote\"
  set d to open POSIX file \"$f\"
  delay 1.5
  if d is missing value then return \"FAIL open returned missing value\"
  set n to name of d
  set c to count of slides of d
  close d saving no
  return \"OK \" & n & \" pages=\" & c
end tell
end timeout" 2>&1)
rc=$?
cleanup
if [ $rc -ne 0 ]; then
  echo "FAIL osascript rc=$rc: $out"
  exit 1
fi
if echo "$out" | grep -q "^OK "; then
  echo "$out"
  exit 0
fi
echo "FAIL $out"
exit 1
