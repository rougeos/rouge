#!/usr/bin/env python3
"""Hot reload for the step-3 renderers, after dev/hmr.py (same four edits, three runs each, same
save-to-frame measure and state check). Run inside a session, in the machine copy (the edits are
made there and reverted).

    opt/renderers/hmr_alt.py react|react-rc|preact|solid OUT.json

react:    dev/launch.mjs --dev (Vite + React Fast Refresh), as dev/hmr.py
react-rc: the same with the React Compiler pass (RR_REACT_COMPILER=1)
preact:   opt/renderers/launch-dev.mjs, the proof's app on preact/compat with Prefresh
solid:    opt/renderers/launch-dev.mjs, the Solid port with solid-refresh
"""
import json, os, sys, time, subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "dev"))
from bench import App, find, acc  # noqa: E402

mode, out = sys.argv[1], sys.argv[2]
NODE = "/opt/node-v26.15.0/bin/node"
solid = mode == "solid"
BASICS = os.path.join(ROOT, "opt/renderers/solid/app/Basics.tsx" if solid else "app/src/Basics.tsx")
UI = os.path.join(ROOT, "opt/renderers/solid/app/ui.tsx" if solid else "app/src/ui.tsx")
STATE = "createSignal" if solid else "useState"
EDITS = {
    "class": (BASICS, 'className="text-xl font-semibold text-ink min-w-24"', 'className="text-2xl font-semibold text-ink min-w-24"'),
    "handler": (BASICS, 'onPress={() => setCount((c) => c + 1)}', 'onPress={() => setCount((c) => c + 2)}'),
    "new-state": (BASICS, f"  const [count, setCount] = {STATE}(0);\n  return (",
                  f"  const [count, setCount] = {STATE}(0);\n  const [step] = {STATE}(5);\n  return ("),
    "shared-component": (UI, '"flex items-center justify-center h-8 px-3 rounded-lg', '"flex items-center justify-center h-9 px-4 rounded-lg'),
}
if mode in ("react", "react-rc"):
    CMD = [NODE, os.path.join(ROOT, "dev/launch.mjs"), "--dev", "app/src/main.tsx"]
else:
    CMD = [NODE, os.path.join(HERE, "launch-dev.mjs"), "--dev", "opt/renderers/solid/main.tsx" if solid else "app/src/main.tsx"]
ENV = {"react-rc": {"RR_REACT_COMPILER": "1"}, "preact": {"RR_RENDERER": "preact"}, "solid": {"RR_RENDERER": "solid"}}.get(mode, {})


class DevApp(App):
    def __init__(self):
        run = os.path.join(ROOT, "run")
        self.insp = os.path.join(run, "inspect-dev.sock")
        self.prob = os.path.join(run, "probe-dev.sock")
        for p in (self.insp, self.prob):
            if os.path.exists(p):
                os.remove(p)
        e = dict(os.environ, DEMO_TAB="basics", DEMO_DB=os.path.join(run, "hmr.db"), RR_PROBE=self.prob, RUNE_CPU_FIRST="only", DO_NOT_TRACK="1", **ENV)
        self.err_path = os.path.join(run, f"dev-{mode}.err")
        self.err = open(self.err_path, "w")
        self.spawn_ms = time.time() * 1000
        self.p = subprocess.Popen(CMD + ["--size", "1000x700", "--", "--inspect-socket", self.insp], cwd=ROOT, env=e,
                                  stdout=subprocess.DEVNULL, stderr=self.err)
        self.first = None


def events(path, kind):
    return [json.loads(l) for l in open(path) if l.startswith("{") and f'"event":"{kind}"' in l]


def count_text(a):
    n = find(acc(a.tree()), "count")
    return n.get("name") if n else None


a = DevApp()
res = {"mode": mode, "load": open("/proc/loadavg").read().split()[:3], "runs": []}
try:
    a.wait_first_frame(60)
    a.wait_sockets(30)
    time.sleep(1.0)
    pid = a.p.pid
    res["dev_first_frame"] = a.first
    res["dev_ready"] = events(a.err_path, "dev-ready")
    for kind, (path, old, new) in EDITS.items():
        for run in range(3):
            src = open(path).read()
            assert old in src, (kind, "pattern missing")
            a.action("inc")
            time.sleep(0.3)
            before = count_text(a)
            n0 = len(events(a.err_path, "hmr"))
            open(path, "w").write(src.replace(old, new, 1))
            t = time.time()
            while time.time() - t < 15 and len(events(a.err_path, "hmr")) <= n0:
                time.sleep(0.01)
            ev = events(a.err_path, "hmr")
            hm = ev[n0] if len(ev) > n0 else None
            time.sleep(0.4)
            after = count_text(a)
            check = None
            if kind == "handler":
                a.action("inc")
                time.sleep(0.3)
                check = count_text(a)
            if kind == "class":
                n = find(acc(a.tree()), "count")
                check = n and n.get("bounds")
            res["runs"].append({"kind": kind, "run": run, "save_to_frame_ms": hm and hm["saveToFrameMs"], "count_before": before,
                                "count_after": after, "state_kept": before == after, "check": check,
                                "same_process": a.p.poll() is None and a.p.pid == pid})
            n1 = len(events(a.err_path, "hmr"))
            open(path, "w").write(src)
            t = time.time()
            while time.time() - t < 15 and len(events(a.err_path, "hmr")) <= n1:
                time.sleep(0.01)
            time.sleep(0.5)
finally:
    res["stderr_tail"] = open(a.err_path).read()[-1500:]
    a.stop()
json.dump(res, open(out, "w"), indent=1)
by = {}
for r in res["runs"]:
    by.setdefault(r["kind"], []).append((r["save_to_frame_ms"], r["state_kept"], r["count_before"], r["count_after"], r["check"] if r["kind"] == "handler" else None))
print(json.dumps({"mode": mode, "dev_first_frame": res.get("dev_first_frame"), "by_kind": by}, indent=1))
print(res["stderr_tail"][-600:])
