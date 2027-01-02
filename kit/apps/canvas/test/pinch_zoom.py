"""A pinch on the canvas keeps to the screen and stops when the fingers do (T3229).

The canvas in dev mode under our compositor, headless with its test input, is pinched by more steps than
can be drawn. Measured from the frames the renderer records (inspect `lists`): how
many frames the steps took, how many were drawn after the last step, and how long after it the window
stood still.

The check: after the last step the canvas commits at most what was on its way and what came
meanwhile, the scale is the pinch's, and the entry was not drawn anew for any step.

    python3 apps/canvas/test/pinch_zoom.py             # the check (part canvas-pinch)
    python3 apps/canvas/test/pinch_zoom.py --measure   # figures for the Trash's page and a plain one

Run from kit/; the compositor's binary as for the painter's check (painter.py)."""
import json, math, os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pan import Canvas, walk  # noqa: E402
import flick  # noqa: E402

LARGE = "Trash in the dock (T2884): large"
# The focused canvas, which is what a design round opens: its entries, and a task's thread beside them.
TASKS = os.path.join(KIT, "..", "tasks")
# What dev/focus-mac points the canvas at.
FOLDERS = [KIT, *(os.path.join(KIT, "..", d) for d in ("apps", "desktop/apps", "tools/tasks"))]
PLAIN = "Code examples/Select"
# The check's own page (test/pinch), which counts how often it was drawn.
CHECKED, CHECKED_FOLDER = "Pinch pictures", os.path.join(HERE, "pinch")
# The check sends its steps faster than a fast machine draws them; the figures are at a trackpad's pace.
STEPS, EVERY_S, FASTER_S, SPREAD = 60, 0.008, 0.002, 2.0


