#!/usr/bin/env python3
"""Menus in a surface of their own on macOS (T535; the Linux check is overlay_surfaces.py).

The app of test/app/overlaySurfaces.tsx in a real 360x240 window without its title bar, with
input posted through the system (CGEvent, apps/tasks/test/macpointer.swift). Run twice: with
the menus in the window, then in child panels of their own (KIT_OVERLAY_SURFACES=1; the native
module built with the backend's `overlay-surfaces` feature). Both with KIT_OVERLAY_TRACE=1.

The same steps as the Linux check, under the same names (`os.<path>.…`): opens, escape, leaves
(the panel leaves the window at its bottom edge), keys, hover, press, outside, longer, submenu,
submenu-press and closing (Command-W with the menu open). Then desktop (a press on the desktop,
beside the window), last of all and in an app of its own: macOS can take that press as the one
that reveals the desktop, which moves the window aside and does not always bring it back.
One more in the window: no-ring-after-keys, no focus ring around the context menu once a key has
been pressed (menu_ring.py on Linux). Its own measure: from the view that asks for a menu to its first frame.

macOS only, with a display and a session that takes posted input (the macOS test VM, or the
workflow's macOS runner). Other sessions may share the screen: before a press on the window or
the desktop, the window under the point is checked, and the group stops UNJUDGED otherwise,
saying what was on screen. A press on the window is never made on its own three buttons, which
lie over the content's top left in a window without its title bar.

    KIT_ADDON=… python3 packages/components/test/overlay_surfaces_mac.py   # after building the bundle

Exit status: 1 with any failure, else 2 when a group was UNJUDGED, else 0. The workflow's macOS
job runs it after `npm ci` and the bundle's build, and takes 2 as a warning."""
import json, os, shutil, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
# No pictures here: the macOS runner's python has no PIL, which behaviour.py imports.
from verdicts import check, failures, known_or_check  # noqa: E402
from kitapp import find, inspect_path, line_call  # noqa: E402
from overlay_surfaces import BUNDLE, CONTEXT, MENU, TRIES, fields, lines, opened_ids, placed, readout  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
POINTER_SRC = os.path.join(KIT, "apps", "tasks", "test", "macpointer.swift")
WINDOW = "360x240"
ESC, ENTER, DOWN, UP, W = 53, 36, 125, 126, 13


class Unjudged(RuntimeError):
    pass


class NoInput(Unjudged):
    """The session takes no posted input: no group can be judged."""


class MacApp:
    """The app in a window of its own; the inspect interface on a socket beside it."""

    def __init__(self, work, pointer, surfaces, group="steps"):
        self.pointer = pointer
        self.surfaces = surfaces
        path = "surface" if surfaces else "window"
        # Relative, and in kit/build (main), so that it stays short.
        self.sock = inspect_path(os.path.relpath(os.path.join(work, f"{path}-{group}.sock"), KIT))
        self.err_path = os.path.join(work, f"app-{path}-{group}.err")
        env = dict(os.environ, KIT_INSPECT=self.sock, RUNE_CPU_FIRST="off", KIT_OVERLAY_TRACE="1", KIT_OVERLAY_SURFACES="1" if surfaces else "0")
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
        try:
            self.call("idle", wait=8, timeout=3)
        except Exception:
            pass

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()


def is_open(a, node=MENU):
    """As on Linux: from the tree in the window, from the backend's trace in a panel."""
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
    if is_open(a):
        a.run("key", ESC)
        wait_for(lambda: not is_open(a), 3)
    a.settle()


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


def run(work, pointer, surfaces, offsets):
    path = "surface" if surfaces else "window"
    if surfaces and not {"alpha", "bravo", "delta", "ctx-transform", "sub-upper"} <= offsets.keys():
        raise Unjudged(f"where the rows lie in a menu was not learned in the window's path: {sorted(offsets)}")
    a = MacApp(work, pointer, surfaces)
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


def desktop(work, pointer, surfaces):
    """A press on the desktop beside the window, with a menu open: the menu closes. The press can
    reach the desktop as well, and macOS's "click wallpaper to reveal desktop" then moves every
    window aside (hosted run 51250785762: ours went to y -204, Finder in front)."""
    path = "surface" if surfaces else "window"
    a = MacApp(work, pointer, surfaces, "desktop")
    try:
        w = frame_of(a)
        desk = (w["x"] - 40, w["y"] + 20) if w["x"] > 60 else (w["x"] + w["width"] + 200, w["y"] + 20)
        open_menu(a, w, on_screen(a, w, "edge"))
        if a.top(*desk):
            raise Unjudged(f"a window lies at {desk}")
        if not is_open(a):
            raise Unjudged("no menu opened to press beside")
        a.run("click", *desk)
        wait_for(lambda: not is_open(a), 3)
        a.settle()
        moved = a.frame()
        aside = moved != w
        seen = {"open": is_open(a), "at": desk, "front": a.run("front").stdout.strip(), "window moved aside": aside, "frame": moved}
        if aside:
            seen = {"note": "(the press also reached the desktop: T621)", **seen}
        check(f"os.{path}.desktop", not seen["open"], seen)
    finally:
        a.stop()


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac: SKIPPED, macOS only", flush=True)
        return 0
    keep = os.environ.get("OS_MAC_KEEP")
    scratch = os.path.join(KIT, "build")
    os.makedirs(scratch, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="kit-os-", dir=scratch) as work:
        pointer = os.path.join(work, "macpointer")
        built = subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], capture_output=True, text=True)
        if built.returncode != 0:
            check("os.mac.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
            return 1
        offsets = {}
        all_judged = True
        try:
            # What one group could not judge does not stop the others: each has its own app.
            for name, group, surfaces in (("window", run, False), ("surface", run, True), ("window.desktop", desktop, False), ("surface.desktop", desktop, True)):
                try:
                    group(work, pointer, surfaces, *((offsets,) if group is run else ()))
                except Unjudged as e:
                    print(f"UNJUDGED os.mac.{name}: {e}", flush=True)
                    all_judged = False
                    if isinstance(e, NoInput):
                        break
                except Exception as e:
                    check(f"os.{name}.run", False, {"error": str(e)[:600]})
        finally:
            if keep:
                os.makedirs(keep, exist_ok=True)
                for f in os.listdir(work):
                    if f.endswith(".png"):
                        shutil.copy(os.path.join(work, f), keep)
                    if f.endswith(".err"):
                        with open(os.path.join(work, f), errors="replace") as src, open(os.path.join(keep, f), "w") as dst:
                            dst.write(src.read())
    return 1 if failures else 0 if all_judged else 2


if __name__ == "__main__":
    sys.exit(main())
