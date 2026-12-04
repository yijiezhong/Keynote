#!/bin/bash
# 反编译 Keynote 任意框架（可复用）
#
# 用法:
#   ./run_headless.sh <框架名> [输出目录]
# 例:
#   ./run_headless.sh TSText
#   ./run_headless.sh TSCharts /tmp/ghidra-charts
#
# 做的事:
#   1. 从 /Applications/Keynote Creator Studio.app/Contents/Frameworks 找到框架的二进制
#   2. lipo 切出 arm64 单架构（26 MB → 12 MB，显著降低 Ghidra 内存与时间）
#   3. 用 Ghidra 12.1.4 headless 跑 DumpFuncs.java（函数清单）与 DumpDecomp.java（伪代码）
#
# 环境要求（本机已满足）:
#   - Ghidra 12.1.4: /Users/yijiezhong/ghidra/ghidra_12.1.4_PUBLIC + JDK 21（默认，稳定）
#   - Ghidra 12.2:  /Users/yijiezhong/tools/ghidra_12.2_PUBLIC + JDK 25（大文件用，环境变量 GHIDRA_VER=12.2）
#   注意：Ghidra 12.2 需要 Java 24+，用 openjdk21 会报 UseCompackObjectHeaders
#
# 用法:
#   ./run_headless.sh TSText                  # 默认 12.1.4 + JDK21
#   GHIDRA_VER=12.2 ./run_headless.sh TSTables   # 大文件（25MB+）用 12.2 + JDK25
set -euo pipefail

FRAMEWORK="${1:?用法: $0 <框架名，如 TSText> [输出目录]}"
OUT_DIR="${2:-/tmp/ghidra-$(echo "$FRAMEWORK" | tr 'A-Z' 'a-z')}"

APP="/Applications/Keynote Creator Studio.app/Contents/Frameworks/${FRAMEWORK}.framework/Versions/A/${FRAMEWORK}"
if [ "${GHIDRA_VER:-12.1.4}" = "12.2" ]; then
  GHIDRA="/Users/yijiezhong/tools/ghidra_12.2_PUBLIC"
  JAVA_HOME="/opt/homebrew/opt/openjdk@25/libexec/openjdk.jdk/Contents/Home"
else
  GHIDRA="/Users/yijiezhong/ghidra/ghidra_12.1.4_PUBLIC"
  JAVA_HOME="/opt/homebrew/opt/openjdk@21/libexec/openjdk.jdk/Contents/Home"
fi
SCRIPTS="$(cd "$(dirname "$0")/ghidra_scripts" && pwd)"
THIN_DIR="$(cd "$(dirname "$0")" && pwd)/thin"
THIN="${THIN_DIR}/${FRAMEWORK}-arm64"

if [ ! -f "$APP" ]; then
  echo "找不到框架二进制: $APP" >&2
  echo "可用框架:" >&2
  ls "/Applications/Keynote Creator Studio.app/Contents/Frameworks/" | sed 's/\.framework$//' >&2
  exit 1
fi

mkdir -p "$THIN_DIR" "$OUT_DIR"

if [ ! -f "$THIN" ] || [ "$APP" -nt "$THIN" ]; then
  echo "==> 切片: $FRAMEWORK"
  lipo -thin arm64 "$APP" -output "$THIN" 2>/dev/null || lipo -thin arm64e "$APP" -output "$THIN"
  ls -lh "$THIN"
else
  echo "==> 已存在切片: $THIN"
fi

if [ ! -d "$OUT_DIR" ]; then mkdir -p "$OUT_DIR"; fi

echo "==> 反编译函数清单（headless，可能要几分钟到几十分钟）"
echo "    日志: ${OUT_DIR}/ghidra.log"
nohup env JAVA_HOME="$JAVA_HOME" "$GHIDRA/support/analyzeHeadless" \
  "$OUT_DIR" "$FRAMEWORK" \
  -import "$THIN" \
  -scriptPath "$SCRIPTS" \
  -postScript DumpFuncs.java \
  > "${OUT_DIR}/ghidra.log" 2>&1 &

echo "    已后台启动（PID $!）"
echo "    跟踪进度: tail -f ${OUT_DIR}/ghidra.log"
echo "    完成后函数清单在 ${OUT_DIR} 下（DumpFuncs.java 的输出路径）"
