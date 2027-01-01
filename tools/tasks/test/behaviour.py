#!/usr/bin/env python3
"""The Tasks app with real pointer and keyboard input in a headless session, over real folders,
read back through our inspect interface. The heart of it is the watch: with the app open,
tools/task changes the folder and every change must show, with no frame drawing a broken file or
a half-updated task.

    ../tools/tasks/test/behaviour.sh     # builds the app, starts a session, runs this

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures.
TASK_TOOL names tools/task (default: beside kit/).
"""
import json, os, re, shutil, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "kit"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, centre, find, pointer, screenshot, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, typed, click, wait_for  # noqa: E402
from reading import node, walk, focused  # noqa: E402

APP = os.path.join(HERE, "..")
BUNDLE = os.path.join(APP, "dist", "app.mjs")
FIXTURE = os.path.join(HERE, "..", "fixture")
TOOL = os.environ.get("TASK_TOOL") or os.path.join(KIT, "..", "tools", "task")
GROUPS = ["broken", "in-progress", "queued", "done"]


def tool(folder, *args):
    r = subprocess.run([sys.executable, TOOL, "--dir", folder, *args], capture_output=True, text=True, timeout=20)
    if r.returncode != 0:
        raise RuntimeError(f"tools/task {args}: {r.stderr}")
    return r.stdout


def open_app(folder, n, env=None, cwd=None, size="1100x640"):
    a = App(bundle=BUNDLE, size=size, n=n, cwd=cwd, env={"TASKS_DIR": folder, "TZ": "UTC", "TASK_TOOL": os.path.abspath(TOOL), **(env or {})})
    a.wait_first_frame()
    for _ in range(200):
        if os.path.exists(a.insp_path):
            break
        time.sleep(0.02)
    a.inspect.idle(5)
    time.sleep(0.4)
    return a


def headers(a):
    """The group headers drawn, top to bottom: (group, label)."""
    t = a.tree()
    hs = [n for n in walk(t) if (n.get("id") or "").startswith("tasks-list-group:")]
    hs.sort(key=lambda n: n["bounds"][1])
    return [(n["id"].split(":", 1)[1], n.get("label")) for n in hs]


def rows(a):
    """The task rows drawn, top to bottom: (file, group, selected)."""
    t = a.tree()
    hs = sorted([n for n in walk(t) if (n.get("id") or "").startswith("tasks-list-group:")], key=lambda n: n["bounds"][1])
    out = []
    for n in sorted([n for n in walk(t) if n.get("role") == "option" and (n.get("id") or "").startswith("tasks-list-")], key=lambda n: n["bounds"][1]):
        above = [h for h in hs if h["bounds"][1] <= n["bounds"][1]]
        g = above[-1]["id"].split(":", 1)[1] if above else None
        out.append((n["id"][len("tasks-list-"):], g, "selected" in (n.get("states") or [])))
    return out


def waiting(a):
    """The rows drawn with the waiting mark (the task waits on the owner), top to bottom. The mark
    has no role, so it is not in the tree: it is read from what is drawn."""
    fs = [f for f, _, _ in rows(a)]
    d = a.inspect.call("drawn", ids=[f"tasks-list-{f}-waiting" for f in fs]) if fs else {}
    return [f for f in fs if d.get(f"tasks-list-{f}-waiting")]


def sidebar(a):
    """The sidebar's rows: {id: (label, badge or None, selected)}."""
    out = {}
    for n in walk(node(a, "tasks-sidebar")):
        i = n.get("id") or ""
        if n.get("role") == "treeitem" and i.startswith("tasks-sidebar-"):
            texts = [k.get("label") for k in walk(n) if k is not n and k.get("label")]
            badge = next((t for t in texts if t.isdigit()), None)
            out[i[len("tasks-sidebar-"):]] = (n.get("label"), badge, "selected" in (n.get("states") or []))
    return out


def show(a, view):
    """Selects a list in the sidebar: inbox, all, reports, area:kit."""
    click(a, f"tasks-sidebar-{view}")


def details_title(a):
    n = node(a, "tasks-details-title")
    return n.get("label")


def file_of(folder, tid):
    return next(f for f in os.listdir(folder) if f.startswith(tid + "-"))


class Sampler:
    """Reads what is drawn for some ids, all from one frame, as often as it can, until stopped."""

    def __init__(self, a, ids):
        self.a, self.ids, self.samples, self.stop_ = a, ids, [], threading.Event()
        self.t = threading.Thread(target=self.run, daemon=True)

    def run(self):
        while not self.stop_.is_set():
            try:
                d = self.a.inspect.call("drawn", wait=5, ids=self.ids)
                f = self.a.inspect.frames()
                self.samples.append((f, d))
            except Exception as e:  # noqa: BLE001
                self.samples.append((None, {"error": str(e)}))
            time.sleep(0.003)

    def __enter__(self):
        self.t.start()
        return self

    def __exit__(self, *exc):
        time.sleep(0.4)
        self.stop_.set()
        self.t.join()

    def frames(self):
        return len({f for f, _ in self.samples if f is not None})


def group_at(d, row):
    """The group a row is drawn in, in one sample: the last header above it."""
    r = d.get(row)
    if not r:
        return None
    hs = [(g, d.get(f"tasks-list-group:{g}")) for g in GROUPS]
    above = [(h["bounds"][1], g) for g, h in hs if h and h["bounds"][1] <= r["bounds"][1]]
    return max(above)[1] if above else None


NAMES = {"broken": "Needs Attention", "in-progress": "In Progress", "queued": "Queued", "done": "Done"}


def fields_of(folder):
    """Each task file's fields, by file name (areas.md is not a task)."""
    out = {}
    for f in os.listdir(folder):
        if f.endswith(".md") and f != "areas.md":
            out[f] = dict(re.findall(r"^(\w+): (.*)$", open(os.path.join(folder, f)).read().split("\n---", 1)[0], re.M))
    return out


def expected_counts(folder):
    """All Tasks' group counts from the files themselves (the fields only, as the app groups them)."""
    n = {}
    for fields in fields_of(folder).values():
        st = fields.get("status")
        g = st if st in ("queued", "in-progress", "done") else "broken"
        n[g] = n.get(g, 0) + 1
    return n


def expected_waiting(folder):
    """How many tasks wait on the owner, by tools/task's rule."""
    return sum(1 for fl in fields_of(folder).values() if fl.get("status") in ("queued", "in-progress")
               and (fl.get("waiting") == "the owner" or (fl.get("blocked") and fl.get("owner") == "the owner")))


def header_tree(a):
    """Each group header in the tree: (group, its label, the texts inside it)."""
    out = []
    for h in walk(a.tree()):
        if (h.get("id") or "").startswith("tasks-list-group:"):
            out.append((h["id"].split(":", 1)[1], h.get("label"), [k.get("label") for k in walk(h) if k is not h and k.get("label")]))
    return out


def check_headers(a, folder, name):
    """The headers' labels and texts in the tree (what a screen reader or an agent reads) match
    the folder: the name and count of each group that has tasks, and nothing for the others."""
    want = expected_counts(folder)
    got = header_tree(a)
    bad = []
    for g, label, texts in got:
        n = want.get(g, 0)
        if label != f"{NAMES[g]}, {n} {'task' if n == 1 else 'tasks'}" or texts != [NAMES[g], str(n)]:
            bad.append((g, label, texts, n))
    missing = [g for g in want if g not in {x[0] for x in got}]
    check(f"watch.{name}.header-labels", not bad and not missing, {"bad": bad, "missing": missing})
    n = expected_waiting(folder)
    inbox = sidebar(a).get("inbox")
    check(f"watch.{name}.inbox-count", inbox and inbox[1] == (str(n) if n else None), [inbox, n])


def first_rows(a):
    """The top of the sidebar's first row and of the task list's first row (a task, or a group
    header in a grouped list)."""
    t = a.tree()
    side = sorted((n["bounds"][1] for n in walk(t) if n.get("role") == "treeitem" and (n.get("id") or "").startswith("tasks-sidebar-")))
    lst = sorted((n["bounds"][1] for n in walk(t) if (n.get("id") or "").startswith("tasks-list-")
                  and (n.get("role") == "option" or (n.get("id") or "").startswith("tasks-list-group:"))))
    return (side[0] if side else None, lst[0] if lst else None)


def layout_checks(a):
    """The layout the owner asked for (T150): the sidebar's first row level with the first row
    inside the panels (not with the panels' top edge), in the inbox and in a grouped list; the
    task list and the details as two cards, 8 pt apart, each rounded as the content card."""
    inbox = first_rows(a)
    show(a, "all")
    grouped = first_rows(a)
    show(a, "inbox")
    check("tasks.sidebar-level-with-first-row", None not in inbox + grouped and abs(inbox[0] - inbox[1]) < 0.5 and abs(grouped[0] - grouped[1]) < 0.5,
          {"inbox (sidebar, list)": inbox, "all tasks (sidebar, list)": grouped})
    d = a.inspect.call("drawn", ids=["tasks-list-panel", "tasks-content"]) or {}
    lp, ct = (d.get("tasks-list-panel") or {}).get("bounds"), (d.get("tasks-content") or {}).get("bounds")
    radii = [((a.inspect.call("node", id=i) or {}).get("style") or {}).get("radius") for i in ("tasks-list-panel", "tasks-content")]
    check("tasks.two-panels", lp is not None and ct is not None and abs(lp[1] - ct[1]) < 0.5 and abs(lp[3] - ct[3]) < 0.5
          and abs(ct[0] - (lp[0] + lp[2]) - 8) < 0.5 and abs(lp[2] - 300) < 0.5 and radii == [10.0, 10.0],
          {"list panel": lp, "details panel": ct, "radii": radii})


