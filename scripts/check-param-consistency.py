#!/usr/bin/env python3
"""静态检查：`main.rs` 里各命令 usage 声称的参数，是否在分支内真的被处理。

背景：`set-build` 曾出现「usage 写支持 effect/direction/delay，实现却没处理」的静默丢弃 bug
（2026-12-06 修复）。这个脚本用于扫同类问题。

判定：usage 里出现的 `key=` 参数，若分支内既没有 `strip_prefix("key=")`，
也没有 `match k { "key" => … }` 或 `"key" =>`，则报疑似。

用法：python3 scripts/check-param-consistency.py [--verbose]
退出码：0 无疑似；1 有疑似。
"""
import re
import sys
from pathlib import Path

MAIN = Path(__file__).resolve().parent.parent / "src" / "main.rs"


def main() -> int:
    src = MAIN.read_text(encoding="utf-8")
    parts = re.split(r'\n        Some\("([a-z][a-z0-9-]*)"\)(?: \| Some\("([a-z][a-z0-9-]*)"\))? => \{', src)
    verbose = "--verbose" in sys.argv
    issues = []
    i = 1
    while i + 2 <= len(parts) + 1 and i + 2 <= len(parts):
        name = parts[i]
        body = parts[i + 2] if i + 2 < len(parts) else ""
        i += 3
        if not body:
            continue
        # usage 里的 key=（形如 [x= y= w=] 或 [effect=…]）
        usages = set(re.findall(r'\[([a-z][a-z-]*)=', body)) | set(re.findall(r'\b([a-z][a-z-]*)=…', body))
        if not usages:
            continue
        # 实际处理：strip_prefix("k=") / match k {...} / "k" => / k == "k"
        handled = set(re.findall(r'strip_prefix\("([a-z][a-z-]*)="\)', body))
        handled |= set(re.findall(r'"([a-z][a-z-]*)"\s*=>', body))
        handled |= set(re.findall(r'k\s*==\s*"([a-z][a-z-]*)"', body))
        for u in usages:
            if u not in handled:
                issues.append((name, u))
        # 再查 --flag 形式：usage 里出现的 --xxx，分支内必须有 "\"--xxx\"" 字面量
        flag_usages = set(re.findall(r'\[(--[a-z][a-z-]*)', body)) | set(re.findall(r'(--[a-z][a-z-]*) [A-Z#]', body))
        for fl in flag_usages:
            if f'"{fl}"' not in body:
                issues.append((name, fl))
    issues = sorted(set(issues))
    if verbose:
        print(f"共 {len(issues)} 处疑似")
    for n, u in issues:
        print(f"  {n}: {u}")
    return 0 if not issues else 1


if __name__ == "__main__":
    sys.exit(main())
