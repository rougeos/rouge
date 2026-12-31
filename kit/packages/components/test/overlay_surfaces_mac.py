#!/usr/bin/env python3
"""Menus at a small window's edges on macOS (T535, T624; the Linux check is overlay_surfaces.py).

The app of test/app/overlaySurfaces.tsx in a real 360x240 window without its title bar, with
input posted through the system (CGEvent, ../tools/tasks/test/macpointer.swift). Run on three paths:
- `window`: the menus drawn in the window (KIT_SYSTEM_MENUS=0);
- `surface`: in child panels of their own (KIT_SYSTEM_MENUS=0, KIT_OVERLAY_SURFACES=1);
- `system`: the system's own menus, as an app started with neither shows them
  (docs/proposals/system-menus.md).

The first two take the same steps as the Linux check, under the same names (`os.<path>.…`):
opens, escape, leaves (the panel leaves the window at its bottom edge), keys, hover, press,
outside, longer, submenu, submenu-press and closing (Command-W with the menu open). One more here:
select, how a select's list is told to a screen reader, and a row chosen in it. Their own
measure: from the view that asks for a menu to its first frame. `system` takes the steps a menu
of the system's has, found by its window: opens, leaves, escape, keys, typing, press, held (a
press held on the trigger, dragged and released on an item), place (as far under its button and
no narrower than ours), outside, select, submenu, chord (an item's shortcut with the menu open,
told and not judged), running (the window's frames and a timer of the app's go on while the menu
is open) and closing. One more in the window: no-ring-after-keys, no focus ring around the
context menu once a key has been pressed (menu_ring.py on Linux).

Then, each in an app of its own so that none can take another's lines with it:
- pictures (with OS_MAC_KEEP, in that folder), light and dark: the menu, the select, the context
  menu with its submenu, and the same with its destructive item highlighted, on every path, for a
  person to compare; our own app's windows only (macpicture.swift). One line on `system` is
  judged from them, look: its menu is light in the light app and dark in the dark one;
- last, desktop: a press on the desktop beside the window. It can reach the desktop, and macOS
  then moves every window aside.

macOS only, with a display and a session that takes posted input (the macOS test VM, or the
workflow's macOS runner). Other sessions may share the screen: before a press on the window or
the desktop, the window under the point is checked, and the group stops UNJUDGED otherwise,
saying what was on screen; the groups after it go on. A press on the window is never made on its
own three buttons, which lie over the content's top left in a window without its title bar.

    KIT_ADDON=… python3 packages/components/test/overlay_surfaces_mac.py   # after building the bundle

Exit status: 1 with any failure, 2 with any group UNJUDGED, else 0. The workflow's macOS job runs
it after `yarn install` and the bundle's build, and takes 2 as a warning."""
import json, os, shutil, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
# No pictures here: the macOS runner's python has no PIL, which behaviour.py imports.
from verdicts import check, failures, known_or_check  # noqa: E402
from kitapp import find, inspect_path, line_call  # noqa: E402
from waits import at_rest  # noqa: E402
from overlay_surfaces import BUNDLE, CONTEXT, MENU, TRIES, fields, lines, opened_ids, placed, readout  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
POINTER_SRC = os.path.join(KIT, "..", "tools", "tasks", "test", "macpointer.swift")
PICTURE_SRC = os.path.join(HERE, "macpicture.swift")
WINDOW = "360x240"
ESC, ENTER, DOWN, UP, C, W = 53, 36, 125, 126, 8, 13
PATHS = ("window", "surface", "system")


class Unjudged(RuntimeError):
    pass


class NoInput(Unjudged):
    """The session takes no posted input: no group can be judged."""