def median(values):
    return sorted(values)[len(values) // 2] if values else 0


def pinch(ctl, steps, to, every):
    """`steps` changes of a pinch that spreads to `to`, `every` seconds apart; the wall time of the last."""
    def send(phase, **h):
        r = ask(ctl, dict(cmd="test_pinch", phase=phase, time_us=int(time.monotonic() * 1e6), **h))
        if not r.get("ok"):
            raise RuntimeError(f"test_pinch: {r}")

    send("begin", fingers=2)
    for i in range(1, steps + 1):
        time.sleep(every)
        send("change", scale=1 + (to - 1) * i / steps)
    last = time.time() * 1000
    send("end")
    return last


def present(c, id):
    try:
        return c.node(id)
    except (OSError, RuntimeError):
        return None


def settle(c, quiet=1.0, most=60):
    """Waits until no batch has reached the window for `quiet` seconds."""
    end, last, since = time.time() + most, None, time.time()
    while time.time() < end:
        now = c.call("frames")
        if now != last:
            last, since = now, time.time()
        elif time.time() - since >= quiet:
            return
        time.sleep(0.1)


def shown(c):
    ns = c.nodes()
    label = next((n.get("label") for n in walk(c.node("scale", ns).get("children") or []) if n.get("role") == "text"), None)
    return {"zoom": label, "page": c.node("canvas-frame", ns)["bounds"]}


def text_of(c, id):
    n = present(c, id)
    return n and next((m.get("label") for m in walk(n) if m.get("role") == "text"), None)


def run(entry, folders=None, every=EVERY_S, tid="T2884"):
    work = tempfile.mkdtemp(prefix="kit-canvas-pinch-")
    flick.OUTPUT, flick.SCALE = (1600, 1000), int(os.environ.get("PINCH_SCALE", "2"))
    comp, log, log_path, rt, ctl = flick.start(work, "pz", os.environ.get("PINCH_RENDERER", "pixman"))
    c = None
    try:
        focus = json.dumps({"tid": tid, "folder": os.path.abspath(TASKS), "entries": [entry]})
        c = Canvas(work=work, folders=folders or FOLDERS, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="pz", KIT_CANVAS_MODE="focus", KIT_CANVAS_FOCUS=focus)
        if not wait_for(lambda: present(c, "canvas-frame"), 120, 0.5):
            said = [n.get("label") for n in walk(c.call("tree") or []) if n.get("role") == "text"] if present(c, "focus-thread") else None
            raise RuntimeError(f"{entry} is not shown; texts: {said and said[:8]}; log: " + open(c.log, errors="replace").read()[-3000:])
        settle(c, 2)
        w = wait_for(lambda: flick.the_window(ctl), 20)
        stage = c.node("canvas-stage")["bounds"]
        x, y = w["x"] + stage[0] + stage[2] / 2, w["y"] + stage[1] + stage[3] / 2
        ask(ctl, {"cmd": "test_motion", "x": x + 1, "y": y})
        ask(ctl, {"cmd": "test_motion", "x": x, "y": y})
        time.sleep(0.5)
        before = shown(c)
        draws = text_of(c, "pinch-draws")
        c.call("lists", record=True)
        start = time.time() * 1000
        last = pinch(ctl, STEPS, SPREAD, every)
        settle(c, 2)
        rec = c.call("lists", record=False)
        after = shown(c)
        frames = rec["frames"]
        after_last = [f for f in frames if f["at"] > last]
        commits_after_last = sum(b["submitted"] > last for b in rec["batches"])
        return {
            "before": before, "after": after,
            "frames": len(frames), "batches": len(rec["batches"]),
            "frames_after_last": len(after_last), "commits_after_last": commits_after_last,
            "drawn_anew": draws and int(text_of(c, "pinch-draws")) - int(draws),
            "still_ms_after_last": round(max([f["at"] for f in frames], default=last) - last),
            "sending_ms": round(last - start),
            "update_ms": round(median([f["update"] for f in frames]), 1),
            "view_ms": round(median([f["view"] for f in frames]), 1),
            "encode_ms": round(median([f["encode"] for f in frames]), 1),
            "log": c.log,
        }
    finally:
        if c:
            c.stop()
        flick.stop(comp, log, log_path)


def measure():
    for name, entry in (("large", LARGE), ("plain", PLAIN)):
        if os.environ.get("PINCH_ONLY", name) != name:
            continue
        r = run(entry)
        lines = [l for l in open(r.pop("log"), errors="replace") if l.startswith("PZ ")]
        print(f"FIGURES {os.environ.get('PINCH_NAME', '')} {name} " + json.dumps(r), flush=True)
        sums = {}
        for l in lines:
            _, kind, ms = l.split()
            sums.setdefault(kind, []).append(float(ms))
        for kind, v in sums.items():
            print(f"  {kind}: {len(v)} times, median {median(v):.1f} ms, total {sum(v):.0f} ms", flush=True)


def verdict():
    r = run(CHECKED, [CHECKED_FOLDER], FASTER_S, "T3229")
    r.pop("log")
    zoomed = r["after"]["page"][2] / r["before"]["page"][2]
    check("canvas-pinch.final-scale", r["before"]["zoom"] == "100%" and r["after"]["zoom"] == f"{round(SPREAD * 100)}%" and abs(zoomed - SPREAD) < 0.01, r)
    # The step on its way as the fingers stop, and the one with what came during it.
    check("canvas-pinch.still-when-the-fingers-stop", r["commits_after_last"] <= 3, r)
    check("canvas-pinch.page-not-drawn-anew", r["drawn_anew"] == 0, r)


if __name__ == "__main__":
    if not os.path.exists(COMPOSITOR):
        # The workflow has the binary on arm64 (kit.yml): there a missing one is a fault.
        is_fault = os.environ.get("GITHUB_ACTIONS") == "true" and os.uname().machine == "aarch64"
        check("canvas-pinch", False, "no compositor") if is_fault else print("UNJUDGED canvas-pinch: no compositor", flush=True)
    elif "--measure" in sys.argv:
        measure()
    else:
        verdict()
    sys.exit(len(failures))
