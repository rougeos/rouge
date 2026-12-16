#!/usr/bin/env python3
"""The React layer's dev/checks.py, run on the styled bundle (RR_STYLED=1 by default). Functional checks with real compositor input (inside a dev/session.sh session):
a write from another process, the 10,000-row virtual list, the scroll-linked header, the drag
spring, and click-to-frame with a real pointer click.

    dev/checks.py [node|bun] [OUT.json]
"""
import json, os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench import App, ROOT, RUNTIMES, find, acc, summary  # noqa: E402

rt = sys.argv[1] if len(sys.argv) > 1 else "node"
out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "results", f"checks-styled-{rt}.json")
VIN = os.path.join(os.environ.get("SESS_STATE", os.path.expanduser("~/rr-spike/sess")), "vinput")
RES = os.path.join(ROOT, "results")


class A:
    runtime = rt
    bundle = os.environ.get("CHECK_BUNDLE", "dist/app-styled.mjs")
    painter = "cpu"


def send(*cmd):
    with open(VIN, "w") as f:
        f.write(" ".join(str(c) for c in cmd) + "\n")
    time.sleep(0.03)


def origin(a):
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == a.p.pid:
            return n["rect"]
        stack += n.get("nodes", []) + n.get("floating_nodes", [])


def centre(a, key):
    b = find(acc(a.tree()), key)["bounds"]
    o = origin(a)
    return o["x"] + b[0] + b[2] / 2, o["y"] + b[1] + b[3] / 2


def keys(node, prefix, acc_=None):
    acc_ = [] if acc_ is None else acc_
    if node.get("key", "").startswith(prefix):
        acc_.append(node["key"])
    for c in node.get("children", []):
        keys(c, prefix, acc_)
    return acc_


def shot(a, name):
    o = origin(a)
    subprocess.run(["grim", "-g", f"{o['x']},{o['y']} {o['width']}x{o['height']}", os.path.join(RES, f"{name}.png")], timeout=10)


res = {"runtime": rt, "load": open("/proc/loadavg").read().split()[:3]}
db = os.path.join(ROOT, "run", "checks.db")
for f in (db, db + "-wal", db + "-shm"):
    if os.path.exists(f):
        os.remove(f)
a = App(A(), tab="tasks", size="1100x760", env={"DEMO_DB": db, "RR_STYLED": os.environ.get("RR_STYLED", "1")})
a.wait_first_frame()
a.wait_sockets()
time.sleep(1.0)

# 1. A write from another process reaches the screen.
writer = ("import { DatabaseSync } from 'node:sqlite';"
          f"const d = new DatabaseSync({json.dumps(db)});"
          "d.exec(\"INSERT INTO tasks (title) VALUES ('Written by another process')\");")
t = time.time()
subprocess.run([RUNTIMES["node"], "--input-type=module", "-e", writer], timeout=20, check=True)
written = time.time()
seen = None
while time.time() - written < 5:
    if "Written by another process" in json.dumps(acc(a.tree()), ensure_ascii=False):
        seen = time.time()
        break
    time.sleep(0.005)
res["external_write"] = {"writer_process_ms": round((written - t) * 1000), "commit_to_tree_ms": seen and round((seen - written) * 1000, 1),
                         "db_stats": a.probe({"op": "stats"})["db"]}
shot(a, "checks-styled-external-write")

# 2. Real pointer click on "Add" with an empty field does nothing; click a checkbox toggles it.
x, y = centre(a, "check-4")
before = find(acc(a.tree()), "check-4").get("states")
send("move", int(x), int(y)); send("click")
time.sleep(0.4)
res["pointer_toggle"] = {"before": before, "after": find(acc(a.tree()), "check-4").get("states")}

# 3. Real pointer click round trip on the counter (pointer event -> JS -> commit -> presented frame).
a.action("tab-basics")
time.sleep(1.0)
x, y = centre(a, "inc")
send("move", int(x), int(y))
rts = []
for i in range(30):
    a.probe({"op": "arm"})
    t = time.time() * 1000
    send("click")
    r = a.probe({"op": "armed"}, timeout=10)
    rts.append(round(r["ms"] - t, 1))
    time.sleep(0.08)
res["pointer_click_to_frame_ms"] = summary(rts)
res["pointer_click_to_frame_ms"]["note"] = "from writing the click to the virtual pointer's fifo (press and release back to back) to the presented frame: compositor, Rune, JS handler, React commit, Rune frame"
res["count_after_clicks"] = find(acc(a.tree()), "count").get("name")

# 4. The 10,000-row virtual list: scroll with the wheel and see which rows exist.
a.action("tab-big")
time.sleep(1.0)
s0 = a.probe({"op": "stats"})
x, y = centre(a, "big-list")
send("move", int(x), int(y))
mounted_start = len(keys(acc(a.tree()), "item-"))
for i in range(60):
    send("scroll", 10)
time.sleep(1.0)
tr = acc(a.tree())
items = sorted(int(k.split("-")[1]) for k in keys(tr, "item-"))
s1 = a.probe({"op": "stats"})
res["virtual_list"] = {"rows_in_tree_at_start": mounted_start, "rows_in_tree_after_scroll": len(items),
                       "first_last_after_scroll": [items[0], items[-1]] if items else None,
                       "react_commits_during_scroll": s1["js"]["commits"] - s0["js"]["commits"],
                       "events_during_scroll": s1["js"]["events"] - s0["js"]["events"],
                       "ops_during_scroll": s1["js"]["ops"] - s0["js"]["ops"]}
shot(a, "checks-styled-virtual-list")
# Fast fling: many wheel steps at once, then check rows are there (placeholders filled).
for i in range(300):
    send("scroll", 30)
time.sleep(1.5)
items = sorted(int(k.split("-")[1]) for k in keys(acc(a.tree()), "item-"))
res["virtual_list"]["after_fling_first_last"] = [items[0], items[-1]] if items else None
shot(a, "checks-styled-virtual-list-fling")

# 5. Scroll-linked header and drag spring (Rust-side bindings, no JavaScript per frame).
a.action("tab-motion")
time.sleep(1.2)
s0 = a.probe({"op": "stats"})
x, y = centre(a, "feed")
send("move", int(x), int(y))
for i in range(12):
    send("scroll", 10)
time.sleep(0.6)
res["scroll_linked"] = {"feed_value": a.probe({"op": "value", "name": "feed"})}
x, y = centre(a, "drag-card")
send("move", int(x), int(y)); send("down")
for i in range(12):
    send("move", int(x - 10 * (i + 1)), int(y))
time.sleep(0.2)
mid = a.probe({"op": "value", "name": "card"})
shot(a, "checks-styled-drag")
send("up")
time.sleep(1.2)
s1 = a.probe({"op": "stats"})
res["drag"] = {"value_mid_drag": mid, "value_after_release": a.probe({"op": "value", "name": "card"}),
               "react_commits_during_scroll_and_drag": s1["js"]["commits"] - s0["js"]["commits"],
               "events_to_js_during_scroll_and_drag": s1["js"]["events"] - s0["js"]["events"]}
a.stop()
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res, indent=1, ensure_ascii=False))
