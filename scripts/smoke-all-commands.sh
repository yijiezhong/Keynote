#!/usr/bin/env bash
# 全命令冒烟：每条命令用空参跑一次，检查是否 panic（退出码 101）。
# 用法错误（退出码 2）是正常的；只抓 panic / 段错误。
# 兼容 macOS 自带 bash 3.2（不用 mapfile）。
set -uo pipefail
cd "$(dirname "$0")/.."
BIN=./bin/kn
TMP=$(mktemp)
trap 'rm -f "$TMP"' EXIT

"$BIN" help 2>&1 | grep -E '^  kn ' | awk '{print $2}' > "$TMP"

total=0; pass=0; panics=""; unexpected=""
while IFS= read -r cmd; do
  [ -z "$cmd" ] && continue
  total=$((total+1))
  "$BIN" "$cmd" >/dev/null 2>&1
  code=$?
  case $code in
    0|1|2) pass=$((pass+1)) ;;
    101)   panics="$panics   $cmd (panic)\n" ;;
    139)   panics="$panics   $cmd (segfault)\n" ;;
    *)     unexpected="$unexpected   $cmd (exit $code)\n" ;;
  esac
done < "$TMP"

echo "命令总数：$total"
echo "正常响应：$pass"
if [ -n "$panics" ]; then echo "❌ panic/崩溃："; printf "$panics"; fi
if [ -n "$unexpected" ]; then echo "⚠️  非常规退出码："; printf "$unexpected"; fi
if [ -n "$panics" ]; then
  echo "✅ 无 panic" >/dev/null
  exit 1
fi
echo "✅ 无 panic"
