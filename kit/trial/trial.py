# The owner's report of 2026-12-27 (T643): a fast pinch out loses the picture, which comes back later.
# Every drawn frame is judged: a side that fits lies within the view, one that does not leaves no gap
# wider than the elastic edge.
import json, os, signal, subprocess, sys, tempfile, time
KIT = os.getcwd()
sys.path[:0] = [os.path.join(KIT, "packages/components/test"), os.path.join(KIT, "tests/lib")]
import back_forward
from back_forward import Window, wait_for
from painter import COMPOSITOR, ask
back_forward.BUNDLE = os.path.join(KIT, "packages/components/test/app/dist/zoomLeave.mjs")
back_forward.SIZE = "648x450"
OUT = os.environ.get("KIT_JOB_FILES", ".")
PORT, SIZE = (648.0, 450.0), (1440, 960)
ELASTIC = 140.0
CODES = {"f": 33, "2": 3, "5": 6, "1": 2, "3": 4}
failed, count = [], 0

def family(pid):
    out = [pid]
    for line in subprocess.run(["ps", "-eo", "pid=,ppid="], capture_output=True, text=True).stdout.split("\n"):
        f = line.split()
        if len(f) == 2 and int(f[1]) in out and int(f[0]) not in out: out.append(int(f[0]))
    return out

rt = tempfile.mkdtemp(prefix="zl-", dir="/tmp")
env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
env.pop("WAYLAND_DISPLAY", None); env.pop("NOTIFY_SOCKET", None)
comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "900x700", "--scale", "1", "--renderer", "pixman", "--wallpaper", "none", "--socket", "zv", "--control", "--no-shell-folders"],
                        cwd=KIT, env=env, stdout=open(rt + "/c.log", "w"), stderr=subprocess.STDOUT)
ctl = rt + "/zv.control"
assert wait_for(lambda: os.path.exists(ctl), 15), open(rt + "/c.log").read()[-1500:]
a = Window(rt, {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "zv", "RUNE_CPU_FIRST": "only", "KIT_SCROLL_RECORD": rt + "/rec.jsonl"})
def rec():
    try: return [r for r in (json.loads(l) for l in open(rt + "/rec.jsonl").read().splitlines() if l.endswith("}")) if r["k"] == "zoom"]
    except FileNotFoundError: return []
def send(cmd, **h):
    r = ask(ctl, dict({"cmd": cmd, "time_us": int(time.monotonic() * 1e6)}, **h)); assert r.get("ok"), (cmd, r)
win = next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w.get("mapped"))
def point(x, y): ask(ctl, {"cmd": "test_motion", "x": win["x"] + x, "y": win["y"] + y}); time.sleep(0.05)
def key(k):
    for s in ("press", "release"): ask(ctl, {"cmd": "test_key", "code": CODES[k], "state": s})
def settle(s=1.1): time.sleep(s); a.inspect.idle(5)
def scroll(dx, dy): send("test_scroll", source="finger", dx=float(dx), dy=float(dy))
def pan(dx, dy, steps=16, ms=8):
    for _ in range(steps): scroll(dx / steps, dy / steps); time.sleep(ms / 1000)
def lift(): scroll(0, 0)
def closing(to, steps): return [1 + (to - 1) * i / steps for i in range(1, steps + 1)]
def pinch(scales, ms=8, during=None, held=False):
    """`held`: no frame is drawn from before the fingers touch to after they lift."""
    pids = family(a.p.pid) if held else []
    for p in pids: os.kill(p, signal.SIGSTOP)
    try:
        send("test_pinch", phase="begin", fingers=2)
        for i, s in enumerate(scales):
            time.sleep(ms / 1000); send("test_pinch", phase="change", scale=s)
            if during: scroll(*during)
        time.sleep(ms / 1000); send("test_pinch", phase="end")
        time.sleep(0.1 if held else 0)
    finally:
        for p in pids: os.kill(p, signal.SIGCONT)

def box(f):
    c, p = f["view"]["content"], f["view"]["view"]
    return (c[0] - p[0], c[1] - p[1]), (c[2], c[3])

