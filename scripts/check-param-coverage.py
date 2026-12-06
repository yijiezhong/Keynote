#!/usr/bin/env python3
"""检查 kn help 里列出的参数是否在测试中出现过（2026-12-08）。

用途：找「实现了但从没测过」的参数，补测试防回归。
退出码：0 = 全覆盖；1 = 有未覆盖（列出）。
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def help_params() -> dict[str, set[str]]:
    """从 kn help 提取 {命令: {参数集合}}。"""
    out = subprocess.run([str(ROOT / 'bin/kn'), 'help'], capture_output=True, text=True).stdout
    result: dict[str, set[str]] = {}
    for line in out.split('\n'):
        m = re.match(r'\s+kn\s+([a-z][a-z0-9-]*)\s+(.*)', line)
        if not m:
            continue
        cmd, rest = m.group(1), m.group(2)
        params = {p for p in re.findall(r'(--[a-z][a-z0-9-]*)', rest)}
        if params:
            result.setdefault(cmd, set()).update(params)
    return result


def test_corpus() -> str:
    """所有测试文件的正文（合并成一个字符串）。"""
    parts = []
    for p in sorted((ROOT / 'tests').glob('*.rs')):
        parts.append(p.read_text(encoding='utf-8'))
    return '\n'.join(parts)


def main() -> int:
    params = help_params()
    corpus = test_corpus()
    total = sum(len(v) for v in params.values())
    covered = 0
    missing: list[tuple[str, str]] = []
    for cmd, ps in sorted(params.items()):
        for p in sorted(ps):
            # 测试里可能直接调用命令名 + 参数，也可能用 common::run_kn(&["cmd", ..., "--param"])
            # 简单判据：参数名在测试语料里出现过
            if p in corpus:
                covered += 1
            else:
                missing.append((cmd, p))

    print(f'help 里的参数总数：{total}')
    print(f'测试语料中出现的：{covered}')
    print(f'未覆盖：{len(missing)}')
    if missing:
        print('\n未覆盖的参数（按命令分组）：')
        for cmd, p in missing:
            print(f'  {cmd:16} {p}')
    return 0 if not missing else 1


if __name__ == '__main__':
    sys.exit(main())
