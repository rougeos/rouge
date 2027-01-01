#!/usr/bin/env python3
"""A window without its title bar on macOS (T175; docs/protocol.md, "The window's title bar"):
macOS's own three buttons against the boxes of the tree, real presses and drags in the bar.
macOS only, with a display (the macOS test VM); the native module built (crates/node-host/
build-addon.sh) and `tools/yarn install` run.

    [MAC_WINDOW_WORK=DIR] python3 ../tools/tasks/test/mac_window.py [--full-screen] [--double-click]

Two windows, each opened with `--title-bar hidden`:

- the components' app window (packages/components/test/app/appWindow.tsx), at each toolbar size:
  the buttons' real frames (the inspect interface's `window` request, read from AppKit) against
  the element that holds them (`win-controls`): the close button's start edge on its start, every
  button's center on its center line, the zoom button's end on its end (it is as wide as they
  are), within half a point; the toolbar's first control 12 after them. Then a real press on a
  toolbar button, typing in the toolbar's search field, a drag of the bar's empty part (the window
  moves by the drag) and of a control (it does not), and a resize (the buttons stay).
  `--double-click`: a double press on the bar's empty part, and what the window did (System
  Settings' choice, read from AppleActionOnDoubleClick), then the same again to undo it.
  `--full-screen`: the green button, into full screen (no buttons over the content, the room
  gone, the toolbar 8 in); last, since the way out does not show for synthetic input.
- the Tasks app over its fixture: the same alignment at its size, its toolbar's controls centered
  on the buttons' center line, and its sidebar's first row level with the list's first row.

Prints PASS or FAIL with what it saw, then the measurements; the exit status is the number of
failures.
"""
import json, os, re, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "kit"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import inspect_path, line_call  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
TOL = 0.5
failures = []
measured = []


def check(name, ok, seen):
    print(f"{'PASS' if ok else 'FAIL'} {name}: {json.dumps(seen)}", flush=True)
    if not ok:
        failures.append(name)


def build(entry, css, out, cwd):
    subprocess.run(["node", CLI, "build", "--entry", entry, "--css", css, "--out", out], cwd=cwd, check=True, stdout=subprocess.DEVNULL)


class Win:
    """An app opened without its title bar, its inspect interface and its window on screen."""

    def __init__(self, work, name, bundle, size, env=None):
        self.sock = inspect_path(os.path.join(work, f"{name}.sock"))
        self.err = os.path.join(work, f"{name}.err")
        e = dict(os.environ, KIT_INSPECT=self.sock, RUNE_CPU_FIRST="off", **(env or {}))
        self.p = subprocess.Popen(["node", CLI, "start", "--bundle", bundle, "--size", size, "--title-bar", "hidden"],
                                  cwd=KIT, env=e, stdout=subprocess.DEVNULL, stderr=open(self.err, "w"))
        end = time.time() + 30
        while time.time() < end and not ('"first-frame"' in open(self.err).read() and os.path.exists(self.sock)):
            if self.p.poll() is not None:
                raise RuntimeError(open(self.err).read()[-2000:])
            time.sleep(0.05)
        self.idle()

    def call(self, op, **kw):
        r = line_call(self.sock, dict(op=op, **kw), 30)
        if "error" in r:
            raise RuntimeError(f"{op}: {r['error']}")
        return r["ok"]

    def idle(self):
        self.call("idle", timeout=5)
        time.sleep(0.4)

    def drawn(self, *ids):
        d = self.call("drawn", ids=list(ids)) or {}
        return [(d.get(i) or {}).get("bounds") for i in ids]

    def tree(self):
        return self.call("tree")

    def frame(self):
        r = subprocess.run([POINTER, "win", str(self.p.pid)], capture_output=True, text=True)
        return [float(v) for v in r.stdout.split()] if r.returncode == 0 else None

    def screen(self, x, y):
        f = self.frame()
        return f[0] + x, f[1] + y

    def ours(self, x, y):
        """Whether this window is the frontmost at its point (x, y): in the test VM other
        sessions' windows may cover it, and a press there would go to them."""
        sx, sy = self.screen(x, y)
        r = subprocess.run([POINTER, "top", str(sx), str(sy)], capture_output=True, text=True)
        return r.stdout.strip() == str(self.p.pid)

    def activate(self, x, y):
        """A first press on the bar's empty part at (x, y), which makes the window the active one
        (a press on an inactive window only activates it); False when another window covers it."""
        if not self.ours(x, y):
            return False
        pointer("click", *self.screen(x, y))
        self.idle()
        return True

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()


