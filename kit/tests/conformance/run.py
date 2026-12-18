#!/usr/bin/env python3
"""The start of the conformance suite (specs/13-app-framework.md, section 9): the demo driven
headless, checked through our inspect interface only, with compositor input and screenshots.

    tests/conformance/run.sh            # starts the headless session, builds the bundle, runs this
    tests/conformance/run.py [--only a,b] [--out FILE]   # inside a session already started

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures. A
timing check that the machine is too loaded to judge prints UNJUDGED instead (counted apart in
the last line, never as a pass; canvas.switch). A measurement kept for comparison and judged by
nobody prints REPORT (the first visits with an assistive client reading, `assistive`).

The session runs with no assistive client reading (tests/lib/session.sh: the AT-SPI bus there,
IsEnabled false), as a desktop without a screen reader does, and timings are judged on that.
The `assistive` group turns it on for its own windows: the accessibility checks, the canvas's
health saying so, and the switch timings again as REPORT lines with an `.assistive` suffix.
Screenshots go to tests/results/. The checks are the proof's functional checks (its
dev/checks.py and dev/shots.py), with pass conditions written down.
"""
import argparse, json, os, re, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, NODE, RESULTS, RUN, Others, find, ids, loadavg, centre, pointer, screenshot, window_rect  # noqa: E402

results = {}
failures = []
unjudged = []


def check(name, ok, seen):
    results[name] = {"pass": bool(ok), "seen": seen}
    print(f"{'PASS' if ok else 'FAIL'} {name}: {json.dumps(seen, ensure_ascii=False, default=str)[:400]}", flush=True)
    if not ok:
        failures.append(name)


def not_judged(name, why, seen):
    """A check whose numbers were measured but cannot be judged here (a timing check on a machine
    too loaded to time anything): its own kind of line, `UNJUDGED`, neither a pass nor a failure,
    counted apart in the summary so that a loaded run is seen and not read as a pass."""
    results[name] = {"pass": None, "not_judged": why, "seen": seen}
    print(f"UNJUDGED {name}: not judged ({why}) {json.dumps(seen, ensure_ascii=False, default=str)[:400]}", flush=True)
    unjudged.append(name)


def report(name, seen):
    """A measurement printed for comparison, judged by nobody: neither a pass nor a failure."""
    results[name] = {"pass": None, "report": True, "seen": seen}
    print(f"REPORT {name}: {json.dumps(seen, ensure_ascii=False, default=str)[:400]}", flush=True)


SESSION = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib", "session.sh")


def assistive_now():
    """Whether the session says an assistive client reads (tests/lib/session.sh), for windows
    started now."""
    try:
        return open(os.path.join(os.environ["SESS_STATE"], "assistive")).read().strip() == "on"
    except (KeyError, OSError):
        return False


def set_assistive(on):
    subprocess.run([SESSION, "assistive", "on" if on else "off"], check=True, timeout=20)


def known_or_check(name, ok, seen, known):
    """A check with a difference that is known and being worked on (`known`: the task and what
    differs): failing, it prints `KNOWN` (counted apart, like the components' settled checks,
    packages/components/test/settled.py), neither a pass nor a failure; passing, it prints
    `FIXED` as well, so the mark is removed."""
    if not known:
        return check(name, ok, seen)
    if not ok:
        results[name] = {"pass": None, "known": known, "seen": seen}
        print(f"KNOWN {name}: {known} {json.dumps(seen, ensure_ascii=False, default=str)[:400]}", flush=True)
        return
    print(f"FIXED {name}: passes; remove its known mark", flush=True)
    check(name, ok, seen)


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
        shutil.copy(os.path.join(kit, "tests", "conformance", "fixtures", "broken.canvas.txt"), os.path.join(broken, "broken.canvas.tsx"))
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


def t_clean_install():
    """A clean install loads every entry: a copy of the workspace without node_modules, `npm ci`
    from the lock file, then a canvas snapshot of all of kit/ with no entry file failing to load
    and no entry failing. (The lock file once did not know two workspace packages: a clean
    install did not link them and every component entry failed to load, silently.)"""
    import shutil
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    work = os.path.join(RESULTS, "clean-install")
    copy = os.path.join(work, "kit")
    shutil.rmtree(work, ignore_errors=True)
    skip = {"node_modules", "target", "build", "results", "run", "dist", ".git"}  # run: live sockets
    shutil.copytree(kit, copy, symlinks=True, ignore=lambda d, names: [n for n in names if n in skip])
    os.symlink(os.path.join(kit, "target"), os.path.join(copy, "target"))  # the native module, built
    t = time.time()
    p = subprocess.run(["npm", "ci", "--no-audit", "--no-fund"], cwd=copy, capture_output=True, text=True, timeout=300)
    ci_s = round(time.time() - t, 1)
    if p.returncode != 0:
        check("clean-install", False, {"step": "npm ci", "exit": p.returncode, "stderr": p.stderr[-600:]})
        return
    out = os.path.join(work, "out")
    t = time.time()
    p = subprocess.run([NODE, os.path.join(copy, "packages", "canvas", "node", "cli.mjs"), "snapshot", copy, "--out", out, "--scale", "1"],
                       cwd=copy, capture_output=True, text=True, timeout=420)
    idx = json.load(open(os.path.join(out, "index.json"))) if os.path.exists(os.path.join(out, "index.json")) else {}
    check("clean-install", p.returncode == 0 and idx.get("entries", 0) >= 20 and not idx.get("fileErrors") and idx.get("failed") == 0,
          {"npm_ci_s": ci_s, "snapshot_s": round(time.time() - t, 1), "entries": idx.get("entries"), "failed": idx.get("failed"),
           "fileErrors": idx.get("fileErrors"), "stderr": "" if p.returncode == 0 else p.stderr[-600:]})
    shutil.rmtree(work, ignore_errors=True)


def t_canvas_control():
    """The canvas's control API (apps/canvas/AGENTS.md): a headless canvas answers every request
    (canvas-control.mjs prints one check per line)."""
    here = os.path.dirname(os.path.abspath(__file__))
    p = subprocess.run([NODE, os.path.join(here, "canvas-control.mjs")], capture_output=True, text=True, timeout=300)
    seen = 0
    for line in p.stdout.splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        seen += 1
        check(r["name"], r["ok"], r.get("detail", {}))
    if p.returncode != 0 and seen == 0:
        check("canvas-control", False, {"exit": p.returncode, "stderr": p.stderr[-600:]})


SWITCH_BUDGET_FRAMES = 6    # any one switch, press to the frame that shows the entry (100 ms at 60 Hz)
SWITCH_MEDIAN_FRAMES = 2    # the median switch
# Judged only when the cores everything else used while the switches were timed leave this many
# free, and the canvas's threads waited for a core no longer than this per switch (T075; the
# calibration is in switch_run's docstring). The variables are for testing that path.
SWITCH_MIN_FREE_CORES = float(os.environ.get("KIT_SWITCH_MIN_FREE_CORES", "2"))
SWITCH_MAX_WAIT_MS = float(os.environ.get("KIT_SWITCH_MAX_WAIT_MS", "15"))


def first_visits(lines):
    """Each entry's first visit, slowest first: frames, ms, and the JavaScript render beside it."""
    out = [{"entry": l["entry"].split(":", 1)[-1], "frames": l["toPresentedFrames"], "ms": l.get("toPresentedMs"),
            "renderMs": (l.get("js") or {}).get("renderMs"), "ops": l.get("ops"),
            "viewMs": (l.get("js") or {}).get("viewMs"), "built": (l.get("js") or {}).get("built")}
           for l in lines if l.get("event") == "switch" and l.get("round") == 0 and "toPresentedFrames" in l]
    return sorted(out, key=lambda v: -v["frames"])


# The heavy entries whose first visits T075 follows. A sixth, the scrolling modes' compare entry,
# went with the modes (T080); the first demo app's two 10,000-row screens, printed but never
# judged (bound by reading every row from SQLite), went with the canvas's cleanup (T145).
HEAVY = ("BounceLists", "BarInsets", "Bar")


def switch_measure(rounds=2, name="switch", health=False):
    """The canvas in dev mode on its own entries, every entry switched to `rounds` times
    (tests/bench/switch.py), with what everything else on the machine used meanwhile
    (kitapp.Others): {"lines", "summary", "firsts", "others", "code", "stderr", "health"};
    `health` (asked for) is the canvas's own answer, read before it stops."""
    import shutil, signal
    from kitapp import line_call
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, name)
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    control = os.path.join(run, "control.sock")
    env = dict(os.environ, KIT_TRACE="1", KIT_TRACE_NATIVE="1", KIT_CANVAS_DARK="0", KIT_INSPECT=os.path.join(run, "inspect.sock"),
               XDG_STATE_HOME=os.path.join(run, "state"), KIT_CANVAS_CONTROL=control)
    log = open(os.path.join(run, "canvas.log"), "w")
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", os.path.join(kit, "apps", "canvas")],
                         cwd=kit, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        for _ in range(300):
            if '"first-frame"' in open(os.path.join(run, "canvas.log")).read():
                break
            time.sleep(0.1)
        others = Others(p.pid)
        b = subprocess.run([sys.executable, os.path.join(kit, "tests", "bench", "switch.py"), run, "--rounds", str(rounds),
                            "--check", str(SWITCH_BUDGET_FRAMES)], capture_output=True, text=True, timeout=600)
        others.stop()
        lines = [json.loads(l) for l in b.stdout.splitlines() if l.startswith("{")]
        h = None
        if health:
            try:
                h = line_call(control, {"op": "health"}, 10).get("ok") or {}
            except (OSError, ValueError) as e:
                h = {"error": repr(e)[:200]}
        return {"lines": lines, "summary": next((l for l in lines if l.get("event") == "summary"), {}), "firsts": first_visits(lines),
                "others": others, "code": b.returncode, "stderr": b.stderr, "health": h}
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)


def t_switch():
    switch_run()