class MacApp:
    """The app in a window of its own; the inspect interface on a socket beside it."""

    def __init__(self, work, pointer, path, group="steps"):
        self.pointer = pointer
        self.path = path
        self.surfaces = path == "surface"
        # Relative, and in kit/build (main), so that it stays short.
        self.sock = inspect_path(os.path.relpath(os.path.join(work, f"{path}-{group}.sock"), KIT))
        self.err_path = os.path.join(work, f"app-{path}-{group}.err")
        env = dict(os.environ, KIT_INSPECT=self.sock, RUNE_CPU_FIRST="off", KIT_OVERLAY_TRACE="1",
                   KIT_OVERLAY_SURFACES="1" if self.surfaces else "0", KIT_SYSTEM_MENUS="0")
        if path == "system":
            del env["KIT_SYSTEM_MENUS"]
        self.p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", WINDOW, "--title-bar", "hidden"],
                                  cwd=KIT, env=env, stdout=subprocess.DEVNULL, stderr=open(self.err_path, "w"))
        end = time.time() + 30
        while time.time() < end and not ('"first-frame"' in open(self.err_path).read() and os.path.exists(os.path.join(KIT, self.sock))):
            if self.p.poll() is not None:
                raise RuntimeError(open(self.err_path).read()[-2000:])
            time.sleep(0.05)
        try:
            self.call("idle", wait=20, timeout=5)
        except Exception:
            self.stop()
            raise
        time.sleep(0.5)

    def call(self, op, wait=30, **kw):
        cwd = os.getcwd()
        os.chdir(KIT)
        try:
            r = line_call(self.sock, dict(op=op, **kw), wait)
        except TimeoutError:
            raise RuntimeError(f"{op}: no answer in {wait} s; the app's last lines: {json.dumps(lines(self, '')[-3:])}")
        finally:
            os.chdir(cwd)
        if "error" in r:
            raise RuntimeError(f"{op}: {r['error']}")
        return r["ok"]

    def tree(self):
        return self.call("tree")

    def action(self, id):
        return self.call("act", id=id, action="press")

    def run(self, *args):
        return subprocess.run([self.pointer, *map(str, args)], capture_output=True, text=True, timeout=60)

    def frame(self):
        r = self.run("win", self.p.pid)
        if r.returncode != 0:
            return None
        x, y, w, h = (float(v) for v in r.stdout.split())
        return {"x": x, "y": y, "width": w, "height": h}

    def controls(self):
        """The window's own buttons, against its content (the inspect interface's `window`)."""
        return self.call("window").get("controls") or []

    def top(self, x, y):
        r = self.run("top", x, y)
        return r.stdout.strip() if r.returncode == 0 else ""

    def settle(self):
        at_rest("os.mac.idle", lambda: self.call("idle", wait=8, timeout=3))

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()


def menus(a):
    """The rects of the system's menus that are up, front to back: windows of our own process
    above the ordinary ones."""
    rows = [[float(v) for v in l.split()] for l in a.run("own", a.p.pid).stdout.splitlines()]
    return [r[1:] for r in rows if r[0] > 0]


def is_open(a, node=MENU):
    """As on Linux: from the tree in the window, from the backend's trace in a panel. A menu of
    the system's is a window."""
    if a.path == "system":
        return bool(menus(a))
    if not a.surfaces:
        return find(a.tree(), node) is not None
    from overlay_surfaces import is_open as traced
    return traced(a)


def wait_for(f, timeout, step=0.02):
    end = time.time() + timeout
    while time.time() < end:
        if f():
            return True
        time.sleep(step)
    return False


def not_ours(a, x, y):
    """Why the window at x, y is not ours, from what the system says at once: the pid there, the
    app's process and its window's frame, the frontmost app, and every window on screen (front to
    back) with ours that are off it. The time is to read against the app's trace."""
    top = a.run("top", x, y)
    seen = {"at": [round(x), round(y)], "pid there": top.stdout.strip() or "none",
            "top's exit": top.returncode, "top's error": top.stderr.strip()[-300:], "ours": a.p.pid,
            "alive": a.p.poll() is None, "our frame": a.frame(), "front": a.run("front").stdout.strip(),
            "wall": round(time.time() * 1000, 1)}
    r = a.run("windows", a.p.pid)
    seen["windows"] = r.stdout.strip().splitlines()[:16] + [l for l in r.stdout.splitlines()[16:] if l.startswith("off ")]
    if r.returncode != 0:
        seen["windows' exit"] = [r.returncode, r.stderr.strip()[-300:]]
    seen["trace"] = [l[4:120] for l in lines(a, "kit: overlay-window-focus")[-3:]]
    return f"the window at {x:.0f},{y:.0f} is not ours {json.dumps(seen, default=str)}"


def frame_of(a):
    w = a.frame()
    if not w:
        raise Unjudged("the app's window is not on screen")
    return w


def press_window(a, w, x, y):
    """A press on the window at screen point x, y; refused when another window is there."""
    if a.top(x, y) != str(a.p.pid):
        raise Unjudged(not_ours(a, x, y))
    a.run("click", x, y)