def pointer(*args):
    subprocess.run([POINTER, *[str(a) for a in args]], check=True)
    time.sleep(0.3)


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def node(t, id):
    return next((n for n in walk(t) if n.get("id") == id), None)


def mid(b):
    return b[0] + b[2] / 2, b[1] + b[3] / 2


def alignment(w, name, holder_id, first_id):
    """The buttons' frames against the element that holds them, and the first control after them."""
    rep = w.call("window")
    lights = rep.get("controls") or []
    holder, first = w.drawn(holder_id, first_id)
    seen = {"controls": lights, "holder": holder, "first control": first}
    ok = len(lights) == 3 and holder is not None and first is not None and rep.get("frameless")
    if ok:
        center = holder[1] + holder[3] / 2
        start, end = holder[0], holder[0] + holder[2]
        d_start = lights[0][0] - start
        d_center = max(abs(l[1] + l[3] / 2 - center) for l in lights)
        d_end = lights[2][0] + lights[2][2] - end
        gap = first[0] - end
        d_first = abs(first[1] + first[3] / 2 - center)
        seen.update(start=round(d_start, 2), center=round(d_center, 2), end=round(d_end, 2), gap=round(gap, 2), first_center=round(d_first, 2))
        ok = abs(d_start) <= TOL and d_center <= TOL and abs(d_end) <= TOL and abs(gap - 12) <= TOL and d_first <= TOL
        measured.append({"window": name, "buttons": lights, "start (tree)": start, "center line (tree)": center, "end (tree)": end,
                         "first control": first})
    check(f"mac.{name}.buttons-where-the-lights-are", ok, seen)
    return lights


def app_window_checks(work, double_click, full_screen):
    app = os.path.join(KIT, "packages", "components", "test", "app")
    bundle = os.path.join(work, "appWindow.mjs")
    build("appWindow.tsx", "app.css", bundle, app)
    w = Win(work, "appwin", bundle, "900x560")
    try:
        for size, bar in (("large", 44), ("regular", 40), ("small", 36)):
            w.call("act", id=f"win-size-{size}", action="press")
            w.idle()
            alignment(w, f"app-window.{size}", "win-controls", "win-new")
        lights = w.call("window")["controls"]

        # The bar's empty part: between the title and the search field.
        title, space_end = w.drawn("win-title")[0], w.drawn("win-search")[0][0]
        empty = (title[0] + title[2] + space_end) / 2, title[1] + title[3] / 2
        if not w.activate(*empty):
            print("UNJUDGED mac.app-window.input: another window covers this one at the bar; close it and run again", flush=True)
            failures.append("mac.app-window.input-unjudged")
            return
        # A press on a toolbar button under the old title bar's band.
        new, = w.drawn("win-new")
        before = w.frame()
        pointer("click", *w.screen(*mid(new)))
        w.idle()
        presses = node(w.tree(), "win-presses")
        check("mac.app-window.press-in-the-bar", presses and presses.get("label") == "presses=1" and w.frame() == before,
              {"readout": presses and presses.get("label"), "frame before": before, "after": w.frame()})

        # Typing in the toolbar's search field.
        search, = w.drawn("win-search")
        pointer("click", *w.screen(*mid(search)))
        pointer("type", "abc")
        w.idle()
        searched = node(w.tree(), "win-searched")
        check("mac.app-window.field-in-the-bar", searched and searched.get("label") == "search=abc", searched and searched.get("label"))

        # The bar's empty part moves the window; a control does not.
        f0 = w.frame()
        x, y = w.screen(*empty)
        pointer("drag", x, y, x + 120, y + 60)
        w.idle()
        f1 = w.frame()
        moved = f1 and [round(f1[0] - f0[0], 1), round(f1[1] - f0[1], 1)]
        check("mac.app-window.bar-moves-the-window", moved == [120.0, 60.0], {"from": f0, "to": f1, "moved": moved})
        nx, ny = w.screen(*mid(w.drawn("win-new")[0]))
        pointer("drag", nx, ny, nx + 80, ny + 40)
        w.idle()
        check("mac.app-window.control-keeps-its-press", w.frame() == f1, {"before": f1, "after": w.frame()})
        check("mac.app-window.buttons-stay-after-a-move", w.call("window")["controls"] == lights, w.call("window")["controls"])

        # A resize: the buttons stay where they are.
        w.call("resize", width=760, height=500)
        w.idle()
        check("mac.app-window.buttons-stay-after-a-resize", w.call("window")["controls"] == lights and w.frame()[2] == 760,
              {"controls": w.call("window")["controls"], "frame": w.frame()})

        if double_click:
            setting = subprocess.run(["defaults", "read", "-g", "AppleActionOnDoubleClick"], capture_output=True, text=True).stdout.strip() or "(not set: Zoom)"
            title = w.drawn("win-title")[0]
            at = (title[0] + title[2] + w.drawn("win-search")[0][0]) / 2, title[1] + title[3] / 2
            f0 = w.frame()
            pointer("click", *w.screen(*at), 2)
            time.sleep(1.0)
            f1 = w.frame()
            print(f"INFO mac.app-window.double-press: setting {setting}; frame {f0} -> {f1}", flush=True)
            if f1 and f1 != f0:
                pointer("click", *w.screen(*at), 2)
                time.sleep(1.0)
            check("mac.app-window.double-press-does-something", f1 != f0 or setting in ("None", "No Action"), {"setting": setting, "before": f0, "after": f1})

        if full_screen:
            # The green button: full screen (the window has no menu with the shortcut). Last, since
            # the way out (the bar the pointer reveals at the top) does not show for synthetic
            # input in the test VM; the window is closed after.
            z = w.call("window")["controls"][2]
            pointer("click", *w.screen(*mid(z)))
            time.sleep(3.0)
            w.idle()
            rep = w.call("window")
            holder, new = w.drawn("win-controls", "win-new")
            check("mac.app-window.full-screen-no-room", rep["fullScreen"] and rep["controls"] == [] and (holder is None or holder[2] == 0)
                  and new and abs(new[0] - 8) <= TOL, {"window": rep, "holder": holder, "first control": new})
    finally:
        w.stop()


