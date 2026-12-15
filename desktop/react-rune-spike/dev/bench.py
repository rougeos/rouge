#!/usr/bin/env python3
"""Measures the React-on-Rune demo inside a sway session (dev/session.sh), after the method of
desktop/bench and the Rune proof's ts_probe.py.

    dev/bench.py --runtime node|bun --bundle dist/app.mjs --painter cpu|shipped --out FILE [--tests a,b]

Tests: startup, memory, interact, click, block, typing, idle, sizes. Each launch gets Rune's
inspect socket (tree, actions, frame counter) and the app's probe socket (app/src/probe.ts:
React and bridge counters, JS heap, timed writes). CPU per thread comes from /proc, so the
JavaScript thread and Rune's main thread are reported apart.
"""
import argparse, json, os, random, socket, statistics, string, subprocess, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
from rune_inspect import call  # noqa: E402

RUNTIMES = {"node": "/opt/node-v26.15.0/bin/node", "bun": "/opt/bun-v1.4.5/bun"}
RUN = os.path.join(ROOT, "run")
os.makedirs(RUN, exist_ok=True)
CLK = os.sysconf("SC_CLK_TCK")


def probe(path, req, timeout=30):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    s.connect(path)
    s.sendall((json.dumps(req) + "\n").encode())
    buf = b""
    while b"\n" not in buf:
        c = s.recv(1 << 20)
        if not c:
            break
        buf += c
    s.close()
    return json.loads(buf.split(b"\n", 1)[0])


def threads(pid):
    out = {}
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            st = open(f"/proc/{pid}/task/{tid}/stat").read()
            name = st[st.index("(") + 1:st.rindex(")")]
            cpu_ns = int(open(f"/proc/{pid}/task/{tid}/schedstat").read().split()[0])
            cs = 0
            for line in open(f"/proc/{pid}/task/{tid}/status"):
                if "ctxt_switches" in line:
                    cs += int(line.split()[1])
            out[int(tid)] = (name, cpu_ns / 1e6, cs)
        except (FileNotFoundError, ProcessLookupError, ValueError):
            pass
    return out


def thread_delta(pid, a, b):
    """CPU ms by thread group: 'rune-main' (the main thread), 'js' (the busiest other), rest by name."""
    groups = {}
    for tid, (name, cpu, _) in b.items():
        d = cpu - a.get(tid, (name, 0, 0))[1]
        key = "rune-main" if tid == pid else name
        groups[key] = round(groups.get(key, 0) + d, 2)
    return groups


def pss_kb(pid):
    for line in open(f"/proc/{pid}/smaps_rollup"):
        if line.startswith("Pss:"):
            return int(line.split()[1])


def proc_cpu_ms(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) * 1000 / CLK


class App:
    def __init__(self, args, tab="basics", size="1000x760", n=0, env=None):
        self.insp = os.path.join(RUN, f"inspect-{n}.sock")
        self.prob = os.path.join(RUN, f"probe-{n}.sock")
        for p in (self.insp, self.prob):
            if os.path.exists(p):
                os.remove(p)
        e = dict(os.environ, DEMO_TAB=tab, DEMO_DB=os.path.join(RUN, "bench.db"), RR_PROBE=self.prob, DO_NOT_TRACK="1")
        if args.painter == "cpu":
            e["RUNE_CPU_FIRST"] = "only"
        else:
            e.pop("RUNE_CPU_FIRST", None)
        e.update(env or {})
        self.err_path = os.path.join(RUN, f"app-{n}.err")
        self.err = open(self.err_path, "w")
        cmd = [RUNTIMES[args.runtime], os.path.join(HERE, "launch.mjs"), "--bundle", args.bundle, "--size", size, "--", "--inspect-socket", self.insp]
        self.spawn_ms = time.time() * 1000
        self.p = subprocess.Popen(cmd, cwd=ROOT, env=e, stdout=subprocess.DEVNULL, stderr=self.err)
        self.first = None

    def wait_first_frame(self, timeout=20):
        end = time.time() + timeout
        while time.time() < end:
            for line in open(self.err_path):
                if '"first-frame"' in line:
                    self.first = json.loads(line)
                    return self.first
            if self.p.poll() is not None:
                raise RuntimeError("app exited: " + open(self.err_path).read()[-2000:])
            time.sleep(0.002)
        raise RuntimeError("no first frame: " + open(self.err_path).read()[-2000:])

    def wait_sockets(self, timeout=10):
        end = time.time() + timeout
        while time.time() < end and not (os.path.exists(self.insp) and os.path.exists(self.prob)):
            time.sleep(0.01)

    def tree(self):
        r, _ = call(self.insp, "tree", {})
        return r["result"]

    def action(self, key, action="click"):
        rev = self.tree()["revision"]
        r, _ = call(self.insp, "action", {"revision": rev, "key": key, "action": action})
        return r

    def frame(self):
        r, _ = call(self.insp, "hello", timeout=3)
        return r["result"]["frame"]

    def probe(self, req, timeout=30):
        return probe(self.prob, req, timeout)

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()


