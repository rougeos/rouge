#!/usr/bin/env python3
"""The start of the conformance suite (specs/13-app-framework.md, section 9): the demo driven
headless, checked through our inspect interface only, with compositor input and screenshots.

    tests/conformance/run.sh            # starts the headless session, builds the bundle, runs this
    tests/conformance/run.py [--only a,b] [--out FILE]   # inside a session already started

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures.
Screenshots go to tests/results/. The checks are the proof's functional checks (its
dev/checks.py and dev/shots.py), with pass conditions written down.
"""
import argparse, json, os, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, NODE, RESULTS, RUN, find, ids, loadavg, centre, pointer, screenshot  # noqa: E402

results = {}
failures = []


def check(name, ok, seen):
    results[name] = {"pass": bool(ok), "seen": seen}
    print(f"{'PASS' if ok else 'FAIL'} {name}: {json.dumps(seen, ensure_ascii=False, default=str)[:400]}", flush=True)
    if not ok:
        failures.append(name)


def shot(a, name):
    screenshot(a, os.path.join(RESULTS, f"{name}.png"))


def light(a):
    """Start in light, as the proof's reference screenshots are. Without this the window follows
    the session's colour scheme, and the build machine's desktop portal answers late (about
    10 s), so the first seconds are drawn dark (the proof's build does the same)."""
    a.probe({"op": "appearance", "dark": False})


