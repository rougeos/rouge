#!/usr/bin/env python3
"""No frame of a list loses its focused look as the menu of its rows goes, on macOS (T2863; the Linux
check is `kept_focus` in row_menu.py).

The apps of test/app/rowMenu.tsx (a table) and rowMenuSidebar.tsx (an `accent` sidebar), with input
posted through the system. A menu is opened on a row that is not the selected one and left by a press
on an item, Return, Escape and a press outside, and the selected row is read in every drawn frame: from
the renderer's own record and from the window server's pictures of the window.

Three menus: `system` (what an app gets on macOS), `window` (ours, KIT_SYSTEM_MENUS=0) and `surface`
(ours in a popup window, KIT_OVERLAY_SURFACES=1 too).

    KIT_ADDON=… python3 packages/components/test/row_menu_mac.py [--rounds N] [--paths system,window,surface]
        [--lists table,sidebar] [--tag NAME]      # bundles: test/app/dist/rowMenu[-TAG].mjs
"""
import argparse, os, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, unjudged, not_judged  # noqa: E402
from kitapp import App, find  # noqa: E402
from mac_input import POINTER_SRC, Stopped, Window  # noqa: E402

FRAMES_SRC = os.path.join(HERE, "macrowframes.swift")
RETURN, ESCAPE, DOWN = 36, 53, 125
ENVS = {
    "system": {"KIT_SYSTEM_MENUS": None, "KIT_OVERLAY_SURFACES": None},
    "window": {"KIT_SYSTEM_MENUS": "0", "KIT_OVERLAY_SURFACES": None},
    "surface": {"KIT_SYSTEM_MENUS": "0", "KIT_OVERLAY_SURFACES": "1"},
}
LISTS = {
    "table": {"app": "rowMenu", "size": "460x620", "selected": "t-r1", "other": "t-r5", "menu": "area-menu", "second": "rename", "outside": (440, 290), "away": "p-r0"},
    "sidebar": {"app": "rowMenuSidebar", "size": "460x640", "selected": "sb-home", "other": "sb-projects", "menu": "area-menu", "second": "remove", "outside": (420, 100), "away": "t-f0"},
}


class Screen:
    """The window server's pictures of one point of the window."""

    def __init__(self, tool, pid, x, y):
        self.seen, self.error = [], None
        self.p = subprocess.Popen([tool, str(pid), str(x), str(y)], stdout=subprocess.PIPE, text=True)
        # A picture may be told before "ready" is.
        for line in self.p.stdout:
            if line.strip() == "ready":
                break
            parts = line.split()
            if parts[:1] == ["refused"]:
                self.error = line.strip()
                break
            if len(parts) == 2:
                self.seen.append((float(parts[0]), parts[1]))
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.p.stdout:
            parts = line.split()
            if len(parts) == 2:
                self.seen.append((float(parts[0]), parts[1]))

    def since(self, ms):
        return [color for at, color in self.seen if at >= ms]

    def stop(self):
        self.p.kill()


class Placed(Window):
    """A Window whose frame is read once, before the screen is captured: macOS then puts a window of
    its own, the capture's mark, in the app's name over its title bar, and `macpointer win` finds that."""

    origin = None

    def on_screen(self, x, y):
        x, y = self.origin[0] + x, self.origin[1] + y
        top = self.run("top", x, y).stdout.strip()
        if top != str(self.app.p.pid):
            raise Stopped("another window is over the app's", {"at": [x, y], "pid there": top, "ours": self.app.p.pid})
        return x, y


def menus(win):
    """The windows of the app's process above the ordinary ones: the system's menus."""
    rows = [[float(v) for v in l.split()] for l in win.run("own", win.app.p.pid).stdout.splitlines()]
    return [r[1:] for r in rows if r[0] > 0]


def own_windows(win):
    return [[float(v) for v in l.split()] for l in win.run("own", win.app.p.pid).stdout.splitlines()]


def is_open(win, path, spec):
    if path == "system":
        return bool(menus(win))
    return find(win.app.tree(), spec["menu"]) is not None


def middle(win, id, across=0.5):
    left, top, w, h = find(win.app.tree(), id)["bounds"]
    return left + w * across, top + h / 2