def switch_run(suffix=""):
    """Switching entries in the canvas (apps/canvas, its own entries: the standard set), in dev
    mode as the owner uses it: every switch, first visit and repeat, from the press reaching
    JavaScript to the frame that shows the new entry, within SWITCH_BUDGET_FRAMES frames of 60 Hz,
    and the median within SWITCH_MEDIAN_FRAMES (tests/bench/switch.py).

    The times are wall times, so they hold only on a machine with cores to spare. What decides is
    how many cores everything else used while the switches were timed (kitapp.Others: busy CPU
    from /proc/stat over the window, less the canvas's own and this script's), not the load
    average, which in the OrbStack machines reads high while the CPUs are idle (T075). Beside it,
    how long the canvas's threads waited for a core while ready to run, per switch (schedstat):
    in the OrbStack machines the Mac takes cores from the machine without /proc/stat showing it,
    and only the wait sees that. When fewer than SWITCH_MIN_FREE_CORES are left free, or the wait
    is over SWITCH_MAX_WAIT_MS per switch, the check is reported as not judged (an UNJUDGED line,
    counted apart), never as a pass. A run that loses switches or has too few still fails,
    whatever the load. The first visits are printed, slowest first, with their render time,
    judged or not.

    Calibration (T075; tests/bench/switch_load.py: N busy loops at the app's own priority, two
    runs a level; medians). Hosted runners, 4 cores (run 50163022578), arm64 and x86_64:

        loops  others' cores  wait ms/switch  median frames  worst frames  Bar first visit ms
        0      0.01           1.6 / 2.0       0.53 / 0.72    2.3 / 2.6     23 / 25
        1      1.02           4.6 / 5.7       0.59 / 0.86    2.2 / 3.0     24 / 26
        2      2.03 / 2.01    13 / 16         0.68 / 1.07    3.3 / 4.7     25 / 38
        3      3.01 / 3.00    25 / 32         0.79 / 1.23    3.5 / 4.9     26 / 48
        4      3.92 / 3.88    44 / 66         1.12 / 1.96    4.6 / 6.3     49 / 77  (x86_64: 2 of 2 fail)
        6      3.92 / 3.89    51 / 77         1.25 / 2.13    5.6 / 7.6     54 / 59  (x86_64: 2 of 2 fail)

    The build machine, 10 cores, shared with other agents (8 runs, 0 to 10 loops): others used
    7.4 to 8.9 cores whatever the loops; the wait was 31 to 93 ms per switch; 6 of the 8 runs
    failed, one of them with free cores reading 2.6. So two free cores and 15 ms of waiting per
    switch: on the runners, judged up to one loop and not from two (where x86_64's first visits
    have grown by half); on the build machine, every one of those runs not judged.

    With `suffix` (`.assistive`), the same measurement is printed as REPORT lines named with it,
    not judged, and the canvas's `health` is read for whether it saw an assistive client.
    Either way each of the HEAVY entries' first visit is a REPORT line of its own."""
    m = switch_measure(name="switch", health=bool(suffix))
    s, firsts, o = m["summary"], m["firsts"], m["others"]
    json.dump(m["lines"], open(os.path.join(RESULTS, f"switch{suffix}.json"), "w"), indent=1)
    print(f"first visits{suffix and ' (' + suffix[1:] + ')'}, slowest first (frames of 60 Hz, ms, React's render ms, ops in the batch, "
          "our view build ms and the elements it built):", flush=True)
    for v in firsts:
        print(f"  {v['frames']:6.2f}  {v['ms'] or 0:7.1f} ms  render {v['renderMs'] if v['renderMs'] is not None else '?':>6}  ops {v['ops'] or 0:>5}"
              f"  view {v['viewMs'] if v['viewMs'] is not None else '?':>6}  built {v['built'] if v['built'] is not None else '?':>5}  {v['entry']}", flush=True)
    free = None if o.cores is None else round(o.cpus - o.cores, 2)
    wait = None if o.waited_ms is None or not s.get("switches") else round(o.waited_ms / s["switches"], 1)
    seen = {"switches": s.get("switches"), "median_frames": s.get("median_frames"), "worst_frames": s.get("worst_frames"),
            "late": s.get("late"), "missing": s.get("missing"), "others_cores": o.cores, "free_cores": free, "cores": o.cpus,
            "own_cores": o.own_cores, "wait_ms_per_switch": wait, "load": loadavg(),
            "slowest_first_visits": firsts[:5], "stderr": m["stderr"][-300:]}
    whole = bool(s) and s.get("switches", 0) >= 20 and not s.get("missing")
    for name in HEAVY:
        v = next((v for v in firsts if v["entry"].endswith("#" + name)), None)
        report(f"canvas.first-visit.{name}{suffix}", v and {k: v[k] for k in ("frames", "ms", "renderMs", "ops")})
    if suffix:
        h = m["health"] or {}
        check(f"canvas.health-assistive{suffix}", h.get("assistive") is True, {"assistive": h.get("assistive"), "error": h.get("error")})
        report(f"canvas.switch{suffix}", seen)
    elif whole and free is not None and free < SWITCH_MIN_FREE_CORES:
        not_judged("canvas.switch", f"others used {o.cores} of {o.cpus} cores, leaving {free}, under {SWITCH_MIN_FREE_CORES}", seen)
    elif whole and wait is not None and wait > SWITCH_MAX_WAIT_MS:
        not_judged("canvas.switch", f"the canvas waited {wait} ms a switch for a core, over {SWITCH_MAX_WAIT_MS}", seen)
    else:
        check("canvas.switch", m["code"] == 0 and whole and (s.get("median_frames") or 99) <= SWITCH_MEDIAN_FRAMES, seen)


def t_assistive():
    """With an assistive client reading (tests/lib/session.sh assistive on), for the windows of
    this group only: the renderer's accessibility path runs in every run. The accessibility
    checks; then the canvas's switches measured again, as REPORT lines named `.assistive` (not
    judged: what an assistive client's reading costs a first visit is followed in T075), with the
    canvas's `health` saying an assistive client reads."""
    set_assistive(True)
    try:
        t_accessibility()
        switch_run(".assistive")
    finally:
        set_assistive(False)


