#!/usr/bin/env python3
"""Scrolls the 10,000-row list under scripted input and reports, per script, every presented
frame that showed an empty row slot, the frame times, the waits for rows, CPU and memory
(docs/lists.md, "Measuring"). Runs inside a headless session (tests/lib/session.sh).

    tests/bench/lists.py [--tab big|template] [--size 800x600] [--mode sync|async]
                         [--single] [--scripts a,b] [--repeat N] [--out FILE]

Modes: `sync` (the default: a frame waits for rows it lacks), `async` (it shows them empty, as
before; KIT_ROWS_SYNC=0). Every run records the load average, since the build machine is shared.
"""
import argparse, json, os, statistics, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, RESULTS, RUN, centre, pointer, threads, thread_delta, pss_kb, loadavg  # noqa: E402

LIST = {"big": "big-list", "template": "big-list-template"}
FRAME_MS = 1000 / 60


def stats_ms(xs):
    if not xs:
        return None
    xs = sorted(xs)
    p95 = xs[min(len(xs) - 1, int(round(0.95 * (len(xs) - 1))))]
    return {"n": len(xs), "median": round(statistics.median(xs), 2), "p95": round(p95, 2), "max": round(xs[-1], 2)}


def analyse(rec, list_id):
    """Frames and waits of one recording, for the list with this id."""
    frames = rec["frames"]
    out = {"frames": len(frames)}
    blank, blank_rows, blank_ms, intervals, work = 0, 0, 0.0, [], []
    # The longest frames' work, each with where it falls in its stroke: the moving frame's number
    # since the list started moving after a pause (500 ms or more), and the ms since then.
    longest = []
    stroke_at, stroke_n = None, 0
    prev = None
    for f in frames:
        ls = [x for x in f["lists"] if x.get("id") == list_id]
        empty = sum(len(x["empty"]) for x in ls)
        moved = prev is not None and any(x.get("offset") != y.get("offset") for x in ls for y in prev["lists"] if y.get("id") == list_id)
        if moved:
            # Frames while the list moves; a pause between steps of a script is not a slow frame.
            dt = (f.get("started") or f["at"]) - (prev.get("started") or prev["at"])
            if dt < 500:
                intervals.append(dt)
            at = f.get("started") or f["at"]
            if stroke_at is None or dt >= 500:
                stroke_at, stroke_n = at, 0
            stroke_n += 1
            if f.get("update") is not None:
                w = f["update"] + (f.get("encode") or 0)
                work.append(w)
                off = [(x.get("offset"), y.get("offset")) for x in ls for y in prev["lists"] if y.get("id") == list_id]
                moved_by = next((round(a - b, 1) for a, b in off if isinstance(a, (int, float)) and isinstance(b, (int, float))), None)
                longest.append({"work": round(w, 2), "update": f.get("update"), "encode": f.get("encode"), "frame_in_stroke": stroke_n,
                                "ms_in_stroke": round(at - stroke_at, 1), "moved_by": moved_by, "empty": empty})
        if empty:
            blank += 1
            blank_rows = max(blank_rows, empty)
            if prev is not None:
                blank_ms += min(f["at"] - prev["at"], 100)
        prev = f
    out.update(blank_frames=blank, most_empty_rows=blank_rows, blank_ms=round(blank_ms, 1),
               frame_ms=stats_ms(intervals), frame_work_ms=stats_ms(work),
               over_budget=sum(1 for d in intervals if d > FRAME_MS * 1.5),
               longest_work=sorted(longest, key=lambda r: -r["work"])[:3])
    waits = [w["ms"] for w in rec["waits"]]
    out["waits"] = stats_ms(waits)
    out["unanswered"] = sum(1 for w in rec["waits"] if not w["answered"])
    out["breakdown"] = breakdown(rec)
    return out


def breakdown(rec):
    """Where the time goes from a range or rows event to its rows applied and drawn."""
    sent = {}
    for r in rec["ranges"]:
        sent.setdefault((r["first"], r["last"]), []).append(r["at"])
    applied = {b["seq"]: b["applied"] for b in rec["batches"] if b.get("applied")}
    frames = [f["at"] for f in rec["frames"]]
    stage = {"deliver": [], "render": [], "commit_encode": [], "to_backend": [], "queue_apply": [], "to_present": [], "total": []}
    rows_stage = {"deliver": [], "render_commit": [], "to_backend": [], "total": []}
    for t in rec["traces"]:
        tr = t["trace"]
        app = applied.get(t["seq"])
        pres = next((f for f in frames if app and f >= app), None)
        # A range event that did not change the window renders nothing; the commit that carries
        # its trace is the one the last range event of the batch caused.
        for first, last, recv in tr.get("ranges", [])[-1:]:
            cands = [s for s in sent.get((first, last), []) if s <= recv + 1]
            if not cands:
                continue
            s = max(cands)
            stage["deliver"].append(recv - s)
            if tr.get("commitStart"):
                stage["render"].append(tr["commitStart"] - recv)
                stage["commit_encode"].append(tr["flushed"] - tr["commitStart"])
            stage["to_backend"].append(t["submitted"] - tr["flushed"])
            if app:
                stage["queue_apply"].append(app - t["submitted"])
                if pres:
                    stage["to_present"].append(pres - app)
                    stage["total"].append(pres - s)
        for req, first, last, recv in tr.get("rows", []):
            w = next((w for w in rec["waits"] if w["first"] == first and w["last"] == last and w["at"] <= recv + 1), None)
            if not w:
                continue
            rows_stage["deliver"].append(recv - w["at"])
            rows_stage["render_commit"].append(tr["flushed"] - recv)
            rows_stage["to_backend"].append(t["submitted"] - tr["flushed"])
            rows_stage["total"].append(w["ms"])
    return {"range": {k: stats_ms(v) for k, v in stage.items()}, "rows": {k: stats_ms(v) for k, v in rows_stage.items()}}