def on_screen(a, w, id):
    """A point of the element `id` on screen: its center, unless the window's own buttons lie
    there. Without its title bar the window keeps macOS's three buttons over the content's top
    left, and a press meant for the app's first button there minimized the window (hosted run
    51232652458: the window off screen with its frame unchanged, the app frontmost). Then the
    nearest point of the element, at its middle height, 4 points clear of every button."""
    b = find(a.tree(), id)["bounds"]
    lights = a.controls()
    y = b[1] + b[3] / 2
    clear = lambda x: all(not (l[0] - 4 <= x <= l[0] + l[2] + 4 and l[1] - 4 <= y <= l[1] + l[3] + 4) for l in lights)
    xs = sorted((b[0] + 3 + i for i in range(int(b[2]) - 5)), key=lambda x: abs(x - (b[0] + b[2] / 2)))
    x = next((x for x in xs if clear(x)), None)
    if x is None:
        raise Unjudged(f"no point of {id} clear of the window's buttons: {json.dumps({'bounds': b, 'controls': lights})}")
    return w["x"] + x, w["y"] + y


def open_menu(a, w, at):
    """Presses the trigger: (ms from the view to the first frame, the trace's fields)."""
    n = len(lines(a, "overlay-first-frame"))
    press_window(a, w, *at)
    if not wait_for(lambda: len(lines(a, "overlay-first-frame")) > n, 5, 0.005):
        return None, None
    f = fields(lines(a, "overlay-first-frame")[n])
    a.settle()
    return (float(f["ms"]) if "ms" in f else None), f


def close_menu(a):
    # The system's Escape closes one level: a submenu, then its menu.
    for _ in range(3):
        if not is_open(a):
            break
        a.run("key", ESC)
        wait_for(lambda: not is_open(a), 1.5 if a.path == "system" else 3)
    a.settle()


def open_system(a, at, how="click"):
    """Presses at screen point `at` (a click, or `rclick`): the menu's rect, once it is up. The
    last of the windows, front to back: a context menu opens with its first item under the
    pointer, and the system can have opened that item's submenu already."""
    if a.top(*at) != str(a.p.pid):
        raise Unjudged(not_ours(a, *at))
    a.run(how, *at)
    if not wait_for(lambda: menus(a), 5, 0.05):
        return None
    time.sleep(0.25)
    up = menus(a)
    return up[-1] if up else None


def row(rect, i, n):
    """The middle of line `i` of the `n` equal lines of a system's menu, which keeps about 5
    points above the first and below the last."""
    x, y, w, h = rect
    return x + w / 2, y + 5 + (h - 10) * (i + 0.5) / n


def going(a, seconds=1.0):
    """How fast the app's timer counts and the window draws, per second, over the next second."""
    a.action("tick")
    time.sleep(0.2)
    count = lambda: (int(readout(a, "out-ticks")), a.call("frames", wait=5), time.time())
    t0, f0, s0 = count()
    time.sleep(seconds)
    t1, f1, s1 = count()
    return {"ticks": round((t1 - t0) / (s1 - s0), 1), "frames": round((f1 - f0) / (s1 - s0), 1)}


def menu_rect(a, w, node=MENU, id=None):
    if a.surfaces:
        p = placed(a, id) if (id or node == MENU) else None
        return [w["x"] + p["x"], w["y"] + p["y"], p["w"], p["h"]] if p else None
    n = find(a.tree(), node)
    return [w["x"] + n["bounds"][0], w["y"] + n["bounds"][1], n["bounds"][2], n["bounds"][3]] if n else None


def offsets_of(a, menu, rows):
    t = a.tree()
    m = find(t, menu)["bounds"]
    out = {}
    for v in rows:
        n = find(t, f"{menu}-{v}")
        if n:
            b = n["bounds"]
            out[v] = (b[0] + b[2] / 2 - m[0], b[1] + b[3] / 2 - m[1])
    return out


def ring_checks(a, w, at):
    """The context menu in the window: its first plain row hovered, then reached by Down and Up.
    The two pictures are the same: the renderer's own blue ring went around the menu once a key had
    been pressed. Compared by node (no PIL here); kept with the logs."""
    a.run("rclick", *at)
    wait_for(lambda: is_open(a, CONTEXT), 3)
    a.settle()
    x, y, width, height = find(a.tree(), CONTEXT)["bounds"]
    area = [max(0, x - 8), max(0, y - 8), width + 16, height + 16]
    a.run("move", *on_screen(a, w, f"{CONTEXT}-copy"))
    files = []
    for how in ("pointer", "keys"):
        if how == "keys":
            a.run("key", DOWN)
            a.settle()
            a.run("key", UP)
        time.sleep(0.4)
        a.settle()
        files.append(os.path.join(os.path.dirname(a.err_path), f"ring-{how}.png"))
        a.call("snapshot", path=files[-1], rect=area)
    count = (f"import {{ readPng }} from {json.dumps(os.path.join(HERE, 'picture.mjs'))};"
             "const [a, b] = process.argv.slice(1).map((f) => readPng(f));"
             "let n = a.w === b.w && a.h === b.h ? 0 : -1;"
             "for (let i = 0; n >= 0 && i < a.px.length; i += 4) if ([0, 1, 2].reduce((d, k) => d + Math.abs(a.px[i + k] - b.px[i + k]), 0) > 24) n++;"
             "console.log(n);")
    r = subprocess.run([NODE, "--input-type=module", "-e", count, *files], capture_output=True, text=True, timeout=60)
    check("os.window.no-ring-after-keys", r.stdout.strip() == "0", {"pixels_differ": r.stdout.strip(), "error": r.stderr[-300:]})
    a.run("key", ESC)
    wait_for(lambda: not is_open(a, CONTEXT), 3)
    a.settle()