def t_motion():
    """Motion from app code (tests/conformance/motion/main.tsx): a change the app's own code
    makes, on an element with a transition or spring class, animates: what is drawn passes
    through values between the start and the end, and reaches the end. Elements that ask for no
    motion land at once; the first render, an appearance switch and rows a virtual list brings
    in while scrolling land at once. Sampled with the inspect interface's `drawn`."""
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "motion.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/conformance/motion/main.tsx",
                    "--out", bundle, "--css", "tests/conformance/motion/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    a = App(bundle=bundle, size="600x800", n=5)
    ins = a.inspect

    def drawn(*ids):
        return ins.call("drawn", ids=list(ids))

    def run(press, ids, span=0.8):
        """Press (or call), then sample what is drawn for `ids` for `span` seconds."""
        t0 = time.time()
        press()
        out = []
        while time.time() - t0 < span:
            out.append((round((time.time() - t0) * 1000), drawn(*ids)))
        ins.idle(5)
        out.append(("end", drawn(*ids)))
        return out

    def series(samples, id, f):
        return [(t, None if d[id] is None else round(f(d[id]), 3)) for t, d in samples]

    def between(xs, lo, hi):
        """Values strictly between the start and the end, with some margin."""
        m = (hi - lo) * 0.03
        return [x for _, x in xs if x is not None and lo + m < x < hi - m]

    w = lambda d: d["bounds"][2]
    y = lambda d: d["bounds"][1]
    try:
        a.wait_first_frame()
        a.wait_sockets()
        # First render: an element with an entrance, present from the first frame, is drawn whole.
        first = drawn("at-start")["at-start"]
        check("motion.first-render", first and first["opacity"] == 1 and not first["moving"], first)
        ins.call("appearance", dark=False)
        ins.idle(5)

        # Sampling is timed by this script, so a busy machine can leave a gap of a hundred
        # milliseconds between samples and miss a short motion. A scenario whose checks fail
        # with such a gap in its first 300 ms is played again (up to three times); a failure
        # with dense samples is reported at once.
        def dense(samples):
            ts = [t for t, _ in samples if t != "end" and t <= 300]
            return len(ts) > 2 and max(b - a_ for a_, b in zip(ts, ts[1:])) < 50

        def tried(scenario, tries=3):
            for i in range(tries):
                results, sampled = scenario()
                if all(ok for _, ok, _ in results) or i == tries - 1 or all(dense(s) for s in sampled):
                    break
            for name, ok, seen in results:
                check(name, ok, dict(seen, attempts=i + 1))

        state = {"wide": False, "open": False}

        def toggled():
            if state["wide"]:
                a.action("toggle")
                ins.idle(5)
            s = run(lambda: a.action("toggle"), ["tween", "spring", "plain", "fader", "follower"])
            state["wide"] = True
            tw, sp, pl = series(s, "tween", w), series(s, "spring", w), series(s, "plain", w)
            # The sibling the tween pushes moves with it, instead of jumping to where it ends up.
            fx = series(s, "follower", lambda d: d["bounds"][0])
            x1 = fx[-1][1]
            gap = x1 - tw[-1][1]  # the follower's x minus the tween's width, at rest
            mids = between(tw, 40, 240)
            op, sc = series(s, "fader", lambda d: d["opacity"]), series(s, "fader", lambda d: d["scale"])
            return [
                ("motion.sibling-follows", len(between(fx, x1 - 200, x1)) >= 2 and all(abs(f[1] - (t[1] + gap)) < 1.5 for f, t in zip(fx, tw)),
                 {"follower_x": fx[:10] + fx[-1:]}),
                ("motion.transition", len(mids) >= 2 and all(b >= a_ - 0.01 for a_, b in zip(mids, mids[1:])) and tw[-1][1] == 240,
                 {"tween_width": tw[:12] + tw[-1:]}),
                ("motion.spring", len(between(sp, 40, 240)) >= 2 and sp[-1][1] == 240, {"spring_width": sp[:12] + sp[-1:]}),
                ("motion.none-asked-lands-at-once", not between(pl, 40, 240) and pl[-1][1] == 240, {"plain_width": pl[:4] + pl[-1:]}),
                ("motion.paint", len(between(op, 0.2, 1.0)) >= 2 and len(between(sc, 1.0, 1.1)) >= 2 and op[-1][1] == 0.2 and sc[-1][1] == 1.1,
                 {"opacity": op[:10] + op[-1:], "scale": sc[:10] + sc[-1:]}),
            ], [s]
        tried(toggled)

        # A spring that gets a new target mid-flight keeps going from where it is (and with its
        # velocity) instead of jumping to either end.
        def retargeted():
            if not state["wide"]:
                a.action("toggle")
                ins.idle(5)
            a.action("toggle")  # back to narrow
            time.sleep(0.12)
            before = w(drawn("spring")["spring"])
            s = run(lambda: a.action("toggle"), ["spring"])  # wide again, mid-flight
            state["wide"] = True
            sp = series(s, "spring", w)
            # The press takes a moment to land, so `before` is context only. Kept velocity shows
            # as the width going on shrinking for a while after the new (wider) target lands,
            # then turning; a jump or a restart would show as a sample at either end or a step
            # of half the travel. Only the first 250 ms count, where the turn happens.
            mid = [x for t, x in sp[:-1] if t < 250]
            steps = [abs(b - a_) for a_, b in zip(mid, mid[1:])]
            return [("motion.retarget", bool(mid) and 40 < before < 240 and mid[0] not in (40.0, 240.0) and min(mid) < mid[0]
                     and max(steps, default=0) < 100 and sp[-1][1] == 240,
                     {"before": round(before, 1), "after": sp[:8] + sp[-1:], "largest_step": round(max(steps, default=0), 1)})], [s]
        tried(retargeted)

        # A curve that leaves 0..1 plays exactly (T147): 250 ms of cubic-bezier(0.34, 1.4, 0.64,
        # 1) passes each end by 5.3% of the travel (10.6 px of 200) and is at rest by 250 ms,
        # growing and shrinking alike. A spring of the same overshoot would still be moving.
        def overshoot():
            out, sampled = [], []
            for wide in (True, False):
                if state["wide"] == wide:
                    a.action("toggle")
                    ins.idle(5)
                # From rest at the other end: a turn that starts while the last one is still
                # moving reverses it, on a shorter way with a smaller overshoot.
                start = 40 if wide else 240
                for _ in range(50):
                    if w(drawn("overshoot")["overshoot"]) == start:
                        break
                    time.sleep(0.05)
                time.sleep(0.1)
                s = run(lambda: a.action("toggle"), ["overshoot"], span=0.6)
                state["wide"] = wide
                ov = [(t, x) for t, x in series(s, "overshoot", w) if x is not None]
                end = 240 if wide else 40
                past = max(x - 240 for _, x in ov) if wide else max(40 - x for _, x in ov)
                out.append((f"motion.overshoot-{'grow' if wide else 'shrink'}", 6 <= past <= 12 and ov[-1][1] == end,
                            {"past_the_end": round(past, 2), "width": [p for i, p in enumerate(ov) if i == 0 or p[1] != ov[i - 1][1]]}))
                sampled.append(s)
            return out, sampled
        tried(overshoot)

        # A change made by a timer, with no input in the window when it lands.
        def timed():
            s = run(lambda: a.action("timer"), ["timed"], span=0.9)
            tm = series(s, "timed", w)
            lo, hi = sorted([tm[0][1], tm[-1][1]])
            after = [(t - 300, d) for t, d in s if t != "end" and t >= 300]
            return [("motion.from-a-timer", len(between(tm, lo, hi)) >= 2 and (lo, hi) == (40.0, 240.0),
                     {"timed_width": [x for x in tm if x[1] not in (lo, hi)][:10] + tm[-1:]})], [after]
        tried(timed)

        # Enter and exit: the popup scales and fades in, then fades out and is removed; a
        # second element leaves on the design's ease-in curve.
        def opened():
            if state["open"]:
                a.action("open")
                ins.idle(5)
            s = run(lambda: a.action("open"), ["popup"], span=0.5)
            state["open"] = True
            op, sc = series(s, "popup", lambda d: d["opacity"]), series(s, "popup", lambda d: d["scale"])
            return [("motion.enter", len(between(op, 0, 1)) >= 2 and len(between(sc, 0.9, 1.0)) >= 1 and op[-1][1] == 1,
                     {"opacity": op[:10] + op[-1:], "scale": sc[:10]})], [s]
        tried(opened)

        def closed():
            if not state["open"]:
                a.action("open")
                ins.idle(5)
            s = run(lambda: a.action("open"), ["popup", "ease-in-exit"], span=0.5)
            state["open"] = False
            op = series(s, "popup", lambda d: d["opacity"])
            exiting = [t for t, d in s if d["popup"] and d["popup"]["exiting"]]
            # `transition duration-200 ease-in exit-fade`: the exit plays on the exact curve,
            # slow at first: 50 to 90 ms after it starts (a quarter to under half of the way), an
            # ease-in fade (0.4, 0, 1, 1) has done at most about a third, where an ease-out one
            # would have done most of it.
            ei = series(s, "ease-in-exit", lambda d: d["opacity"])
            t0 = next((t for t, x in ei if x is not None and x < 0.999), None)
            early = [x for t, x in ei if t0 is not None and t != "end" and x is not None and 50 <= t - t0 <= 90]
            return [
                ("motion.exit", len(between(op, 0, 1)) >= 2 and bool(exiting) and op[-1][1] is None, {"opacity": op[:10] + op[-1:]}),
                ("motion.exit-ease-in", len(between(ei, 0, 1)) >= 2 and ei[-1][1] is None and bool(early) and min(early) > 0.55,
                 {"opacity": ei[:14] + ei[-1:], "50_to_90ms_in": early}),
            ], [s]
        tried(closed)

        # Added in an animated commit without an entrance: drawn whole from its first frame.
        s = run(lambda: a.action("add-plain"), ["added"], span=0.4)
        seen = [d["added"] for _, d in s if d["added"]]
        check("motion.no-entrance-appears-whole", seen and all(d["opacity"] == 1 and d["bounds"] == d["target"] for d in seen),
              {"first_seen": seen and seen[0]})

        # Layout: a row inserted above moves the rows below; removed, they close up.
        s = run(lambda: a.action("insert"), ["item-a", "item-new"], span=0.6)
        ya = series(s, "item-a", y)
        y1 = ya[-1][1]  # one row (20 points) lower than where it was
        check("motion.layout", len(between(ya, y1 - 20, y1)) >= 2 and ya[0][1] < y1, {"item_a_y": ya[:10] + ya[-1:]})
        a.action("insert")
        ins.idle(5)

        # The appearance switch lands at once, even on an element with a transition: no colour
        # between the light and the dark one is ever drawn.
        light_fill = drawn("swatch")["swatch"]["fill"]
        s = run(lambda: ins.call("appearance", dark=True), ["swatch"], span=0.5)
        fills = [d["swatch"]["fill"] for _, d in s]
        check("motion.appearance-lands-at-once", light_fill == "#ff0000ff" and set(fills) <= {"#ff0000ff", "#0000ffff"} and fills[-1] == "#0000ffff",
              {"before": light_fill, "fills_drawn_after": sorted(set(fills))})
        ins.call("appearance", dark=False)
        ins.idle(5)

        # A pressed control never changes size or place and never pops on release: with a real
        # pointer held down then released, frame by frame, its bounds and scale stay put while its
        # colour changes (press-plain: only active:bg-*; press-transition: the same with a
        # transition class). The press also changes app state, as a control's does.
        def pixel(pid, d):
            """The colour drawn at the middle of the element, from the backend's own snapshot."""
            from PIL import Image
            path = os.path.join(RUN, "motion-press.png")
            ins.call("snapshot", path=path)
            im = Image.open(path).convert("RGB")
            b = d["bounds"]
            k = im.size[0] / 600  # the window is 600 points wide
            return "#%02x%02x%02x" % im.getpixel((int((b[0] + b[2] / 2) * k), int((b[1] + b[3] / 2) * k)))

        for pid in ("press-plain", "press-transition"):
            x, yy = centre(a, pid)
            pointer("move", int(x), int(yy))
            time.sleep(0.2)
            rest = drawn(pid)[pid]
            before_px = pixel(pid, rest)
            count0 =(find(a.tree(), "counter") or {}).get("label")
            seen, t0 = [], time.time()
            pointer("down")
            while time.time() - t0 < 0.35:
                seen.append(("down", round((time.time() - t0) * 1000), drawn(pid)[pid]))
            held = pixel(pid, rest)
            pointer("up")
            t1 = time.time()
            while time.time() - t1 < 0.5:
                seen.append(("up", round((time.time() - t1) * 1000), drawn(pid)[pid]))
            ins.idle(5)
            after = pixel(pid, rest)
            moved = [(p, t, d["bounds"], d["target"], d["scale"]) for p, t, d in seen
                     if d["bounds"] != rest["bounds"] or d["target"] != rest["bounds"] or d["scale"] != rest["scale"] or d["moving"]]
            # The press landed: the app's state changed (the press colour is painted by the
            # renderer as a state, which `drawn` does not report).
            count1 = (find(a.tree(), "counter") or {}).get("label")
            check(f"motion.press-stays-put.{pid}", not moved and count1 != count0 and held != before_px and after == before_px,
                  {"rest": [rest["bounds"], rest["scale"]], "samples": len(seen), "moved": moved[:4], "count": [count0, count1],
                   "colour_at_rest_held_released": [before_px, held, after]})
            ins.idle(5)

        # Pressed and released colours change at once (owner: the pressed state is not
        # animated): with a real pointer held down, every frame drawn from the first one after
        # the press has the full pressed colour, and every frame from the first one after the
        # release has the rest colour; no colour in between, in either direction. Frames are the
        # backend's own snapshots, taken back to back.
        def frames_after(action, pid, rest, ms):
            action()
            out, t0 = [], time.time()
            while time.time() - t0 < ms / 1000:
                out.append(pixel(pid, rest))
            return out

        for pid in ("press-plain", "press-transition"):
            x, yy = centre(a, pid)
            pointer("move", int(x), int(yy))
            time.sleep(0.2)
            ins.idle(5)
            rest = drawn(pid)[pid]
            rest_px = pixel(pid, rest)
            down = frames_after(lambda: pointer("down"), pid, rest, 300)
            pressed_px = down[-1]
            up = frames_after(lambda: pointer("up"), pid, rest, 300)
            ins.idle(5)
            # The first snapshot may still be the frame before the event reached the app (the
            # pointer goes through the compositor); after the first change, nothing but the end.
            def clean(seq, before, after):
                i = next((k for k, c in enumerate(seq) if c != before), len(seq))
                return i <= 2 and all(c == after for c in seq[i:])
            check(f"motion.press-instant.{pid}", pressed_px != rest_px and clean(down, rest_px, pressed_px) and clean(up, pressed_px, rest_px),
                  {"rest": rest_px, "pressed": pressed_px, "down": down[:8], "up": up[:8], "frames": [len(down), len(up)]})

        # Rows a virtual list brings in while scrolling do not play their entrance or fly in:
        # the React list, and the template list whose rows the core builds (docs/lists.md).
        for list_id, prefix, name in (("vlist", "v-", "virtual-rows-land"), ("tlist", "t-", "template-rows-land")):
            x, yy = centre(a, list_id)
            pointer("move", int(x), int(yy))
            before = set(ids(a.tree(), prefix))
            for _ in range(30):
                pointer("scroll", 10)
            # While the list glides, every row is drawn short of its resting place by the same
            # distance; a row that flew in on its own would be off by more than the others.
            t0, fresh, off = time.time(), {}, []
            while time.time() - t0 < 1.0:
                now = ids(a.tree(), prefix)
                new = [k for k in now if k not in before]
                if not new:
                    continue
                got = drawn(*now)
                glide = [d["target"][1] - d["bounds"][1] for k, d in got.items() if d and k in before]
                for k in new:
                    d = got.get(k)
                    if d and k not in fresh:
                        fresh[k] = d
                    if d and glide:
                        off.append(abs((d["target"][1] - d["bounds"][1]) - glide[0]))
            faded = {k: d for k, d in fresh.items() if d["opacity"] < 1 or d["exiting"]}
            check(f"motion.{name}", len(fresh) > 0 and not faded and max(off, default=0) < 1,
                  {"new_rows": len(fresh), "faded": list(faded.items())[:3], "largest_offset_from_glide": round(max(off, default=0), 2)})

        # A record the app inserts: its row appears whole and in place at once, its entrance
        # class notwithstanding (D62: no entrance motion on list rows by default).
        a.inspect.call("scroll", id="tlist", y=0)
        ins.idle(3)
        # (`target` leaves out the list's scroll offset, which the renderer's scroll anchoring
        # changes when a row is inserted above the visible ones; so the row is judged by being
        # drawn whole at first sight and never moving after.)
        a.action("t-insert")
        t0, frames = time.time(), []
        while time.time() - t0 < 0.8:
            d = drawn("t--2001", "t-0")
            if d.get("t--2001"):
                frames.append(d)
        ins.idle(3)
        end = drawn("t--2001", "t-0")
        still = all(f[k]["bounds"] == end[k]["bounds"] for f in frames for k in ("t--2001", "t-0") if f.get(k) and end.get(k))
        whole = all(f["t--2001"]["opacity"] == 1 and f["t--2001"]["scale"] == 1 for f in frames)
        check("motion.template-insert-lands", len(frames) > 0 and still and whole,
              {"samples": len(frames), "first": frames[0] if frames else None, "end": end})

        # At its top, a list shows a row inserted first (as a Mac table does); scrolled away, it
        # keeps the rows in view where they are (docs/lists.md, "Inserting at the top").
        def offset(list_id):
            return next((l["offset"] for l in ins.call("lists")["lists"] if l["id"] == list_id), None)
        box = drawn("tlist")["tlist"]
        top = {"offset": offset("tlist"), "new_y": end["t--2001"] and end["t--2001"]["bounds"][1], "list_y": box["bounds"][1]}
        check("lists.insert-at-top-shows", top["offset"] == 0 and top["new_y"] == top["list_y"], top)
        a.inspect.call("scroll", id="tlist", y=400)
        ins.idle(3)
        seen = drawn("t-22")["t-22"]
        a.action("t-insert")
        ins.idle(3)
        after = drawn("t-22")["t-22"]
        away = {"offset_before": 400, "offset_after": offset("tlist"), "t-22_before": seen and seen["bounds"][1], "t-22_after": after and after["bounds"][1]}
        check("lists.insert-above-keeps-view", seen is not None and after is not None and seen["bounds"][1] == after["bounds"][1], away)
    finally:
        a.stop()


