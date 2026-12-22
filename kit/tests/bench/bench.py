#!/usr/bin/env python3
"""Measures the demo inside a headless session (tests/lib/session.sh), as the proof did.

    tests/bench/bench.py --bundle apps/demo/dist/app.mjs --painter cpu|shipped --out FILE [--tests a,b]

Tests: startup, memory, interact, click, block, typing, idle, sizes. Each launch gets our
inspect interface (tree, actions, frame counter) and the demo's probe socket (apps/demo/src/probe.ts:
React and bridge counters, JS heap, timed writes). CPU per thread comes from /proc, so the
JavaScript thread and the drawing loop's thread are reported apart. Only Node is measured (D59).
"""
import argparse, json, os, random, statistics, string, subprocess, sys, threading, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App as KitApp, ROOT, RESULTS, NODE, BUNDLE, find, summary, threads, thread_delta, pss_kb, loadavg  # noqa: E402

CLK = os.sysconf("SC_CLK_TCK")


def App(args, **kw):
    return KitApp(painter=args.painter, bundle=args.bundle, single=args.single, **kw)


def acc(tree):
    return tree


def proc_cpu_ms(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) * 1000 / CLK


# ------------------------------------------------------------------ tests

def t_startup(args, res):
    runs = []
    for i in range(args.repeat):
        a = App(args, size="800x600")
        f = a.wait_first_frame()
        runs.append({"wall_ms": round(f["ms"] - a.spawn_ms, 1), "process_cpu_ms": f["processCpuMs"]})
        a.stop()
        time.sleep(0.3)
    res["startup"] = {"runs": runs, "wall_ms": summary([r["wall_ms"] for r in runs]), "cpu_ms": summary([r["process_cpu_ms"] for r in runs])}


def t_memory(args, res):
    out = {}
    for size in ("800x600", "1920x1080"):
        apps, totals = [], []
        for n in range(3):
            a = App(args, size=size, n=n)
            a.wait_first_frame()
            a.wait_sockets()
            apps.append(a)
            time.sleep(3)
            totals.append(sum(pss_kb(x.p.pid) for x in apps))
        st = apps[0].probe({"op": "gc"})
        out[size] = {
            "pss_kb_1": totals[0], "marginal_kb_2": totals[1] - totals[0], "marginal_kb_3": totals[2] - totals[1],
            "js_heap_bytes": st["heapBytes"], "rss_bytes_1": st["rssBytes"],
        }
        for a in apps:
            a.stop()
        time.sleep(0.5)
    res["memory"] = out


def timed_series(a, op, ids, pid):
    rows = []
    for i in ids:
        t0 = threads(pid)
        r = a.probe({"op": op, "id": i})
        t1 = threads(pid)
        r["thread_cpu_ms"] = thread_delta(pid, t0, t1)
        rows.append(r)
        time.sleep(0.12)
    return rows


def condense(rows):
    pick = lambda path: [eval_path(r, path) for r in rows]  # noqa: E731
    return {
        "write_to_frame_ms": summary(pick("writeToFrameMs")),
        "process_cpu_ms": summary(pick("processCpuMs")),
        "commit_phase_ms": summary(pick("delta.js.commitPhaseMs")),
        "bridge_ms": summary([r["delta"]["js"]["bridgeMs"] for r in rows]),
        "write_and_query_ms": summary(pick("writeAndQueryMs")),
        "commits": summary([r["delta"]["js"]["commits"] for r in rows]),
        "ops": summary([r["delta"]["js"]["ops"] for r in rows]),
        "bytes": summary([r["delta"]["js"]["bytes"] for r in rows]),
        "host_apply_us": summary([r["delta"]["host"].get("applyUs", 0) for r in rows]),
        "host_view_us": summary([r["delta"]["host"].get("viewUs", 0) for r in rows]),
        "host_views": summary([r["delta"]["host"].get("views", 0) for r in rows]),
        "host_built": summary([r["delta"]["host"].get("built", 0) for r in rows]),
        "row_renders": summary([sum(r["delta"]["rowRenders"].values()) for r in rows]),
        "thread_cpu_ms_median": {k: v for k, v in ((k, round(statistics.median([r["thread_cpu_ms"].get(k, 0) for r in rows]), 2)) for k in rows[-1]["thread_cpu_ms"]) if v > 0.005},
    }


def eval_path(r, path):
    for k in path.split("."):
        r = r[k]
    return r


def t_interact(args, res):
    a = App(args, tab="bench")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    rows = timed_series(a, "bench-bump", [((i * 7) % 20) + 1 for i in range(30)], a.p.pid)
    res["one_row_change_1000"] = condense(rows)
    res["one_row_change_1000"]["sample"] = rows[-1]
    a.action("tab-tasks")
    time.sleep(1.0)
    rows = timed_series(a, "toggle", [3] * 30, a.p.pid)
    res["toggle_task"] = condense(rows)
    res["toggle_task"]["sample"] = rows[-1]
    a.stop()