def item_at(win, path, spec, index):
    """The screen point of the menu's item `index` of its two."""
    if path == "window":
        name = f"{spec['menu']}-{('act', spec['second'])[index]}"
        return win.on_screen(*middle(win, name))
    if path == "system":
        rect = menus(win)[-1]
    else:
        # The popup: the window that was not there before the press (the capture's mark was).
        rect = [r for r in own_windows(win) if r not in win.before][-1][1:]
        # The item's place in the menu, as the popup lays it out.
        tree = win.app.tree()
        print(f"REPORT popup: windows before {win.before}, now {own_windows(win)}, menu {find(tree, spec['menu'])['bounds']}, item {find(tree, spec['menu'] + '-act')['bounds']}", flush=True)
        menu, item = (find(tree, id)["bounds"] for id in (spec["menu"], f"{spec['menu']}-{('act', spec['second'])[index]}"))
        return rect[0] + item[0] - menu[0] + item[2] / 2, rect[1] + item[1] - menu[1] + item[3] / 2
    x, y, w, h = rect
    return x + w / 2, y + 5 + (h - 10) * (index + 0.5) / 2


def readout(win, id):
    node = find(win.app.tree(), id) or {}
    return " ".join(str(node.get(k, "")) for k in ("label", "name", "value", "description"))


def leave(win, path, spec, way):
    if way == "item":
        win.post("click", *item_at(win, path, spec, 0))
    elif way == "return":
        # A menu of the system's opens with its first item under the pointer: Down from there is the
        # second. The pointer is moved off it first.
        win.post("move", *win.on_screen(*spec["outside"]))
        time.sleep(0.25)
        win.post("key", DOWN)
        time.sleep(0.25)
        win.post("key", RETURN)
    elif way == "escape":
        win.post("key", ESCAPE)
    elif way == "outside":
        win.post("click", *win.on_screen(*spec["outside"]))
    elif way == "other":
        win.post("click", *item_at(win, path, spec, 1))


def one(win, path, spec, way, screen, target):
    """One menu opened on the other row and left by `way`: what every drawn frame showed."""
    app = win.app
    win.post("click", *win.on_screen(*middle(win, spec["selected"], 0.6)))
    time.sleep(0.3)
    app.inspect.act("do-forget")
    app.inspect.idle(5)
    at = win.on_screen(*middle(win, spec["other"], 0.6))
    win.before = own_windows(win)
    app.inspect.call("lists", record=True)
    since = time.time() * 1000
    win.post("rclick", *at)
    if not win.until(lambda: is_open(win, path, spec), bool, 5):
        app.inspect.call("lists", record=False)
        raise Stopped("no menu opened", {"at": at})
    time.sleep(0.35)
    opened_at = len(screen.since(since))
    leave(win, path, spec, way)
    if win.until(lambda: is_open(win, path, spec), lambda o: not o, 4):
        win.run("key", ESCAPE)
        app.inspect.call("lists", record=False)
        raise Stopped(f"the menu did not go by {way}", {})
    time.sleep(0.6)
    app.inspect.idle(5)
    drawn = app.inspect.call("lists", record=False).get("drawn", [])
    seen = {
        "selected": [f["nodes"][spec["selected"]]["shown"] for f in drawn if spec["selected"] in f["nodes"]],
        "other": [f["nodes"][target]["shown"] for f in drawn if target in f["nodes"]],
        "screen": screen.since(since),
        "screen_open": opened_at,
        "done": readout(win, "out-done"),
        "focus": win.focus(),
    }
    return seen