def tasks_checks(work):
    app = os.path.join(KIT, "..", "tools", "tasks")
    bundle = os.path.join(work, "tasks.mjs")
    build("src/main.tsx", "src/app.css", bundle, app)
    w = Win(work, "tasks", bundle, "1100x640", {"TASKS_DIR": os.path.join(app, "fixture"), "TZ": "UTC"})
    try:
        alignment(w, "tasks", "tasks-controls", "tasks-title")
        rep = w.call("window")
        t = w.tree()
        center = None
        if rep.get("controls"):
            center = sum(l[1] + l[3] / 2 for l in rep["controls"]) / 3
        bar = [n["bounds"] for n in walk(t) if (n.get("id") or "") in ("tasks-filter", "tasks-new", "tasks-search")]
        off = [round(b[1] + b[3] / 2 - center, 2) for b in bar] if center is not None else None
        check("mac.tasks.toolbar-on-the-buttons-line", off is not None and len(bar) == 3 and all(abs(o) <= TOL for o in off), {"offsets": off})
        side = sorted(n["bounds"][1] for n in walk(t) if n.get("role") == "treeitem" and (n.get("id") or "").startswith("tasks-sidebar-"))
        rows = sorted(n["bounds"][1] for n in walk(t) if (n.get("id") or "").startswith("tasks-list-") and n.get("role") == "option")
        lp, ct = w.drawn("tasks-list-panel", "tasks-content")
        check("mac.tasks.sidebar-and-panels", side and rows and abs(side[0] - rows[0]) <= TOL and lp and ct and abs(lp[1] - 44) <= TOL and abs(ct[1] - 44) <= TOL,
              {"sidebar first row": side[:1], "list first row": rows[:1], "list panel": lp, "details panel": ct})
    finally:
        w.stop()


if __name__ == "__main__":
    if sys.platform != "darwin":
        sys.exit("mac_window.py runs on macOS")
    # The inspect sockets' paths must stay short (macOS: 104 bytes): MAC_WINDOW_WORK names a short
    # folder when the temporary one is too deep.
    base = os.environ.get("MAC_WINDOW_WORK")
    if base:
        os.makedirs(base, exist_ok=True)
    work = tempfile.mkdtemp(prefix="w", dir=base)
    POINTER = os.path.join(work, "macpointer")
    subprocess.run(["swiftc", "-O", os.path.join(HERE, "macpointer.swift"), "-o", POINTER], check=True)
    app_window_checks(work, "--double-click" in sys.argv, "--full-screen" in sys.argv)
    tasks_checks(work)
    print("MEASURED " + json.dumps(measured), flush=True)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
