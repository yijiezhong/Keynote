#!/usr/bin/env bash
# 渲染回归：导出当前 deck 的逐页 PNG，与基准目录比较。
#
# 用法：scripts/render-check.sh <deck.key> <基准目录> [--threshold 0.005] [--update]
#   --update 只用当前渲染覆盖基准目录（建立基线）
#
# 依赖：kn、Keynote、pdftoppm（poppler）、python3 + Pillow
set -euo pipefail

if [ $# -lt 2 ]; then
  echo "用法: $0 <deck.key> <基准目录> [--threshold 0.005] [--update]" >&2
  exit 2
fi

DECK="$1"
BASELINE="$2"
shift 2
THRESHOLD=""
UPDATE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --threshold) THRESHOLD="${2:-}"; shift 2 ;;
    --update) UPDATE=1; shift ;;
    *) echo "未知参数：$1" >&2; exit 2 ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "导出 $DECK → $TMP"
"$ROOT/bin/kn" export-png "$DECK" "$TMP" 72 >/dev/null

if [ -n "$UPDATE" ]; then
  mkdir -p "$BASELINE"
  rm -f "$BASELINE"/*.png
  cp "$TMP"/*.png "$BASELINE"/
  echo "已更新基准：$BASELINE（$(ls "$BASELINE" | wc -l | tr -d ' ') 张）"
  exit 0
fi

if [ -n "$THRESHOLD" ]; then
  exec python3 "$ROOT/scripts/render-diff.py" "$BASELINE" "$TMP" --threshold "$THRESHOLD"
else
  exec python3 "$ROOT/scripts/render-diff.py" "$BASELINE" "$TMP"
fi