def run(name, path, pointer, tool, rounds, tag, ways):
    spec = LISTS[name]
    part = f"row-menu-mac.{tag or 'repair'}.{name}.{path}"
    bundle = os.path.join(HERE, "app", "dist", f"{spec['app']}{'-' + tag if tag else ''}.mjs")
    env = dict(ENVS[path], KIT_WATCH_DRAWN=f"{spec['selected']},{spec['other']}")
    app = App(bundle=bundle, size=spec["size"], painter="shipped", env=env, cwd=KIT)
    screen = None
    try:
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        win = Placed(app, pointer)
        win.run("activate", app.p.pid)
        time.sleep(0.5)
        if name == "sidebar":
            app.inspect.act("do-variant")
            app.inspect.idle(5)
        frame = [float(v) for v in win.run("win", app.p.pid).stdout.split()]
        bar = frame[3] - app.tree()["bounds"][3]
        win.origin = (frame[0], frame[1] + bar)
        x, y = middle(win, spec["selected"], 0.8)
        screen = Screen(tool, app.p.pid, x, y + bar)
        if screen.error:
            print(f"REPORT {part}: no pictures of the screen: {screen.error}", flush=True)
        time.sleep(0.5)
        if not screen.seen:
            # A still window delivers no picture: a press elsewhere and back makes two.
            win.post("click", *win.on_screen(*middle(win, spec["other"], 0.6)))
            win.post("click", *win.on_screen(*middle(win, spec["selected"], 0.6)))
            time.sleep(0.5)

        # What the two looks are: with the keyboard, and with it in something else.
        look = {}
        for where, id in (("focused", spec["selected"]), ("away", spec["away"])):
            app.inspect.call("lists", record=True)
            win.post("click", *win.on_screen(*middle(win, id, 0.6)))
            time.sleep(0.6)
            app.inspect.idle(5)
            drawn = app.inspect.call("lists", record=False).get("drawn", [])
            fills = [f["nodes"][spec["selected"]]["shown"] for f in drawn if spec["selected"] in f["nodes"]]
            look[where] = (fills[-1] if fills else None, screen.seen[-1][1] if screen.seen else None)
            if where == "focused":
                win.post("click", *win.on_screen(*middle(win, spec["away"], 0.6)))
                time.sleep(0.4)
        print(f"REPORT {part}: looks (renderer, screen): {look}", flush=True)

        for way in ways or ("item", "return", "escape", "outside") + (("other",) if name == "table" else ()):
            totals = {"drawn": 0, "screen": 0, "after": 0}
            fills, colors, others, odd = set(), set(), set(), []
            done_wrong = 0
            for n in range(rounds):
                seen = one(win, path, spec, way, screen, spec["other"])
                totals["drawn"] += len(seen["selected"])
                totals["screen"] += len(seen["screen"])
                totals["after"] += len(seen["screen"]) - seen["screen_open"]
                fills |= set(seen["selected"])
                colors |= set(seen["screen"])
                others |= set(seen["other"])
                focus = seen["focus"]
                if way in ("item", "return") and "act:" not in seen["done"]:
                    done_wrong += 1
                bad = [i for i, f in enumerate(seen["selected"]) if f != seen["selected"][0]]
                bad_screen = [i for i, c in enumerate(seen["screen"]) if c != seen["screen"][0]] if seen["screen"] else []
                if bad or bad_screen:
                    odd.append({"round": n, "drawn": bad, "of": len(seen["selected"]), "screen": bad_screen, "of_screen": len(seen["screen"]), "ends_off": bool(bad) and seen["selected"][-1] != seen["selected"][0]})
                if way == "other":
                    # "Rename" opened a dialog.
                    win.post("key", ESCAPE)
                    time.sleep(0.4)
            told = {"rounds": rounds, "frames": totals, "fills": sorted(map(str, fills)), "screen": sorted(colors), "other_row": sorted(map(str, others)), "odd_rounds": len(odd), "odd": odd[:3], "focus_after": focus}
            if done_wrong:
                told["not_chosen"] = done_wrong
            if way == "other":
                # The keyboard is in the dialog: the look goes and does not come back under it.
                check(f"{part}.keyboard-elsewhere-loses-the-look", len(odd) == rounds and all(o["ends_off"] for o in odd), told)
            else:
                check(f"{part}.{way}.no-frame-unfocused", not odd and not done_wrong and totals["drawn"] >= rounds, told)
    except Stopped as e:
        not_judged(part, str(e), e.seen)
    except Exception as e:  # noqa: BLE001
        check(f"{part}.ran", False, f"{type(e).__name__}: {e}")
    finally:
        if screen:
            screen.stop()
        app.stop()
        for line in open(app.err_path, errors="replace"):
            if "T2863" in line:
                print(line.rstrip(), flush=True)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--rounds", type=int, default=10)
    args.add_argument("--paths", default="system,window,surface")
    args.add_argument("--lists", default="table,sidebar")
    args.add_argument("--tag", default="")
    args.add_argument("--ways", default="")
    a = args.parse_args()
    if sys.platform != "darwin":
        print("UNJUDGED row-menu-mac: SKIPPED, macOS only", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="rmm-") as work:
        tools = []
        for src in (POINTER_SRC, FRAMES_SRC):
            out = os.path.join(work, os.path.basename(src)[:-6])
            built = subprocess.run(["swiftc", "-O", "-o", out, src], capture_output=True, text=True)
            if built.returncode != 0:
                check("row-menu-mac.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
                return 1
            tools.append(out)
        for name in a.lists.split(","):
            for path in a.paths.split(","):
                started = time.time()
                run(name, path, *tools, a.rounds, a.tag, a.ways.split(",") if a.ways else None)
                print(f"MEASURE row-menu-mac.{name}.{path}: {time.time() - started:.0f} s", flush=True)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