def t_lists():
    """Lists (D70, docs/lists.md): no presented frame shows an empty row slot, under wheel steps,
    touchpad flings and jumps far down the list, for the React list (rows from JavaScript, waited
    for) and the template list (rows built by the core). Frame times during the same scrolls are
    recorded alongside, so a slowdown that waiting causes is seen and tracked."""
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "bench"))
    import lists  # noqa: E402

    class Args:
        size = "800x600"
        mode = "sync"
        painter = "cpu"
        single = False
    for tab in ("big", "template"):
        Args.tab = tab
        worst = {"blank_frames": 0, "frames": 0, "scripts": {}}
        for script in ("wheel", "fling-5000", "jump"):
            r = lists.run_one(Args, script)
            worst["blank_frames"] += r["blank_frames"]
            worst["frames"] += r["frames"]
            worst["scripts"][script] = {k: r[k] for k in ("frames", "blank_frames", "most_empty_rows", "frame_ms", "over_budget", "waits", "load")}
        check(f"lists.{tab}.no-empty-rows", worst["frames"] > 20 and worst["blank_frames"] == 0, worst)
        times = {s: v["frame_ms"] for s, v in worst["scripts"].items()}
        check(f"lists.{tab}.frame-times", all(times.values()), {s: (t, worst["scripts"][s]["over_budget"]) for s, t in times.items()})


def t_busy():
    """The busy state (docs/threads.md): a handler that blocks for 3 s (tests/bench/threads).
    The app's not answering is noticed within the limit, through an inspect request answered off
    the interface thread, and ends when the handler returns, with its new state shown. With the
    app on the interface thread (KIT_THREAD=interface), no frame is drawn while it is stuck: the
    window keeps its last frame and shows nothing the app has not produced. With the app in a
    worker (the default), a jump in the React list during the handler waits for rows past the
    limit, and the window is then drawn busy (dimmed, a loader, no input) until the app answers."""
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "threads.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/bench/threads/main.tsx",
                    "--out", bundle, "--css", "tests/bench/threads/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    model = os.environ.get("KIT_THREAD") or "worker"
    a = App(bundle=bundle, size="900x700", n=6)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        ins = a.inspect
        limit = ins.call("busy")["limit_ms"]
        before = find(a.tree(), "count").get("label")
        ins.call("lists", record=True)
        x, y = centre(a, "slow-3000")
        pointer("move", int(x), int(y))
        t0 = time.time() * 1000
        pointer("click")
        if model == "worker":
            time.sleep(0.2)
            ins.call("scroll", id="rlist", y=150000)  # rows the app cannot give for 3 s
        noticed, shown, t = None, False, time.time()
        while time.time() - t < 8:
            b = ins.call("busy")
            if b["busy"] and noticed is None:
                noticed = round(time.time() * 1000 - t0)
            shown |= bool(b["shown"])
            if noticed is not None and not b["busy"]:
                break
            time.sleep(0.05)
        ins.idle(5)
        rec = ins.call("lists", record=False)
        b = ins.call("busy")
        after = find(a.tree(), "count").get("label")
        stall = b["stalls"][-1] if b["stalls"] else None
        during = [round(f["at"] - t0) for f in rec["frames"] if t0 + 150 < f["at"] < t0 + 2850]
        seen = {"model": model, "limit_ms": limit, "noticed_after_ms": noticed, "stall": stall, "count": [before, after], "frames_while_stuck": during[:20]}
        check("busy.noticed", noticed is not None and noticed <= limit + 600 + (200 if model == "worker" else 0), seen)
        check("busy.answered", stall is not None and stall["ms"] >= 1800 and not b["busy"] and after != before, seen)
        if model == "worker":
            check("busy.drawn-busy", shown and not b["shown"], seen)
        else:
            check("busy.no-frame-while-stuck", not during, seen)
    finally:
        a.stop()


def t_no_async_load():
    """No asynchronous list loading (D76, docs/lists.md): neither list, the React list or the
    template list, draws a blank row that is filled in later: when it is mounted, when the data
    changes, on a jump far down, and during a fling while the app's JavaScript is busy for 500 ms
    (tests/bench/threads). For the last, the longest time between two frames while the list moves
    is recorded: the React list waits for its rows, so it stalls instead of drawing blanks."""
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "bench"))
    import lists  # noqa: E402
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "threads.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/bench/threads/main.tsx",
                    "--out", bundle, "--css", "tests/bench/threads/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    a = App(bundle=bundle, size="900x700", n=8)

    def press(name):
        x, y = centre(a, name)
        pointer("move", int(x), int(y))
        pointer("click")

    def recorded(step):
        a.inspect.call("lists", record=True)
        step()
        a.inspect.idle(5)
        return a.inspect.call("lists", record=False)

    def blanks(rec):
        out = {}
        for lid in ("rlist", "tlist"):
            fs = [f for f in rec["frames"] if any(x.get("id") == lid for x in f["lists"])]
            out[lid] = {"frames": len(fs), "blank_frames": sum(1 for f in fs if any(x["empty"] for x in f["lists"] if x.get("id") == lid))}
        return out

    def stall(rec, lid, t0):
        """The longest gap between drawn frames from the fling until the list stops moving."""
        fs = [f for f in rec["frames"] if f["at"] >= t0]
        moving = [i for i in range(1, len(fs)) if [x.get("offset") for x in fs[i]["lists"] if x.get("id") == lid] != [x.get("offset") for x in fs[i - 1]["lists"] if x.get("id") == lid]]
        if not moving:
            return None
        span = fs[: moving[-1] + 1]
        return round(max(b["at"] - p["at"] for p, b in zip(span, span[1:])), 1) if len(span) > 1 else None

    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        seen = {}
        press("lists")  # unmount both lists
        time.sleep(0.6)
        seen["mount"] = blanks(recorded(lambda: (press("lists"), time.sleep(1.0))))
        seen["data"] = blanks(recorded(lambda: (press("data"), time.sleep(1.0))))

        def jump():
            for y in (150000, 3000, 240000):
                a.inspect.call("scroll", id="rlist", y=y)
                a.inspect.call("scroll", id="tlist", y=y)
                time.sleep(0.6)
        seen["jump"] = blanks(recorded(jump))
        for lid in ("rlist", "tlist"):
            box = {}

            def busy_fling():
                press("slow-500")
                time.sleep(0.05)
                x, y = centre(a, lid)
                pointer("move", int(x), int(y))
                box["t0"] = time.time() * 1000
                pointer("swipe", 40, 6, 8)
                time.sleep(2.5)
            rec = recorded(busy_fling)
            r = blanks(rec)[lid]
            r["longest_stall_ms"] = stall(rec, lid, box["t0"])
            r["waits"] = lists.stats_ms([w["ms"] for w in rec["waits"]])
            seen[f"busy-fling-{lid}"] = r
        total = sum(v["blank_frames"] for k, v in seen.items() if k.startswith("busy")) + sum(
            v[l]["blank_frames"] for k, v in seen.items() if not k.startswith("busy") for l in ("rlist", "tlist"))
        counted = sum(v["frames"] for k, v in seen.items() if k.startswith("busy")) + sum(
            v[l]["frames"] for k, v in seen.items() if not k.startswith("busy") for l in ("rlist", "tlist"))
        seen["model"] = os.environ.get("KIT_THREAD") or "worker"
        check("no-async-load.no-blank-row", counted > 50 and total == 0, seen)
        check("no-async-load.mounted-with-rows", seen["mount"]["rlist"]["frames"] > 0 and seen["mount"]["tlist"]["frames"] > 0, seen["mount"])
    finally:
        a.stop()


