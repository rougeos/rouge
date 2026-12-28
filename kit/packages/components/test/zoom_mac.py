"""Trial only (T1118), never to land: the zoom view on macOS. Its commands by its buttons, and pans by
strokes posted through the system as a trackpad sends them. No pinch: the system has no public way to
post one."""
import json, math, os, shutil, subprocess, sys, tempfile, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import back_forward as bf
from back_forward import KIT, Window, check, failures, find, not_judged, unjudged, wait_for

bf.BUNDLE = os.path.join(HERE, "app", "dist", "zoomTrial.mjs")
bf.SIZE = "648x500"
OUT = os.environ.get("KIT_CI_LOGS") or os.path.join(KIT, "tests", "results")
BEGAN, CHANGED, ENDED = 1, 2, 4
W, H = 864, 540


def stroke(dx, dy, steps=20, ms=12, rest=0.1, glide=True):
    """The fingers right by `dx` and down by `dy`, a rest, the lift, and the system's momentum after it."""
    t, out = 0.0, []
    for i in range(steps):
        out.append([t, dx / steps, dy / steps, BEGAN if i == 0 else CHANGED, 0]); t += ms / 1000
    t += rest
    out.append([t, 0, 0, ENDED, 0]); t += 0.005
    if glide:
        for i in range(25):
            out.append([t, dx / steps * 0.85 ** i, dy / steps * 0.85 ** i, 0, 1 if i == 0 else 2]); t += 0.008
        out.append([t, 0, 0, 0, 3])
    return out


def judge(name, frames, scale, source):
    """The two findings of T643: the picture goes to where it rests and nowhere else, and each bar's
    thumb is as long as the picture asks in every frame. Whether what was asked for (`source`) still
    moved the picture when the command came: with no answer, nothing is judged."""
    at = lambda f: (f["view"]["content"][2] / W, f["view"]["content"][0] - f["view"]["view"][0], f["view"]["content"][1] - f["view"]["view"][1])
    port = frames[-1]["view"]["view"][2:]
    begins = next((i for i, f in enumerate(frames) if abs(f["view"]["scale"] - frames[0]["view"]["scale"]) > 1e-4), 1)
    frames = frames[max(0, begins - 1):]
    if source and frames[0]["view"]["source"] != source:
        return False
    last = at(frames[-1])
    want = [(port[i] - l * scale) / 2 for i, l in enumerate((W, H))]
    off = [abs(last[1 + i] - want[i]) for i in (0, 1)]
    middle = lambda f: [at(f)[1 + i] + (W, H)[i] * at(f)[0] / 2 for i in (0, 1)]
    far = [math.dist(middle(f), [l / 2 for l in port]) for f in frames]
    check(f"zoom.mac.{name}", abs(last[0] - scale) < 2e-3 and max(off) < 1.01 and max(far) - far[0] < 12 and frames[-1]["view"]["mended"] == frames[0]["view"]["mended"],
          {"off at rest": [round(o, 1) for o in off], "further on the way": round(max(far) - far[0], 1), "frames": len(frames), "moved by": frames[0]["view"]["source"], "offset then": [round(o, 1) for o in frames[0]["view"]["offset"]]})
    for i, bar in enumerate(("side", "bottom")):
        axis, rows = 1 - i, []
        for before, f in zip(frames, frames[1:]):
            if not f["view"]["bars"][i]:
                continue
            rect, opacity = f["view"]["bars"][i]
            wants = []
            for g in (before, f):
                s, *to = at(g); size = (W, H)[axis] * s; most = size - port[axis]
                past = 0.0 if most <= 0.5 else max(0.0, to[axis], -to[axis] - most)
                wants.append(min(1.0, (port[axis] - past) / size) * (port[axis] - 18))
            rows.append((opacity if rect[2 + axis] > 0 else 0.0, rect[2 + axis], wants, abs(at(f)[0] - at(before)[0]) > 1e-3 and wants[1] < 0.99 * (port[axis] - 18)))
        zooming, shown = [r for r in rows if r[3]], [r for r in rows if r[0] > 0.02]
        worst = max((min(abs(r[1] - w) for w in r[2]) for r in shown), default=999)
        cut = max((x[0] - y[0] for x, y in zip(rows, rows[1:])), default=1)
        check(f"zoom.mac.{name}.bar-{bar}", len(zooming) > 3 and all(r[0] > 0.9 for r in zooming[1:]) and worst < 4 and cut < 0.5,
              {"frames of the zoom": len(zooming), "most from its length": round(worst, 1), "largest drop of opacity": round(cut, 2), "lengths": [round(r[1]) for r in shown][:16]})
    return True