def fresh_db(name):
    db = os.path.join(RUN, name)
    for f in (db, db + "-wal", db + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    return db


# ---------------------------------------------------------------------------------------------

def t_inspect():
    """The inspect interface itself: tree with ids, roles, labels, values and bounds; act by id;
    wait for idle; frames; snapshot."""
    a = App(tab="basics", size="1000x760", db=fresh_db("inspect.db"))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        tree = a.tree()
        inc, count, name = find(tree, "inc"), find(tree, "count"), find(tree, "name")
        check("inspect.tree", inc and count and name and inc["role"] == "button" and name["role"] == "textbox"
              and all(len(n["bounds"]) == 4 and n["bounds"][2] > 0 for n in (inc, count, name)),
              {"inc": inc and {k: inc.get(k) for k in ("role", "label", "bounds")},
               "name": name and {k: name.get(k) for k in ("role", "value")}})
        before = count.get("label")
        a.action("inc")
        a.action("inc")
        a.inspect.idle(5)
        after = find(a.tree(), "count").get("label")
        check("inspect.act", before == "Count: 0" and after == "Count: 2", {"before": before, "after": after})
        f0 = a.frame()
        a.action("tab-motion")  # running animations
        time.sleep(1.0)
        f1 = a.frame()
        check("inspect.frames", f1 > f0, {"frames": [f0, f1]})
        snap = os.path.join(RESULTS, "inspect-snapshot.png")
        if os.path.exists(snap):
            os.remove(snap)
        a.inspect.snapshot(snap)
        check("inspect.snapshot", os.path.exists(snap) and os.path.getsize(snap) > 1000, {"bytes": os.path.exists(snap) and os.path.getsize(snap)})
        try:
            a.action("no-such-node")
            check("inspect.unknown-id", False, "no error")
        except Exception as e:
            check("inspect.unknown-id", True, str(e))
    finally:
        a.stop()


def t_accessibility():
    """Roles, labels, values and states the demo sets reach the tree as the platform sees it."""
    a = App(tab="tasks", size="1100x760", db=fresh_db("a11y.db"))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        tree = a.tree()
        tabs = [find(tree, f"tab-{t}") for t in ("basics", "tasks", "big", "text", "motion")]
        task = find(tree, "check-4")
        check("a11y.tabs", all(t and t["role"] in ("tab", "button") and t.get("label") for t in tabs),
              [t and {k: t.get(k) for k in ("id", "role", "label", "states")} for t in tabs])
        check("a11y.checkbox", task and task["role"] == "checkbox", task and {k: task.get(k) for k in ("role", "label", "states")})
        a.action("tab-basics")
        time.sleep(0.8)
        name = find(a.tree(), "name")
        check("a11y.textbox", name and name["role"] == "textbox" and name.get("label") == "Name" and name.get("value") == "",
              name and {k: name.get(k) for k in ("role", "label", "value", "states")})
    finally:
        a.stop()


def t_functional():
    """The proof's dev/checks.py: an external write, pointer toggles and clicks, the 10,000-row
    list under the wheel, the scroll-linked header and the drag spring."""
    db = fresh_db("checks.db")
    a = App(tab="tasks", size="1100x760", db=db)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        light(a)
        time.sleep(1.0)

        # 1. A write from another process reaches the screen.
        writer = ("import { DatabaseSync } from 'node:sqlite';"
                  f"const d = new DatabaseSync({json.dumps(db)});"
                  "d.exec(\"INSERT INTO tasks (title) VALUES ('Written by another process')\");")
        subprocess.run([NODE, "--input-type=module", "-e", writer], timeout=20, check=True)
        written, seen = time.time(), None
        while time.time() - written < 5:
            if "Written by another process" in json.dumps(a.tree(), ensure_ascii=False):
                seen = time.time()
                break
            time.sleep(0.005)
        check("external-write", seen is not None, {"commit_to_tree_ms": seen and round((seen - written) * 1000, 1)})
        shot(a, "check-external-write")

        # 2. A real pointer click on a task's checkbox toggles it.
        x, y = centre(a, "check-4")
        before = find(a.tree(), "check-4").get("states")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.4)
        after = find(a.tree(), "check-4").get("states")
        check("pointer-toggle", ("checked" in before) != ("checked" in after), {"before": before, "after": after})

        # 3. Pointer clicks on the counter: thirty, each to a presented frame.
        a.action("tab-basics")
        time.sleep(1.0)
        x, y = centre(a, "inc")
        pointer("move", int(x), int(y))
        rts = []
        for _ in range(30):
            a.probe({"op": "arm"})
            t = time.time() * 1000
            pointer("click")
            r = a.probe({"op": "armed"}, timeout=10)
            rts.append(round(r["ms"] - t, 1))
            time.sleep(0.08)
        count = find(a.tree(), "count").get("label")
        rts.sort()
        check("pointer-clicks", count == "Count: 30", {"count": count, "click_to_frame_ms_median": rts[len(rts) // 2]})

        # 4. The 10,000-row virtual list: only a window of rows exists; scrolling moves it
        #    without a React commit per frame.
        a.action("tab-big")
        time.sleep(1.0)
        s0 = a.probe({"op": "stats"})
        x, y = centre(a, "big-list")
        pointer("move", int(x), int(y))
        at_start = len(ids(a.tree(), "item-"))
        for _ in range(60):
            pointer("scroll", 10)
        time.sleep(1.0)
        items = sorted(int(k.split("-")[1]) for k in ids(a.tree(), "item-"))
        s1 = a.probe({"op": "stats"})
        commits = s1["js"]["commits"] - s0["js"]["commits"]
        check("virtual-list", 0 < at_start < 200 and items and items[0] > 0 and len(items) < 200 and commits < 60,
              {"rows_at_start": at_start, "rows_after": len(items), "first_last": items and [items[0], items[-1]], "react_commits": commits})
        shot(a, "check-virtual-list")
        for _ in range(300):
            pointer("scroll", 30)
        time.sleep(1.5)
        items2 = sorted(int(k.split("-")[1]) for k in ids(a.tree(), "item-"))
        check("virtual-list-fling", items2 and items and items2[0] > items[-1], {"first_last": items2 and [items2[0], items2[-1]]})
        shot(a, "check-virtual-list-fling")

        # 5. The scroll-linked header and the drag spring run without JavaScript per frame.
        a.action("tab-motion")
        time.sleep(1.2)
        s0 = a.probe({"op": "stats"})
        x, y = centre(a, "feed")
        pointer("move", int(x), int(y))
        for _ in range(12):
            pointer("scroll", 10)
        time.sleep(0.6)
        feed = a.probe({"op": "value", "name": "feed"})
        x, y = centre(a, "drag-card")
        pointer("move", int(x), int(y))
        pointer("down")
        for i in range(12):
            pointer("move", int(x - 10 * (i + 1)), int(y))
        time.sleep(0.2)
        mid = a.probe({"op": "value", "name": "card"})
        shot(a, "check-drag-and-scroll-linked")
        pointer("up")
        time.sleep(1.2)
        end = a.probe({"op": "value", "name": "card"})
        s1 = a.probe({"op": "stats"})
        commits = s1["js"]["commits"] - s0["js"]["commits"]
        check("scroll-linked", isinstance(feed, (int, float)) and feed > 0, {"feed": feed})
        check("drag-spring", isinstance(mid, (int, float)) and mid < -40 and isinstance(end, (int, float)) and abs(end) < 2 and commits == 0,
              {"mid": mid, "after_release": end, "react_commits": commits})
    finally:
        a.stop()


def t_screens():
    """The proof's dev/shots.py: every tab in light, then dark, from one launch. Switching the
    appearance must not run React."""
    a = App(tab="basics", size="1280x800", db=fresh_db("shots.db"))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        light(a)
        time.sleep(1.2)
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
            shot(a, f"screen-{tab}")
        s0 = a.probe({"op": "stats"})
        a.probe({"op": "appearance", "dark": True})
        time.sleep(0.8)
        s1 = a.probe({"op": "stats"})
        shot(a, "screen-motion-dark")
        a.action("tab-tasks")
        time.sleep(1.0)
        a.action("task-3")
        time.sleep(0.6)
        shot(a, "screen-tasks-dark")
        commits = s1["js"]["commits"] - s0["js"]["commits"]
        views = s1["host"]["views"] - s0["host"]["views"]
        check("appearance-switch", commits == 0 and views >= 1, {"react_commits": commits, "view_runs": views})
    finally:
        a.stop()


def t_single():
    """Linux only: the single-context variant starts and answers (needs the patched renderer)."""
    a = App(tab="basics", size="800x600", single=True, db=fresh_db("single.db"))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.action("inc")
        a.inspect.idle(5)
        check("single-context", find(a.tree(), "count").get("label") == "Count: 1", {"first_frame": a.first})
    except Exception as e:
        check("single-context", False, {"error": repr(e)[-300:], "stderr": open(a.err_path).read()[-600:]})
    finally:
        a.stop()


def t_canvas():
    """The canvas (apps/canvas): `kit-canvas snapshot` renders every entry of its own in light and
    dark with none failing, and an entry that throws makes it fail while the others still render."""
    import shutil, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    cli = os.path.join(kit, "packages", "canvas", "node", "cli.mjs")
    out = os.path.join(RESULTS, "canvas")
    shutil.rmtree(out, ignore_errors=True)
    t = time.time()
    p = subprocess.run([NODE, cli, "snapshot", os.path.join(kit, "apps", "canvas"), "--out", out], cwd=kit, capture_output=True, text=True, timeout=300)
    idx = json.load(open(os.path.join(out, "index.json"))) if os.path.exists(os.path.join(out, "index.json")) else {}
    shots = [r for r in idx.get("results", []) if os.path.exists(os.path.join(out, r["light"])) and os.path.exists(os.path.join(out, r["dark"]))]
    check("canvas.snapshot", p.returncode == 0 and idx.get("entries", 0) >= 10 and idx.get("failed") == 0 and len(shots) == idx.get("entries"),
          {"exit": p.returncode, "entries": idx.get("entries"), "failed": idx.get("failed"), "ms_per_entry": idx.get("msPerEntry"),
           "s": round(time.time() - t, 1), "stderr": "" if p.returncode == 0 else p.stderr[-600:]})
    broken = tempfile.mkdtemp(prefix="canvas-broken-")
    try:
        shutil.copy(os.path.join(kit, "packages", "canvas", "test", "broken.canvas.txt"), os.path.join(broken, "broken.canvas.tsx"))
        bout = os.path.join(broken, "out")
        p = subprocess.run([NODE, cli, "snapshot", broken, "--out", bout], cwd=kit, capture_output=True, text=True, timeout=120)
        idx = json.load(open(os.path.join(bout, "index.json"))) if os.path.exists(os.path.join(bout, "index.json")) else {}
        res = {r["title"]: r for r in idx.get("results", [])}
        err = (res.get("Throws") or {}).get("error") or ""
        check("canvas.throwing-entry", p.returncode != 0 and idx.get("failed") == 1 and "throws on purpose" in err
              and res.get("Fine", {}).get("error") is None,
              {"exit": p.returncode, "failed": idx.get("failed"), "error": err[:120]})
    finally:
        shutil.rmtree(broken, ignore_errors=True)


TESTS = {"canvas": t_canvas, "inspect": t_inspect, "accessibility": t_accessibility, "functional": t_functional, "screens": t_screens, "single": t_single}

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="inspect,accessibility,functional,screens,canvas")
    ap.add_argument("--out", default=os.path.join(RESULTS, "conformance.json"))
    args = ap.parse_args()
    results["load"] = loadavg()
    for name in args.only.split(","):
        try:
            TESTS[name]()
        except Exception as e:  # a crashed group fails, the others still run
            check(name, False, repr(e)[:600])
    json.dump(results, open(args.out, "w"), indent=1, ensure_ascii=False)
    print(f"{len(failures)} failed" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))