def run(work, pointer, path, offsets):
    surfaces = path == "surface"
    if surfaces and not {"alpha", "bravo", "delta", "ctx-transform", "sub-upper"} <= offsets.keys():
        raise Unjudged(f"where the rows lie in a menu was not learned in the window's path: {sorted(offsets)}")
    a = MacApp(work, pointer, path)
    try:
        w = frame_of(a)
        if surfaces:
            check(f"os.{path}.bound", bool(lines(a, "overlays in surfaces of their own: on")), lines(a, "surfaces of their own")[:1])
        trigger = on_screen(a, w, "edge")
        times = []
        for _ in range(TRIES + 3):
            if len(times) == TRIES:
                break
            ms, _ = open_menu(a, w, trigger)
            if ms is None:
                if not times and not surfaces and not is_open(a):
                    raise NoInput("a press on the trigger opened nothing: the session takes no posted input")
                close_menu(a)
                continue
            times.append(ms)
            a.run("key", ESC)
            wait_for(lambda: not is_open(a), 3)
            a.settle()
        if times:
            print(f"MEASURE os.mac.{path}.view-to-first-frame: median {statistics.median(times):.1f} ms, min {min(times):.1f}, max {max(times):.1f}, n {len(times)}", flush=True)
        check(f"os.{path}.opens", len(times) == TRIES, {"opened": len(times), "tries": TRIES, "log": lines(a, "kit: overlay")[-3:]})
        check(f"os.{path}.escape", not is_open(a), {"open": is_open(a)})

        open_menu(a, w, trigger)
        r = menu_rect(a, w)
        if not surfaces:
            offsets.update(offsets_of(a, MENU, ("alpha", "bravo", "delta")))
        bottom, right = w["y"] + w["height"], w["x"] + w["width"]
        if surfaces:
            check(f"os.{path}.leaves", bool(r) and r[1] + r[3] > bottom + 1, {"menu": r, "window": w})
        else:
            check(f"os.{path}.inside", bool(r) and r[1] + r[3] <= bottom + 1 and r[0] + r[2] <= right + 1, {"menu": r})

        a.run("key", DOWN)
        a.settle()
        a.run("key", ENTER)
        wait_for(lambda: not is_open(a), 3)
        a.settle()
        check(f"os.{path}.keys", readout(a, "out-picked") == "alpha" and not is_open(a), {"picked": readout(a, "out-picked")})

        open_menu(a, w, trigger)
        r = menu_rect(a, w)
        if r and "delta" in offsets:
            a.run("move", r[0] + offsets["delta"][0], r[1] + offsets["delta"][1])
            time.sleep(0.15)
            a.settle()
            a.run("key", ENTER)
            wait_for(lambda: not is_open(a), 3)
            a.settle()
        check(f"os.{path}.hover", readout(a, "out-picked") == "delta", {"picked": readout(a, "out-picked"), "menu": r})
        close_menu(a)

        open_menu(a, w, trigger)
        r = menu_rect(a, w)
        if r and "bravo" in offsets:
            a.run("click", r[0] + offsets["bravo"][0], r[1] + offsets["bravo"][1])
            wait_for(lambda: not is_open(a), 3)
            a.settle()
        check(f"os.{path}.press", readout(a, "out-picked") == "bravo", {"picked": readout(a, "out-picked")})
        close_menu(a)

        # A select's list is told as a menu, its chosen option as the item with the check: as a
        # list, VoiceOver's press chose another row than the one it had said (T1058).
        open_menu(a, w, on_screen(a, w, "edge-select"))
        told = find(a.tree(), "edge-select-list") or {}
        rows = [(n.get("role"), n.get("label"), "checked" in (n.get("states") or [])) for n in told.get("children") or []]
        a.run("key", DOWN)
        a.settle()
        a.run("key", ENTER)
        wait_for(lambda: not is_open(a, "edge-select-list"), 3)
        a.settle()
        check(f"os.{path}.select", told.get("role") == "menu" and rows == [("menuitem", s, s == "Medium") for s in ("Small", "Medium", "Large", "Larger", "Largest")]
              and readout(a, "out-picked") == "large", {"told as": told.get("role"), "rows": rows, "picked": readout(a, "out-picked")})
        close_menu(a)

        before = readout(a, "out-presses")
        behind = on_screen(a, w, "behind")
        open_menu(a, w, trigger)
        a.run("click", *behind)
        wait_for(lambda: not is_open(a), 3)
        a.settle()
        check(f"os.{path}.outside", not is_open(a) and readout(a, "out-presses") == before,
              {"open": is_open(a), "presses": [before, readout(a, "out-presses")], "at": behind, "window": w, "controls": a.controls()})
        close_menu(a)

        a.action("longer")
        _, f = open_menu(a, w, trigger)
        first = [l for l in lines(a, "overlay-placed") if f and f"id={f.get('id')} " in l] if surfaces else []
        h0 = float(fields(first[0])["h"]) if first else (menu_rect(a, w) or [0, 0, 0, 0])[3]
        wait_for(lambda: (menu_rect(a, w) or [0, 0, 0, 0])[3] > h0 + 40, 4, 0.2)
        a.settle()
        h1 = (menu_rect(a, w) or [0, 0, 0, 0])[3]
        check(f"os.{path}.longer", h1 > h0 + 40 and is_open(a), {"height": [h0, h1], "open": is_open(a)})
        close_menu(a)

        # The context menu at the window's right edge, and its submenu.
        before = set(opened_ids(a))
        at = (right - 30, bottom - 60)
        if a.top(*at) != str(a.p.pid):
            raise Unjudged(not_ours(a, *at))
        a.run("rclick", *at)
        wait_for(lambda: is_open(a, CONTEXT), 3)
        a.settle()
        new = [i for i in opened_ids(a) if i not in before]
        menu = menu_rect(a, w, CONTEXT, new[0] if new else None)
        if not surfaces and menu:
            offsets.update({f"ctx-{k}": v for k, v in offsets_of(a, CONTEXT, ("transform",)).items()})
        sub = None
        if menu and "ctx-transform" in offsets:
            row = (menu[0] + offsets["ctx-transform"][0], menu[1] + offsets["ctx-transform"][1])
            a.run("move", *row)
            sub_node = f"{CONTEXT}-transform-menu"
            wait_for(lambda: len(opened_ids(a)) > len(before) + 1 if surfaces else find(a.tree(), sub_node) is not None, 3)
            time.sleep(0.15)
            a.settle()
            new = [i for i in opened_ids(a) if i not in before]
            sub = menu_rect(a, w, sub_node, new[1] if len(new) > 1 else None)
            if not surfaces and sub:
                offsets.update({f"sub-{k}": v for k, v in offsets_of(a, sub_node, ("upper",)).items()})
            if sub and "sub-upper" in offsets:
                ux, uy = sub[0] + offsets["sub-upper"][0], sub[1] + offsets["sub-upper"][1]
                a.run("move", ux, row[1])
                time.sleep(0.15)
                a.run("move", ux, uy)
                time.sleep(0.15)
                a.settle()
                a.run("click", ux, uy)
                wait_for(lambda: not is_open(a, CONTEXT), 3)
                a.settle()
        inside = bool(sub) and sub[0] >= w["x"] - 1 and sub[0] + sub[2] <= right + 1
        check(f"os.{path}.submenu", bool(sub) and inside != surfaces, {"menu": menu, "submenu": sub, "window": w})
        check(f"os.{path}.submenu-press", readout(a, "out-picked") == "upper" and not is_open(a, CONTEXT), {"picked": readout(a, "out-picked")})
        if is_open(a, CONTEXT):
            a.run("key", ESC)
        close_menu(a)
        # A popup's menu is in no tree, so its place is not known: the window's menu alone.
        if not surfaces:
            ring_checks(a, w, at)

        # Command-W with the menu open: the window goes, with no fault.
        open_menu(a, w, trigger)
        held = a.run("cmdkey", W).stdout.strip()
        gone = wait_for(lambda: a.p.poll() is not None or a.frame() is None, 5, 0.1)
        bad = [l for l in open(a.err_path, errors="replace") if "panicked" in l]
        # In a panel, the renderer gives every key but Command-Q, -H, -M, -` and -Tab to the menu,
        # so Command-W does not reach the window yet (T621).
        known_or_check(f"os.{path}.closing", gone and not bad, {"gone": gone, "status": a.p.poll(), "log": bad[:2], "modifiers after": held},
                       "T621: Command-W with a popup menu open does not reach the window" if surfaces else None)
    finally:
        a.stop()


