#!/usr/bin/env python3
"""Threading models compared on the same scripts (docs/threads.md): the app's JavaScript on the
interface thread (the default), in a worker, and in Node's main thread with the drawing loop on a
thread of the backend's own (`--single`, Linux). Runs inside a headless session (tests/lib/session.sh).

Scripts, on tests/bench/threads/main.tsx:
  press      a click that changes state: time until the new state is in the core's tree
  slow-50    the same with a 50 ms handler; slow-500 with a 500 ms one
  stall-*    a scroll-bar jump in each list right after a 500 ms handler starts: how long frames
             stop (the React list waits for its rows; the template list does not)
  text       typing into a controlled field: how long the field shows text the app's state does
             not hold yet (the field runs ahead), plain and during a 500 ms handler
  resize     the window's size changes: time until the layout follows
  momentum-* a fling in the template list, the script stalling 50 or 500 ms in the middle of it
  spinner-*  the same stalls with only a spinner turning
Each reports the frames drawn meanwhile (their own work: update plus encode) and the load.
    tests/bench/threads.py [--repeat N] [--out FILE]"""
import argparse, json, os, statistics, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kitapp import App, NODE, RESULTS, RUN, centre, find, loadavg, pointer  # noqa: E402
import lists  # noqa: E402

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
BUNDLE = os.path.join(RUN, "threads.mjs")


def build():
    subprocess.run([NODE, os.path.join(KIT, "packages", "react", "node", "cli.mjs"), "build", "--entry", "tests/bench/threads/main.tsx",
                    "--out", BUNDLE, "--css", "tests/bench/threads/app.css"], cwd=KIT, check=True, capture_output=True, timeout=120)


def label(a, id):
    n = find(a.tree(), id)
    return n and n.get("label")


def until(f, limit=3.0):
    """Seconds until f() is true (polled), or None."""
    t0 = time.time()
    while time.time() - t0 < limit:
        if f():
            return time.time() - t0
        time.sleep(0.002)
    return None


def stats(xs):
    xs = [x for x in xs if x is not None]
    if not xs:
        return None
    xs = sorted(xs)
    return {"n": len(xs), "median": round(statistics.median(xs), 1), "p95": round(xs[min(len(xs) - 1, int(len(xs) * 0.95))], 1), "max": round(xs[-1], 1)}


def frames_of(rec):
    fs = rec.get("frames", [])
    work = [f["update"] + (f.get("encode") or 0) for f in fs if f.get("update") is not None]
    starts = [f.get("started") or f["at"] for f in fs]
    gaps = [b - a for a, b in zip(starts, starts[1:])]
    return {"frames": len(fs), "work_ms": stats(work), "longest_gap_ms": round(max(gaps), 1) if gaps else None}


def record(a, fn):
    a.inspect.call("lists", record=True)
    out = fn()
    a.inspect.idle(3)
    rec = a.inspect.call("lists", record=False)
    out.update(frames_of(rec))
    return out, rec


def s_press(a, button):
    def run():
        before = label(a, "count")
        x, y = centre(a, button)
        pointer("move", int(x), int(y))
        pointer("click")
        t = until(lambda: label(a, "count") != before)
        return {"state_ms": t and round(t * 1000, 1)}
    return record(a, run)[0]


def s_stall(a, list_id):
    """A jump in a list while a 500 ms handler runs: the time from the request to the first frame
    that shows the list at its new place."""
    def run():
        x, y = centre(a, "slow-500")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.05)                      # the handler is running
        t0 = time.time() * 1000
        a.inspect.call("scroll", id=list_id, y=150000)
        time.sleep(1.2)
        return {"asked_at": t0}
    out, rec = record(a, run)
    res = lists.analyse(rec, list_id)
    t0 = out.pop("asked_at")
    shown = next((f["at"] for f in rec["frames"] if f["at"] >= t0 and any(l["id"] == list_id and l["offset"] >= 149000 for l in f["lists"])), None)
    out.update(shown_after_ms=shown and round(shown - t0, 1), blank_frames=res["blank_frames"], waits=res["waits"])
    return out