def t_one_pass():
    """One update in one pass (D76, docs/threads.md): a React update reaches the screen whole.
    The fixture (tests/bench/onepass) steps 300 times; each step changes 500 boxes, replaces half
    of a list and sets a marker from a layout effect (a second commit in the same task), while a
    spinner keeps the renderer drawing at full rate. Every frame drawn meanwhile is recorded with
    the props of some of those elements as the tree held them for that frame (the inspect request
    `lists` with KIT_WATCH_NODES): no frame may show part of a step."""
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "onepass.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/bench/onepass/main.tsx",
                    "--out", bundle, "--css", "tests/bench/onepass/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    boxes = ["b-0", "b-1", "b-250", "b-499"]
    watch = boxes + ["marker", "ilast", "i-0", "i-74"]
    a = App(bundle=bundle, size="900x700", n=7, env={"KIT_WATCH_NODES": ",".join(watch)})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        ins = a.inspect
        ins.call("lists", record=True)
        x, y = centre(a, "run")
        pointer("move", int(x), int(y))
        pointer("click")
        t = time.time()
        while time.time() - t < 30:
            time.sleep(0.25)
            d = find(a.tree(), "done")
            if d and str(d.get("label", "")).startswith("done") and d.get("label") != "done 0":
                break
        time.sleep(0.3)
        rec = ins.call("lists", record=False)
        num = lambda raw, p: next((int(v[1:]) for v in (raw or {}).values() if isinstance(v, str) and v[:1] == p and v[1:].isdigit()), None)
        frames, partial, steps = 0, [], set()
        for f in rec["frames"]:
            w = f.get("watched") or {}
            if not all(k in w for k in boxes + ["marker", "ilast"]):
                continue
            frames += 1
            ps = [num(w[k], "p") for k in boxes + ["ilast"]]
            m = num(w["marker"], "m")
            s = ps[0]
            steps.add(s)
            odd = s is not None and s % 2 == 1
            whole = len(set(ps)) == 1 and m == s and (("i-74" in w) == odd) and (("i-0" in w) == (not odd))
            if not whole:
                partial.append({"seq": f.get("seq"), "p": ps, "m": m, "i0": "i-0" in w, "i74": "i-74" in w})
        seen = {"frames": frames, "steps_drawn": len(steps), "partial_frames": len(partial), "first_partial": partial[:5],
                "frame_gap_ms": None}
        ats = [f["at"] for f in rec["frames"]]
        if len(ats) > 2:
            gaps = sorted(b - a_ for a_, b in zip(ats, ats[1:]))
            seen["frame_gap_ms"] = {"median": round(gaps[len(gaps) // 2], 1), "max": round(gaps[-1], 1)}
        check("one-pass.exercised", frames >= 100 and len(steps) >= 50, seen)
        check("one-pass.no-partial-frame", frames > 0 and not partial, seen)
    finally:
        a.stop()


def t_scroll_record():
    """The scroll recorder in the canvas, started as the owner starts it (dev mode on kit/ with
    KIT_SCROLL_RECORD) with "Glide and stretch" opened from the sidebar: a fling over each of its
    two lists must leave scroll events (`ev`), drawn frames with the offsets of both (`fr`) and
    every frame the window ended (`enc`) in the recording
    (crates/backend-rune/src/scroll_record.rs). The display's refresh rate and present times
    (`enc`'s `hz`, `pr`) are reported, not required: a headless session has neither; macOS
    gives both."""
    import shutil, signal
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "scroll-record")
    KEYS = ("scroll-long", "scroll-short")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    sock = os.path.join(run, "inspect.sock")
    rec = os.path.join(run, "rec.jsonl")
    env = dict(os.environ, KIT_SCROLL_RECORD=rec, KIT_CANVAS_DARK="0", KIT_INSPECT=sock, XDG_STATE_HOME=os.path.join(run, "state"))
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", kit],
                         cwd=kit, env=env, stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10)

    def nodes(n, acc):
        for c in n if isinstance(n, list) else [n]:
            acc.append(c)
            nodes(c.get("children") or [], acc)
        return acc
    try:
        entry = None
        for _ in range(600):
            try:
                all_ = nodes(call("tree").get("ok") or [], [])
                entry = next((n for n in all_ if str(n.get("id", "")).startswith("entry:") and (n.get("label") or "").endswith("Glide and stretch")), None)
                if entry:
                    break
            except Exception:
                pass
            time.sleep(0.1)
        call("act", id=entry["id"], action="press")
        lists = {}
        for _ in range(100):
            time.sleep(0.1)
            try:
                all_ = nodes(call("tree").get("ok") or [], [])
            except Exception:
                continue
            lists = {k: next((n for n in all_ if str(n.get("id", "")).endswith(k)), None) for k in KEYS}
            if all(lists.values()):
                break
        o = window_rect(p.pid)
        for k, n in lists.items():
            b = n["bounds"]
            pointer("move", int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2))
            time.sleep(0.3)
            pointer("swipe", 20, 6, 8)
            time.sleep(2.0)
        time.sleep(0.5)
        lines = [json.loads(l) for l in open(rec)] if os.path.exists(rec) else []
        kinds = {}
        for l in lines:
            kinds[l["k"]] = kinds.get(l["k"], 0) + 1
        both = [l for l in lines if l["k"] == "fr" and set(KEYS) <= set(l.get("y", {}))]
        moved = {k: max((abs(l["y"][k]) for l in both), default=0) for k in KEYS}
        hz = [l["hz"] for l in lines if l["k"] == "enc" and l.get("hz")]
        ok = kinds.get("ev", 0) > 0 and len(both) > 0 and all(v > 0 for v in moved.values()) and kinds.get("enc", 0) > 0
        check("canvas.scroll-record", ok, {"kinds": kinds, "fr_with_all": len(both), "moved": moved, "hz": hz[-1] if hz else None,
                                           "keys": [l["found"] for l in lines if l["k"] == "keys"][-1:]})
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)


REDRAW_ENTRY = """import { entry } from "@rouge-kit/canvas";

const ROWS = Array.from({ length: 40 }, (_, i) => i);

export const Redraw = entry("Redraw", () => (
  <view className="flex flex-col gap-2 h-64">
    <text testID="redraw-version" className="text-sm">Version 1</text>
    <scroll testID="redraw-list" className="grow min-h-0">
      <view className="flex flex-col">
        {ROWS.map((i) => <text key={i} className="h-7 text-sm">Row {i}</text>)}
      </view>
    </scroll>
  </view>
), { size: [240, 300] });
"""


def t_redraw():
    """Changes reach the screen with no input: in the canvas's real window (on macOS opened
    behind, never clicked, as open-mac --background does), an inspect scroll is drawn within three
    frames and 250 ms, and a hot update of the shown entry is in the committed tree (which only a
    frame commits) within 2 s of the save. Runs on Linux in the sway session and on macOS as is.
    On macOS a window covered whole draws nothing until it is uncovered, then at once."""
    import shutil, signal, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "redraw")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    # Not under tests/ (dev mode does not watch it); inside kit/ so the entry resolves the
    # workspace's packages; build/ is ignored by git.
    os.makedirs(os.path.join(kit, "build"), exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="redraw-", dir=os.path.join(kit, "build"))
    src = os.path.join(scratch, "redraw.canvas.tsx")
    open(src, "w").write(REDRAW_ENTRY)
    sock = os.path.join(run, "inspect.sock")
    rec = os.path.join(run, "rec.jsonl")
    env = dict(os.environ, KIT_SCROLL_RECORD=rec, KIT_SCROLL_RECORD_KEYS="redraw-list", KIT_CANVAS_DARK="0", KIT_INSPECT=sock,
               RUNE_OPEN_INACTIVE="1", XDG_STATE_HOME=os.path.join(run, "state"))
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", scratch],
                         cwd=kit, env=env, stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10)

    def nodes():
        acc, stack = [], [call("tree").get("ok") or []]
        while stack:
            n = stack.pop()
            for c in n if isinstance(n, list) else [n]:
                acc.append(c)
                stack.append(c.get("children") or [])
        return acc

    def lines(k):
        return [json.loads(l) for l in open(rec) if f'"k":"{k}"' in l] if os.path.exists(rec) else []
    seen = {}
    try:
        entry = None
        for _ in range(600):
            try:
                entry = next((n for n in nodes() if str(n.get("id", "")).startswith("entry:") and (n.get("label") or "").endswith("Redraw")), None)
                if entry:
                    break
            except Exception:
                pass
            time.sleep(0.1)
        call("act", id=entry["id"], action="press")
        for _ in range(100):
            if any(n.get("id") == "redraw-list" for n in nodes()):
                break
            time.sleep(0.1)
        time.sleep(0.5)
        # An inspect scroll: drawn within three frames.
        enc0 = max((e["seq"] for e in lines("enc")), default=0)
        t0 = time.time()
        call("scroll", id="redraw-list", y=40.0)
        fr = None
        while time.time() - t0 < 2.0 and not fr:
            fr = next((f for f in lines("fr") if f["enc"] > enc0 and f["y"].get("redraw-list") == 40.0), None)
            time.sleep(0.01)
        seen["scroll"] = {"ms": round((time.time() - t0) * 1000), "frames": fr["enc"] - enc0 if fr else None}
        # A hot update: in the committed tree within 2 s of the save.
        open(src, "w").write(REDRAW_ENTRY.replace("Version 1", "Version 2"))
        t0 = time.time()
        shown = False
        while time.time() - t0 < 5.0 and not shown:
            try:
                shown = any((n.get("label") or "") == "Version 2" for n in nodes())
            except Exception:
                pass
            time.sleep(0.02)
        seen["hot_update"] = {"ms": round((time.time() - t0) * 1000) if shown else None}
        log = open(os.path.join(run, "canvas.log")).read()
        seen["hmr"] = [json.loads(l).get("saveToFrameMs") for l in log.splitlines() if '"hmr"' in l and l.startswith("{")]
        ok = (seen["scroll"]["frames"] is not None and seen["scroll"]["frames"] <= 3 and seen["scroll"]["ms"] <= 250
              and seen["hot_update"]["ms"] is not None and seen["hot_update"]["ms"] <= 2000)
        check("canvas.redraw", ok, seen)
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)
        shutil.rmtree(scratch, ignore_errors=True)