def system(work, pointer):
    a = MacApp(work, pointer, "system")
    try:
        w = frame_of(a)
        bottom, right = w["y"] + w["height"], w["x"] + w["width"]
        trigger, behind = on_screen(a, w, "edge"), on_screen(a, w, "behind")
        picked = lambda: readout(a, "out-picked")

        def chosen(name, value, **seen):
            """The menu is gone and `value` is what the app was told."""
            wait_for(lambda: not menus(a), 3)
            wait_for(lambda: picked() == value, 2)
            check(f"os.system.{name}", picked() == value and not menus(a), {"picked": picked(), "open": menus(a), **seen})
            close_menu(a)

        r = open_system(a, trigger)
        drawn = find(a.tree(), MENU) is not None
        check("os.system.opens", bool(r) and not drawn, {"menu": r, "drawn by us too": drawn, "windows": a.run("own", a.p.pid).stdout.splitlines()[:6], "log": lines(a, "rune:")[-3:]})
        if not r:
            return
        check("os.system.leaves", r[1] + r[3] > bottom + 1, {"menu": r, "window": w})
        b = find(a.tree(), "edge")["bounds"]
        gap = r[1] - (w["y"] + b[1] + b[3])
        check("os.system.place", abs(gap - 2) <= 1 and r[2] >= 160, {"points under its button": round(gap, 1), "width": r[2]})
        a.run("key", ESC)
        by_key = wait_for(lambda: not menus(a), 3)
        if not by_key:
            # The menu's own loop reads the input: one that takes neither a key nor a press outside
            # takes nothing this helper posts, and the steps below would say nothing of the menu.
            a.run("click", *behind)
            if not wait_for(lambda: not menus(a), 3):
                raise Unjudged(f"the system's open menu took neither a posted Escape nor a posted press outside it: {json.dumps(menus(a))}")
        check("os.system.escape", by_key and picked() == "none", {"closed by Escape": by_key, "picked": picked()})
        close_menu(a)

        open_system(a, trigger)
        a.run("key", DOWN)
        a.run("key", ENTER)
        chosen("keys", "alpha")

        open_system(a, trigger)
        a.run("type", "d")
        time.sleep(0.2)
        a.run("key", ENTER)
        chosen("typing", "delta")

        r = open_system(a, trigger)
        at = row(r, 1, 5) if r else trigger
        a.run("click", *at)
        chosen("press", "bravo", menu=r, at=at)

        # The press goes down on the trigger, moves to the third item and is released there.
        at = row(r, 2, 5) if r else trigger
        a.run("drag", *trigger, *at)
        chosen("held", "charlie", at=at)

        before = readout(a, "out-presses")
        open_system(a, trigger)
        a.run("click", *behind)
        wait_for(lambda: not menus(a), 3)
        time.sleep(0.3)
        a.settle()
        check("os.system.outside", not menus(a) and readout(a, "out-presses") == before,
              {"open": menus(a), "presses": [before, readout(a, "out-presses")], "at": behind})
        close_menu(a)

        # The chosen size, the second, lies over the trigger; the next one down is Large.
        size = on_screen(a, w, "edge-select")
        r = open_system(a, size)
        over = bool(r) and r[0] <= size[0] <= r[0] + r[2] and r[1] <= size[1] <= r[1] + r[3]
        a.run("key", DOWN)
        a.run("key", ENTER)
        wait_for(lambda: picked() == "large", 3)
        check("os.system.select", over and picked() == "large", {"menu": r, "trigger": size, "picked": picked()})
        close_menu(a)

        # The context menu near the window's right edge, and its submenu, its first item's.
        corner = (right - 30, bottom - 60)
        r = open_system(a, corner, "rclick")
        sub = None
        if r:
            a.run("move", r[0] + r[2] / 2, r[1] + 16)
            wait_for(lambda: len(menus(a)) > 1, 3)
            time.sleep(0.25)
            sub = next((m for m in menus(a) if m != r), None)
        if sub:
            at = row(sub, 0, 3)
            a.run("move", at[0], r[1] + 16)
            time.sleep(0.15)
            a.run("click", *at)
        chosen("submenu", "upper", menu=r, submenu=sub)

        # An item's own shortcut while its menu is open: what AppKit makes of it is told.
        open_system(a, corner, "rclick")
        a.run("cmdkey", C)
        gone = wait_for(lambda: not menus(a), 2)
        time.sleep(0.2)
        print(f"MEASURE os.system.chord: Command-C with Copy in the open menu: closed {gone}, picked {picked()}", flush=True)
        close_menu(a)

        closed = going(a)
        time.sleep(4)
        open_system(a, trigger)
        try:
            opened = going(a)
        except Exception as e:
            opened = {"ticks": 0, "frames": 0, "error": str(e)[:300]}
        check("os.system.running", bool(menus(a)) and all(opened[k] >= 0.8 * closed[k] > 0 for k in ("ticks", "frames")),
              {"a second, closed": closed, "a second, open": opened, "still open": bool(menus(a))})
        close_menu(a)
        time.sleep(4)

        open_system(a, trigger)
        a.run("cmdkey", W)
        gone = wait_for(lambda: a.p.poll() is not None or a.frame() is None, 5, 0.1)
        bad = [l for l in open(a.err_path, errors="replace") if "panicked" in l]
        check("os.system.closing", gone and not bad, {"gone": gone, "status": a.p.poll(), "menu": menus(a), "log": bad[:2]})
    finally:
        a.stop()


