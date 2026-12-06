#!/usr/bin/env python3
"""检查 kn help 里的命令是否都在文档中提及（2026-12-08）。

用途：加了新命令但忘了写文档时，本脚本报出来。
退出码：0 = 全覆盖；1 = 有遗漏（列出前 20 个）。
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def help_commands() -> list[str]:
    """从 `kn help` 的输出提取命令名。"""
    out = subprocess.run([str(ROOT / 'bin/kn'), 'help'], capture_output=True, text=True).stdout
    cmds = []
    for line in out.split('\n'):
        m = re.match(r'\s+kn\s+([a-z][a-z0-9-]*)(?:\s|$)', line)
        if m:
            cmds.append(m.group(1))
    return sorted(set(cmds))


def doc_mentions(path: Path) -> set[str]:
    """文档里出现的命令名（`kn xxx` 形式的反引号或纯文本）。"""
    if not path.exists():
        return set()
    text = path.read_text(encoding='utf-8')
    return {m.group(1) for m in re.finditer(r'\bkn\s+([a-z][a-z0-9-]*)\b', text)}


def main() -> int:
    cmds = help_commands()
    guide = doc_mentions(ROOT / 'docs/kn-guide.zh-CN.md')
    readme = doc_mentions(ROOT / 'README.md') | doc_mentions(ROOT / 'README.zh-CN.md')

    missing_guide = [c for c in cmds if c not in guide]
    missing_both = [c for c in cmds if c not in guide and c not in readme]

    print(f'kn help 命令数：{len(cmds)}')
    print(f'guide 提及：{len(guide)}　README 提及：{len(readme)}')
    print(f'guide 未提及：{len(missing_guide)}')
    print(f'guide 与 README 都未提及：{len(missing_both)}')
    if missing_both:
        print('\n两边都缺（优先补）：')
        for c in missing_both[:20]:
            print(f'  {c}')
    if missing_guide and len(missing_guide) <= 40:
        print('\n仅 guide 缺：')
        for c in missing_guide[:20]:
            print(f'  {c}')
    return 0 if not missing_both else 1


if __name__ == '__main__':
    sys.exit(main())