FIXTURE_ENTRIES = """import { entry } from "@rouge-kit/canvas";
import { useLiveQuery } from "@rouge-kit/live-query";

function Rows() {
  const rows = useLiveQuery<{ id: number; v: string }>("SELECT id, v FROM t ORDER BY id", [], ["t"]);
  return <view className="flex flex-col">{rows.map((r) => <text key={r.id} testID={`fx-row-${r.id}`} className="h-7 text-sm">{r.v}</text>)}</view>;
}

export const Plain = entry("Plain", () => <text testID="fx-plain" className="text-sm">Plain</text>, { size: [240, 200] });
export const WithDb = entry("With a database", () => <Rows />, {
  size: [240, 200],
  db: "CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT); WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 5000) INSERT INTO t (v) SELECT printf('Row %d', i) FROM n;",
});
"""


PLACE_APP = """import { render, native, TemplateList, type HostNode } from "@rouge-kit/react";
import { useLayoutEffect, useRef, useState } from "react";

const make = (n: number, gen: number) => Array.from({ length: n }, (_, i) => ({ k: `${gen}-${i}`, t: `Row ${i} of set ${gen}` }));
const ROWS = make(1000, 0);

function Lists() {
  return (
    <view className="flex-row gap-2 h-[300px]">
      <TemplateList testID="pl-end" items={ROWS} keyField="k" rowHeight={28} initialScroll="end" className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
      <TemplateList testID="pl-row" items={ROWS} keyField="k" rowHeight={28} initialScroll={{ row: "0-600" }} className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
    </view>
  );
}

function Shown() {
  const [gen, setGen] = useState(1);
  const items = useRef(new Map<number, ReturnType<typeof make>>());
  const rows = items.current.get(gen) ?? items.current.set(gen, make(1000, gen)).get(gen)!;
  const list = useRef<HostNode>(null);
  useLayoutEffect(() => { if (gen > 1 && list.current) native.show(list.current, "start"); }, [gen]);
  return (
    <view className="flex-col gap-2">
      <view testID="pl-next" role="button" aria-label="next" className="h-8 w-24 bg-gray-300" onPress={() => setGen((g) => g + 1)} />
      <view testID="pl-gen" aria-label={`g${gen}`} className="h-1 w-1" />
      <TemplateList testID="pl-show" listRef={list} items={rows} keyField="k" rowHeight={28} className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
    </view>
  );
}

function Follow() {
  const [n, setN] = useState(200);
  const rows = useRef(new Map<number, ReturnType<typeof make>>());
  const items = rows.current.get(n) ?? rows.current.set(n, make(n, 9)).get(n)!;
  return (
    <view className="flex-col gap-2">
      <view testID="pl-add" role="button" aria-label="add" className="h-8 w-24 bg-gray-300" onPress={() => setN((x) => x + 3)} />
      <view testID="pl-fcount" aria-label={`n${n}`} className="h-1 w-1" />
      <TemplateList testID="pl-follow" shouldFollowEnd items={items} keyField="k" rowHeight={28} className="w-[200px] h-[300px]"
        row={(r) => <text className="h-7 text-sm">{r.t}</text>} />
    </view>
  );
}

function App() {
  const [open, setOpen] = useState(false);
  return (
    <view className="flex-row gap-4 p-4 w-full h-full bg-white">
      <Follow />
      <Shown />
      <view className="flex-col gap-2">
        <view testID="pl-open" role="button" aria-label="open" className="h-8 w-24 bg-gray-300" onPress={() => setOpen(true)} />
        {open ? <Lists /> : null}
      </view>
    </view>
  );
}

render(<App />);
"""


def t_list_place():
    """A list built at a place, and moved with its content, draws no frame elsewhere first (D70).
    `lists.place-first-frame`: two template lists of 1000 rows mount on a press, one with
    `initialScroll="end"`, one at the row keyed 0-600; in the first recorded frame that draws them,
    the first already shows its last row and the second row 600. `lists.show-same-frame`: a list
    scrolled down gets new records and `native.show(list, "start")` from a layout effect; every
    frame drawing the new records (a watched marker) shows the list at its top."""
    import shutil, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    os.makedirs(os.path.join(kit, "build"), exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="list-place-", dir=os.path.join(kit, "build"))
    open(os.path.join(scratch, "main.tsx"), "w").write(PLACE_APP)
    bundle = os.path.join(RUN, "listplace.mjs")
    try:
        subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", os.path.relpath(os.path.join(scratch, "main.tsx"), kit),
                        "--out", bundle, "--css", "tests/bench/onepass/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    a = App(bundle=bundle, size="1100x500", n=8, env={"KIT_WATCH_NODES": "pl-gen,pl-fcount"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(0.8)
        ins = a.inspect
        by = lambda f, k: next((l for l in f.get("lists") or [] if l.get("id") == k), None)

        # Built at its place.
        ins.call("lists", record=True)
        x, y = centre(a, "pl-open")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(1.0)
        rec = ins.call("lists", record=False)
        firsts = {}
        for f in rec["frames"]:
            for k in ("pl-end", "pl-row"):
                l = by(f, k)
                if l and k not in firsts:
                    firsts[k] = {"first": l["first"], "last": l["last"], "offset": l["offset"]}
        end, row = firsts.get("pl-end"), firsts.get("pl-row")
        check("lists.place-first-frame",
              bool(end and row) and end["last"] >= 1000 and end["offset"] > 0 and row["first"] <= 600 < row["last"],
              {"first_frame": firsts, "frames": len(rec["frames"])})

        # Moved with its content.
        ins.call("scroll", id="pl-show", y=8000)
        time.sleep(0.6)
        ins.call("lists", record=True)
        x, y = centre(a, "pl-next")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(1.0)
        rec = ins.call("lists", record=False)
        before, after, wrong = 0, 0, []
        for f in rec["frames"]:
            g = ((f.get("watched") or {}).get("pl-gen") or {}).get("label")
            l = by(f, "pl-show")
            if not l or not g:
                continue
            if g == "g1":
                before += 1
            else:
                after += 1
                if l["first"] != 0 or l["offset"] != 0:
                    wrong.append({"gen": g, "first": l["first"], "offset": l["offset"], "seq": f.get("seq")})
        check("lists.show-same-frame", after > 0 and not wrong,
              {"frames_before": before, "frames_after": after, "wrong": wrong[:5]})

        # Following the end: opened at its end; rows added while at the end are drawn in view in
        # their first frame; scrolled up, adding rows leaves the view where it is.
        def add_frames():
            ins.call("lists", record=True)
            x, y = centre(a, "pl-add")
            pointer("move", int(x), int(y))
            pointer("click")
            time.sleep(0.8)
            out = []
            for f in ins.call("lists", record=False)["frames"]:
                lab = ((f.get("watched") or {}).get("pl-fcount") or {}).get("label") or ""
                l = by(f, "pl-follow")
                if l and lab.startswith("n"):
                    out.append((int(lab[1:]), l["last"], l["offset"]))
            return out
        ins.call("lists", record=True)
        time.sleep(0.2)
        opened = by((ins.call("lists", record=False)["frames"] or [{}])[-1], "pl-follow") or by(ins.call("lists"), "pl-follow")
        at_end = add_frames()
        new = [f for f in at_end if f[0] == 203]
        behind = [f for f in new if f[1] < 203]
        ins.call("scroll", id="pl-follow", y=0)
        time.sleep(0.6)
        up = add_frames()
        moved = [f for f in up if f[2] != 0]
        check("lists.follow-end", bool(new) and not behind and bool(up) and not moved,
              {"opened": opened, "frames_with_new_rows": len(new), "behind": behind[:3], "scrolled_up_frames": len(up), "moved": moved[:3]})
    finally:
        a.stop()


def t_fixture_switch():
    """Switching to a canvas entry with a fixture database (D70): the database is made in the same
    pass as the switch, so the first frame that no longer shows the old entry already shows the
    new entry's rows; no frame in between (an empty stage or a "preparing" text). Sampled with the
    inspect interface's `drawn` and the frame counter, every frame of the switch seen."""
    import shutil, signal, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "fixture-switch")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    os.makedirs(os.path.join(kit, "build"), exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="fixture-switch-", dir=os.path.join(kit, "build"))
    open(os.path.join(scratch, "fixture.canvas.tsx"), "w").write(FIXTURE_ENTRIES)
    sock = os.path.join(run, "inspect.sock")
    env = dict(os.environ, KIT_CANVAS_DARK="0", KIT_INSPECT=sock, XDG_STATE_HOME=os.path.join(run, "state"))
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", scratch],
                         cwd=kit, env=env, stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10).get("ok")

    def entries():
        acc, stack = [], [call("tree") or []]
        while stack:
            n = stack.pop()
            for c in n if isinstance(n, list) else [n]:
                acc.append(c)
                stack.append(c.get("children") or [])
        return {(n.get("label") or ""): n["id"] for n in acc if str(n.get("id", "")).startswith("entry:")}
    try:
        ids = {}
        for _ in range(600):
            try:
                ids = entries()
                if any(k.endswith("With a database") for k in ids):
                    break
            except Exception:
                pass
            time.sleep(0.1)
        plain = next(v for k, v in ids.items() if k.endswith("Plain"))
        withdb = next(v for k, v in ids.items() if k.endswith("With a database"))
        rounds = []
        for _ in range(3):
            call("act", id=plain, action="press")
            call("idle", timeout=5)
            time.sleep(0.3)
            f0 = call("frames")
            call("act", id=withdb, action="press")
            t0, samples = time.time(), []
            while time.time() - t0 < 3:
                f = call("frames")
                d = call("drawn", ids=["fx-plain", "fx-row-1"])
                samples.append((f, bool(d.get("fx-plain")), bool(d.get("fx-row-1"))))
                if d.get("fx-row-1") and samples[-1][0] > f0 + 1:
                    break
            # Every sample shows the old entry or the new one's rows, never neither; and the
            # frame counter never moved by more than one between samples, so no frame went unseen.
            between = [s for s in samples if not s[1] and not s[2]]
            gaps = [b[0] - a[0] for a, b in zip(samples, samples[1:]) if b[0] - a[0] > 1]
            first = next((s[0] - f0 for s in samples if s[2]), None)
            rounds.append({"samples": len(samples), "frames_to_rows": first, "neither": len(between), "unseen_frame_gaps": gaps,
                           "ms": round((time.time() - t0) * 1000)})
        ok = all(r["neither"] == 0 and r["frames_to_rows"] is not None and not r["unseen_frame_gaps"] for r in rounds)
        check("canvas.fixture-switch-one-frame", ok, rounds)
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)
        shutil.rmtree(scratch, ignore_errors=True)


