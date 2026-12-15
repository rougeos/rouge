#!/usr/bin/env python3
"""Step 11: drive edits against a running `rune-dev --local` session (dev/hot.sh) and time them.

Edits go to the machine's synced copy of the app (~/rune-spike/app), never the worktree, and are
reverted at the end. For each edit: time from the file write until the change is visible through
the inspect socket, and whether state survived (the counter, the name field's text, the fruit
list's scroll offset, the focused element) or the process restarted.

    hot_probe.py SOCKET OUT.json
"""
import json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from rune_inspect import call  # noqa: E402

sock, out_path = sys.argv[1], sys.argv[2]
APP = os.path.expanduser("~/rune-spike/app")
F = {k: os.path.join(APP, p) for k, p in
     {"main": "demo/src/main.rs", "basics": "demo/src/basics.rs", "lib": "livedb/src/lib.rs"}.items()}
orig = {k: open(p).read() for k, p in F.items()}
results = []


def tree():
    return call(sock, "tree", {}, timeout=5)[0]["result"]


def find(t, key):
    if isinstance(t, dict):
        if t.get("key") == key:
            return t
        t = list(t.values())
    if isinstance(t, list):
        for v in t:
            r = find(v, key)
            if r:
                return r


def snapshot():
    t = tree()["tree"]
    acc, el = t.get("accessibility", {}), t.get("elements", t)
    h = call(sock, "hello", timeout=5)[0]["result"]
    fr = find(el, "fruits") or {}
    return {"count": (find(acc, "count") or {}).get("name"), "name": (find(el, "name") or {}).get("text"),
            "focused": find_focused(acc), "fruits_scroll": fr.get("scrollY", fr.get("scroll")),
            "frame": h.get("frame"), "pid": h.get("pid"), "inc_radius": (find(el, "tab-basics") or {}).get("radius"),
            "extra": (find(acc, "hot-extra") or {}).get("name")}


def find_focused(t):
    if isinstance(t, dict):
        if "focused" in (t.get("states") or []) and t.get("key"):
            return t["key"]
        t = list(t.values())
    if isinstance(t, list):
        for v in t:
            r = find_focused(v)
            if r:
                return r


def act(key, action="click"):
    rev = tree().get("revision")  # top-level result revision
    return call(sock, "action", {"revision": rev, "key": key, "action": action}, timeout=10)[0]


def wait_socket(deadline):
    while time.monotonic() < deadline:
        try:
            s = snapshot()
            if s["count"] is not None:
                return s
        except Exception:
            pass
        time.sleep(0.05)
    return None


def write(k, text):
    with open(F[k], "w") as f:
        f.write(text)


def measure(kind, run, k, text, done, timeout=600):
    before = wait_socket(time.monotonic() + 900)
    t0 = time.monotonic()
    write(k, text)
    seen = None
    while time.monotonic() - t0 < timeout:
        try:
            s = snapshot()
            if done(s):
                seen = s
                break
        except Exception:
            pass
        time.sleep(0.05)
    dt = round(time.monotonic() - t0, 2)
    r = {"edit": kind, "run": run, "seconds": dt if seen else None, "before": before, "after": seen,
         "state_kept": bool(seen) and seen["count"] == before["count"] and seen["name"] == before["name"],
         "load": open("/proc/loadavg").read().split()[:3]}
    print(json.dumps({k2: v for k2, v in r.items() if k2 not in ("before", "after")}), flush=True)
    results.append(r)
    return seen


def setup_state():
    for _ in range(3):
        act("inc")
    act("load")
    time.sleep(1.5)
    act("name", "focus")
    subprocess.run([os.path.join(HERE, "input.sh"), "type", "ap"], timeout=20)
    time.sleep(0.5)


PHASES = os.environ.get("PHASES", "style,handler,new-state,library").split(",")
s0 = wait_socket(time.monotonic() + 1800)
print("first window:", s0, flush=True)
if "style" in PHASES:
    setup_state()
print("state set:", snapshot(), flush=True)

if "style" not in PHASES:
    results = json.load(open(out_path)) if os.path.exists(out_path) else []
# 1. Style edit inside a function body (main.rs `view`): the tab buttons' corner radius.
for run, r in enumerate([14.0, 20.0, 8.0] if "style" in PHASES else []):
    cur = open(F["main"]).read()
    new = re.sub(r"\.px\(12\.0\)\.py\(6\.0\)\.radius\([0-9.]+\)", f".px(12.0).py(6.0).radius({r})", cur, count=1)
    measure("style", run, "main", new, lambda s, r=r: s["inc_radius"] == r)

# 2. Handler logic (basics.rs: what "+" adds). Detect by clicking "+" until the step changes.
for run, step in enumerate([10, 100, 1] if "handler" in PHASES else []):
    cur = open(F["basics"]).read()
    new = re.sub(r"s\.count \+= [0-9]+\)\)", f"s.count += {step}))", cur, count=1)
    before = snapshot()
    t0 = time.monotonic()
    write("basics", new)
    seen = None
    while time.monotonic() - t0 < 600:
        try:
            c0 = int(snapshot()["count"].split()[-1])
            act("inc")
            c1 = int(snapshot()["count"].split()[-1])
            if c1 - c0 == step:
                seen = snapshot()
                act("dec")  # keep the counter comparable
                break
        except Exception:
            pass
        time.sleep(0.1)
    r = {"edit": "handler", "run": run, "seconds": round(time.monotonic() - t0, 2) if seen else None,
         "before": before, "after": seen, "pid_same": bool(seen) and seen["pid"] == before["pid"],
         "state_kept_name": bool(seen) and seen["name"] == before["name"], "load": open("/proc/loadavg").read().split()[:3]}
    print(json.dumps({k2: v for k2, v in r.items() if k2 not in ("before", "after")}), flush=True)
    results.append(r)

# 3. New state: a field in State, initialised in init, shown in the view (structural edit).
for run in (range(3) if "new-state" in PHASES else []):
    m = orig["main"].replace("    pub count: i32,\n", f"    pub count: i32,\n    pub hot_extra: u32,\n", 1) \
                    .replace("        count: 0,\n", f"        count: 0,\n        hot_extra: {run + 7},\n", 1)
    b = open(F["basics"]).read().replace(
        '.child(button("inc", "+", t)',
        '.child(text(format!("extra {}", s.hot_extra)).key("hot-extra").color(t.text))\n        .child(button("inc", "+", t)', 1)
    write("basics", b)
    measure("new-state", run, "main", m, lambda s, run=run: s["extra"] == f"extra {run + 7}", timeout=900)
    write("basics", orig["basics"]); time.sleep(0.2); write("main", orig["main"])
    time.sleep(5); wait_socket(time.monotonic() + 900); time.sleep(20); wait_socket(time.monotonic() + 900)

# 4. An edit in a library crate (livedb), not in the --patch globs.
for run in (range(3) if "library" in PHASES else []):
    s0 = wait_socket(time.monotonic() + 900); pid0, f0 = s0["pid"], s0["frame"]
    lib = orig["lib"].replace("pub fn path(&self) -> &Path { &self.path }",
                              f"pub fn path(&self) -> &Path {{ let _v = {run}; &self.path }}", 1)
    measure("library", run, "lib", lib, lambda s, pid0=pid0, f0=f0: (s["pid"] != pid0 if pid0 else s["frame"] < f0) and s["count"] is not None, timeout=900)
    time.sleep(20)

for k in F:
    write(k, orig[k])
json.dump(results, open(out_path, "w"), indent=1, ensure_ascii=False)
