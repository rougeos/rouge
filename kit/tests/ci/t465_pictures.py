"""Trial only (T465): the canvas's pictures with the libraries compiled at the start and built ahead.
    t465_pictures.py SCALE stale.node fresh.node"""
import json, os, subprocess, sys
import numpy
from PIL import Image

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
WORK, OUT = os.path.join(os.environ["RUNNER_TEMP"], "t465p"), os.path.join(os.environ["KIT_CI_LOGS"], "pictures")
os.makedirs(OUT, exist_ok=True)
FOLDERS = [os.path.join(KIT, f) for f in ("apps/canvas/entries", "packages/components/src", "apps/prototypes")]
scale, stale, fresh = sys.argv[1:4]
for name, module in (("a", stale), ("b", stale), ("fresh", fresh)):
    home = os.path.join(WORK, f"home-{name}-{scale}"); os.makedirs(home)
    r = subprocess.run(["node", os.path.join(KIT, "packages/canvas/node/cli.mjs"), "snapshot", *FOLDERS, "--scale", scale, "--out", os.path.join(WORK, name + scale)],
                       cwd=KIT, capture_output=True, text=True,
                       env=dict(os.environ, HOME=home, KIT_ADDON=module, RUNE_CPU_FIRST="off", XDG_STATE_HOME=os.path.join(WORK, "state"), KIT_CANVAS_RUN=os.path.join(WORK, "run")))
    print(f"{name}: exit {r.returncode}: " + r.stderr.strip().splitlines()[-1][:300], flush=True)
    if r.returncode:
        print(r.stderr[-3000:], flush=True)


def pictures(name):
    root = os.path.join(WORK, name + scale)
    return {os.path.relpath(os.path.join(d, f), root) for d, _, fs in os.walk(root) for f in fs if f.endswith(".png")}


def differ(x, y, file):
    a, b = (numpy.asarray(Image.open(os.path.join(WORK, n + scale, file)).convert("RGBA")).astype(int) for n in (x, y))
    if a.shape != b.shape:
        return 256, 0
    d = abs(a - b).max(axis=2)
    return int(d.max()), int((d > 0).sum())


files = sorted(pictures("a") & pictures("b") & pictures("fresh"))
moving, same, small, large = 0, 0, [], []
for f in files:
    (self_, _), (most, count) = differ("a", "b", f), differ("a", "fresh", f)
    if self_ > 2:
        moving += 1
    elif most == 0:
        same += 1
    elif most <= 2:
        small.append((most, count, f))
    else:
        large.append((most, count, self_, f))
        for n in ("a", "fresh"):
            Image.open(os.path.join(WORK, n + scale, f)).save(os.path.join(OUT, f"{scale}-{f.replace('/', '_')[:-4]}-{n}.png"))
print(f"MEASURE pictures at scale {scale}: {len(files)} compared; {moving} that differ between two runs of one module left out; {same} the same; "
      f"{len(small)} within 2 of 255 (the most points: {max((c for _, c, _ in small), default=0)}); {len(large)} further apart")
for most, count, self_, f in sorted(large, reverse=True)[:40]:
    print(f"  {f}: {most} of 255 at most, {count} points (two runs of one module: {self_})")
