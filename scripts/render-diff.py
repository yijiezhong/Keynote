#!/usr/bin/env python3
"""比较两套逐页 PNG（基准 vs 当前），输出差异比例。

用法：render-diff.py <基准目录> <当前目录> [--threshold 0.005]
退出码：0 全部在阈值内；1 有页面超阈值；2 参数/文件问题。
"""
import sys
from pathlib import Path

try:
    from PIL import Image, ImageChops
except ImportError:
    print("需要 Pillow：python3 -m pip install pillow", file=sys.stderr)
    sys.exit(2)


def diff_ratio(a_path: Path, b_path: Path) -> float:
    a = Image.open(a_path).convert("RGB")
    b = Image.open(b_path).convert("RGB")
    if a.size != b.size:
        return 1.0
    diff = ImageChops.difference(a, b)
    # 非零像素比例
    total = a.size[0] * a.size[1]
    # 用直方图统计非零像素
    hist = diff.convert("L").histogram()
    changed = total - hist[0]
    return changed / total if total else 1.0


def main() -> int:
    if len(sys.argv) < 3:
        print("用法: render-diff.py <基准目录> <当前目录> [--threshold 0.005]", file=sys.stderr)
        return 2
    base = Path(sys.argv[1])
    cur = Path(sys.argv[2])
    threshold = 0.005
    if "--threshold" in sys.argv:
        i = sys.argv.index("--threshold")
        if i + 1 < len(sys.argv):
            threshold = float(sys.argv[i + 1])
    if not base.is_dir() or not cur.is_dir():
        print("两个参数都必须是目录", file=sys.stderr)
        return 2
    base_files = sorted(p.name for p in base.glob("*.png"))
    cur_files = set(p.name for p in cur.glob("*.png"))
    if not base_files:
        print(f"基准目录没有 PNG：{base}", file=sys.stderr)
        return 2

    bad = []
    missing = []
    worst = (0.0, "")
    for name in base_files:
        if name not in cur_files:
            missing.append(name)
            continue
        r = diff_ratio(base / name, cur / name)
        # 绝对像素数 + 差异区域定位（区分「边缘抗锯齿噪声」与「真实渲染变化」）
        try:
            from PIL import Image
            import numpy as np
            a = Image.open(base / name).convert("RGB")
            b = Image.open(cur / name).convert("RGB")
            if a.size == b.size:
                aa = np.array(a).astype(int)
                bb = np.array(b).astype(int)
                d = np.abs(aa - bb).sum(axis=2)
                ys, xs = np.where(d > 10)
                changed = int(len(ys))
                if changed > 0:
                    x0, x1, y0, y1 = int(xs.min()), int(xs.max()), int(ys.min()), int(ys.max())
                    w = x1 - x0 + 1
                    h = y1 - y0 + 1
                    filled = changed / (w * h)
                    H, W = aa.shape[0], aa.shape[1]
                    edge = (x0 <= 1 or y0 <= 1 or x1 >= W - 2 or y1 >= H - 2)
                    kind = "边缘窄条(疑似抗锯齿噪声)" if (min(w, h) <= 3 and filled > 0.5) else ("局部区域" if filled < 0.3 else "成片区域")
                    print(f"  {name}: {changed} 像素变化（{r*100:.2f}%）bbox=({x0},{y0})-({x1},{y1}) 尺寸 {w}x{h} 填充率 {filled*100:.0f}%{' 贴边' if edge else ''} → {kind}")
        except Exception:
            pass
        if r > worst[0]:
            worst = (r, name)
        if r > threshold:
            bad.append((name, r))

    print(f"基准 {len(base_files)} 张，当前 {len(cur_files)} 张，阈值 {threshold:.2%}")
    if missing:
        print(f"缺少 {len(missing)} 张：{', '.join(missing[:5])}")
    for name, r in sorted(bad, key=lambda x: -x[1])[:10]:
        print(f"  差异 {r:.2%}  {name}")
    if worst[1]:
        print(f"最大差异：{worst[0]:.2%}（{worst[1]}）")
    if bad or missing:
        print(f"结果：FAIL（{len(bad)} 张超阈值，{len(missing)} 张缺失）")
        return 1
    print("结果：PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
