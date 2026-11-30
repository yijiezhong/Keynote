#!/bin/bash
# 非阻塞 Keynote 验证：自动处理崩溃/损坏对话框，失败不卡住；崩溃自动重启并重试一次。
# 用法: scripts/keynote-open-check.sh <file.key> [超时秒数]
set -u
f="${1:?用法: keynote-open-check.sh <file.key> [超时秒数]}"
t="${2:-25}"
APP_ID="com.apple.Keynote"
APP_PATH="/Applications/Keynote Creator Studio.app"

close_dialogs() {
  osascript -e 'tell application "System Events"
  repeat with p in (every process whose name contains "Keynote")
    try
      repeat with w in windows of p
        try
          if exists button "不重新打开" of w then click button "不重新打开" of w
        end try
        try
          if exists button "忽略" of w then click button "忽略" of w
        end try
        try
          if exists button "好" of w then click button "好" of w
        end try
        try
          if exists button "OK" of w then click button "OK" of w
        end try
        try
          if exists button "以后" of w then click button "以后" of w
        end try
        try
          if exists button "取消" of w then click button "取消" of w
        end try
      end repeat
    end try
  end repeat
  end tell' >/dev/null 2>&1
}

ensure_app() {
  open -a "$APP_PATH" 2>/dev/null
  for _ in $(seq 1 24); do
    if osascript -e "tell application id \"$APP_ID\" to return 1" >/dev/null 2>&1; then
      return 0
    fi
    close_dialogs
    sleep 0.5
  done
  return 1
}

restart_app() {
  pkill -9 -f "Keynote Creator Studio" 2>/dev/null
  sleep 4
  ensure_app
}

try_open() {
  out=$(osascript -e "with timeout of ${t} seconds
tell application id \"$APP_ID\"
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
}

ensure_app || { echo "FAIL 应用无法连接"; exit 1; }
close_dialogs
try_open

if [ $rc -ne 0 ] || ! echo "$out" | grep -q "^OK "; then
  close_dialogs
  # 崩溃（-609 / 连接无效）→ 重启应用后重试一次
  if echo "$out" | grep -qE "\(-609\)|连接无效|意外退出"; then
    restart_app && try_open
  fi
fi

if [ $rc -eq 0 ] && echo "$out" | grep -q "^OK "; then
  echo "$out"
  exit 0
fi
close_dialogs
echo "FAIL ${out}"
exit 1
