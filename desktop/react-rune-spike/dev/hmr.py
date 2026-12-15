#!/usr/bin/env python3
"""Hot reload: save-to-frame time and state survival, three runs per kind of edit, in dev mode
(Vite + React Fast Refresh in the app's worker). Run inside a dev/session.sh session, in the
machine's copy of the project (the edits are made there and reverted).

    dev/hmr.py [node|bun] [OUT.json]

Before each edit the counter is clicked so it holds a known value; after the edit the tree is
read again. Save-to-frame is measured by the dev worker: the file's mtime to the moment Rune
presented the frame with the update.
"""
import json, os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench import App, ROOT, find, acc, RUNTIMES  # noqa: E402
import subprocess  # noqa: E402

rt = sys.argv[1] if len(sys.argv) > 1 else "node"
out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "results", f"hmr-{rt}.json")
BASICS = os.path.join(ROOT, "app/src/Basics.tsx")
UI = os.path.join(ROOT, "app/src/ui.tsx")

EDITS = {
    "class": (BASICS, 'className="text-xl font-semibold text-ink min-w-24"', 'className="text-2xl font-semibold text-ink min-w-24"'),
    "handler": (BASICS, 'onPress={() => setCount((c) => c + 1)}', 'onPress={() => setCount((c) => c + 2)}'),
    "new-state": (BASICS, "  const [count, setCount] = useState(0);\n  return (",
                  "  const [count, setCount] = useState(0);\n  const [step] = useState(5);\n  return ("),
    "shared-component": (UI, '"flex items-center justify-center h-8 px-3 rounded-lg', '"flex items-center justify-center h-9 px-4 rounded-lg'),
}


class Args:
    runtime = rt
    bundle = None
    painter = "cpu"


class DevApp(App):
    def __init__(self):
        import subprocess as sp
        self.insp = os.path.join(ROOT, "run", "inspect-dev.sock")
        self.prob = os.path.join(ROOT, "run", "probe-dev.sock")
        for p in (self.insp, self.prob):
            if os.path.exists(p):
                os.remove(p)
        e = dict(os.environ, DEMO_TAB="basics", DEMO_DB=os.path.join(ROOT, "run", "hmr.db"), RR_PROBE=self.prob,
                 RUNE_CPU_FIRST="only", DO_NOT_TRACK="1")
        self.err_path = os.path.join(ROOT, "run", "dev.err")
        self.err = open(self.err_path, "w")
        self.spawn_ms = time.time() * 1000
        self.p = sp.Popen([RUNTIMES[rt], os.path.join(ROOT, "dev/launch.mjs"), "--dev", "app/src/main.tsx", "--size", "1000x700",
                           "--", "--inspect-socket", self.insp], cwd=ROOT, env=e, stdout=sp.DEVNULL, stderr=self.err)
        self.first = None


def events(path, kind):
    res = []
    for line in open(path):
        if line.startswith("{") and f'"event":"{kind}"' in line:
            res.append(json.loads(line))
    return res


def count_text(a):
    n = find(acc(a.tree()), "count")
    return n.get("name") if n else None


def pid_alive_threads(a):
    return len(os.listdir(f"/proc/{a.p.pid}/task"))


a = DevApp()
a.wait_first_frame(60)
a.wait_sockets(30)
time.sleep(1.0)
host_pid = a.p.pid
res = {"runtime": rt, "load": open("/proc/loadavg").read().split()[:3], "dev_first_frame": a.first,
       "dev_ready": events(a.err_path, "dev-ready"), "runs": []}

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
            check = find(acc(a.tree()), "count").get("bounds")
        res["runs"].append({"kind": kind, "run": run, "save_to_frame_ms": hm and hm["saveToFrameMs"],
                            "count_before": before, "count_after": after, "state_kept": before == after, "check": check,
                            "same_process": a.p.poll() is None and a.p.pid == host_pid})
        # Revert (also a hot update; not timed) and let it settle.
        n1 = len(events(a.err_path, "hmr"))
        open(path, "w").write(src)
        t = time.time()
        while time.time() - t < 15 and len(events(a.err_path, "hmr")) <= n1:
            time.sleep(0.01)
        time.sleep(0.5)

res["refresh_events"] = events(a.err_path, "refresh")[-4:]
res["stderr_tail"] = open(a.err_path).read()[-1500:]
a.stop()
json.dump(res, open(out, "w"), indent=1)
by = {}
for r in res["runs"]:
    by.setdefault(r["kind"], []).append((r["save_to_frame_ms"], r["state_kept"]))
print(json.dumps({"dev_first_frame": res["dev_first_frame"], "by_kind": by}, indent=1))
print(res["stderr_tail"][-800:])