def on(a, tool, pointer, record):
    said = lambda: [json.loads(l) for l in a.log().splitlines() if l.startswith('{"event":"said"')]
    told = lambda: [s["settled"] for s in said() if "settled" in s]
    rec = lambda: [r for r in (json.loads(l) for l in open(record).read().splitlines() if l.endswith("}")) if r["k"] == "zoom"]
    events = lambda: [r for r in (json.loads(l) for l in open(record).read().splitlines() if l.endswith("}")) if r["k"] == "ev"]
    at = lambda v: (v["content"][2] / W, v["content"][0] - v["view"][0], v["content"][1] - v["view"][1])

    def settle(s=1.0):
        time.sleep(s)
        a.inspect.idle(6)

    def press(k):
        a.inspect.act(f"key-{k}")

    def post(events, wait=True):
        v = rec()[-1]["view"]["view"]
        pointer.move(v[0] + v[2] / 2, v[1] + v[3] / 2)
        c = [tool, *map(str, pointer.at), json.dumps(events)]
        return subprocess.run(c, check=True, timeout=30) if wait else subprocess.Popen(c)

    settle()
    s = told()
    check("zoom.mac.opens", len(s) == 1 and s[0]["zoom"] == "fit" and abs(s[0]["scale"] - 0.75) < 2e-3, s)
    asked = subprocess.run(["defaults", "read", "com.apple.universalaccess", "reduceMotion"], capture_output=True, text=True)
    print("NOTE zoom.mac: the system's reduceMotion is", asked.stdout.strip() or asked.stderr.strip()[-120:], flush=True)

    def scales(k):
        i = len(rec())
        press(k); settle()
        return sorted({round(at(f["view"])[0], 3) for f in rec()[i:]})

    a.inspect.call("reduced_motion", on=True)
    was = scales("m")
    a.inspect.call("reduced_motion", on=False)
    moves = scales("f")
    check("zoom.mac.reduced-motion", set(was) <= {0.75, 1.5} and len(moves) > 5, {"asked for": was, "not asked for": moves})
    for name, k, want in (("in", "m", 1.5), ("back-to-fit", "f", 0.75), ("in-again", "m", 1.5)):
        n, i = len(told()), len(rec())
        press(k); settle()
        sc = [at(f["view"])[0] for f in rec()[i:]]
        one_way = all(y >= x - 1e-4 for x, y in zip(sc, sc[1:])) or all(y <= x + 1e-4 for x, y in zip(sc, sc[1:]))
        new = told()[n:]
        check(f"zoom.mac.{name}", len(new) == 1 and abs(new[0]["scale"] - want) < 2e-3 and one_way and len({round(x, 3) for x in sc}) > 5,
              {"told": new, "frames": len(sc), "scales": [round(x, 3) for x in sc][:16]})
    before = at(rec()[-1]["view"])
    post(stroke(-60, -40)); settle(1.2)
    if at(rec()[-1]["view"]) == before:
        not_judged("zoom.mac.pans", "no posted stroke reached the view", {"at": before})
        return
    for name, d, want in (("right-down", (-900, -700), (432, 240)), ("left-up", (900, 700), (0, 0)), ("left-down", (0, -700), (0, 240)), ("right-up", (-900, 700), (432, 0))):
        n = len(told())
        post(stroke(*d)); settle(1.4)
        new = told()[n:]
        v = new[-1]["visible"] if new else {"x": -1, "y": -1}
        check(f"zoom.mac.pan-{name}", len(new) == 1 and abs(v["x"] - want[0]) < 0.5 and abs(v["y"] - want[1]) < 0.7, {"told": new})
    # A quick lift: it glides on, and is told once, at its end. The runner may hand over a whole stroke
    # at once, which has no speed: then again.
    def in_time(i):
        moved = [e["t"] for e in events()[i:] if e["phase"] in ("began", "moved") and not e["os_momentum"]]
        return bool(moved) and moved[-1] - moved[0] > 0.03
    for _ in range(4):
        n, i, j = len(told()), len(rec()), len(events())
        post(stroke(120, -60, steps=8, ms=8, rest=0)); settle(2.0)
        if in_time(j): break
        post(stroke(-900, 700)); settle(1.4)
    fr = [at(f["view"]) for f in rec()[i:]]
    went = math.hypot(fr[-1][1] - fr[0][1], fr[-1][2] - fr[0][2])
    if in_time(j):
        check("zoom.mac.glides", len(told()) - n == 1 and went > math.hypot(120, 60) + 10, {"told": told()[n:], "went, points": round(went, 1), "frames": len(fr)})
    else:
        not_judged("zoom.mac.glides", "the runner handed over each stroke at once", {"tries": 4})
    # Fingers that stay on it are no rest; it is told once they lift.
    n = len(told())
    held = stroke(60, 40, glide=False)
    post(held[:-1]); time.sleep(0.8)
    during = len(told()) - n
    post([[0, 0, 0, ENDED, 0]]); settle(0.8)
    check("zoom.mac.held", during == 0 and len(told()) - n == 1, {"told while held": during, "after the lift": told()[n:]})
    # A pan while a command is on its way: the zoom arrives and the pan stays.
    press("f"); settle(); press("m"); settle()
    n, c = len(told()), told()[-1]["center"]["x"]
    p = post(stroke(60, 30, steps=8, ms=8), wait=False)
    time.sleep(0.2); press("="); p.wait(20); settle(1.2)
    new = told()[n:]
    check("zoom.mac.pan-with-a-command", bool(new) and abs(new[-1]["scale"] - 1.875) < 2e-3 and new[-1]["center"]["x"] < c - 15, {"center was": c, "told": new})
    # The owner's findings (T643): Fit and 50% while a pan still moves, and at rest.
    def tail():
        with open(record, "rb") as f:
            f.seek(0, 2); f.seek(max(0, f.tell() - 20000))
            last = [l for l in f.read().decode(errors="replace").splitlines() if l.startswith("{") and l.endswith("}") and '"zoom"' in l]
        return json.loads(last[-1])["view"]["source"] if last else None
    for key, scale in (("f", None), ("5", 0.5)):
        for state, d, source in (("rest", (-120, -80), None), ("fling", (-120, -70), "Momentum"), ("far-return", (-1500, -1200), "EdgeReturn"), ("near-return", (1500, 1200), "EdgeReturn")):
            name = f"{'fit' if key == 'f' else '50'}-{state}"
            for _ in range(4):
                press("f"); settle(); press("2"); settle(1.2)
                if state == "fling":  # from the near corner, for room to glide in
                    post(stroke(1500, 1200)); settle(1.4)
                p = post(stroke(*d, steps=8 if state == "fling" else 20, rest=0 if state == "fling" else 0.1, glide=state != "rest"), wait=state == "rest")
                if state == "rest": settle(1.4)
                else: wait_for(lambda: tail() == source, 5, 0.004)
                i = len(rec()); press(key); settle(1.8)
                if state != "rest": p.wait(20)
                port = rec()[-1]["view"]["view"][2:]
                if judge(name, rec()[max(0, i - 1):], scale or min(port[0] / W, port[1] / H), source): break
            else:
                not_judged(f"zoom.mac.{name}", f"no command came while {source} moved the picture", {"tries": 4})
    # A glide that runs into an edge goes past it as what scrolls does, and comes back with it.
    for name, sign in (("far", -1), ("near", 1)):
        for _ in range(4):
            press("f"); settle(); press("2"); settle(1.2); post(stroke(-sign * 420, -sign * 220)); settle(1.4)
            i, j = len(rec()), len(events()); post(stroke(sign * 420, sign * 260, steps=10, rest=0)); settle(2.0)
            if in_time(j): break
        else:
            not_judged(f"zoom.mac.glide-into-{name}-edge", "the runner handed over each stroke at once", {"tries": 4}); continue
        wrong, most, by = 0.0, [0.0, 0.0], set()
        for f in rec()[i:]:
            v = f["view"]
            for k, l in enumerate((W, H)):
                end = l * 2 - v["view"][2 + k]; past = lambda o: o - min(max(o, 0), end)
                drawn, scrolled = past(v["view"][k] - v["content"][k]), past(v["offset"][k])
                most[k] = max(most[k], abs(scrolled)); wrong = max(wrong, abs(drawn - scrolled))
                if abs(scrolled) > 0.5: by.add(v["source"])
        check(f"zoom.mac.glide-into-{name}-edge", wrong < 0.6 and min(most) > 4 and "EdgeReturn" in by, {"most between them": round(wrong, 2), "past the edge": [round(m, 1) for m in most], "named": sorted(by)})
    lines = [l for l in a.log().splitlines() if "rror" in l or "panicked" in l]
    check("zoom.mac.log", not lines, {"errors": lines[:4]})


