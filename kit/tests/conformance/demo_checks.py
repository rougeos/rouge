"""The conformance groups that drive the demo (run.py): inspect, accessibility, functional, screens, single."""
import json, os, subprocess, time

from kitapp import App, NODE, RESULTS, find, ids, centre, pointer  # noqa: E402
from verdicts import check
from helpers import fresh_db, light, shot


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


A11Y_TREE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "data", "a11y", "basics.txt")


def _gdbus(address, dest, path, method, *args):
    """One call on the accessibility bus, through glib's `gdbus` (the session has no Python
    bindings for AT-SPI); its reply as GVariant text."""
    r = subprocess.run(["gdbus", "call", "--address", address, "--dest", dest, "--object-path", path,
                        "--method", method, *args], capture_output=True, text=True, timeout=10)
    if r.returncode != 0:
        raise RuntimeError(f"{method} on {dest}{path}: {r.stderr.strip()}")
    return r.stdout.strip()


def _a11y_tree(pid):
    """The tree an assistive client reads from the process `pid` over AT-SPI, one line an object,
    depth-first: its role, name, state set and interfaces (no extents: the pictures judge layout).
    LookupError while the process has no application on the bus."""
    import re
    bus = subprocess.run(["gdbus", "call", "--session", "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus",
                          "--method", "org.a11y.Bus.GetAddress"], capture_output=True, text=True, timeout=10)
    address = re.search(r"'([^']+)'", bus.stdout).group(1)
    refs = lambda s: re.findall(r"\('([^']+)', (?:objectpath )?'([^']+)'\)", s)
    app, seen = None, []
    for dest, path in refs(_gdbus(address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root",
                                  "org.a11y.atspi.Accessible.GetChildren")):
        owner = _gdbus(address, "org.freedesktop.DBus", "/org/freedesktop/DBus",
                       "org.freedesktop.DBus.GetConnectionUnixProcessID", dest)
        found = int(re.search(r"uint32 (\d+)", owner).group(1))
        seen.append(found)
        if found == pid:
            app = (dest, path)
    if app is None:
        raise LookupError(f"no application of process {pid} on the accessibility bus (processes there: {seen})")
    lines = []

    def walk(dest, path, depth):
        def call(m, *a):
            # An object that does not answer a method (the application's root answers fewer)
            # shows it in its line rather than ending the walk.
            try:
                return _gdbus(address, dest, path, m, *a)
            except RuntimeError:
                return ""
        role = re.search(r"'(.*)'", call("org.a11y.atspi.Accessible.GetRoleName")) \
            or re.search(r"uint32 (\d+)", call("org.a11y.atspi.Accessible.GetRole"))
        role = role.group(1) if role else "?"
        name = re.search(r"<(['\"])(.*)\1>", call("org.freedesktop.DBus.Properties.Get", "org.a11y.atspi.Accessible", "Name"))
        # The reply is "([uint32 A, B],)": the type word's digits are not a state word, so only
        # whole numbers count. Bit n of the two words is AT-SPI state n.
        states = [int(x) for x in re.findall(r"\b\d+\b", call("org.a11y.atspi.Accessible.GetState"))]
        bits = [i + 32 * w for w, s in enumerate(states) for i in range(32) if s >> i & 1]
        ifaces = sorted(i.rsplit(".", 1)[-1] for i in re.findall(r"'org\.a11y\.atspi\.([^']+)'", call("org.a11y.atspi.Accessible.GetInterfaces")))
        lines.append("  " * depth + f"{role} name={json.dumps(name.group(2) if name else '')} "
                     f"states={','.join(map(str, bits))} ifaces={','.join(ifaces)}")
        for d, p in refs(call("org.a11y.atspi.Accessible.GetChildren")):
            walk(d, p, depth + 1)

    walk(*app, 0)
    return lines


def t_accessibility_tree():
    """What an assistive client reads (over AT-SPI, through AccessKit's filter and adapter) from
    the demo's basics tab, against the tree stored in tests/data/a11y/basics.txt (T042): any
    change of the renderer's accessibility tree or of the library that exposes it shows here, so
    a renderer rebase lists what changed and someone sorts it before the stored tree moves. Run
    with an assistive client reading (the `assistive` group). KIT_A11Y_RECORD=1 writes the stored
    tree instead of comparing."""
    a = App(tab="basics", size="1000x760", db=fresh_db("a11y-tree.db"))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        light(a)
        a.inspect.idle(5)
        lines, error, end = [], None, time.time() + 10
        while time.time() < end:
            try:
                lines, error = _a11y_tree(a.p.pid), None
                break
            except (LookupError, RuntimeError, AttributeError) as e:
                error = str(e)
                time.sleep(0.5)
        if not error:
            time.sleep(1.0)
            lines = _a11y_tree(a.p.pid)
        out = os.path.join(RESULTS, "a11y-basics.txt")
        with open(out, "w") as f:
            f.write("\n".join(lines) + "\n")
        if os.environ.get("KIT_A11Y_RECORD") == "1":
            os.makedirs(os.path.dirname(A11Y_TREE), exist_ok=True)
            with open(A11Y_TREE, "w") as f:
                f.write("\n".join(lines) + "\n")
        want = open(A11Y_TREE).read().splitlines() if os.path.exists(A11Y_TREE) else []
        import difflib
        diff = list(difflib.unified_diff(want, lines, "stored", "now", n=1, lineterm=""))
        if diff:
            # The whole difference in the log, so a run's tree can be read (and stored) from it.
            for d in diff:
                print("a11y-tree " + d, flush=True)
        check("a11y.tree-unchanged", bool(lines) and bool(want) and not diff,
              {"error": error, "objects": len(lines), "stored": len(want), "diff": diff[:40],
               "now": "tests/results/a11y-basics.txt"})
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