def picture_of(a, shooter, file, rect=()):
    """Our own windows as they are on screen, into `file`: the picture's size, and with a rect of
    the screen how light it is there, from 0 to 1."""
    try:
        r = subprocess.run([shooter, str(a.p.pid), file, *map(str, rect)], capture_output=True, text=True, timeout=30)
        why = "" if r.returncode == 0 else r.stderr.strip()[-600:] or f"exit {r.returncode}"
    except subprocess.TimeoutExpired:
        why = "the capture did not answer in 30 s"
    if why:
        raise Unjudged(f"the session refused a picture of our own windows: {why}")
    return r.stdout.strip()


def open_submenu(a, w, before):
    """The pointer onto the open context menu's first item: whether its submenu is up."""
    new = [i for i in opened_ids(a) if i not in before]
    m = menus(a)[-1] if a.path == "system" else menu_rect(a, w, CONTEXT, new[0] if new else None)
    if not m:
        return False
    # Two moves: a menu of ours lights its rows once the pointer has moved over it.
    a.run("move", m[0] + 50, m[1] + 16)
    a.run("move", m[0] + 60, m[1] + 16)
    up = {"system": lambda: len(menus(a)) > 1, "surface": lambda: len(set(opened_ids(a)) - before) > 1,
          "window": lambda: find(a.tree(), f"{CONTEXT}-transform-menu") is not None}[a.path]
    return wait_for(up, 3, 0.05)