def judge(name, frames):
    global count
    count += 1
    worst, where, wrong, bad = 0.0, None, 0, []
    # What a pan before the fingers pinch does past an edge is the scroller's own.
    first = next((i for i, f in enumerate(frames) if f["view"]["pinched"]), 0)
    frames = frames[first:]
    def outside(f):
        at, size = box(f)
        return [max(-at[i], at[i] + size[i] - PORT[i], 0.0) if size[i] <= PORT[i] + 0.5 else max(at[i], PORT[i] - at[i] - size[i], 0.0) for i in (0, 1)]
    def middle(f):
        at, size = box(f)
        return [at[i] + size[i] / 2 for i in (0, 1)]
    at_first, end, lost, grew = outside(frames[0]), middle(frames[-1]), 0, 0
    for n, f in enumerate(frames):
        at, size = box(f)
        # Lost: less than half of what could be in view is.
        is_lost = any(min(at[i] + size[i], PORT[i]) - max(at[i], 0.0) < min(size[i], PORT[i]) / 2 for i in (0, 1))
        out = 0.0
        for i, o in enumerate(outside(f)):
            fits = size[i] <= PORT[i] + 0.5
            o = o if fits else max(o - max(ELASTIC, at_first[i]), 0.0)
            # On the spring nothing is held in place: it may not move away from where it ends.
            if not f["view"]["pinched"] and n:
                o = o if abs(middle(f)[i] - end[i]) > abs(middle(frames[n - 1])[i] - end[i]) + 2.0 else 0.0
            out = max(out, o)
        lost += is_lost
        if out > 2.0 or is_lost: wrong += 1
        out = max(out, max(outside(f)) if is_lost else 0.0)
        if out > worst: worst, where = out, (n, [round(v) for v in at], [round(v) for v in size], [round(v) for v in f["view"]["fix"]])
    at, size = box(frames[-1])
    off = [round(at[i] - (PORT[i] - size[i]) / 2, 1) for i in (0, 1) if size[i] <= PORT[i]]
    seen_off = 0.0
    for f in frames:
        p, s = box(f)
        for i in (0, 1):
            if s[i] <= PORT[i] + 0.5: seen_off = max(seen_off, abs(p[i] - (PORT[i] - s[i]) / 2))
    ok = wrong == 0 and all(abs(o) < 1.5 for o in off)
    if not ok: failed.append(name)
    print("OK  " if ok else "BAD ", name, "|", json.dumps({"frames": len(frames), "wrong": wrong, "lost": lost, "most out": round(worst), "at frame, at, size, fix": where,
          "most off center of a side that fits": round(seen_off), "off center at rest": off, "fix at start": [round(v) for v in frames[0]["view"]["fix"]], "mended": frames[-1]["view"].get("mended", 0) - frames[0]["view"].get("mended", 0)}), flush=True)

def from_200(pan_by=(-300, -200)):
    key("f"); settle(); key("2"); settle()
    if pan_by != (0, 0): pan(*pan_by); time.sleep(0.2); lift(); settle()
def run(name, start, act, after=1.6):
    try:
        start(); k = len(rec()); assert k, "nothing recorded"; act(); settle(after)
        judge(name, rec()[k - 1:])
    except Exception:
        import traceback; traceback.print_exc(); failed.append(name + " stopped")

