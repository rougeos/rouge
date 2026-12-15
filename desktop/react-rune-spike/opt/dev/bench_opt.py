#!/usr/bin/env python3
"""The optimisation round's benchmark driver: the proof's dev/bench.py method, with the command
line, environment and configuration of each variant taken from opt/dev/variants.py.

    opt/dev/bench_opt.py --variant node --config default|single --tests startup,memory,interact,heavy,idle,sizes
                         [--repeat 7] [--sizes 800x600] [--apps 3] [--out FILE]

Configurations, as in desktop/bench: `default` runs the variant as it is; `single` pins the whole
process to one CPU (taskset -c 3) and sets MALLOC_ARENA_MAX=1 (and LP_NUM_THREADS=0).

Everything from the proof's driver is reused (rune_inspect, the probe protocol, /proc readings);
what is added: per-thread CPU at the first frame, start-up marks (RR_MARKS), an smaps breakdown of
the first app, the heavier interactions (filter 1,000 rows, first render of 300 components) and
component execution counts.
"""
import argparse, json, os, statistics, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))  # the spike folder (opt/dev/..)
sys.path.insert(0, os.path.join(ROOT, "dev"))
sys.path.insert(0, HERE)
import bench as B  # noqa: E402  (the proof's dev/bench.py)
from variants import VARIANTS, CONFIGS, expand  # noqa: E402
from smaps import breakdown  # noqa: E402

RUN = os.path.join(ROOT, "run")
os.makedirs(RUN, exist_ok=True)


class App(B.App):
    """Same as the proof's App, but the command and environment come from the variant."""

    def __init__(self, args, tab="basics", size="1000x760", n=0, env=None):
        self.insp = os.path.join(RUN, f"inspect-{n}.sock")
        self.prob = os.path.join(RUN, f"probe-{n}.sock")
        for p in (self.insp, self.prob):
            if os.path.exists(p):
                os.remove(p)
        v, c = args.v, args.c
        e = dict(os.environ, DEMO_TAB=tab, DEMO_DB=os.path.join(RUN, "bench.db"), RR_PROBE=self.prob, DO_NOT_TRACK="1",
                 RR_MARKS="1", RUNE_CPU_FIRST="only")
        if args.painter == "shipped":
            e.pop("RUNE_CPU_FIRST", None)
        e.update(c.get("env", {}))
        e.update(expand(v.get("env", {})))
        e.update(env or {})
        self.err_path = os.path.join(RUN, f"app-{n}.err")
        self.err = open(self.err_path, "w")
        bundle = args.bundle or v.get("bundle", "dist-opt/app.mjs")
        cmd = c.get("prefix", []) + expand(v["cmd"]) + ["--bundle", bundle, "--size", size, "--", "--inspect-socket", self.insp]
        self.spawn_ms = time.time() * 1000
        self.p = subprocess.Popen(cmd, cwd=ROOT, env=e, stdout=subprocess.DEVNULL, stderr=self.err)
        self.first = None
        self.first_threads = None

    def wait_first_frame(self, timeout=30):
        end = time.time() + timeout
        while time.time() < end:
            for line in open(self.err_path):
                if '"first-frame"' in line:
                    self.first_threads = B.threads(self.p.pid)
                    self.first = json.loads(line)
                    return self.first
            if self.p.poll() is not None:
                raise RuntimeError("app exited: " + open(self.err_path).read()[-2000:])
            time.sleep(0.002)
        raise RuntimeError("no first frame: " + open(self.err_path).read()[-2000:])

    def marks(self):
        out = []
        for line in open(self.err_path):
            if line.startswith('{"event":"mark"'):
                m = json.loads(line)
                m["t"] = round(m["ms"] - self.spawn_ms, 1)
                out.append(m)
        return out


B.App = App


def thread_delta(pid, a, b):
    """CPU ms by thread name; the process's main thread is "main" (Rune's in the proof's design,
    the app's JavaScript in the any-thread and embedded designs)."""
    groups = {}
    for tid, (name, cpu, _) in b.items():
        d = cpu - a.get(tid, (name, 0, 0))[1]
        key = "main" if tid == pid else name
        groups[key] = round(groups.get(key, 0) + d, 2)
    return groups