def t_click(args, res):
    """From an inspect `act` on the counter's button to the frame that shows the new count presented.
    Not a user's press latency: the renderer answers the act only once the frame of the press itself
    is presented (0.7 to 45 ms, median 23, on the remote build machine; T422), and the app's commit
    then waits for a frame of its own (median 20 ms more), each paced by the headless output's
    60 Hz. Hence a median near 55 ms with a minimum near 3. A press as a user makes it is
    threads.py's `press` (until the new state is in the tree)."""
    a = App(args, tab="basics")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    rts = []
    for i in range(30):
        a.probe({"op": "arm"})
        t = time.time() * 1000
        a.action("inc")
        r = a.probe({"op": "armed"}, timeout=10)
        rts.append(round(r["ms"] - t, 1))
        time.sleep(0.1)
    count = find(acc(a.tree()), "count")
    res["click_roundtrip_ms"] = summary(rts)
    res["click_roundtrip_ms"]["count_after"] = count.get("label") if count else None
    a.stop()


def t_block(args, res):
    a = App(args, tab="motion")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    samples = []
    t0 = time.time()
    holder = {}
    th = None
    while time.time() - t0 < 5.0:
        el = time.time() - t0
        if el >= 1.5 and th is None:
            th = threading.Thread(target=lambda: holder.setdefault("r", a.probe({"op": "block", "ms": 2000}, timeout=10)))
            th.start()
            holder["start"] = el
        try:
            samples.append((round(el, 2), a.frame()))
        except Exception as e:
            samples.append((round(el, 2), str(e)))
        time.sleep(0.1)
    th.join(5)
    s = holder["start"]
    before = [f for t, f in samples if 0.0 <= t <= 1.4 and isinstance(f, int)]
    during = [f for t, f in samples if s + 0.1 <= t <= s + 1.9 and isinstance(f, int)]
    res["js_block"] = {
        "frames_per_s_before": round((before[-1] - before[0]) / 1.4, 1) if len(before) > 1 else None,
        "frames_per_s_during_block": round((during[-1] - during[0]) / 1.8, 1) if len(during) > 1 else None,
        "block_reply": holder.get("r"),
        "samples": samples,
    }
    subprocess.run(["grim", os.path.join(RESULTS, f"motion-node-{args.painter}.png")], timeout=10)
    a.stop()


def t_typing(args, res):
    a = App(args, tab="basics")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.0)
    rnd = random.Random(7)
    text = "".join(rnd.choice(string.ascii_letters + string.digits) for _ in range(200))
    a.action("name", "focus")
    time.sleep(0.3)
    t = time.time()
    subprocess.run(["wtype", text], timeout=60)
    typed_s = time.time() - t
    time.sleep(1.5)
    tr = acc(a.tree())
    got = find(tr, "name").get("value", "")
    greet = find(tr, "greeting").get("label", "")
    lost = len(text) - len(got)
    res["typing_200"] = {
        "typed_in_s": round(typed_s, 2), "field_equals_typed": got == text, "field_len": len(got), "lost": lost,
        "react_state_matches": f"Hello, {text}!" in greet,
        "first_diff_at": next((i for i, (x, y) in enumerate(zip(text, got)) if x != y), None),
    }
    a.stop()


def t_idle(args, res):
    a = App(args, tab="basics")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(3)
    pid = a.p.pid
    t0, c0 = threads(pid), time.time()
    time.sleep(10)
    t1, c1 = threads(pid), time.time()
    dt = c1 - c0
    cpu = sum(v[1] for v in t1.values()) - sum(v[1] for k, v in t0.items() if k in t1)
    wake = sum(v[2] for v in t1.values()) - sum(v[2] for k, v in t0.items() if k in t1)
    res["idle"] = {"cpu_percent": round(cpu / (dt * 1000) * 100, 2), "wakeups_per_s": round(wake / dt, 1),
                   "by_thread_cpu_ms": thread_delta(pid, t0, t1), "threads": len(t1)}
    a.stop()


def t_sizes(args, res):
    sz = lambda p: os.path.getsize(p) if os.path.exists(p) else None  # noqa: E731
    res["sizes"] = {
        "addon_bytes": sz(os.environ.get("KIT_ADDON") or os.path.join(ROOT, "target", "addon", "kit_node_host.node")),
        "bundle_bytes": sz(args.bundle),
        "runtime_bytes": sz(os.path.realpath(NODE)),
    }


TESTS = {"startup": t_startup, "memory": t_memory, "interact": t_interact, "click": t_click, "block": t_block,
         "typing": t_typing, "idle": t_idle, "sizes": t_sizes}

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--bundle", default=BUNDLE)
    ap.add_argument("--single", action="store_true", help="the Linux single-context variant")
    ap.add_argument("--painter", default="cpu", choices=["cpu", "shipped"])
    ap.add_argument("--tests", default=",".join(TESTS))
    ap.add_argument("--repeat", type=int, default=7)
    ap.add_argument("--out")
    args = ap.parse_args()
    res = {"runtime": "node", "bundle": args.bundle, "painter": args.painter, "single": args.single, "load_before": loadavg()}
    for t in args.tests.split(","):
        try:
            TESTS[t](args, res)
        except Exception as e:  # keep going: a partial result is still useful
            res[t + "_error"] = repr(e)[:2000]
        print(f"# {t} done", file=sys.stderr)
    res["load_after"] = loadavg()
    text = json.dumps(res, indent=1, ensure_ascii=False)
    if args.out:
        open(args.out, "w").write(text)
    print(json.dumps({k: v for k, v in res.items() if k not in ("startup",)}, ensure_ascii=False, default=str)[:6000])