def pictures(work, pointer, path, shooter, out):
    """The menu, the select, and the context menu with its submenu, light and dark. The look is
    asked of the app, whose menus of the system's must follow it; no setting is changed."""
    taken, without, light = [], [], {}
    for look in ("light", "dark"):
        a = MacApp(work, pointer, path, f"pictures-{look}")
        try:
            w = frame_of(a)
            a.call("appearance", dark=look == "dark")
            a.action("icons")
            a.settle()
            for name, at, how, node in (("menu", on_screen(a, w, "edge"), "click", MENU),
                                        ("select", on_screen(a, w, "edge-select"), "click", "edge-select-list"),
                                        ("context", (w["x"] + w["width"] - 30, w["y"] + w["height"] - 60), "rclick", CONTEXT)):
                if a.top(*at) != str(a.p.pid):
                    raise Unjudged(not_ours(a, *at))
                before = set(opened_ids(a))
                a.run(how, *at)
                if not wait_for(lambda: is_open(a, node), 5, 0.05):
                    raise Unjudged(f"no {name} to take a picture of")
                a.settle()
                # One without its submenu is told at the end, so that the others are still taken.
                if name == "context" and not open_submenu(a, w, before):
                    without.append(look)
                time.sleep(0.6)
                file = os.path.join(out, f"{name}-{look}-{path}.png")
                if path == "system" and name == "menu":
                    size, light[look] = picture_of(a, shooter, file, menus(a)[-1]).split()
                else:
                    size = picture_of(a, shooter, file)
                taken.append(f"{os.path.basename(file)} {size}")
                if name == "context":
                    # The pointer onto Delete, the last row but one: how red reads when highlighted.
                    new = [i for i in opened_ids(a) if i not in before]
                    m = menus(a)[-1] if path == "system" else menu_rect(a, w, CONTEXT, new[0] if new else None)
                    a.run("move", m[0] + 50, m[1] + m[3] - 38)
                    a.run("move", m[0] + 60, m[1] + m[3] - 40)
                    time.sleep(1.2)
                    file = os.path.join(out, f"destructive-{look}-{path}.png")
                    taken.append(f"{os.path.basename(file)} {picture_of(a, shooter, file)}")
                for _ in range(3):
                    if is_open(a, node):
                        a.run("key", ESC)
                        wait_for(lambda: not is_open(a, node), 1.5)
                if is_open(a, node):
                    raise Unjudged(f"the {name} did not close by a posted Escape, and the next picture would be of it; taken: {', '.join(taken)}")
                a.settle()
        finally:
            a.stop()
    print(f"MEASURE os.{path}.pictures: {', '.join(taken)}", flush=True)
    if light:
        check(f"os.{path}.look", float(light["light"]) > 0.6 and float(light["dark"]) < 0.4, {"lightness": light})
    if without:
        raise Unjudged(f"the context menu's picture has no submenu: {', '.join(without)}")