def boxes(a):
    """Every element with an id, and where it is."""
    return {n["id"]: n["bounds"] for n in walk(a.tree()) if n.get("id")}


def title_bar_checks(folder):
    """The window asked for without its title bar (as dev/open and open-mac ask): on Linux under a
    compositor without our window shape protocol (the session's) that changes nothing
    (docs/protocol.md, "The window's title bar"; on ours, packages/components/test/shape.py). Every element is where it is
    in a window that did not ask; the window reports no controls over the content; the toolbar
    starts 8 in, as a bar with no controls at its start does."""
    a = open_app(folder, 0)
    try:
        shown, shown_window = boxes(a), a.inspect.call("window")
    finally:
        a.stop()
    a = open_app(folder, 1, {"KIT_TITLE_BAR": "hidden"})
    try:
        hidden, hidden_window = boxes(a), a.inspect.call("window")
    finally:
        a.stop()
    moved = {k: (shown.get(k), hidden.get(k)) for k in set(shown) | set(hidden) if shown.get(k) != hidden.get(k)}
    check("tasks.title-bar-request-changes-nothing-here", not moved and len(shown) > 50, {"moved": dict(list(moved.items())[:6]), "ids": len(shown)})
    # In what the window reports, the request changes what was asked and nothing else: the two
    # windows' reports are held to each other, so that a field another change adds is not this
    # check's to know (packages/inspect/test/windowReport.test.mjs tells it, without a run: T1140).
    # What draws a window (`drawnOn`) and the look it was last drawn with (`inactive`) are not the
    # request's, and may differ between two starts.
    unasked = ("drawnOn", "inactive")
    both = lambda k: [w.get(k, "no field") for w in (shown_window, hidden_window)]
    changed = {k: both(k) for k in {**shown_window, **hidden_window} if k not in unasked and both(k)[0] != both(k)[1]}
    # And these say what they do in this session. Its compositor has no window shape protocol: not
    # shaped either (T258); nor the material's: nothing asked (T530). The person may close and
    # minimize it (T858); the buttons are a Mac's. The app calls its one window nothing (T820).
    here = {"frameless": False, "controls": [], "fullScreen": False, "shaped": False, "shape": None, "material": None,
            "closable": True, "minimizable": True, "buttons": None, "id": None, "title": None, "windows": [None]}
    wrong = {k: both(k) for k, v in here.items() if both(k) != [v, v]}
    check("tasks.title-bar-window-reported", changed == {"titleBar": ["shown", "hidden"]} and not wrong,
          {"changed by the request": changed, "not as here": wrong, "window": hidden_window})
    bar = hidden.get("tasks-toolbar")
    check("tasks.title-bar-toolbar-start", bar is not None and abs(bar[0] - 8) < 0.5 and "tasks-controls" not in hidden, {"toolbar": bar})


def fixture_checks(folder):
    a = open_app(folder, 0)
    try:
        # The start: the inbox, since tasks wait on the owner: oldest question first, in no
        # groups, the first selected; the sidebar's counts.
        sb = sidebar(a)
        rs = rows(a)
        check("tasks.opens-on-inbox", [f.split("-")[0] for f, _, _ in rs] == ["T012", "T009", "T010"] and headers(a) == []
              and waiting(a) == [f for f, _, _ in rs] and sb.get("inbox") == ("Inbox", "3", True)
              and details_title(a) == "Boot test on the lab machine" and [f for f, _, s in rs if s] == [file_of(folder, "T012")], [rs, sb.get("inbox"), details_title(a)])
        check("tasks.sidebar", [(k, v[1]) for k, v in sb.items()] == [("inbox", "3"), ("all", None), ("reports", None), ("area:os", "2"), ("area:kit", "7"),
                                                                       ("area:apps", None), ("area:design", "2")]
              and [v[0] for v in sb.values()] == ["Inbox", "All Tasks", "Reports", "OS", "Kit", "Apps", "Design"], sb)
        areas_header = [n.get("label") for n in walk(node(a, "tasks-sidebar")) if n.get("role") == "heading"]
        check("tasks.sidebar-areas-header", areas_header == ["Areas"], areas_header)
        layout_checks(a)
        # An area: its tasks in groups, no file that cannot be read.
        show(a, "area:os")
        row5 = [n.get("label") for n in walk(node(a, f"tasks-list-{file_of(folder, 'T005')}")) if n.get("label")]
        check("tasks.row-area-name", "build agent · OS" in row5, row5)
        check("tasks.area", [(f.split("-")[0], g) for f, g, _ in rows(a)] == [("T005", "in-progress"), ("T012", "queued")]
              and details_title(a) == "Fonts fetched at build time" and sidebar(a)["area:os"][2], [rows(a), details_title(a)])
        # All Tasks: every file, grouped; a task waiting on the owner in its status group, marked.
        show(a, "all")
        hs = headers(a)
        check("tasks.groups-and-counts", hs == [
            ("broken", "Needs Attention, 1 task"), ("in-progress", "In Progress, 5 tasks"),
            ("queued", "Queued, 6 tasks"), ("done", "Done, 4 tasks")], hs)
        rs = rows(a)
        order = [f.split("-")[0] for f, _, _ in rs]
        check("tasks.order-newest-first", order == ["T015", "T016", "T004", "T006", "T008", "T005", "T013", "T010", "T009", "T012", "T011", "T007",
                                                   "T014", "T002", "T003", "T001"], order)
        check("tasks.waiting-marked-in-group", [f.split("-")[0] for f in waiting(a)] == ["T010", "T009", "T012"]
              and all(g == "queued" for f, g, _ in rs if f in waiting(a)), waiting(a))
        # Another list selects its first task as drawn, below the file that needs attention, with
        # the list open at its top.
        top = a.inspect.call("drawn", ids=["tasks-list-group:broken"]).get("tasks-list-group:broken")
        check("tasks.list-starts-on-first-task-at-top", details_title(a) == "Task board app" and [f for f, _, s in rs if s] == [file_of(folder, "T016")]
              and bool(top), [details_title(a), [f for f, _, s in rs if s], top])
        # A log line starts with its time as the rows write it ("Dec 16 3:30 PM started", and "Dec 16,
        # 2026 3:30 PM started" in another year), never with the file's stamp.
        click(a, f"tasks-list-{file_of(folder, 'T016')}")
        words = [n.get("label") or "" for n in walk(a.tree())]
        stamps = [w for w in words if re.search(r"\d{4}-\d\d-\d\dT\d\d:\d\dZ", w)]
        clocks = [w for w in words if re.match(r"(?:[A-Z][a-z]{2} \d{1,2}(?:, \d{4})? )?\d{1,2}:\d\d ", w)]
        check("tasks.log-times", not stamps and len(clocks) >= 2, [stamps[:3], clocks[:5]])
        # A paragraph or a list item is one text, its styled runs inside it, not a text per word:
        # a long log was thousands of elements, and every key typed in the window cost a frame
        # (T293). A text per word showed as single words that keep the space after them.
        alone = [w for w in words if re.fullmatch(r"\S+ ", w)]
        check("tasks.body-line-one-text", not alone and len(clocks) >= 2, {"words-alone": alone[:6], "lines": clocks[:2]})
        toolbar = [n.get("label") for n in walk(node(a, "tasks-title")) if n.get("label")]
        check("tasks.toolbar-count", "16 tasks" in toolbar, toolbar)

        # The pointer: a row shows its details; the list takes the focus.
        click(a, f"tasks-list-{file_of(folder, 'T012')}")
        check("tasks.pointer-selects", details_title(a) == "Boot test on the lab machine" and "tasks-list" in focused(a), [details_title(a), focused(a)])
        # The keys: Down and Up move over the tasks only, across a group's end.
        key("Down")
        t1 = details_title(a)
        key("Down")
        t2 = details_title(a)
        key("Down")
        t3 = details_title(a)
        check("tasks.arrows-across-groups", t1.startswith("Keyboard navigation everywhere") and t2 == "Shell: the dock" and t3 == "Snapshot runner in light and dark",
              [t1, t2, t3])
        key("Up")
        key("Up")
        check("tasks.arrow-up", details_title(a).startswith("Keyboard navigation everywhere"), details_title(a))
        # Home: the first row, the file that cannot be read: its name and what is wrong.
        key("Home")
        prob = [n.get("label") for n in walk(node(a, "tasks-details-problem")) if n.get("label")]
        check("tasks.broken-file-details", details_title(a) == "T015-notes-from-the-review.md" and any("doing" in (p or "") for p in prob), [details_title(a), prob])
        # The parent link selects the parent.
        click(a, f"tasks-list-{file_of(folder, 'T008')}")
        click(a, "tasks-details-parent")
        check("tasks.parent-link", details_title(a) == "Desktop shell prototype", details_title(a))
        # A task nobody has been given: the notice names its area's coordinator, the area by name.
        click(a, f"tasks-list-{file_of(folder, 'T013')}")
        un = node(a, "tasks-details-unassigned").get("label") or [n.get("label") for n in walk(node(a, "tasks-details-unassigned")) if n.get("label")]
        check("tasks.unassigned-notice", "Unassigned: waiting for the Kit coordinator" in (un if isinstance(un, list) else [un])
              and node(a, "tasks-details-area").get("label") == "Kit", [un, node(a, "tasks-details-area").get("label")])
        click(a, f"tasks-list-{file_of(folder, 'T008')}")
        click(a, "tasks-details-parent")
        # The body: a checklist half done, a code block, a long log (the details open at the top).
        body = [n for n in walk(a.tree()) if (n.get("id") or "").startswith("tasks-details-body-")]
        checks = [n.get("label") for n in body if (n.get("label") or "").startswith(("Done:", "Not done:"))]
        check("tasks.checklist", checks[:3] == ["Done: Windows that stack, move and resize.", "Done: The menu bar with the frontmost app's menus.", "Not done: The dock (T007)."],
              checks or [(n.get("id"), n.get("role"), n.get("label")) for n in body][:8])

        # The search: title, owner, id, body; then Escape clears it.
        click(a, "tasks-search")
        typed("lab machine")
        found = [f.split("-")[0] for f, _, _ in rows(a)]
        check("tasks.search-title", found == ["T012"], found)
        key("Escape")
        typed("bootc install")
        found = [f.split("-")[0] for f, _, _ in rows(a)]
        check("tasks.search-body", found == ["T012"], found)
        key("Escape")
        typed("zebra")
        empty = [n.get("label") for n in walk(node(a, "tasks-list")) if n.get("label") == "No Matches"]
        check("tasks.search-no-matches", rows(a) == [] and empty == ["No Matches"], [rows(a), empty])
        key("Escape")
        check("tasks.search-cleared", len(rows(a)) == 16, len(rows(a)))

        # The filter: one status (the broken file still shown), then all.
        click(a, "tasks-filter-done")
        hs = headers(a)
        check("tasks.filter-done", [g for g, _ in hs] == ["broken", "done"] and len(rows(a)) == 5, hs)
        click(a, "tasks-filter-queued")
        hs = headers(a)
        check("tasks.filter-queued-keeps-waiting", [g for g, _ in hs] == ["broken", "queued"] and len(rows(a)) == 7 and len(waiting(a)) == 3, [hs, waiting(a)])
        click(a, "tasks-filter-all")
        check("tasks.filter-all", len(rows(a)) == 16, len(rows(a)))
    finally:
        a.stop()