def find(node, key):
    if isinstance(node, dict):
        if node.get("key") == key:
            return node
        for c in node.get("children", []):
            r = find(c, key)
            if r:
                return r
    return None


def acc(tree):
    return tree["tree"]["accessibility"]


def summary(xs):
    xs = sorted(xs)
    return {"n": len(xs), "min": xs[0], "median": statistics.median(xs), "max": xs[-1]}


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
        "rune_apply_us": summary([r["delta"]["host"].get("applyUs", 0) for r in rows]),
        "rune_view_us": summary([r["delta"]["host"].get("viewUs", 0) for r in rows]),
        "rune_views": summary([r["delta"]["host"].get("views", 0) for r in rows]),
        "rune_built": summary([r["delta"]["host"].get("built", 0) for r in rows]),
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
    a = App(args, tab="basics")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    rts = []
    for i in range(30):
        a.probe({"op": "arm"})
        rev = a.tree()["revision"]
        t = time.time() * 1000
        call(a.insp, "action", {"revision": rev, "key": "inc", "action": "click"})
        r = a.probe({"op": "armed"}, timeout=10)
        rts.append(round(r["ms"] - t, 1))
        time.sleep(0.1)
    count = find(acc(a.tree()), "count")
    res["click_roundtrip_ms"] = summary(rts)
    res["click_roundtrip_ms"]["count_after"] = count.get("name") if count else None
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
    subprocess.run(["grim", os.path.join(ROOT, "results", f"motion-{args.runtime}-{args.painter}.png")], timeout=10)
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
    greet = find(tr, "greeting").get("name", "")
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
        "addon_bytes": sz(os.path.join(ROOT, "rune_react_host.node")),
        "bundle_bytes": sz(os.path.join(ROOT, args.bundle)),
        "runtime_bytes": sz(os.path.realpath(RUNTIMES[args.runtime])),
    }


TESTS = {"startup": t_startup, "memory": t_memory, "interact": t_interact, "click": t_click, "block": t_block,
         "typing": t_typing, "idle": t_idle, "sizes": t_sizes}

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--runtime", default="node", choices=list(RUNTIMES))
    ap.add_argument("--bundle", default="dist/app.mjs")
    ap.add_argument("--painter", default="cpu", choices=["cpu", "shipped"])
    ap.add_argument("--tests", default=",".join(TESTS))
    ap.add_argument("--repeat", type=int, default=7)
    ap.add_argument("--out")
    args = ap.parse_args()
    res = {"runtime": args.runtime, "bundle": args.bundle, "painter": args.painter, "load_before": open("/proc/loadavg").read().split()[:3]}
    for t in args.tests.split(","):
        try:
            TESTS[t](args, res)
        except Exception as e:  # keep going: a partial result is still useful
            res[t + "_error"] = repr(e)[:2000]
        print(f"# {t} done", file=sys.stderr)
    res["load_after"] = open("/proc/loadavg").read().split()[:3]
    text = json.dumps(res, indent=1, ensure_ascii=False)
    if args.out:
        open(args.out, "w").write(text)
    print(json.dumps({k: v for k, v in res.items() if k not in ("startup",)}, ensure_ascii=False, default=str)[:6000])