def canvas(work):
    """The focused canvas on the entries, as the preview opens it (apps/canvas/dev/focus-mac), seen just
    opened and not touched."""
    sock = bf.inspect_path(os.path.relpath(os.path.join(work, "f.sock"), KIT))
    log = os.path.join(OUT, "zoom-canvas.log")
    titles = ["Zoom view: a large picture", "Zoom view: a page", "Zoom view: a small picture"]
    env = dict(os.environ, KIT_INSPECT=sock, KIT_CANVAS_MODE="focus", KIT_CANVAS_DARK="0", KIT_CANVAS_CONTROL=os.path.relpath(os.path.join(work, "f.c"), KIT),
               KIT_CANVAS_STATE=os.path.join(work, "state.json"), TASK_TOOL=os.path.join(KIT, "..", "tools", "task"),
               KIT_CANVAS_FOCUS=json.dumps({"tid": "T1118", "folder": os.path.abspath(os.path.join(KIT, "..", "tasks")), "entries": titles}))
    with open(log, "w") as f:
        p = subprocess.Popen([bf.NODE, "packages/canvas/node/cli.mjs", "dev", "packages/components", "--size", "1000x660"], cwd=KIT, env=env, stdout=f, stderr=subprocess.STDOUT)
    try:
        text = lambda: open(log, errors="replace").read()
        drew = wait_for(lambda: '"first-frame"' in text() or p.poll() is not None, 60, 0.1) and p.poll() is None
        i = drew and bf.Inspect(sock)
        shown = drew and wait_for(lambda: find(i.tree(), "zoom-large"), 10, 0.2)
        check("zoom.mac.canvas-opens", bool(shown), {"drew": bool(drew), "log": None if shown else text()[-900:]})
        if shown:
            for name, wait in (("at-once", 0.3), ("after-2-s", 1.7)):
                time.sleep(wait)
                subprocess.run(["screencapture", "-x", os.path.join(OUT, f"zoom-canvas-{name}.png")], timeout=20)
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def main():
    os.chdir(KIT)  # the sockets' paths are from here
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    work = tempfile.mkdtemp(prefix="zv-", dir=os.path.join(KIT, "build"))
    a = None
    try:
        tools = {}
        for name, src in (("pointer", bf.POINTER_SRC), ("stroke", os.path.join(HERE, "swipe_stroke.swift"))):
            tools[name] = os.path.join(work, name)
            r = subprocess.run(["swiftc", "-O", "-o", tools[name], src], capture_output=True, text=True)
            if r.returncode:
                check("zoom.mac.helper", False, {"of": name, "error": r.stderr[-900:]})
                return 1
        record = os.path.join(OUT, "zoom-mac-frames.jsonl")
        a = Window(work, {"KIT_SCROLL_RECORD": record})
        hand = bf.MacPointer(tools["pointer"], a.p.pid)
        hand.run("activate", a.p.pid)
        on(a, tools["stroke"], hand, record)
        subprocess.run(["screencapture", "-x", os.path.join(OUT, "zoom-mac.png")], timeout=20)
    except Exception as e:
        check("zoom.mac.run", False, {"error": repr(e), "app": a and a.log()[-800:]})
    finally:
        if a:
            a.stop()
    try:
        canvas(work)
    except Exception as e:
        check("zoom.mac.canvas-opens", False, {"error": repr(e)})
    shutil.rmtree(work, ignore_errors=True)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