def desktop(work, pointer, path):
    """A press on the desktop beside the window, with a menu open: the menu closes. The press can
    reach the desktop as well, and macOS's "click wallpaper to reveal desktop" then moves every
    window aside (hosted run 51250785762: ours went to y -204, Finder in front)."""
    a = MacApp(work, pointer, path, "desktop")
    try:
        w = frame_of(a)
        trigger = on_screen(a, w, "edge")
        desk = (w["x"] - 40, w["y"] + 20) if w["x"] > 60 else (w["x"] + w["width"] + 200, w["y"] + 20)
        if a.path == "system":
            open_system(a, trigger)
        else:
            open_menu(a, w, trigger)
        if a.top(*desk):
            raise Unjudged(f"a window lies at {desk}")
        if not is_open(a):
            raise Unjudged("no menu opened to press beside")
        a.run("click", *desk)
        wait_for(lambda: not is_open(a), 3)
        time.sleep(0.5)
        a.settle()
        moved = a.frame()
        aside = moved != w
        seen = {"open": is_open(a), "at": desk, "front": a.run("front").stdout.strip(), "window moved aside": aside, "frame": moved}
        if aside:
            seen = {"note": "(the press also reached the desktop: T621)", **seen}
        # The system's menu has the press to itself; a panel's reaches the desktop too, until T621.
        check(f"os.{path}.desktop", not seen["open"] and not (aside and path == "system"), seen)
    finally:
        a.stop()


def compiled(work, name, src):
    """The helper compiled, or None with its own FAIL line."""
    exe = os.path.join(work, name)
    built = subprocess.run(["swiftc", "-O", "-o", exe, src], capture_output=True, text=True)
    if built.returncode == 0:
        return exe
    check(f"os.mac.{name}", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
    return None


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac: SKIPPED, macOS only", flush=True)
        return 0
    keep = os.environ.get("OS_MAC_KEEP")
    if keep:
        os.makedirs(keep, exist_ok=True)
    scratch = os.path.join(KIT, "build")
    os.makedirs(scratch, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="kit-os-", dir=scratch) as work:
        pointer = compiled(work, "macpointer", POINTER_SRC)
        if not pointer:
            return 1
        offsets = {}
        groups = [("window", lambda: run(work, pointer, "window", offsets)), ("surface", lambda: run(work, pointer, "surface", offsets)), ("system", lambda: system(work, pointer))]
        shooter = compiled(work, "macpicture", PICTURE_SRC) if keep else None
        if shooter:
            groups += [(f"{p}.pictures", lambda p=p: pictures(work, pointer, p, shooter, keep)) for p in PATHS]
        groups += [(f"{p}.desktop", lambda p=p: desktop(work, pointer, p)) for p in PATHS]
        all_judged = True
        try:
            for name, group in groups:
                try:
                    group()
                except Unjudged as e:
                    print(f"UNJUDGED os.mac.{name}: {e}", flush=True)
                    all_judged = False
                    if isinstance(e, NoInput):
                        break
                except Exception as e:
                    check(f"os.{name}.run", False, {"error": str(e)[:600]})
        finally:
            if keep:
                for f in os.listdir(work):
                    if f.endswith(".png"):
                        shutil.copy(os.path.join(work, f), keep)
                    if f.endswith(".err"):
                        with open(os.path.join(work, f), errors="replace") as src, open(os.path.join(keep, f), "w") as dst:
                            dst.write(src.read())
    return 1 if failures else 0 if all_judged else 2


if __name__ == "__main__":
    sys.exit(main())