def t_scroll_replay():
    """Our scrolling physics (a native Mac list's, the default) against AppKit's, gesture by
    gesture: each fixture in tests/data/scroll holds the scroll events an NSScrollView received
    for a gesture and the offsets it drew (tests/bench/scroll_fixture.py, docs/scrolling.md). The
    same events go through our physics headless (crates/backend-rune/examples/scroll_trace.rs,
    KIT_SCROLL_TRACE or target/release/examples/scroll_trace). AppKit draws 20 ms behind its
    events (measured on a drag, APPKIT_LAG) and in whole points at scale 1 (an offset rounded
    towards zero), so at every frame it drew after the fingers lifted, ours (aligned within a
    frame of that lag) must round to what it drew within half a point, with the same resting
    place within half a point and the deepest stretch within a point.

    A fixture with "place": "crossing" is a glide that runs into the top: the momentum AppKit
    was sent in the VM is scripted and its launch there is not a real trackpad's, so ours is
    started where its own glide reaches the top at the speed AppKit's reached it with (from
    AppKit's last frames before it), and the frames compared are those from each side's crossing:
    the stretch and the return a glide makes at an end. "place": "rest" starts ours where its
    glide comes to rest exactly at the top, and "expect" states where ours must rest and how deep
    it may stretch. A fixture with "flicks" holds real flicks on a native list (native_flicks)."""
    import glob, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    tool = os.environ.get("KIT_SCROLL_TRACE") or os.path.join(kit, "target", "release", "examples", "scroll_trace")
    if not os.path.exists(tool):
        check("scroll.replay", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    lead = 0.1  # scroll_trace posts the first event 0.1 s into its trace
    APPKIT_LAG = 0.020
    FAR = 14000.0  # a start with room to glide either way

    def ours_at(s, t):
        t += lead
        for i in range(1, len(s)):
            if s[i][0] >= t:
                (t0, y0), (t1, y1) = s[i - 1], s[i]
                return y0 + (y1 - y0) * (t - t0) / (t1 - t0) if t1 > t0 else y1
        return s[-1][1]

    def trace(fx, start):
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
            json.dump({"name": fx["name"], "start": start, "events": fx["events"]}, f)
        r = subprocess.run([tool, f.name, "120"], capture_output=True, text=True, timeout=60)
        os.unlink(f.name)
        return json.loads(r.stdout)["samples"]

    for path in sorted(glob.glob(os.path.join(kit, "tests", "data", "scroll", "*.json"))):
        fx = json.load(open(path))
        if "flicks" in fx:
            native_flicks(tool, fx)
            default_launch(tool, fx)
            continue
        lift = max((e["t"] for e in fx["events"] if e["phase"] in (4, 8)), default=0.0)
        place, start, placed = fx.get("place"), fx["start"], {}
        if place in ("crossing", "rest"):
            # Ours from far away, toward the top: where its glide is as fast as AppKit's at the
            # crossing (or at rest), counted from the start, is where the top goes.
            far = trace(fx, FAR)
            moved = [(t, y) for t, y in far if t - lead >= lift]
            if place == "crossing":
                ak = fx["appkit"]
                # AppKit's speed where it crosses: its last three frames before the top give two
                # speeds, carried on to the moment it reaches the top (its glide is slowing).
                i = next(i for i, (t, y) in enumerate(ak) if t >= lift and y <= 0)
                (t1, y1), (t2, y2), (t3, y3) = ak[i - 3:i]
                v12, v23 = (y1 - y2) / (t2 - t1), (y2 - y3) / (t3 - t2)
                t_top = t3 + y3 / v23
                v_ak = v23 + (v23 - v12) / ((t3 - t1) / 2) * (t_top - (t2 + t3) / 2)
                at = next(((t, y) for (t, y), (t2, y2) in zip(moved, moved[1:]) if (y - y2) / (t2 - t) <= v_ak), moved[-1])
                placed = {"appkit_speed": round(v_ak), "at": round(at[0] - lead - lift, 3)}
            else:
                at = moved[-1]
            start = FAR - at[1]
            placed["start"] = round(start, 1)
        s = trace(fx, start)
        if "expect" in fx:
            # No AppKit recording: what ours must do (where it rests, how deep it stretches).
            want = fx["expect"]
            got = {"end": round(s[-1][1], 2), "stretch": round(min(0, min(y for _, y in s)), 2)}
            ok = abs(got["end"] - want["end"]) <= 0.5 and abs(got["stretch"] - want["stretch"]) <= 1.0
            check(f"scroll.replay.{fx['name']}", ok, {"placed": placed, "ours": got, "expected": want})
            continue
        ak = fx["appkit"]
        def off(y, v):
            # How far ours (v) is from the interval of true offsets AppKit's whole point y shows.
            lo, hi = (y - 1, y) if y <= 0 else (y, y + 1)
            if y == 0:
                lo, hi = -1, 1
            return 0.0 if lo - 0.5 < v <= hi + 0.5 else (v - hi if v > hi else v - lo)
        # The shape, not the latency: the best alignment within a frame of AppKit's lag (each
        # side's own frame timing moves its curve by up to a frame; latency is measured apart).
        # Compared after the fingers lift; a mouse wheel has no fingers, so every frame.
        base, since = APPKIT_LAG, lift
        if place == "crossing":
            ak_cross = next((t for t, y in ak if t >= lift and y <= 0), None)
            our_cross = next((t - lead for t, y in s if t - lead >= lift and y <= 0), None)
            if ak_cross is not None and our_cross is not None:
                base, since = ak_cross - our_cross, ak_cross
            else:
                since = float("inf")  # no crossing on one side: resting place and stretch only
        best = None
        for shift in (base + k / 1000 for k in range(-17, 18)):
            after = [(t, y, ours_at(s, t - shift)) for t, y in ak if t >= since]
            w = max(after, key=lambda x: abs(off(x[1], x[2]))) if after else None
            score = sum(abs(off(y, v)) for _, y, v in after)
            if best is None or score < best[0]:
                best = (score, w, shift)
        worst = best[1]
        end_diff = s[-1][1] - ak[-1][1]
        stretch_ak = min(0, min(y for _, y in ak))
        stretch_ours = min(0, min(y for _, y in s))
        ok = abs(end_diff) <= 0.5 and abs(stretch_ours - stretch_ak) <= 1.0 and (worst is None or off(worst[1], worst[2]) == 0.0)
        known_or_check(f"scroll.replay.{fx['name']}", ok, {**({"placed": placed} if placed else {}),
            "end": [round(s[-1][1], 2), ak[-1][1]], "stretch": [round(stretch_ours, 2), stretch_ak],
            "worst_after_lift": worst and {"t": worst[0], "appkit": worst[1], "ours": round(worst[2], 2)},
            "aligned_ms": round(best[2] * 1000)}, fx.get("known"))


def native_flicks(tool, fx):
    """Flicks of a real trackpad on a native list (tests/bench/scroll_native_flicks.py; the
    AppKit reference's recordings of the owner's hands, 2026-12-16 and 17): each flick's finger
    events, with their own timestamps, go through our physics headless, and our glide is compared
    with the offsets the native list drew for them, from its first glide frame to where it stopped
    (the system's momentum ending, the next touch, or an end of the list). The native list's
    drawing lag and its offset at the lift are not ours to match, so ours is aligned to its path
    by the best shift (up to 60 ms) and offset, and the rms of what is left is compared with the
    path's length: the median under 2%, and no more than a tenth of the flicks over 5%. Traced
    with the default launch (the fitted one, the owner's choice in T080), with nothing set. Also
    reported, and the median held within 10%: the distance ours covers over the native list's
    glide (the same span of time, aligned as above) against the distance it drew. Its
    launch was 0.51 of ours before the launch was fitted (median rms 36% of the path). Until
    2026-12-17 this check compared our glide with the system's momentum events (owner-flicks:
    start, distance, time and speed at 0.25 s against the momentum macOS sent), which a native
    list does not draw."""
    import tempfile, statistics
    lead, fps = 0.1, 240
    rel, out, dist = [], [], []
    for fl in fx["flicks"]:
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
            json.dump({"name": fx["name"], "start": fx["start"], "events": fl["events"]}, f)
        env = dict(os.environ)
        env.pop("SCROLL_LAUNCH", None)  # the default launch
        r = subprocess.run([tool, f.name, str(fps)], capture_output=True, text=True, timeout=60, env=env)
        os.unlink(f.name)
        s = json.loads(r.stdout)["samples"]
        sign = 1 if sum(-e["dy"] for e in fl["events"]) > 0 else -1
        y_lift = next(y for t, y in s if t - lead >= fl["lift"])
        ours = [(t - lead, (y - y_lift) * sign) for t, y in s]

        def at(t):
            for i in range(1, len(ours)):
                if ours[i][0] >= t:
                    (t0, y0), (t1, y1) = ours[i - 1], ours[i]
                    return y0 + (y1 - y0) * (t - t0) / (t1 - t0)
            return ours[-1][1]
        native = fl["native"]["frames"]
        best = None
        for k in range(-10, 61):
            d = [at(t - k / 1000) - y for t, y in native]
            mean = sum(d) / len(d)
            rms = (sum((x - mean) ** 2 for x in d) / len(d)) ** 0.5
            if best is None or rms < best[0]:
                best = (rms, k)
        path = native[-1][1] - native[0][1]
        rel.append(best[0] / max(path, 1.0))
        k = best[1] / 1000
        dist.append((at(native[-1][0] - k) - at(native[0][0] - k)) / max(path, 1.0))
        out.append([round(path), round(best[0], 1)])
    med = statistics.median(rel)
    over = sum(1 for v in rel if v > 0.05)
    dmed = statistics.median(dist)
    dworst = max(dist, key=lambda v: abs(v - 1))
    ok = med <= 0.02 and over <= len(rel) // 10 and abs(dmed - 1) <= 0.1
    check(f"scroll.replay.{fx['name']}", ok, {"flicks": len(rel), "median rms / path": round(med, 4), "over 5%": over,
                                             "worst": round(max(rel), 3),
                                             "distance, ours / native": {"median": round(dmed, 3), "worst": round(dworst, 3),
                                                                         "min": round(min(dist), 3), "max": round(max(dist), 3)},
                                             "path, rms (pt)": out})


def default_launch(tool, fx):
    """The default launch is the one fitted on a native list, the owner's choice (T080,
    2026-12-18): each of the native flicks, traced with no launch set, draws exactly what the
    fitted launch draws, and not what the first one does; and the first launch, still a switch
    away in the canvas, carries a flick about 2.5 times as far after the lift (the median of the
    flicks' ratios between 2 and 3), so the switch still shows the difference the owner felt."""
    import tempfile, statistics
    lead = 0.1
    same, ratios = True, []
    for fl in fx["flicks"]:
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
            json.dump({"name": fx["name"], "start": fx["start"], "events": fl["events"]}, f)
        def run(launch):
            env = dict(os.environ)
            env.pop("SCROLL_LAUNCH", None)
            if launch:
                env["SCROLL_LAUNCH"] = launch
            r = subprocess.run([tool, f.name, "240"], capture_output=True, text=True, timeout=60, env=env)
            return json.loads(r.stdout)["samples"]
        try:
            d, native, chosen = run(None), run("native"), run("chosen")
        finally:
            os.unlink(f.name)
        same = same and d == native and d != chosen
        after = lambda s: abs(s[-1][1] - next(y for t, y in s if t - lead >= fl["lift"]))
        ratios.append(after(chosen) / max(after(native), 1.0))
    med = statistics.median(ratios)
    check("scroll.launch.default", same and 2.0 <= med <= 3.0,
          {"default is the fitted launch": same, "first launch's glide / the fitted one's": {
              "median": round(med, 2), "min": round(min(ratios), 2), "max": round(max(ratios), 2)}})


def frame_work(path):
    """Where each frame's time went while a list moved, from the renderer's frame log (written
    only by a native module built with the `frame-profile` feature; None without one): per burst
    of frames (split at gaps over 400 ms; bursts under 10 frames skipped), the frame's total work
    and its painting stages, median and slowest, in ms."""
    if not os.path.exists(path):
        return None
    fr = []
    for line in open(path):
        try:
            f = json.loads(line)
        except ValueError:
            continue
        if "t" in f and "total" in f:
            fr.append(f)
    ms = lambda v: (v or 0) / 1e6
    bursts, cur = [], []
    for f in fr:
        end = ms(f["t"]) + ms(f["total"])
        if cur and end - cur[-1][0] > 400:
            bursts.append(cur); cur = []
        cur.append((end, f))
    if cur:
        bursts.append(cur)
    out = []
    for b in bursts:
        if len(b) < 10:
            continue
        row = {"frames": len(b)}
        for k in ("total", "paint", "upload", "encode", "submit", "acquire", "present", "layout", "commit"):
            v = sorted(ms(f.get(k)) for _, f in b)
            row[k] = [round(v[len(v) // 2], 1), round(v[-1], 1)]
        row["over_budget"] = sum(1 for _, f in b if ms(f.get("total")) > 1000 / 60)
        out.append(row)
    return out


def group_cpu(pgid):
    """Linux: CPU time (ms) of every thread of the processes in a process group, by thread name
    (summed over threads of the same name); {} elsewhere."""
    out = {}
    if not os.path.isdir("/proc"):
        return out
    hz = os.sysconf("SC_CLK_TCK")
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            st = open(f"/proc/{pid}/stat").read()
            if int(st.rsplit(")", 1)[1].split()[2]) != pgid:
                continue
            for tid in os.listdir(f"/proc/{pid}/task"):
                t = open(f"/proc/{pid}/task/{tid}/stat").read()
                name = t[t.index("(") + 1:t.rindex(")")]
                f = t.rsplit(")", 1)[1].split()
                out[name] = out.get(name, 0) + (int(f[11]) + int(f[12])) * 1000 / hz
        except (OSError, ValueError, IndexError):
            continue
    return out


def t_sidebar():
    """Scrolling the canvas's sidebar with the pointer resting on its rows (the owner's report of
    missed frames): two flings of the entry list, down and back, in dev mode on kit/. Scrolling
    is the drawing thread's alone: no event reaches JavaScript and no batch comes back while the
    list moves (KIT_TRACE's trace-in and trace-batch lines). Frames drawn against due at 60 Hz
    (the inspect frame counter, read every 5 ms) are reported, not required: they depend on the
    machine (the Linux build machine paints on the CPU; the macOS test VM missed 0 to 2 of about
    125 per fling, idle or loaded). On Linux each fling also reports its threads' CPU time, and
    per frame drawn, and the test session's compositor's; with a native module built with `frame-profile` on the GPU painter,
    frame_work says how long each frame's work took by stage (frame_work(); the CPU painter
    writes no frame log)."""
    import shutil, signal
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "sidebar")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    sock = os.path.join(run, "inspect.sock")
    frames_log = os.path.join(run, "frames.jsonl")
    env = dict(os.environ, KIT_TRACE="1", KIT_CANVAS_DARK="0", KIT_INSPECT=sock, XDG_STATE_HOME=os.path.join(run, "state"),
               RUNE_FRAME_LOG=frames_log)
    logp = os.path.join(run, "canvas.log")
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", kit],
                         cwd=kit, env=env, stdout=open(logp, "w"), stderr=subprocess.STDOUT, start_new_session=True)

    class A:  # what kitapp.centre needs
        pass
    a = A(); a.p = p
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10)
    try:
        tree = None
        for _ in range(600):
            try:
                tree = call("tree").get("ok")
                if tree and re.search(r"\d+ of \d+ entries", json.dumps(tree)):
                    break
            except (OSError, ValueError):  # the canvas not answering yet, or half an answer
                pass
            time.sleep(0.1)
        list_node = find(tree, "canvas-list")
        o = window_rect(p.pid)
        b = list_node["bounds"]
        x, y = o["x"] + b[0] + b[2] / 2, o["y"] + b[1] + b[3] / 2
        pointer("move", int(x), int(y))
        time.sleep(1.0)
        before = open(logp).read().count("\n")
        samples, late, flings = [], [], []
        # The test session's compositor (tests/lib/session.sh), its own process group.
        try:
            compositor = int(open(os.path.join(os.environ.get("SESS_STATE", ""), "sway.pid")).read())
        except (OSError, ValueError):
            compositor = None
        for px in (20, -20):
            t0 = time.time()
            cpu0 = group_cpu(p.pid)
            comp0 = sum(group_cpu(compositor).values()) if compositor else 0
            pointer("swipe", px, 6, 8)
            s = []
            while time.time() - t0 < 2.5:
                s.append((time.time(), call("frames")["ok"]))
                time.sleep(0.005)
            # The motion: from the first frame after the swipe to the last one.
            moving = [s[i] for i in range(1, len(s)) if s[i][1] != s[i - 1][1]]
            if len(moving) < 2:
                flings.append({"frames": len(moving)}); continue
            span = moving[-1][0] - moving[0][0]
            drawn = moving[-1][1] - moving[0][1]
            due = round(span * 60)
            gaps = [moving[i][0] - moving[i - 1][0] for i in range(1, len(moving))]
            cpu = group_cpu(p.pid)
            busy = sorted(((round(v - cpu0.get(k, 0)), k) for k, v in cpu.items()), reverse=True)
            fling = {"drawn": drawn, "due": due, "ms": round(span * 1000), "longest_gap_ms": round(max(gaps) * 1000, 1)}
            if busy:
                # The 2.5 s window's CPU by thread (the fling and its tail), and per frame drawn.
                fling["cpu_ms_by_thread"] = {k: v for v, k in busy[:5] if v > 0}
                fling["cpu_ms_per_frame"] = {k: round(v / max(drawn, 1), 1) for v, k in busy[:3] if v > 0}
            if compositor:
                fling["compositor_cpu_ms"] = round(sum(group_cpu(compositor).values()) - comp0)
            flings.append(fling)
            time.sleep(0.5)
        lines = open(logp).read().splitlines()[before:]
        js = [l for l in lines if '"trace-in"' in l or '"trace-batch"' in l]
        ok = all(f.get("drawn", 0) >= 10 for f in flings) and not js
        check("canvas.sidebar-scroll", ok, {"flings": flings, "frame_work": frame_work(frames_log), "javascript": js[:5], "load": loadavg()})
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)


