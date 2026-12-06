#!/usr/bin/env bash
# 全命令冒烟：每条命令用空参跑一次，检查是否 panic（退出码 101）。
# 用法错误（退出码 2）是正常的；只抓 panic / 段错误。
# 兼容 macOS 自带 bash 3.2（不用 mapfile）。
set -uo pipefail
cd "$(dirname "$0")/.."
BIN=./bin/kn
TMP=$(mktemp)
trap 'rm -f "$TMP"' EXIT

# 2026-12-08：只数「完整命令列表」之后的行——「最常用」区块也是 "  kn xxx" 格式，会重复计数
"$BIN" help 2>&1 | awk '/^完整命令列表/{found=1; next} found && /^  kn /{print $2}' > "$TMP"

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

# 文档覆盖检查（2026-12-08）：保证新命令不会悄悄没有文档。
# 只报告不阻断——文档滞后不算冒烟失败，但要看得见。
if [ -x scripts/check-docs-coverage.py ] || [ -f scripts/check-docs-coverage.py ]; then
  if python3 scripts/check-docs-coverage.py > /tmp/kn-docs-check.txt 2>&1; then
    echo "✅ 文档覆盖：0 遗漏"
  else
    echo "⚠️  文档覆盖有遗漏（详见 /tmp/kn-docs-check.txt）："
    grep -A6 '两边都缺' /tmp/kn-docs-check.txt | head -8
  fi
fi

# 参数覆盖检查（2026-12-08）：保证新参数都有测试。同样只报告不阻断。
if [ -f scripts/check-param-coverage.py ]; then
  if python3 scripts/check-param-coverage.py > /tmp/kn-param-check.txt 2>&1; then
    echo "✅ 参数覆盖：全覆盖"
  else
    n=$(grep -oE '未覆盖：[0-9]+' /tmp/kn-param-check.txt | grep -oE '[0-9]+' | head -1)
    echo "⚠️  参数覆盖：${n:-?} 个未测（详见 /tmp/kn-param-check.txt）"
    grep -A20 '未覆盖的参数' /tmp/kn-param-check.txt | head -8
  fi
fi