def watch_checks(folder):
    """tools/task on the folder while the app is open: each change shows, frames stay whole."""
    a = open_app(folder, 1)
    try:
        check("watch.opens-on-inbox", sidebar(a).get("inbox", (0, 0, False))[2] and len(rows(a)) == 3, [sidebar(a).get("inbox"), rows(a)])
        show(a, "all")
        before = dict(headers(a))
        with Sampler(a, [f"tasks-list-group:{g}" for g in GROUPS]) as s:
            out = tool(folder, "new", "Watched task", "--owner", "watch agent", "--area", "kit", "--goal", "Seen by the app.",
                       "--done-when", "Shown.")
            tid = out.split()[0]
            time.sleep(0.6)
        f = file_of(folder, tid)
        row = f"tasks-list-{f}"
        hs = dict(headers(a))
        check("watch.new-appears-queued", (f, "queued", False) in rows(a) and hs.get("queued") == "Queued, 7 tasks"
              and before.get("queued") == "Queued, 6 tasks" and sidebar(a)["area:kit"][1] == "8", [hs.get("queued"), [r for r in rows(a) if r[0] == f], sidebar(a).get("area:kit")])
        check("watch.new-no-broken-frame", not any(isinstance(d, dict) and d.get("tasks-list-group:broken") for _, d in s.samples), s.frames())
        click(a, row)
        check("watch.select-new", details_title(a) == "Watched task", details_title(a))
        check_headers(a, folder, "new")

        ids = [row, "tasks-details-blocked"] + [f"tasks-list-group:{g}" for g in GROUPS] + [f"tasks-details-body-{i}" for i in range(12)]

        def blocks(d):
            return sum(1 for i in range(12) if d.get(f"tasks-details-body-{i}"))

        def step(name, args, want_group, want_blocked, want_blocks, wait=0.8):
            n0 = blocks(a.inspect.call("drawn", ids=ids))
            with Sampler(a, ids) as s:
                tool(folder, *args)
                time.sleep(wait)
            samples = [d for fr, d in s.samples if fr is not None and "error" not in d]
            # Every frame: the row drawn, and the list and the details from the same file. A frame
            # whose details have the new log line has the row in its new group, and the other way.
            bad = []
            for d in samples:
                g = group_at(d, row)
                new_body = blocks(d) == want_blocks
                if d.get(row) is None:
                    bad.append("row missing")
                elif d.get("tasks-list-group:broken"):
                    bad.append("broken shown")
                elif (g == want_group) != new_body and want_group != "same":
                    bad.append(f"half: group {g}, blocks {blocks(d)}")
                elif new_body and bool(d.get("tasks-details-blocked")) != want_blocked:
                    bad.append(f"half: blocked {bool(d.get('tasks-details-blocked'))}, blocks {blocks(d)}")
            last = samples[-1] if samples else {}
            ok = not bad and last and blocks(last) == want_blocks and (want_group == "same" or group_at(last, row) == want_group) \
                and bool(last.get("tasks-details-blocked")) == want_blocked and blocks(last) != n0
            check(f"watch.{name}", bool(ok), {"frames": s.frames(), "samples": len(samples), "bad": bad[:5], "last_group": group_at(last, row), "blocks": [n0, blocks(last)]})
            check_headers(a, folder, name)

        # The body is Goal (heading, paragraph), Done when (heading, item), then Log (heading and
        # one item per line): each step adds one line.
        step("start", ["start", tid], "in-progress", False, 6)
        step("log", ["log", tid, "a step that the details show"], "same", False, 7)
        step("block", ["block", tid, "waiting for a review"], "same", True, 8)
        step("block-on-owner", ["start", tid, "--owner", "the owner"], "same", True, 9)
        check("watch.waiting-count", sidebar(a)["inbox"][1] == "4" and f in waiting(a), [sidebar(a)["inbox"], waiting(a)])
        # done: the log line, then a Result section (heading and paragraph).
        step("done", ["done", tid, "It shows.", "--by", "orchestrator"], "done", False, 12)
        hs = dict(headers(a))
        check("watch.done-counts", hs.get("done") == "Done, 5 tasks" and sidebar(a)["inbox"][1] == "3" and sidebar(a)["area:kit"][1] == "7",
              [hs, sidebar(a)["inbox"], sidebar(a)["area:kit"]])
        check("watch.stays-selected", details_title(a) == "Watched task" and [r for r in rows(a) if r[2]] == [(f, "done", True)], [details_title(a), [r for r in rows(a) if r[2]]])

        # A file written in two halves, 50 ms apart: never shown as broken, never gone.
        other = file_of(folder, "T013")
        text = open(os.path.join(folder, other)).read().replace("Sound settings panel", "Sound settings, written in halves")
        orow = f"tasks-list-{other}"
        with Sampler(a, [orow, "tasks-list-group:broken"]) as s:
            with open(os.path.join(folder, other), "w") as fh:
                fh.write(text[: len(text) // 3])
            time.sleep(0.05)
            with open(os.path.join(folder, other), "w") as fh:
                fh.write(text)
            time.sleep(0.8)
        samples = [d for fr, d in s.samples if fr is not None and "error" not in d]
        shown_broken = sum(1 for d in samples if d.get("tasks-list-group:broken"))
        gone = sum(1 for d in samples if not d.get(orow))
        title = [r for r in rows(a) if r[0] == other]
        check("watch.two-halves-never-broken", shown_broken == 0 and gone == 0 and title, {"samples": len(samples), "frames": s.frames(), "broken": shown_broken, "gone": gone})
        t = node(a, orow).get("label") or ""
        check("watch.two-halves-shown", t.startswith("Sound settings, written in halves"), t)
        check_headers(a, folder, "two-halves")

        # A delete: the row goes, the counts follow, the details say nothing is selected.
        with Sampler(a, [row, "tasks-list-group:broken"]) as s:
            os.unlink(os.path.join(folder, f))
            time.sleep(0.6)
        hs = dict(headers(a))
        none = node(a, "tasks-none")
        check("watch.delete", not node(a, row) and hs.get("done") == "Done, 4 tasks" and none.get("role") == "status"
              and not any(d.get("tasks-list-group:broken") for _, d in s.samples if isinstance(d, dict)), [hs.get("done"), none.get("label")])
        check_headers(a, folder, "delete")
        # A rename keeps the task selected.
        click(a, orow)
        renamed = other.replace("sound-settings-panel", "sound-settings")
        os.rename(os.path.join(folder, other), os.path.join(folder, renamed))
        time.sleep(0.8)
        check("watch.rename-keeps-selection", details_title(a) == "Sound settings, written in halves"
              and [r[0] for r in rows(a) if r[2]] == [renamed], [details_title(a), [r for r in rows(a) if r[2]]])
        check_headers(a, folder, "rename")
        # A burst: three tasks done one after the other (as on the owner's Mac, where the tree's
        # In Progress header kept its old count); the headers are read at once and again later.
        for tid in ["T016", "T004", "T006"]:
            tool(folder, "done", tid, "--by", "orchestrator")
        time.sleep(0.8)
        check_headers(a, folder, "burst")
        time.sleep(2.5)
        check_headers(a, folder, "burst-later")

        # The inbox follows a question and its answer: the question goes in last (the newest),
        # the answer takes it out; the selected task stays shown when it leaves the list.
        # assign: the notice goes in the same frame as the owner changes (the notice and the
        # owner's field are read from one drawn frame each time).
        q = file_of(folder, "T013")
        click(a, f"tasks-list-{q}")
        had = bool(node(a, "tasks-details-unassigned"))
        with Sampler(a, ["tasks-details-unassigned", f"tasks-list-{q}"]) as s:
            tool(folder, "assign", "T013", "--owner", "settings agent")
            time.sleep(0.8)
        samples = [d for fr, d in s.samples if fr is not None and "error" not in d]
        gone_at = next((i for i, d in enumerate(samples) if not d.get("tasks-details-unassigned")), None)
        back = gone_at is not None and any(d.get("tasks-details-unassigned") for d in samples[gone_at:])
        check("watch.assign-clears-unassigned", had and gone_at is not None and not back and all(d.get(f"tasks-list-{q}") for d in samples)
              and node(a, "tasks-details-owner").get("label") == "settings agent", {"had": had, "gone_at": gone_at, "back": back, "samples": len(samples)})
        show(a, "inbox")
        with Sampler(a, [f"tasks-list-{q}", "tasks-list-group:broken"]) as s:
            tool(folder, "ask", "T013", "Is the volume step right?", "--option", "5%", "--option", "10%")
            time.sleep(0.8)
        rs = [r[0].split("-")[0] for r in rows(a)]
        check("watch.ask-into-inbox", rs == ["T012", "T009", "T010", "T013"] and sidebar(a)["inbox"][1] == "4"
              and not any(d.get("tasks-list-group:broken") for _, d in s.samples if isinstance(d, dict)), [rs, sidebar(a)["inbox"]])
        click(a, f"tasks-list-{q}")
        tool(folder, "answer", "T013", "--option", "2")
        time.sleep(0.8)
        rs = [r[0].split("-")[0] for r in rows(a)]
        check("watch.answer-out-of-inbox", rs == ["T012", "T009", "T010"] and sidebar(a)["inbox"][1] == "3"
              and details_title(a) == "Sound settings, written in halves", [rs, sidebar(a)["inbox"], details_title(a)])
    finally:
        a.stop()


def choice_checks(folder):
    """The owner answers a choice from the details: tools/task answer writes it; nothing is drawn
    ahead of the file (every frame shows the form with the row waiting, or the answer with the
    row queued, never one with the other)."""
    a = open_app(folder, 3)
    f = file_of(folder, "T010")
    row = f"tasks-list-{f}"
    C = "tasks-details-choice"
    try:
        show(a, "all")
        click(a, row)
        opts = [n.get("label") for n in walk(node(a, f"{C}-options")) if n.get("role") == "radio"]
        send = node(a, f"{C}-send")
        check("choice.form", opts == ["13 pt, as the canvas has it today (Recommended)", "14 pt, closer to current macOS"]
              and "disabled" in (send.get("states") or []), [opts, send.get("states")])
        # The Choice and Answer sections are drawn as the form only, not again as Markdown.
        texts = [n.get("label") or "" for n in walk(a.tree())]
        check("choice.not-as-markdown", not any(t.startswith("Lean:") for t in texts) and texts.count("Choice") == 0, [t for t in texts if "Lean" in t or t == "Choice"])

        def answer(clicks, name, want_option, first):
            for c in clicks:
                click(a, c)
            ids = [row, f"{row}-waiting", f"{C}-send", f"{C}-when", "tasks-list-group:queued", "tasks-details-blocked"]
            before = len(open(os.path.join(folder, f)).read())
            with Sampler(a, ids) as s:
                click(a, f"{C}-send")
                time.sleep(1.2)
            samples = [d for fr, d in s.samples if fr is not None and "error" not in d]
            bad = []
            seen = False
            for d in samples:
                marked = bool(d.get(f"{row}-waiting"))
                answered = bool(d.get(f"{C}-when"))
                if answered == bool(d.get(f"{C}-send")):
                    bad.append(f"form and answer: {answered}")
                elif seen and not answered:
                    bad.append("the form came back")
                elif group_at(d, row) != "queued":
                    bad.append(f"group {group_at(d, row)}")
                elif first and (answered == marked or answered == bool(d.get("tasks-details-blocked"))):
                    bad.append(f"half: answered {answered}, marked {marked}, blocked {bool(d.get('tasks-details-blocked'))}")
                seen = seen or answered
            text = open(os.path.join(folder, f)).read()
            last = re.findall(r"^- \S+ (option \d+: .*|wrote: .*)$", text.split("## Answer", 1)[-1].split("## Log")[0], re.M)
            check(f"choice.{name}", not bad and len(text) > before and last and last[-1].startswith(want_option) and "\nowner: design agent\n" in text.split("\n---", 1)[0]
                  and "\nblocked:" not in text.split("\n---", 1)[0] and "\nwaiting:" not in text.split("\n---", 1)[0]
                  and re.search(r"\n- \S+ answered: [^\n]+\n$", text), {"frames": s.frames(), "samples": len(samples), "bad": bad[:4], "answers": last})

        answer([f"{C}-options-1"], "answer-option", "option 1: 13 pt", True)
        hs = dict(headers(a))
        chosen = [n.get("label") for n in walk(node(a, f"{C}-options")) if (n.get("label") or "").startswith("Chosen")]
        check("choice.answered-shown", chosen == ["Chosen: 13 pt, as the canvas has it today (Recommended)"] and sidebar(a)["inbox"][1] == "2" and f not in waiting(a)
              and details_title(a) == "Choose: the default text size" and node(a, "tasks-details-owner").get("label") == "design agent", [chosen, sidebar(a)["inbox"], hs])
        check_headers(a, folder, "after-answer")
        # Change Answer: the form again, a written answer this time; the history stays.
        click(a, f"{C}-change")
        click(a, f"{C}-text")
        typed("Fourteen after all")
        answer([], "answer-written", "wrote: Fourteen after all", False)
        w = node(a, f"{C}-written").get("label")
        check("choice.written-shown", w == "You wrote: Fourteen after all", w)
        # A chosen option with a note: the option is checked, the note shown under it.
        click(a, f"{C}-change")
        click(a, f"{C}-options-2")
        click(a, f"{C}-text")
        typed("and try it at 2x")
        answer([], "answer-with-note", "option 2: 14 pt, closer to current macOS; and try it at 2x", False)
        chosen = [n.get("label") for n in walk(node(a, f"{C}-options")) if (n.get("label") or "").startswith("Chosen")]
        check("choice.note-shown", chosen == ["Chosen: 14 pt, closer to current macOS"] and node(a, f"{C}-note").get("label") == "Note: and try it at 2x"
              and not node(a, f"{C}-written"), [chosen, node(a, f"{C}-note").get("label")])

        # An open question (no options): a reply only, Send Reply; the same rules as Send Answer.
        q = file_of(folder, "T012")
        qrow = f"tasks-list-{q}"
        show(a, "inbox")
        click(a, qrow)
        for _ in range(100):
            if node(a, f"{C}-send"):
                break
            time.sleep(0.02)
        if not node(a, f"{C}-send"):
            check("choice.open-question-shown", False, [details_title(a), [r for r in rows(a) if r[2]], [(n.get("id"), n.get("label")) for n in walk(node(a, "tasks-details"))][:20]])
            return
        radios = [n for n in walk(node(a, C)) if n.get("role") == "radio"]
        send = node(a, f"{C}-send")
        heads = [n.get("label") for n in walk(node(a, C)) if n.get("role") == "heading"]
        check("choice.open-question-form", not radios and send.get("label") == "Send Reply" and "disabled" in (send.get("states") or [])
              and heads == ["Your Question"] and (node(a, f"{C}-question").get("label") or "").startswith("May the test wipe"), [len(radios), send.get("label"), heads])
        click(a, f"{C}-text")
        typed("Only the first")
        ids = [qrow, f"{C}-send", f"{C}-when", "tasks-details-blocked"]
        with Sampler(a, ids) as s:
            click(a, f"{C}-send")
            time.sleep(1.2)
        samples = [d for fr, d in s.samples if fr is not None and "error" not in d]
        # Every frame: the form (with the row in the inbox and the task blocked) or the reply (the
        # row gone from the inbox, not blocked), never one with the other.
        bad = [d for d in samples if bool(d.get(f"{C}-when")) == bool(d.get(f"{C}-send"))
               or (d.get(f"{C}-when") and (d.get(qrow) or d.get("tasks-details-blocked")))
               or (d.get(f"{C}-send") and not (d.get(qrow) and d.get("tasks-details-blocked")))]
        text = open(os.path.join(folder, q)).read()
        head = text.split("\n---", 1)[0]
        check("choice.open-question-reply", not bad and re.search(r"\n- \S+ wrote: Only the first\n", text) and "\nwaiting:" not in head
              and "\nblocked:" not in head and "\nowner: lab agent\n" in head and text.rstrip().endswith("answered: Only the first"),
              {"samples": len(samples), "bad": len(bad)})
        r = node(a, f"{C}-written").get("label")
        ch = node(a, f"{C}-change").get("label")
        check("choice.open-question-replied", r == "You replied: Only the first" and ch == "Change Reply" and details_title(a) == "Boot test on the lab machine"
              and sidebar(a)["inbox"][1] == "1", [r, ch, details_title(a), sidebar(a)["inbox"]])
    finally:
        a.stop()


def answer_lines(folder, f):
    """The answers in a task's file, oldest first: 'option N: ...' or 'wrote: ...'."""
    text = open(os.path.join(folder, f)).read()
    if "## Answer" not in text:
        return []
    return re.findall(r"^- \S+ (option \d+: .*|wrote: .*)$", text.split("## Answer", 1)[1].split("\n## ", 1)[0], re.M)


def owner_messages(folder, f):
    """The owner's messages in a task's thread, oldest first."""
    text = open(os.path.join(folder, f)).read()
    if "## Thread" not in text:
        return []
    return re.findall(r"^- \S+ owner: (.*)$", text.split("## Thread", 1)[1].split("\n## ", 1)[0], re.M)


def settle(read, n0, wait=1.5):
    """What `read()` gives once it has more than `n0` items (or after a few seconds), and then a
    second later again, so that a second write from the same key press is seen too."""
    for _ in range(int(wait * 3 / 0.05)):
        if len(read()) > n0:
            break
        time.sleep(0.05)
    time.sleep(wait)
    return read()


def send_command(a):
    """The Send Answer command as the window publishes it: (whether it can run, its keys)."""
    doc = a.inspect.call("commands") or {}
    c = next((c for c in doc.get("commands", []) if c.get("id") == "answer.send"), None)
    return (c.get("isEnabled"), c.get("shortcuts")) if c else (None, None)


def can_run(a, id, button):
    """A command, its item in the published File menu and its button (T468): whether each can run."""
    doc = a.inspect.call("commands") or {}
    command = next((c.get("isEnabled") for c in doc.get("commands", []) if c.get("id") == id), None)
    item = next((i.get("isEnabled") for m in doc.get("menus", []) for i in m.get("items", []) if i.get("id") == id), None)
    return [command, item, "disabled" not in (node(a, button).get("states") or [])]


def shortcut_checks(folder):
    """Command-Return sends the answer (T336; Control-Return here, on Linux): from the written
    answer's field, from a picked option with the focus on the group, never when Send is disabled,
    once for one press, never from New Task; the design round's field keeps its own Command-Return,
    which sends the thread's message and not the answer."""
    a = open_app(folder, 5)
    f = file_of(folder, "T010")
    C = "tasks-details-choice"
    try:
        show(a, "all")
        click(a, f"tasks-list-{f}")
        # Nothing picked or written: the key does nothing, and the command says it cannot run.
        click(a, f"{C}-text")
        state = send_command(a)
        follows = {"nothing picked": can_run(a, "answer.send", f"{C}-send"), "new task": can_run(a, "task.new", "tasks-new")}
        key("ctrl+Return")
        got = settle(lambda: answer_lines(folder, f), 0, 1.0)
        send = node(a, f"{C}-send")
        check("shortcut.not-sent-when-empty", got == [] and state[0] is False and len(state[1] or []) == 1 and "Enter" in state[1][0]
              and "disabled" in (send.get("states") or [])
              and f"{C}-text" in focused(a), {"answers": got, "command": state, "send": send.get("states"), "focused": focused(a)})

        # An option picked with the pointer: the focus on the group, one press, one answer.
        click(a, f"{C}-options-2")
        state = send_command(a)
        on_group = [i for i in focused(a) if i.startswith(f"{C}-options")]
        follows["picked"] = can_run(a, "answer.send", f"{C}-send")
        key("ctrl+Return")
        got = settle(lambda: answer_lines(folder, f), 0)
        check("shortcut.sent-from-option", got == ["option 2: 14 pt, closer to current macOS"] and state[0] is True and on_group,
              {"answers": got, "command": state, "focused": on_group})
        check("shortcut.disabled-once-answered", send_command(a)[0] is False and not node(a, f"{C}-send"), send_command(a))

        # From the field: its own submit, and the window's command not as well.
        click(a, f"{C}-change")
        click(a, f"{C}-text")
        typed("Thirteen in the end")
        # Send tells its shortcut: its tooltip, the label and the keys.
        x, y = centre(a, f"{C}-send")
        pointer("move", int(x), int(y))
        time.sleep(1.2)
        tip = node(a, f"{C}-send-tip-tip")
        tip_texts = [n.get("label") for n in walk(tip) if n.get("label")]
        check("shortcut.send-tooltip", tip.get("role") == "tooltip" and tip.get("label") == "Send Answer" and "Ctrl+Enter" in tip_texts,
              {"tip": tip.get("label"), "texts": tip_texts})
        click(a, f"{C}-text")
        key("ctrl+Return")
        got = settle(lambda: answer_lines(folder, f), 1)
        check("shortcut.sent-from-field-once", got[1:] == ["wrote: Thirteen in the end"], got)

        # New Task is modal for commands: the key in it never sends the answer behind it. Not from
        # a field (a multi-line field keeps the key), but from its Area menu, where the key would
        # otherwise reach the window.
        click(a, f"{C}-change")
        click(a, f"{C}-options-1")
        click(a, "tasks-new")
        for _ in range(100):
            if node(a, "tasks-new-task"):
                break
            time.sleep(0.02)
        # Behind the dialog the command is out of reach; its button is drawn as it was.
        follows["behind the dialog"] = can_run(a, "task.new", "tasks-new")[:2]
        key("Tab")
        on = focused(a)
        key("ctrl+Return")
        got = settle(lambda: answer_lines(folder, f), 2, 1.0)
        check("shortcut.not-from-new-task", len(got) == 2 and bool(node(a, "tasks-new-task")) and on and all(i.startswith("tasks-new-task-") for i in on),
              {"answers": got, "focused": on})
        click(a, "tasks-new-task-cancel")
        time.sleep(0.3)

        # An open question with a design round beside it: the thread's field sends its message on
        # the key, once, and the reply waiting in the answer's field is not sent with it.
        q = file_of(folder, "T012")
        R = "tasks-details-round-composer"
        tool(folder, "thread", "say", "T012", "Have a look at the first disk.")
        show(a, "inbox")
        click(a, f"tasks-list-{q}")
        for _ in range(100):
            if node(a, f"{R}-text"):
                break
            time.sleep(0.02)
        click(a, f"{C}-text")
        typed("Only the first")
        follows["no message"] = can_run(a, "thread.send", f"{R}-send")
        click(a, f"{R}-text")
        typed("Looks right")
        follows["message written"] = can_run(a, "thread.send", f"{R}-send")
        check("commands.menu-follows-command", follows == {
            "nothing picked": [False] * 3, "new task": [True] * 3, "picked": [True] * 3, "behind the dialog": [False] * 2,
            "no message": [False] * 3, "message written": [True] * 3}, follows)
        key("ctrl+Return")
        msgs = settle(lambda: owner_messages(folder, q), 0)
        check("shortcut.thread-field-unchanged", msgs == ["Looks right"] and answer_lines(folder, q) == [],
              {"thread": msgs, "answers": answer_lines(folder, q)})
        # And then from the reply's field: the reply, once, and no message.
        click(a, f"{C}-text")
        key("ctrl+Return")
        got = settle(lambda: answer_lines(folder, q), 0)
        check("shortcut.sent-reply-once", got == ["wrote: Only the first"] and owner_messages(folder, q) == ["Looks right"],
              {"answers": got, "thread": owner_messages(folder, q)})
    finally:
        a.stop()


def new_task_checks(folder):
    """New Task: a failure shows the tool's reason and the form stays; a task created closes the
    dialog only once the watch has it in, with it selected in its area's list."""
    a = open_app(folder, 4)
    N = "tasks-new-task"
    try:
        show(a, "area:os")
        click(a, "tasks-new")
        for _ in range(100):
            if node(a, N):
                break
            time.sleep(0.02)
        area = [k.get("label") for k in walk(node(a, f"{N}-area")) if k.get("label")]
        confirm = node(a, f"{N}-confirm")
        check("new.dialog", bool(node(a, N)) and "OS" in area and "disabled" in (confirm.get("states") or []), [area, confirm.get("states")])
        click(a, f"{N}-title")
        typed("Check the fan curve")
        # A failure: the folder cannot be written; the reason shows, the form can be sent again.
        os.chmod(folder, 0o555)
        try:
            click(a, f"{N}-confirm")
            for _ in range(150):
                if node(a, f"{N}-error"):
                    break
                time.sleep(0.02)
        finally:
            os.chmod(folder, 0o755)
        err = [k.get("label") for k in walk(node(a, f"{N}-error")) if k.get("label")]
        confirm = node(a, f"{N}-confirm")
        check("new.failure-shown", err[:1] == ["cannot write T017-check-the-fan-curve.md: permission denied"] and bool(node(a, N)) and "disabled" not in (confirm.get("states") or [])
              and not [f for f in os.listdir(folder) if f.startswith("T017")], [err, confirm.get("states")])
        # Created: every frame has the dialog open or the new row drawn and selected, never neither.
        f = "T017-check-the-fan-curve.md"
        row = f"tasks-list-{f}"
        with Sampler(a, [N, row]) as s:
            click(a, f"{N}-confirm")
            time.sleep(1.5)
        samples = [d for fr, d in s.samples if fr is not None and "error" not in d]
        bad = [i for i, d in enumerate(samples) if not d.get(N) and not d.get(row)]
        text = open(os.path.join(folder, f)).read() if os.path.exists(os.path.join(folder, f)) else ""
        head = text.split("\n---", 1)[0]
        check("new.created", "\nowner: unassigned\n" in head and "\narea: os\n" in head and text.endswith("---\n\n## Goal\n"),
              head)
        check("new.closes-when-in", not bad and samples and not samples[-1].get(N) and samples[-1].get(row)
              and details_title(a) == "Check the fan curve" and [r[0] for r in rows(a) if r[2]] == [f] and sidebar(a)["area:os"][2],
              {"samples": len(samples), "bad": len(bad), "title": details_title(a)})
        un = [n.get("label") for n in walk(node(a, "tasks-details-unassigned")) if n.get("label")]
        check("new.unassigned", "Unassigned: waiting for the OS coordinator" in un, un)
        # Cancel closes without writing.
        n0 = len(os.listdir(folder))
        click(a, "tasks-new")
        time.sleep(0.2)
        click(a, f"{N}-cancel")
        time.sleep(0.3)
        check("new.cancel", not node(a, N) and len(os.listdir(folder)) == n0, n0)
    finally:
        a.stop()


def empty_checks(folder):
    a = open_app(folder, 2)
    try:
        e = [n.get("label") for n in walk(node(a, "tasks-empty")) if n.get("label")]
        check("empty.folder", node(a, "tasks-empty").get("label") == "No Tasks"
              and node(a, "tasks-empty").get("description") == "Task files in this folder show here as they are written."
              and "Task files in this folder show here as they are written." in e and rows(a) == [], e)
        # No list of areas: no Areas section; nothing waits, so it opens on All Tasks.
        check("empty.no-areas-section", list(sidebar(a)) == ["inbox", "all", "reports"] and sidebar(a)["all"][2]
              and "disabled" in (node(a, "tasks-new").get("states") or []), [sidebar(a), node(a, "tasks-new").get("states")])
        # The list of areas is not a task: written into the folder, its areas show, no task does.
        with open(os.path.join(folder, "areas.md"), "w") as fh:
            fh.write("- kit: Kit; coordinator: kit coordinator\n- specs: Specs; coordinator: kit coordinator\n")
        time.sleep(0.8)
        e = [n.get("label") for n in walk(node(a, "tasks-empty")) if n.get("label")]
        check("empty.areas-file-is-not-a-task", "No Tasks" in e and rows(a) == [] and not node(a, "tasks-list-group:broken")
              and list(sidebar(a)) == ["inbox", "all", "reports", "area:kit", "area:specs"], [e, rows(a), sidebar(a)])
        tool(folder, "new", "The first task", "--owner", "orchestrator", "--area", "specs", "--goal", "g")
        time.sleep(0.8)
        rs = rows(a)
        check("empty.first-task-appears-selected", len(rs) == 1 and details_title(a) == "The first task" and rs[0][2], [rs, details_title(a)])
        # A renamed area: its row in the sidebar, the task's row and its details follow.
        row = f"tasks-list-{rs[0][0]}" if rs else ""
        with open(os.path.join(folder, "areas.md"), "w") as fh:
            fh.write("- kit: Kit; coordinator: kit coordinator\n- specs: The Specs; coordinator: kit coordinator\n")
        time.sleep(0.8)
        texts = [n.get("label") for n in walk(node(a, row)) if n.get("label")]
        check("empty.area-renamed", "orchestrator · The Specs" in texts and sidebar(a)["area:specs"][0] == "The Specs"
              and node(a, "tasks-details-area").get("label") == "The Specs", [texts, sidebar(a).get("area:specs"), node(a, "tasks-details-area").get("label")])
    finally:
        a.stop()


def report_file(day, area, body, date=None):
    return f"---\ndate: {date or day}\narea: {area}\ncoordinator: {area} coordinator\n---\n\n# {area}, {day}\n\n{body}"


def write_report(reports, day, area, body, date=None):
    os.makedirs(os.path.join(reports, day), exist_ok=True)
    tmp = os.path.join(reports, day, f".{area}.md.tmp")
    with open(tmp, "w") as fh:
        fh.write(report_file(day, area, body, date))
    os.rename(tmp, os.path.join(reports, day, f"{area}.md"))


def days(a):
    """The days drawn in the Reports section's list, top to bottom: (day, label, selected)."""
    ns = [n for n in walk(a.tree()) if n.get("role") == "option" and (n.get("id") or "").startswith("tasks-days-")]
    ns.sort(key=lambda n: n["bounds"][1])
    return [(n["id"][len("tasks-days-"):], n.get("label"), "selected" in (n.get("states") or [])) for n in ns]


def texts_of(a, id):
    """The labels in the nodes whose id is `id` or starts with `id-`, and in what they hold (an
    element with no role is not in the tree, but its parts with one are)."""
    out = []
    for n in walk(a.tree()):
        i = n.get("id") or ""
        if i == id or i.startswith(id + "-"):
            out += [k.get("label") for k in walk(n) if k.get("label")]
    return out


def reports_checks(root):
    """The Reports section over a reports folder beside the task folder (reports/README.md):
    the days newest first, a day's reports one area at a time in the board's order, an area that
    wrote none, a report whose fields are wrong, a task id that opens its task, and a report
    written while the app is open."""
    folder, reports = os.path.join(root, "tasks"), os.path.join(root, "reports")
    os.makedirs(reports)
    with open(os.path.join(reports, "README.md"), "w") as fh:
        fh.write("# Reports\n\nNot a report.\n")
    write_report(reports, "2026-12-20", "os", "## Done\n\n- The boot test ran.\n")
    write_report(reports, "2026-12-20", "kit", "## Done\n\n- The scroll bar.\n")
    write_report(reports, "2026-12-21", "kit", "## Done\n\n- The fonts, T004 and T999.\n\n## Next\n\n- The dock.\n")
    write_report(reports, "2026-12-21", "apps", "## Done\n\n- Nothing new.\n", date="2026-12-19")
    t004 = next(n for n in os.listdir(folder) if n.startswith("T004-"))
    t004_title = re.search(r"^title: (.*)$", open(os.path.join(folder, t004)).read(), re.M).group(1)
    a = open_app(folder, 7)
    try:
        sb = list(sidebar(a))
        check("reports.sidebar-row", sb[:3] == ["inbox", "all", "reports"] and sidebar(a)["reports"][0] == "Reports"
              and sidebar(a)["reports"][1] is None, sb)
        show(a, "reports")
        ds = days(a)
        check("reports.days-newest-first", [d for d, _, _ in ds] == ["2026-12-21", "2026-12-20"] and ds[0][2]
              and ds[0][1].startswith("Monday, December 21") and ds[1][1].startswith("Sunday, December 20"), ds)
        # The day's areas in the board's order (fixture/areas.md: os, kit, apps, design); the first
        # that wrote a report is shown.
        opts = [n for n in walk(node(a, "tasks-report-areas")) if n.get("role") == "radio"]
        shown = [n.get("label") for n in opts if "checked" in (n.get("states") or []) or "selected" in (n.get("states") or [])]
        check("reports.areas-in-board-order", [n.get("label") for n in opts] == ["OS", "Kit", "Apps", "Design"] and shown == ["Kit"],
              [[n.get("label"), n.get("states")] for n in opts])
        body = texts_of(a, "tasks-report-kit-body")
        check("reports.report-drawn", "Done" in body and "Next" in body and "The dock." in body
              and not any("kit, 2026-12-21" in t for t in texts_of(a, "tasks-report")), body)
        summary = node(a, "tasks-report-summary").get("label") or " ".join(texts_of(a, "tasks-report-summary"))
        check("reports.summary-names-missing", "2 reports" in summary and "OS" in summary and "Design" in summary, summary)
        click(a, "tasks-report-areas-os")
        check("reports.area-with-none", "No report from OS for this day." in texts_of(a, "tasks-report-os"), texts_of(a, "tasks-report-os"))
        click(a, "tasks-report-areas-apps")
        note = node(a, "tasks-report-apps-problem").get("label") or ""
        check("reports.wrong-fields-noted", "Its date, 2026-12-19, is not the day of its folder." in note
              and "Nothing new." in texts_of(a, "tasks-report-apps-body"), [note, texts_of(a, "tasks-report-apps-body")])
        # The area picked stays when another day is selected.
        click(a, "tasks-days-2026-12-20")
        check("reports.area-kept-across-days", days(a)[1][2] and "No report from Apps for this day." in texts_of(a, "tasks-report-apps"),
              [days(a), texts_of(a, "tasks-report-apps")])
        click(a, "tasks-days-2026-12-21")
        click(a, "tasks-report-areas-kit")
        links = [n for n in walk(a.tree()) if (n.get("id") or "").startswith("tasks-report-kit-body-") and (n.get("id") or "").endswith(("-T004", "-T999"))]
        check("reports.task-ids-linked", [n["id"].rsplit("-", 1)[1] for n in links] == ["T004"] and links[0].get("role") == "link",
              [[n.get("id"), n.get("role")] for n in links])
        if links:
            click(a, links[0]["id"])
        check("reports.task-link-opens-task", sidebar(a)["all"][2] and details_title(a) == t004_title
              and any(f == t004 and sel for f, _, sel in rows(a)), [sidebar(a).get("all"), details_title(a)])
        # A report written while the app is open: a new day, at the top; the day shown stays.
        show(a, "reports")
        write_report(reports, "2026-12-22", "os", "## Done\n\n- The updater.\n")
        ok = False
        for _ in range(40):
            ds = days(a)
            if [d for d, _, _ in ds][:1] == ["2026-12-22"]:
                ok = True
                break
            time.sleep(0.1)
        check("reports.report-written-appears", ok and [d for d, _, sel in ds if sel] == ["2026-12-21"], ds)
        os.unlink(os.path.join(reports, "2026-12-20", "os.md"))
        os.unlink(os.path.join(reports, "2026-12-20", "kit.md"))
        for _ in range(40):
            if [d for d, _, _ in days(a)] == ["2026-12-22", "2026-12-21"]:
                break
            time.sleep(0.1)
        check("reports.report-removed-goes", [d for d, _, _ in days(a)] == ["2026-12-22", "2026-12-21"], days(a))
    finally:
        a.stop()


def no_reports_checks(folder):
    """No reports folder at all: the section says so, and where reports come from."""
    a = open_app(folder, 8)
    try:
        show(a, "reports")
        e = texts_of(a, "tasks-no-reports")
        # The state is named by its title and described by its sentence, which is a text of its own too.
        check("reports.none-yet", node(a, "tasks-no-reports").get("label") == "No Reports Yet"
              and "reports folder" in (node(a, "tasks-no-reports").get("description") or "")
              and any("reports folder" in t for t in e) and days(a) == [], [e, days(a)])
    finally:
        a.stop()


PSEUDO = re.compile(r"⟦[^⟦⟧]*⟧")


def unbracketed(text, corpus):
    """What of a drawn or announced text is neither a message (bracketed by the pseudo-language)
    nor the folder's own data (found in its files), nor a number."""
    while True:
        rest = PSEUDO.sub("\0", text)
        if rest == text:
            break
        text = rest
    out = []
    for piece in re.split(r"\0| · |, ", text):
        piece = " ".join(piece.split()).strip(" ,·:;()")
        if any(c.isalpha() for c in piece) and piece not in corpus:
            out.append(piece)
    return out


def pseudo_checks(folder):
    """The pseudo-language (KIT_LANG=pseudo-long; @rouge-kit/intl): every word the app writes is
    a message, so every text it draws or announces is bracketed, accented and longer; what is not
    is the folder's own (titles, owners, the files' text). A text written outside a message shows
    here, in the app's English."""
    # The files' names and text, with the lines joined as a paragraph is drawn, and again as
    # the Markdown is drawn: a link as its text and its address, no marks of emphasis or code.
    files = [f for f in os.listdir(folder) if f.endswith(".md")]
    text = " ".join(" ".join(open(os.path.join(folder, f)).read().split()) for f in files)
    drawn = re.sub(r"\[([^\]]*)\]\(([^)]*)\)", r"\1 (\2)", text)
    drawn = re.sub(r"\*\*|__|`|(?<!\w)[*_]|[*_](?!\w)", "", drawn)
    corpus = "\n".join([*files, text, drawn])
    # Under the app's own declaration, whose name its window has (the other checks start in the
    # demo's folder). A declared name is one word for every language, so it is not bracketed.
    with open(os.path.join(APP, "package.json")) as f:
        name = json.load(f)["kit"]["name"]
    a = open_app(folder, 6, {"KIT_LANG": "pseudo-long"}, cwd=APP)
    seen, bracketed, bad = set(), 0, {}

    def read(where):
        nonlocal bracketed
        window, *inside = walk(a.tree())
        if window.get("label") != name:
            bad.setdefault(where, []).append([window.get("id"), "label", window.get("label"), f"the window's name is not the app's, {name}"])
        for n in inside:
            for k in ("label", "placeholder"):
                v = n.get(k)
                if not isinstance(v, str) or not v or (k, v) in seen:
                    continue
                seen.add((k, v))
                bracketed += "⟦" in v
                miss = unbracketed(v, corpus)
                if miss:
                    bad.setdefault(where, []).append([n.get("id"), k, v, miss])

    try:
        read("inbox")  # a question waiting, its form
        show(a, "all")
        read("all")  # the groups and their counts, the first task
        for tid in ("T015", "T007", "T005"):  # a file that cannot be read, an answered choice, a log
            click(a, f"tasks-list-{file_of(folder, tid)}")
            time.sleep(0.3)
            read(tid)
        show(a, "reports")  # no reports folder beside it: the empty state
        read("reports")
        show(a, "area:os")
        click(a, "tasks-new")
        for _ in range(100):
            if node(a, "tasks-new-task"):
                break
            time.sleep(0.02)
        read("new task")
        for where, texts in bad.items():
            for id, k, v, miss in texts[:20]:
                print(f"  not bracketed ({where}, {id}, {k}): {miss}", flush=True)
        check("pseudo.every-text-bracketed", not bad and bracketed >= 40,
              {"bracketed": bracketed, "not bracketed": {w: v[:8] for w, v in bad.items()}})
    finally:
        a.stop()


# The task whose text is selected and copied (T2561): a paragraph with inline code, a second one,
# a command alone in a block, a block of several lines, a log entry with inline code, and a choice,
# whose answer field is where what was copied is pasted and read.
COPY_TASK = """---
id: T100
title: Make the signing key
status: queued
owner: kit agent
area: kit
created: 2026-12-16
updated: 2026-12-16T08:10Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Run `ssh-keygen -t ed25519 -f dev-key` on the   laptop and keep the file safe.

Then say so here.

```
ssh-keygen -t ed25519 -C "dev  key" -f dev-key
```

```
openssl genpkey -algorithm ed25519 \\
  -out dev-root.key

openssl pkey -in dev-root.key -pubout
```

## Choice

Where does the key go?

1. In the password manager
2. On a stick in a drawer

## Log

- 2026-12-16T15:41Z ran `git log --oneline` twice
"""
COPY_THREAD = """---
id: T101
title: Look at the new key page
status: queued
owner: kit agent
area: kit
created: 2026-12-15
updated: 2026-12-15T08:10Z
---

## Goal

A round.

## Thread

- 2026-12-16T09:00Z agent, iteration 1: Run `make look` and say what you see.
"""


def select_checks(root):
    """A task's text is selected with the pointer and copied with the Copy key, and comes out as
    the file has it; a press on a choice's label still picks it, and a link in the text still
    opens; chrome is not selected (T2561)."""
    folder, reports = os.path.join(root, "tasks"), os.path.join(root, "reports")
    os.makedirs(folder)
    shutil.copy(os.path.join(FIXTURE, "areas.md"), folder)
    for name, text in (("T100-make-the-signing-key.md", COPY_TASK), ("T101-look-at-the-new-key-page.md", COPY_THREAD)):
        with open(os.path.join(folder, name), "w") as fh:
            fh.write(text)
    write_report(reports, "2026-12-21", "kit", "## Done\n\n- The key of T101 is made with `ssh-keygen` now.\n")
    a = open_app(folder, 9, size="1200x1000")
    C = "tasks-details-choice"
    try:
        window = window_rect(a.p.pid)
        shots = os.path.join(KIT, "..", "build", "ci-logs", "tasks-select")
        os.makedirs(shots, exist_ok=True)

        def labelled(label):
            found = [n for n in walk(a.tree()) if n.get("label") == label and n.get("bounds")]
            return found[-1]["bounds"] if found else None

        def at(x, y):
            pointer("move", round(window["x"] + x), round(window["y"] + y))

        def apart():
            time.sleep(0.6)  # longer than the time of a double click

        def drag(start, end):
            apart()
            at(*start)
            time.sleep(0.1)
            pointer("down")
            for k in range(1, 11):
                at(*(start[i] + (end[i] - start[i]) * k / 10 for i in (0, 1)))
                time.sleep(0.03)
            pointer("up")
            time.sleep(0.2)

        def whole(label):
            """A drag from the start of the text drawn with this label to its end."""
            b = labelled(label)
            if not b:
                return False
            x, y, w, h = b
            drag((x + 0.5, y + 3), (x + w - 1, y + h - 3))
            return True

        def pasted():
            """What the clipboard holds, read in the choice's answer field."""
            apart()
            click(a, f"{C}-text")
            key("ctrl+a", "BackSpace")
            wait_for(lambda: not node(a, f"{C}-text").get("value"))
            key("ctrl+v")
            return wait_for(lambda: node(a, f"{C}-text").get("value"), tries=6) or ""

        def copy():
            key("ctrl+c")
            return pasted()

        def same(name, label, want=None):
            want = label if want is None else want
            got = copy() if whole(label) else None
            check(f"select.{name}", got == want, {"copied": got, "wanted": want})

        show(a, "all")
        click(a, "tasks-list-T100-make-the-signing-key.md")
        goal = "Run ssh-keygen -t ed25519 -f dev-key on the   laptop and keep the file safe."
        command = 'ssh-keygen -t ed25519 -C "dev  key" -f dev-key'
        block = "openssl genpkey -algorithm ed25519 \\\n  -out dev-root.key\n\nopenssl pkey -in dev-root.key -pubout"
        tree = [n.get("label") for n in walk(a.tree()) if n.get("label")]
        check("select.drawn", goal in tree and command in tree and block in tree, [t for t in tree if "ssh" in t or "openssl" in t])
        same("title", "Make the signing key")
        same("goal-with-inline-code", goal)
        same("command-block", command)
        same("block-of-lines", block)
        same("log-entry", next((t for t in tree if t.endswith("ran git log --oneline twice")), "no log entry"))
        # By its own place: the group of options is named by the question too.
        x, y, w, h = node(a, f"{C}-question")["bounds"]
        drag((x + 0.5, y + 3), (x + w - 1, y + h - 3))
        got = copy()
        check("select.question", got == "Where does the key go?", {"copied": got})

        # Three presses take a command that is a block of one line, whole.
        x, y, w, h = labelled(command)
        apart()
        at(x + 30, y + h / 2)
        time.sleep(0.1)
        for i, step in enumerate(("down", "up") * 3):
            time.sleep(0.03 if i else 0)
            pointer(step)
        time.sleep(0.2)
        got = copy()
        check("select.triple-press-command", got == command, {"copied": got})

        # From one text into the next, down and up, and over a block between (T2575).
        def across(name, start, end, want):
            for way in ("down", "up"):
                # (Read each time: the answer field, where a copy is pasted, grows with it and moves the text.)
                first, second = labelled(start), labelled(end)
                points = [(first[0] + 0.5, first[1] + 3), (second[0] + second[2] - 1, second[1] + second[3] - 3)]
                drag(*(points if way == "down" else points[::-1]))
                got = copy()
                check(f"select.across-{name}.{way}", want(got), {"copied": got})

        across("paragraphs", goal, "Then say so here.", lambda got: got == f"{goal}\nThen say so here.")
        across("blocks", goal, command, lambda got: got == f"{goal}\nThen say so here.\n{command}")
        across("title-and-text", "Make the signing key", goal, lambda got: got.startswith("Make the signing key\n") and got.endswith(f"\n{goal}"))

        # The block's Copy button.
        ids = [n.get("id") or "" for n in walk(a.tree())]
        buttons = [i for i in ids if i.startswith("tasks-details-body-") and i.endswith("-copy")]
        check("select.copy-buttons", len(buttons) == 2, buttons)
        if len(buttons) == 2:
            apart()
            click(a, buttons[1])
            said = wait_for(lambda: node(a, buttons[1]).get("label") == "Copied")
            got = pasted()
            back = wait_for(lambda: node(a, buttons[1]).get("label") == "Copy", tries=20)
            check("select.copy-button", said and back and got == block, {"said": said, "back": back, "copied": got})

        # Chrome: what was copied last stays on the clipboard.
        same("before-chrome", "Then say so here.")
        for name, label in (("field-name", "Owner"), ("toolbar", "2 tasks"), ("section-heading", "Your Choice")):
            got = copy() if whole(label) else None
            check(f"select.chrome-{name}", got == "Then say so here.", {"copied": got})

        # The keys after a press on text do as after a press on a field's name, which selects nothing.
        def after_press(label):
            click(a, "tasks-list-T100-make-the-signing-key.md")
            x, y, w, h = labelled(label)
            apart()
            at(x + 4, y + h / 2)
            pointer("click")
            time.sleep(0.2)
            seen = [sorted(focused(a))]
            for k in ("Down", "Tab", "Tab"):
                key(k)
                seen.append([details_title(a), sorted(focused(a))])
            return seen

        plain, text = after_press("Owner"), after_press("Then say so here.")
        check("select.keys-as-before", plain == text, {"after a field's name": plain, "after text": text})
        click(a, "tasks-list-T100-make-the-signing-key.md")

        # A choice's label: selected and copied, and a press on it picks it.
        option = "On a stick in a drawer"
        def checked():
            return [n.get("label") for n in walk(node(a, f"{C}-options")) if n.get("role") == "radio" and "checked" in (n.get("states") or [])]
        x, y, w, h = [n["bounds"] for n in walk(node(a, f"{C}-options")) if n.get("role") == "radio" and n.get("label") == option][0]
        apart()
        at(x + 60, y + h / 2)
        pointer("click")
        picked = wait_for(lambda: checked() == [option])
        check("select.press-on-a-label-picks", picked, checked())
        drag((x + 21, y + h / 2), (x + w - 1, y + h / 2))
        got = copy()
        check("select.radio-label", got == option, {"copied": got, "wanted": option, "checked after": checked()})

        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            whole(block)
            time.sleep(0.3)
            screenshot(a, os.path.join(shots, f"{'dark' if dark else 'light'}.png"))

        # A thread's message.
        click(a, "tasks-list-T101-look-at-the-new-key-page.md")
        message = "Run `make look` and say what you see."
        got = None
        if whole(message):
            key("ctrl+c")
            click(a, "tasks-list-T100-make-the-signing-key.md")
            got = pasted()
        check("select.thread-message", got == message, {"copied": got})

        # A report: its text, and the task's id in it, which is a link.
        show(a, "reports")
        line = "The key of T101 is made with ssh-keygen now."
        got = None
        if whole(line):
            key("ctrl+c")
            show(a, "all")
            click(a, "tasks-list-T100-make-the-signing-key.md")
            got = pasted()
        check("select.report", got == line, {"copied": got})
        show(a, "reports")
        link = next((n for n in walk(a.tree()) if (n.get("id") or "").endswith("-T101") and n.get("bounds")), None)
        check("select.link-drawn", link is not None, [n.get("id") for n in walk(a.tree()) if "body" in (n.get("id") or "")])
        if link:
            x, y, w, h = link["bounds"]
            drag((x + 2, y + h / 2), (x + w + 60, y + h / 2))
            stayed = not any(n.get("id") == "tasks-details-title" for n in walk(a.tree()))
            key("ctrl+c")
            apart()
            at(x + w / 2, y + h / 2)
            pointer("click")
            opened = wait_for(lambda: any(n.get("label") == "Look at the new key page" for n in walk(a.tree()) if n.get("id") == "tasks-details-title"))
            show(a, "all")
            click(a, "tasks-list-T100-make-the-signing-key.md")
            got = pasted()
            check("select.drag-on-a-link-selects", stayed and got.startswith("T101"), {"stayed": stayed, "copied": got})
            check("select.press-on-a-link-opens", opened, opened)
    finally:
        a.stop()


def main():
    work = tempfile.mkdtemp(prefix="tasks-behaviour-")
    try:
        a = os.path.join(work, "fixture")
        shutil.copytree(FIXTURE, a)
        fixture_checks(a)
        title_bar_checks(a)
        b = os.path.join(work, "watched")
        shutil.copytree(FIXTURE, b)
        # No broken file here, so a frame that draws one is the watch's doing.
        os.unlink(os.path.join(b, "T015-notes-from-the-review.md"))
        watch_checks(b)
        d = os.path.join(work, "choice")
        shutil.copytree(FIXTURE, d)
        choice_checks(d)
        k = os.path.join(work, "shortcut")
        shutil.copytree(FIXTURE, k)
        shortcut_checks(k)
        n = os.path.join(work, "new")
        shutil.copytree(FIXTURE, n)
        new_task_checks(n)
        c = os.path.join(work, "empty")
        os.makedirs(c)
        empty_checks(c)
        # A checkout's two folders, side by side.
        r = os.path.join(work, "beside")
        shutil.copytree(FIXTURE, os.path.join(r, "tasks"))
        reports_checks(r)
        r = os.path.join(work, "alone")
        shutil.copytree(FIXTURE, os.path.join(r, "tasks"))
        no_reports_checks(os.path.join(r, "tasks"))
        select_checks(os.path.join(work, "select"))
        p = os.path.join(work, "pseudo")
        shutil.copytree(FIXTURE, p)
        pseudo_checks(p)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