def s_later(a, n, scroll):
    """A script that stalls n ms, 300 ms after a press (a timer), while the template list glides
    after a fling (scroll) or while only the spinner turns: the longest time between frames, and
    for the scroll the largest step of the list between two frames (a stalled momentum resumes
    where it stopped, or jumps to where it would have been)."""
    if not scroll:
        a.action("spin")
        time.sleep(0.3)
    def run():
        x, y = centre(a, f"later-{n}")
        pointer("move", int(x), int(y))
        pointer("click")
        if scroll:
            lx, ly = centre(a, "tlist")
            pointer("move", int(lx), int(ly))
            pointer("swipe", 40, 6, 8)
        time.sleep(2.0)
        if not scroll:
            a.action("spin")
        return {}
    out, rec = record(a, run)
    if scroll:
        offs = [l["offset"] for f in rec["frames"] for l in f["lists"] if l["id"] == "tlist"]
        steps = [abs(b - c) for c, b in zip(offs, offs[1:])]
        out.update(largest_step_px=round(max(steps), 1) if steps else None, travelled_px=round(offs[-1] - offs[0], 1) if offs else None)
    return out


def s_text(a, slow):
    """Typing into a controlled field: the field's own text (as drawn, from the accessibility tree)
    against the app's state (echoed in a text beside it)."""
    def run():
        x, y = centre(a, "field")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.3)
        if slow:
            a.action("slow-500")              # the handler runs; the field keeps the focus
        word = "frames"
        ahead, t0, caught = [], time.time(), None
        subprocess.Popen(["wtype", "-d", "30", word])
        while time.time() - t0 < 2.0:
            t = a.tree()
            f, e = find(t, "field"), find(t, "echo")
            shown = (f or {}).get("value") or ""
            held = ((e or {}).get("label") or "").removeprefix("Echo ")
            ahead.append(shown != held)
            if held.endswith(word) and caught is None:
                caught = time.time() - t0
            time.sleep(0.005)
        return {"app_has_text_ms": caught and round(caught * 1000), "samples_field_ahead": f"{sum(ahead)}/{len(ahead)}"}
    return record(a, run)[0]


def s_resize(a):
    """The window is made smaller: the time until the layout follows (an element as wide as the
    window). Layout is the core's and the backend's in both models; nothing waits for the app."""
    def run():
        bar = lambda: a.inspect.call("drawn", ids=["bar"])["bar"]["bounds"][2]
        before = bar()
        crit = f"[pid={a.p.pid}]"
        subprocess.run(["swaymsg", "-q", crit, "floating", "enable"], timeout=5)
        subprocess.run(["swaymsg", "-q", crit, "resize", "set", "width", "700", "px", "height", "560", "px"], timeout=5)
        t = until(lambda: bar() != before)
        after = bar()
        subprocess.run(["swaymsg", "-q", crit, "resize", "set", "width", "900", "px", "height", "700", "px"], timeout=5)
        return {"layout_follows_ms": t and round(t * 1000, 1), "width": [before, after]}
    return record(a, run)[0]


MODELS = {"interface": {"KIT_THREAD": "interface"}, "worker": {"KIT_THREAD": "worker"}, "single": {}}


def run_model(model):
    env = {"KIT_LIST_TRACE": "1", **MODELS[model]}
    a = App(bundle=BUNDLE, size="900x700", single=model == "single", env=env)
    out = []
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.5)
        for name, fn in (("press", lambda: s_press(a, "press")), ("slow-50", lambda: s_press(a, "slow-50")),
                         ("slow-500", lambda: s_press(a, "slow-500")), ("stall-react-list", lambda: s_stall(a, "rlist")),
                         ("stall-template-list", lambda: s_stall(a, "tlist")), ("text", lambda: s_text(a, False)),
                         ("text-during-500", lambda: s_text(a, True)), ("resize", lambda: s_resize(a)),
                         ("momentum-50", lambda: s_later(a, 50, True)), ("momentum-500", lambda: s_later(a, 500, True)),
                         ("spinner-50", lambda: s_later(a, 50, False)), ("spinner-500", lambda: s_later(a, 500, False))):
            load = loadavg()[0]
            r = fn()
            r.update(script=name, model=model, load=load)
            print(json.dumps(r), flush=True)
            out.append(r)
            a.inspect.idle(3)
    finally:
        a.stop()
    return out


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--out", default=os.path.join(RESULTS, "threads.json"))
    ap.add_argument("--models", default="interface,worker,single")
    args = ap.parse_args()
    build()
    out = []
    for _ in range(args.repeat):
        for model in args.models.split(","):
            out += run_model(model)
    json.dump(out, open(args.out, "w"), indent=1)