def t_scroll_bar():
    """The overlay scroll bar every scrolling element draws, from pictures of the canvas's
    "Scroll bar" entry (tests/lib/scroll_bar.py; kit/docs/scrolling.md)."""
    import scroll_bar
    scroll_bar.run(check)


def t_first_frame():
    """The first frame is the settled frame (D70): every canvas entry of the components and the
    prototypes, switched to by a press in the sidebar, draws no frame that fades, slides or grows
    on the way to its settled picture (tests/lib/first_frame.py; docs/backend.md, "Motion")."""
    import first_frame
    first_frame.run(check)


def t_mac_list():
    """Our scrolling, with a native Mac list's physics (the default): headless against the
    formulas it is made from, and drawn in the canvas's "Glide and stretch"
    (tests/lib/mac_list.py; kit/docs/scrolling.md, "As a native Mac list")."""
    import mac_list
    kit = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    tool = os.environ.get("KIT_SCROLL_TRACE") or os.path.join(kit, "target", "release", "examples", "scroll_trace")
    mac_list.run(check, tool, kit)
    mac_list.drawn(check)


def t_pan_both():
    """Panning a view that scrolls both ways, locked and free, headless against AppKit's
    (tests/lib/pan_both.py; kit/docs/scrolling.md, "Both ways")."""
    import pan_both
    kit = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    tool = os.environ.get("KIT_SCROLL_TRACE") or os.path.join(kit, "target", "release", "examples", "scroll_trace")
    pan_both.run(check, tool, kit)


TESTS = {"mac-list": t_mac_list, "pan-both": t_pan_both, "first-frame": t_first_frame, "fixture-switch": t_fixture_switch, "list-place": t_list_place, "scroll-bar": t_scroll_bar, "sidebar": t_sidebar, "scroll-replay": t_scroll_replay, "no-async-load": t_no_async_load, "one-pass": t_one_pass, "busy": t_busy, "motion": t_motion, "lists": t_lists, "canvas": t_canvas, "switch": t_switch, "scroll-record": t_scroll_record, "redraw": t_redraw, "canvas-control": t_canvas_control, "assistive": t_assistive, "clean-install": t_clean_install, "inspect": t_inspect, "accessibility": t_accessibility, "functional": t_functional, "screens": t_screens, "single": t_single}

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="inspect,assistive,functional,screens,canvas,switch,fixture-switch,first-frame,list-place,scroll-record,redraw,sidebar,scroll-replay,mac-list,pan-both,scroll-bar,motion,lists,busy,one-pass,no-async-load,canvas-control,clean-install")
    ap.add_argument("--out", default=os.path.join(RESULTS, "conformance.json"))
    args = ap.parse_args()
    results["load"] = loadavg()
    for name in args.only.split(","):
        try:
            TESTS[name]()
        except Exception as e:  # a crashed group fails, the others still run
            check(name, False, repr(e)[:600])
    json.dump(results, open(args.out, "w"), indent=1, ensure_ascii=False)
    print(f"{len(failures)} failed" + (f": {', '.join(failures)}" if failures else "")
          + (f"; {len(unjudged)} not judged: {', '.join(unjudged)}" if unjudged else ""))
    sys.exit(len(failures))