B.thread_delta = thread_delta
summary = B.summary


def load():
    return open("/proc/loadavg").read().split()[:3]


def t_startup(args, res):
    runs = []
    for i in range(args.repeat + 1):  # the first launch warms caches and is discarded
        a = App(args, size="800x600")
        f = a.wait_first_frame()
        a.wait_sockets()
        try:
            rune = {k: round(v - a.spawn_ms, 1) for k, v in a.probe({"op": "marks"}, timeout=5).items()}
        except Exception as e:  # an addon without the marks request
            rune = {"error": repr(e)[:200]}
        by = {}
        for tid, (name, cpu, _) in a.first_threads.items():
            key = "main" if tid == a.p.pid else name
            by[key] = round(by.get(key, 0) + cpu, 1)
        r = {"wall_ms": round(f["ms"] - a.spawn_ms, 1), "process_cpu_ms": f["processCpuMs"],
             "threads_cpu_ms": round(sum(v[1] for v in a.first_threads.values()), 1), "by_thread": by,
             "marks": [{k: m[k] for k in ("name", "t", "thr", "proc")} for m in a.marks()], "rune_marks": rune, "load": load()[0]}
        if i > 0:
            runs.append(r)
        a.stop()
        time.sleep(0.3)
    res["startup"] = {"runs": runs, "wall_ms": summary([r["wall_ms"] for r in runs]),
                      "cpu_ms": summary([r["process_cpu_ms"] for r in runs]),
                      "threads_cpu_ms": summary([r["threads_cpu_ms"] for r in runs])}


def t_memory(args, res):
    out = {}
    for size in args.sizes.split(","):
        apps, totals, loads = [], [], []
        for n in range(args.apps):
            a = App(args, size=size, n=n, tab=args.mem_tab)
            a.wait_first_frame()
            a.wait_sockets()
            apps.append(a)
            time.sleep(3)
            totals.append(sum(B.pss_kb(x.p.pid) for x in apps))
            loads.append(load()[0])
        st = apps[0].probe({"op": "gc"})
        r = {"pss_kb": totals, "pss_kb_1": totals[0], "loads": loads,
             "js_heap_bytes": st["heapBytes"], "rss_bytes_1": st["rssBytes"],
             "threads_1": len(os.listdir(f"/proc/{apps[0].p.pid}/task")),
             "smaps_1": breakdown(apps[0].p.pid)}
        for k in range(1, len(totals)):
            r[f"marginal_kb_{k + 1}"] = totals[k] - totals[k - 1]
        out[size] = r
        for a in apps:
            a.stop()
        time.sleep(0.5)
    res["memory"] = out


def renders(st):
    """Component executions counted by the app: the heavy screens' counter plus the proof's row counters."""
    return st.get("renders", 0) + sum(st.get("rowRenders", {}).values())


def series(a, reqs):
    rows = []
    for req in reqs:
        r0 = renders(a.probe({"op": "stats"}))
        t0 = B.threads(a.p.pid)
        r = a.probe(req)
        t1 = B.threads(a.p.pid)
        r["thread_cpu_ms"] = B.thread_delta(a.p.pid, t0, t1)
        r["all_threads_cpu_ms"] = round(sum(r["thread_cpu_ms"].values()), 2)
        r["renders"] = renders(a.probe({"op": "stats"})) - r0
        rows.append(r)
        time.sleep(0.12)
    return rows


def condense(rows):
    c = B.condense(rows)
    c["all_threads_cpu_ms"] = summary([r["all_threads_cpu_ms"] for r in rows])
    c["component_renders"] = summary([r["renders"] for r in rows])
    c["load"] = load()[0]
    return c


def t_interact(args, res):
    a = App(args, tab="bench")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    rows = series(a, [{"op": "bench-bump", "id": ((i * 7) % 20) + 1} for i in range(args.n_interact)])
    res["one_row_change_1000"] = condense(rows)
    res["one_row_change_1000"]["sample"] = rows[-1]
    a.action("tab-tasks")
    time.sleep(1.0)
    rows = series(a, [{"op": "toggle", "id": 3} for _ in range(args.n_interact)])
    res["toggle_task"] = condense(rows)
    a.stop()


