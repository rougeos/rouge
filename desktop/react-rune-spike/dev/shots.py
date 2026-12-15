#!/usr/bin/env python3
"""Screenshots of every tab, then a switch to dark, from one launch (inside a dev/session.sh
session). Prints the React commits and Rust view runs during the theme switch.
    dev/shots.py [node|bun]"""
import json, os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench import App, ROOT  # noqa: E402


class A:
    runtime = sys.argv[1] if len(sys.argv) > 1 else "node"
    bundle = "dist/app.mjs"
    painter = "cpu"


out = os.path.join(ROOT, "results")
a = App(A(), tab="basics", size="1280x800")
a.wait_first_frame()
a.wait_sockets()
time.sleep(1.2)


def rect():
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == a.p.pid:
            r = n["rect"]
            return f"{r['x']},{r['y']} {r['width']}x{r['height']}"
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return None


def shot(name):
    subprocess.run(["grim", "-g", rect(), os.path.join(out, f"{name}.png")], timeout=10)


for tab in ["basics", "tasks", "big", "text", "motion"]:
    a.action(f"tab-{tab}")
    time.sleep(1.2)
    if tab == "tasks":
        a.action("task-2")
        time.sleep(0.6)
    if tab == "motion":
        for k in ["toggle-spring", "shuffle", "toast-add", "toast-add", "expand"]:
            a.action(k)
            time.sleep(0.15)
        time.sleep(1.0)
    shot(f"screen-{tab}")
# Dark appearance: the host re-runs its Rust view with dark resolved; no React render may run.
s0 = a.probe({"op": "stats"})
a.probe({"op": "appearance", "dark": True})
time.sleep(0.8)
s1 = a.probe({"op": "stats"})
shot("screen-motion-dark")
a.action("tab-tasks")
time.sleep(1.0)
a.action("task-3")
time.sleep(0.6)
shot("screen-tasks-dark")
print(json.dumps({"react_commits_during_theme_switch": s1["js"]["commits"] - s0["js"]["commits"],
                  "rust_view_runs_during_theme_switch": s1["host"]["views"] - s0["host"]["views"],
                  "rust_view_us_during_theme_switch": round(s1["host"]["viewUs"] - s0["host"]["viewUs"])}))
a.stop()