# ------------------------------------------------------------------ scripts

def s_slow(a, x, y):
    pointer("move", int(x), int(y))
    pointer("swipe", 36, 150, 16)  # 36 points every 16 ms with the fingers down, then a slow coast
    time.sleep(1.5)


def s_wheel(a, x, y):
    pointer("move", int(x), int(y))
    for _ in range(40):
        pointer("scroll", 15)       # one wheel notch each
        time.sleep(0.05)
    time.sleep(1.0)


def fling(px):
    def run(a, x, y):
        pointer("move", int(x), int(y))
        for _ in range(3):
            pointer("swipe", px, 6, 8)
            time.sleep(2.5)         # the momentum runs out
    return run


def s_jump(a, x, y):
    for target in (200000, 40000, 250000, 1000, 120000):
        a.inspect.call("scroll", id=a.list_id, y=target)
        time.sleep(0.6)


def s_glide(a, x, y):
    # 1.5 s apart: a 300 ms glide's tail settles about 830 ms after it is asked for, and with
    # 1.2 s the pause before the next glide (370 to 390 ms) fell under analyse()'s 500 ms and was
    # read as the worst frame interval of every glide run (T422).
    for target in (180000, 20000, 260000):
        a.inspect.call("scroll", id=a.list_id, y=target, glide=300)
        time.sleep(1.5)


def s_pagedown(a, x, y):
    pointer("move", int(x), int(y))
    pointer("click")                # focus the window (a row press bumps its value; harmless)
    time.sleep(0.3)
    subprocess.run(["wtype", "-P", "Next", "-s", "3000", "-p", "Next"], timeout=10)
    time.sleep(0.8)


# The flings' names are kept for the history of results: they were named for 10, 20 and 40 points
# every 8 ms, when a finger's amount was taken for points but the renderer moved 12 times that
# (T369); the amounts are what the lists really moved then.
SCRIPTS = {"slow": s_slow, "wheel": s_wheel, "fling-1200": fling(120), "fling-2500": fling(240), "fling-5000": fling(480),
           "jump": s_jump, "glide": s_glide, "pagedown": s_pagedown}


def run_one(args, script):
    env = {"KIT_TRACE": "1"}
    if args.mode == "async":
        env["KIT_ROWS_SYNC"] = "0"
    if getattr(args, "cap", None) is not None:
        env["KIT_VLIST_MAX"] = str(args.cap)
    a = App(tab=args.tab, size=args.size, painter=args.painter, single=args.single, env=env, db=os.path.join(RUN, "lists.db"))
    a.list_id = LIST[args.tab]
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.probe({"op": "appearance", "dark": False})
        time.sleep(1.5)
        a.inspect.call("scroll", id=a.list_id, y=0)
        time.sleep(0.5)
        x, y = centre(a, a.list_id)
        load = loadavg()
        pid = a.p.pid
        t0 = threads(pid)
        a.inspect.call("lists", record=True)
        time.sleep(0.1)
        SCRIPTS[script](a, x, y)
        a.inspect.idle(3)
        rec = a.inspect.call("lists", record=False)
        t1 = threads(pid)
        secs = (rec["stopped"] - rec["started"]) / 1000
        cpu = thread_delta(pid, t0, t1)
        res = analyse(rec, a.list_id)
        res.update(script=script, load=load, seconds=round(secs, 2), pss_kb=pss_kb(pid),
                   cpu_ms_per_s={k: round(v / secs, 1) for k, v in sorted(cpu.items(), key=lambda kv: -kv[1])[:4]})
        st = a.probe({"op": "stats"})
        res["js_heap_mb"] = round(st["heapBytes"] / 1e6, 1)
        return res
    finally:
        a.stop()


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--tab", default="big", choices=list(LIST))
    ap.add_argument("--size", default="800x600")
    ap.add_argument("--mode", default="sync", choices=["sync", "async"])
    ap.add_argument("--painter", default="cpu")
    ap.add_argument("--single", action="store_true")
    ap.add_argument("--cap", type=int, default=None, help="most React rows mounted (KIT_VLIST_MAX; 0: no cap)")
    ap.add_argument("--scripts", default=",".join(SCRIPTS))
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    out = []
    for _ in range(args.repeat):
        for s in args.scripts.split(","):
            r = run_one(args, s)
            r.update(mode=args.mode, tab=args.tab, size=args.size, single=args.single)
            print(json.dumps({k: r[k] for k in ("script", "load", "frames", "blank_frames", "most_empty_rows", "blank_ms", "frame_ms", "frame_work_ms", "over_budget", "longest_work", "waits", "unanswered", "cpu_ms_per_s", "pss_kb", "js_heap_mb")}), flush=True)
            out.append(r)
    path = args.out or os.path.join(RESULTS, f"lists-{args.tab}-{args.mode}-{args.size}{'-single' if args.single else ''}.json")
    json.dump(out, open(path, "w"), indent=1)
    print("wrote", path)