def t_heavy(args, res):
    a = App(args, tab="filter")
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    rows = series(a, [{"op": "filter", "q": "7" if i % 2 == 0 else ""} for i in range(10)])
    res["filter_1000"] = {"narrow": condense(rows[0::2]), "widen": condense(rows[1::2])}
    rows = series(a, [{"op": "mode", "mode": "s300" if i % 2 == 0 else "blank"} for i in range(12)])
    res["screen_300"] = {"mount": condense(rows[0::2]), "unmount": condense(rows[1::2])}
    a.stop()


def t_idle(args, res):
    B.t_idle(args, res)


def t_sizes(args, res):
    v = args.v
    sz = lambda p: os.path.getsize(p) if p and os.path.exists(p) else None  # noqa: E731
    res["sizes"] = {k: sz(expand(p)) for k, p in v.get("ships", {}).items()}
    res["sizes"]["bundle_bytes"] = sz(os.path.join(ROOT, args.bundle or v.get("bundle", "dist-opt/app.mjs")))


TESTS = {"startup": t_startup, "memory": t_memory, "interact": t_interact, "heavy": t_heavy, "idle": t_idle, "sizes": t_sizes}

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--variant", required=True)
    ap.add_argument("--config", default="default", choices=list(CONFIGS))
    ap.add_argument("--bundle")
    ap.add_argument("--painter", default="cpu", choices=["cpu", "shipped"])
    ap.add_argument("--tests", default="startup,memory,interact,heavy,idle,sizes")
    ap.add_argument("--repeat", type=int, default=7)
    ap.add_argument("--n-interact", type=int, default=20)
    ap.add_argument("--sizes", default="800x600")
    ap.add_argument("--apps", type=int, default=3)
    ap.add_argument("--mem-tab", default="basics")  # the proof measured memory on this tab
    ap.add_argument("--out")
    args = ap.parse_args()
    args.v, args.c = VARIANTS[args.variant], CONFIGS[args.config]
    args.runtime = args.variant  # used by the proof's t_idle only for naming
    res = {"variant": args.variant, "config": args.config, "painter": args.painter, "bundle": args.bundle or args.v.get("bundle"),
           "cmd": args.v["cmd"], "env": args.v.get("env", {}), "load_before": load(), "started": time.strftime("%Y-%m-%dT%H:%M:%S")}
    for t in args.tests.split(","):
        t0 = time.time()
        try:
            TESTS[t](args, res)
        except Exception as e:  # keep going: a partial result is still useful
            res[t + "_error"] = repr(e)[:3000]
        print(f"# {args.variant}/{args.config} {t} done in {time.time() - t0:.0f} s", file=sys.stderr)
    res["load_after"] = load()
    text = json.dumps(res, indent=1, ensure_ascii=False)
    if args.out:
        open(args.out, "w").write(text)
    brief = {k: res[k] for k in res if k in ("variant", "config", "load_before", "load_after") or k.endswith("_error")}
    if "startup" in res:
        brief["startup"] = {"cpu": res["startup"]["cpu_ms"], "wall": res["startup"]["wall_ms"]}
    if "memory" in res:
        brief["memory"] = {s: {k: m[k] for k in m if k.startswith(("pss_kb", "marginal", "js_heap"))} for s, m in res["memory"].items()}
    for k in ("one_row_change_1000", "toggle_task"):
        if k in res:
            brief[k] = {"cpu": res[k]["all_threads_cpu_ms"]["median"], "renders": res[k]["component_renders"]["median"], "threads": res[k]["thread_cpu_ms_median"]}
    if "filter_1000" in res:
        brief["filter"] = {k: res["filter_1000"][k]["all_threads_cpu_ms"]["median"] for k in ("narrow", "widen")}
        brief["s300_mount"] = res["screen_300"]["mount"]["all_threads_cpu_ms"]["median"]
    if "idle" in res:
        brief["idle"] = res["idle"]
    print(json.dumps(brief))
