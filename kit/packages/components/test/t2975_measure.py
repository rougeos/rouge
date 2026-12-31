#!/usr/bin/env python3
"""T2975, a trial and no check: the one step "rest on the top arrow, then leave", many times, with a
picture every 50 ms after the pointer has left."""
import io, os, statistics, sys, tempfile, time

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import long_menus as m  # noqa: E402
import overlay_surfaces as o  # noqa: E402
from compositor import ask, wait_for  # noqa: E402

surfaces = sys.argv[1] in ("surface", "wheel")
wheel = sys.argv[1] == "wheel"
trials, budget = int(sys.argv[2]), float(sys.argv[3])
kept = os.environ.get("KIT_JOB_FILES") or o.OUT
os.makedirs(kept, exist_ok=True)


def text(img, rect):
    """Where the list's text is, whatever its row's ground: what is much darker than the ground at
    the end of its own line."""
    x, y, w, h = (int(v) for v in rect)
    g = img.convert("L")
    px = g.load()
    return bytes(px[x + w - 14, j] - px[i, j] > 90 for j in range(y + 6, y + h - 6) for i in range(x + 8, x + 70))


def since(values, times):
    """The time from which `values` are what they end as."""
    i = len(values) - 1
    while i > 0 and values[i - 1] == values[-1]:
        i -= 1
    return times[i]


def stats(name, v):
    if v:
        s = sorted(v)
        print(f"STAT {name}: n={len(s)} median={statistics.median(s):.3f} p95={s[int(len(s) * .95)]:.3f} worst={s[-1]:.3f}", flush=True)


work = tempfile.mkdtemp(prefix="t2975-")
comp, log, log_path, ctl, a = o.session(work, surfaces, purpose="-t2975", bundle=m.BUNDLE, size="400x300")
rows_t, hi_t, after_t, shots, bad, saved, orig, done = [], [], [], [], {}, 0, 0, 0
start = time.time()
try:
    r = m.Run(a, ctl, surfaces)
    for n in range(trials):
        if time.time() - start > budget:
            break
        r.open("long", "long-menu")
        if wheel:
            mid = r.middle()
            r.move(mid[0], mid[1] - 3)
            r.move(*mid)
            time.sleep(0.6)
        else:
            x, y = r.strip("bottom")
            r.move(x, y - 2)
            r.move(x, y)
            if not wait_for(lambda: not r.mark("bottom")[0], 12, 0.1):
                print(f"trial {n}: the end was not reached", flush=True)
                r.shut("long-menu")
                continue
            x, y = r.strip("top")
            r.move(x, y + 2)
            r.move(x, y)
            time.sleep(0.6)
            mid = r.middle()
        t0 = time.time()
        if wheel:
            r.send({"cmd": "test_scroll", "source": "wheel", "dy": 15.0, "v120_y": 120.0})
        else:
            r.move(*mid)
        frames = []
        for k in range(1, 100):
            # One every 50 ms for 2.5 s, then one at 4 s.
            at = k * 0.05 if k <= 50 else 4.0
            time.sleep(max(0, t0 + at - time.time()))
            asked = time.time() - t0
            png = ask(ctl, {"cmd": "picture"})["png"]
            frames.append((asked, time.time() - t0, png))
            if asked >= 3.9:
                break
        imgs = [Image.open(io.BytesIO(p)).convert("RGB") for _, _, p in frames]
        times = [f[0] for f in frames]
        shots += [f[1] - f[0] for f in frames]
        texts = [text(i, r.rect) for i in imgs]
        bands = [r.band(img=i) for i in imgs]
        rows, hi = since(texts, times), since(bands, times)
        at08 = next(i for i, t in zip(imgs, times) if t >= 0.8)
        at13 = next(i for i, t in zip(imgs, times) if t >= 1.3)
        differs = at08.tobytes() != at13.tobytes()
        orig += differs
        seen = [bands[0]]
        for b in bands[1:]:
            if b != seen[-1]:
                seen.append(b)
        # A highlight that stood on one row and then on another, after the rows had stopped.
        stopped = [b for b, t in zip(bands, times) if t >= rows and b]
        jump = len(set(stopped)) > 1
        kind = "none" if bands[-1] is None else "jump" if jump else "late" if hi - rows > 0.3 else "slow" if hi > 0.6 else None
        done += 1
        rows_t.append(rows)
        hi_t.append(hi)
        after_t.append(hi - rows)
        if kind or differs or n < 3:
            path = " ".join(f"{t:.2f}:{b and b[0]}" for i, (t, b) in enumerate(zip(times, bands)) if i == 0 or b != bands[i - 1])
            print(f"trial {n}: t0={t0:.3f} {kind or 'ok'} rows={rows:.2f} hi={hi:.2f} differs08-13={differs} bands {path} rect={r.rect} mid={mid}", flush=True)
        if kind:
            bad[kind] = bad.get(kind, 0) + 1
        if kind or differs or n < 2:
            for line in open(a.err_path, errors="replace"):
                f = line.split()
                if "T2975" in f:
                    at = int(f[f.index("T2975") + 1]) / 1000 - t0
                    if -0.3 < at < 2.5:
                        print(f"  ev {at:+.3f} {' '.join(f[f.index('T2975') + 2:])}", flush=True)
        if (kind or differs) and saved < 4 or n == 0:
            saved += n != 0
            for i, (img, t) in enumerate(zip(imgs, times)):
                if i == len(imgs) - 1 or i == 0 or bands[i] != bands[i - 1] or texts[i] != texts[i - 1]:
                    img.crop((int(r.rect[0]) - 10, int(r.rect[1]) - 10, int(r.rect[0] + r.rect[2]) + 10, int(r.rect[1] + r.rect[3]) + 10)).save(
                        os.path.join(kept, f"{sys.argv[1]}-t{n}-{int(t * 1000):04d}.png"))
        r.shut("long-menu")
finally:
    print(f"DONE {sys.argv[1]}: trials={done} bad={bad} differs08-13={orig}", flush=True)
    stats("rows-stop", rows_t)
    stats("highlight-final", hi_t)
    stats("highlight-after-rows", after_t)
    stats("picture-takes", shots)
    o.end(comp, log, log_path, a, sys.argv[1] + "-t2975")
