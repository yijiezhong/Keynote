#!/usr/bin/env bash
# 一键推送 GitHub「清理版」——剔除超大样本，保留完整历史与全部代码文档。
#
# 背景（2026-12-08）：GitHub 单文件上限 100 MB，本仓库有两个超大样本
#   tests/samples/样例.key   163 MB
#   tests/样例.key           155 MB
# 直接 push 会被拒。本脚本在**临时克隆**里用 git-filter-repo 剔除它们再推，
# **不动本地仓库、不动 NAS**。
#
# 用法：
#   scripts/push-github.sh            # 推送到默认 origin
#   scripts/push-github.sh --dry-run  # 只做检查与预演，不真推
#   scripts/push-github.sh --force    # 允许强推（远端已有不同历史时必需）
#
# 退出码：0 成功；1 检查失败；2 推送失败

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
GH_URL="${GH_URL:-https://github.com/yijiezhong/Keynote.git}"
BRANCH="${BRANCH:-main}"
TMP="$(mktemp -d /tmp/kn-gh-XXXXXX)"

# 从历史中剔除超过此大小的 blob（字节）。GitHub 上限 100 MB，留足余量。
# 用「按大小剔除」而非「按路径」——中文路径在 filter-repo --path 下匹配不稳，
# 而按大小剔除能精准去掉大样本、保留小对照样本（测试仍能跑）。
MAX_BLOB_HUMAN="${MAX_BLOB_HUMAN:-50M}"   # git-filter-repo 认 50M 这种写法（50MB 字符串也行）

DRY_RUN=0
FORCE=0
for a in "$@"; do
  case "$a" in
    --dry-run) DRY_RUN=1 ;;
    --force)   FORCE=1 ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "未知参数：$a" >&2; exit 1 ;;
  esac
done

cleanup() { rm -rf "$TMP"; }
trap cleanup EXIT

cd "$REPO_ROOT"

echo "== 1/5 环境检查 =="
command -v git-filter-repo >/dev/null 2>&1 || { echo "❌ 缺 git-filter-repo（brew install git-filter-repo）"; exit 1; }
command -v gh >/dev/null 2>&1 || { echo "❌ 缺 gh（brew install gh）"; exit 1; }
gh auth status >/dev/null 2>&1 || { echo "❌ gh 未登录（gh auth login）"; exit 1; }
echo "✅ 工具齐备，gh 已登录：$(gh api user --jq .login 2>/dev/null || echo '?')"

echo
echo "== 2/5 安全检查（拒绝推送含密钥/密码/内网地址的文件）=="
FAIL=0
check() {
  local label="$1" pattern="$2"
  # 排除 .git、二进制、以及本脚本自身（它含示例 pattern）
  local hits
  hits=$(grep -rEn "$pattern" . \
      --exclude-dir=.git --exclude-dir=target --exclude-dir=.build \
      --exclude='*.key' --exclude='*.pdf' --exclude='*.png' --exclude='*.jpg' \
      --exclude='push-github.sh' 2>/dev/null | head -3 || true)
  if [ -n "$hits" ]; then
    echo "❌ $label:"
    echo "$hits" | sed 's/^/    /'
    FAIL=1
  else
    echo "✅ $label"
  fi
}

# 用精确头部匹配，避免把本脚本里的 pattern 字面量误判
check "私钥"        '-----BEGIN [A-Z ]*PRIVATE KEY-----'
check "GitHub token" 'gh[pousr]_[A-Za-z0-9]{20,}'
check "OpenAI key"   'sk-[A-Za-z0-9]{20,}'
check "AWS key"      'AKIA[A-Z0-9]{16}'
check "明文密码"      '(password|passwd|secret)[[:space:]]*[=:][[:space:]]*["'\''][^"'\'']{6,}'

if [ "$FAIL" -ne 0 ]; then
  echo
  echo "❌ 安全检查未通过，中止推送。请先清理上面列出的文件。"
  exit 1
fi

echo
echo "== 3/5 克隆到临时目录 =="
git clone --quiet --no-hardlinks "$REPO_ROOT" "$TMP/repo"
cd "$TMP/repo"
echo "克隆大小：$(du -sh .git | cut -f1)"

echo
echo "== 4/5 剔除超大 blob 历史（阈值 ${MAX_BLOB_HUMAN}）=="
MAX_BYTES=$(( $(echo "$MAX_BLOB_HUMAN" | sed 's/[Mm]$//') * 1048576 ))
BEFORE=$(git cat-file --batch-all-objects --batch-check='%(objectsize)' 2>/dev/null | awk -v t="$MAX_BYTES" '$1 > t' | wc -l | tr -d ' ')
echo "清理前 >阈值 的对象：$BEFORE 个"
git filter-repo --strip-blobs-bigger-than "$MAX_BLOB_HUMAN" --force >/dev/null 2>&1 || true
echo "清理后大小：$(du -sh .git | cut -f1)"

BIG=$(git cat-file --batch-all-objects --batch-check='%(objectsize)' 2>/dev/null | awk -v t="$MAX_BYTES" '$1 > t' | wc -l | tr -d ' ')
if [ "$BIG" != "0" ]; then
  echo "❌ 仍有 $BIG 个 >阈值 的对象"
  git rev-list --objects --all 2>/dev/null | git cat-file --batch-check='%(objectsize) %(rest)' 2>/dev/null \
    | awk -v t="$MAX_BYTES" '$1 > t {printf "    %.1f MB  %s\n", $1/1048576, $2}' | head -5
  exit 1
fi
echo "✅ 无超大对象"
echo "被剔除的文件历史（HEAD 仍在，这些路径从此不存在于 GitHub 副本）："
git log --oneline -1 >/dev/null

echo
echo "== 5/5 推送 =="
git remote remove origin 2>/dev/null || true
git remote add origin "$GH_URL"
gh auth setup-git
echo "目标：${GH_URL}（分支 ${BRANCH}）"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "🔍 --dry-run：跳过实际推送（上面各步都已真跑）"
  exit 0
fi

PUSH_ARGS=(-u origin "$BRANCH")
[ "$FORCE" -eq 1 ] && PUSH_ARGS+=(--force)
if git push "${PUSH_ARGS[@]}"; then
  echo
  echo "✅ 推送成功"
  gh repo view --json url,diskUsage,visibility 2>/dev/null || true
else
  echo
  echo "❌ 推送失败"
  echo "   如果远端历史与本脚本产物不一致，加 --force 重试。"
  exit 2
fi
