#!/usr/bin/env bash
# 一键自检：语法/编译 + 全部测试 + 可选渲染回归。
#
# 用法：scripts/check-all.sh [deck.key 基准目录]
#   不给参数时只跑测试；给了 deck 与基准目录时额外跑渲染回归。
set -euo pipefail
cd "$(dirname "$0")/.."
# 保证 rustup 的 cargo 可见（非交互 shell 的 PATH 常缺 ~/.cargo/bin）
export PATH="$HOME/.cargo/bin:$PATH"

echo "== cargo test =="
cargo test --release 2>&1 | tail -5

echo
echo "== 参数一致性（usage 声称 vs 实际处理） =="
python3 scripts/check-param-consistency.py
echo
echo "== 全命令冒烟 =="
scripts/smoke-all-commands.sh

if [ $# -ge 2 ]; then
  echo
  echo "== 渲染回归：$1 vs $2 =="
  scripts/render-check.sh "$1" "$2"
else
  echo
  echo "（跳过渲染回归：未提供 deck 与基准目录）"
fi
