#!/usr/bin/env python3
"""Hot reload: save-to-frame time and state survival, three runs per kind of edit, in dev mode
(Vite and React Fast Refresh in the app's worker). Run inside a tests/lib/session.sh session, in
the machine's copy of the workspace (the edits are made there and reverted).

    tests/bench/hmr.py [OUT.json]

Before each edit the counter is clicked so it holds a known value; after the edit the tree is
read again. Save-to-frame is measured by the dev worker: the file's mtime to the moment the backend
presented the frame with the update.
"""
import json, os, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, DEMO, RESULTS, find, loadavg  # noqa: E402

out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(RESULTS, "hmr.json")
BASICS = os.path.join(DEMO, "src/Basics.tsx")
UI = os.path.join(DEMO, "src/ui.tsx")
APP_CSS = os.path.join(DEMO, "src/app.css")

EDITS = {
    "class": (BASICS, "tiwi.text`text-xl font-semibold text-ink min-w-24`", "tiwi.text`text-2xl font-semibold text-ink min-w-24`"),
    "handler": (BASICS, 'onPress={() => setCount((c) => c + 1)}', 'onPress={() => setCount((c) => c + 2)}'),
    "new-state": (BASICS, "  const [count, setCount] = useState(0);\n  return (",
                  "  const [count, setCount] = useState(0);\n  const [step] = useState(5);\n  return ("),
    "shared-component": (UI, "flex items-center justify-center h-8 px-3 rounded-lg", "flex items-center justify-center h-9 px-4 rounded-lg"),
    # A variant of a component in another module (the + button is `primary`).
    "variant": (UI, 'primary: "bg-accent active:bg-accent-active text-white"', 'primary: "bg-violet-500 active:bg-accent-active text-white"'),
    # A token in the app's stylesheet (its theme): every module that uses it is compiled again.
    "theme-token": (APP_CSS, "--color-accent-soft: light-dark(#e6e2ff, #3a3366);", "--color-accent-soft: light-dark(#ff0000, #ff0000);"),
}


def events(path, kind):
    res = []
    for line in open(path):
        if line.startswith("{") and f'"event":"{kind}"' in line:
            res.append(json.loads(line))
    return res


def count_text(a):
    n = find(a.tree(), "count")
    return n.get("label") if n else None


a = App(dev=True, tab="basics", size="1000x700", n="dev")
a.wait_first_frame(60)
a.wait_sockets(30)
time.sleep(1.0)
host_pid = a.p.pid
res = {"runtime": "node", "load": loadavg(), "dev_first_frame": a.first,
       "dev_ready": events(a.err_path, "dev-ready"), "runs": []}

ONLY = os.environ.get("HMR_KINDS")  # comma-separated kinds, to run some only
for kind, (path, old, new) in EDITS.items():
    if ONLY and kind not in ONLY.split(","):
        continue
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
            check = find(a.tree(), "count").get("bounds")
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