try:
    time.sleep(0.5); point(323, 225); point(324, 225)
    for held in (False, True):
        how = "with no frame drawn in between" if held else "drawn as it goes"
        for label, to in (("to about Fit", 0.22), ("to small", 0.08), ("to 75%", 0.375)):
            run(f"200% scrolled, pinched {label}, {how}", from_200, lambda: pinch(closing(to, 6), held=held))
        run(f"300% far corner, pinched small, {how}", lambda: (key("f"), settle(), key("3"), settle(), pan(-3000, -3000), time.sleep(0.2), lift(), settle(1.6)), lambda: pinch(closing(0.05, 8), held=held))
        run(f"Fit, pinched in and then small, {how}", lambda: (key("f"), settle(), pinch(closing(5, 20)), settle()), lambda: pinch(closing(0.05, 6), held=held))
        run(f"200%, two quick pinches, {how}", from_200, lambda: (pinch(closing(0.45, 4), held=held), time.sleep(0.04), pinch(closing(0.3, 4), held=held)))
    run("200%, three flicks while the last still moves", from_200, lambda: [(pinch(closing(0.55, 3), ms=8), time.sleep(0.09)) for _ in range(3)])
    # The fingers scroll before, with and after.
    run("past the near edge, fingers still down, then pinched small", lambda: from_200((0, 0)) or (pan(3000, 3000),), lambda: (pan(-0.1, 0, steps=1), pan(1500, 1000, steps=6), pinch(closing(0.1, 20)), lift()))
    run("past the near edge, lifted, pinched small on its way back", lambda: from_200((0, 0)), lambda: (pan(2500, 1800, steps=10), lift(), time.sleep(0.03), pinch(closing(0.1, 20))))
    run("fling, then pinched small", lambda: from_200((0, 0)), lambda: (pan(900, 600, steps=6), lift(), time.sleep(0.03), pinch(closing(0.1, 20))))
    run("pinched small while the fingers scroll", from_200, lambda: (pinch(closing(0.1, 20), during=(14, 9)), lift()))
    run("pinched small, then scrolled on", from_200, lambda: (pinch(closing(0.1, 8)), pan(400, 300, steps=10), lift()))
    run("pinched small and out again, drawn", from_200, lambda: pinch(closing(0.05, 12) + [0.05 + i * 0.05 for i in range(1, 12)]))
    def scales(name, start, act, want):
        global count
        try:
            start(); k = len(rec()); act(); settle(1.6)
            frames = rec()[k - 1:]; got = [f["view"]["scale"] for f in frames]
            count += 1
            ok, saw = want(got, frames)
            if not ok: failed.append(name)
            print("OK  " if ok else "BAD ", name, "|", json.dumps(dict(saw, frames=len(got), first=round(got[0], 3), last=got[-1])), flush=True)
        except Exception:
            import traceback; traceback.print_exc(); failed.append(name + " stopped")
    def from_key(k): return lambda: (key("f"), settle(), key(k), settle())
    def steps(rate, n): return [rate ** i for i in range(1, n + 1)]
    def through(sign):
        def want(got, frames):
            way = [(b / a) ** sign for a, b in zip(got, got[1:])]
            end = next((i for i, f in enumerate(frames) if i and frames[i - 1]["view"]["pinched"] and not f["view"]["pinched"]), len(got))
            held = sum(1 for s in got[:end] if abs(s - 1) < 1e-6)
            back, jump = min(way[:end - 1]), max(way[:end - 1])
            return held >= 4 and back > 0.999 and jump < 1.05 and (got[-1] - 1) * sign > 0.05, {"frames at 1": held, "most back": round(back, 4), "largest step": round(jump, 4)}
        return want
    def ends_at_1(got, frames):
        at, size = box(frames[-1])
        return abs(got[-1] - 1) < 1e-6 and all(abs(v - round(v)) < 0.01 for v in at), {"at": at}
    scales("stop: slowly up through 100%", from_key("5"), lambda: pinch(steps(1.015, 70), ms=16), through(1))
    scales("stop: slowly down through 100%", from_key("2"), lambda: pinch(steps(1 / 1.015, 70), ms=16), through(-1))
    scales("stop: let go a little past 100%", from_key("5"), lambda: pinch(steps(1.015, 50), ms=16), ends_at_1)
    scales("stop: at 100%, spread by 8%", from_key("1"), lambda: pinch(steps(1.015, 5), ms=16), ends_at_1)
    scales("stop: from 100%, spread by 30%", from_key("1"), lambda: pinch(steps(1.015, 18), ms=16),
           lambda got, frames: (1.12 < got[-1] < 1.2, {}))
    scales("stop: a fast pinch from 50% passes it", from_key("5"), lambda: pinch(steps(1.18, 6), ms=16),
           lambda got, frames: (abs(got[-1] - 0.5 * 1.18 ** 6) < 0.02, {"wanted": round(0.5 * 1.18 ** 6, 3)}))
    scales("stop: the command to 200% passes it", from_key("5"), lambda: key("2"),
           lambda got, frames: (got[-1] == 2, {}))
finally:
    os.system(f"cp {rt}/rec.jsonl {OUT}/leave.jsonl"); open(f"{OUT}/leave.log", "w").write(a.log())
    print("errors in the log:", [l[:300] for l in a.log().splitlines() if "rror" in l or "panicked" in l][:5])
    a.stop(); comp.send_signal(signal.SIGTERM)
print(f"RAN {count} cases; NOT AS WANTED: {len(failed)}")
