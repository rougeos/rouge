#!/usr/bin/env python3
"""Menus in a surface of their own: T535's spike (docs/proposals/overlay-surfaces.md).

Under our compositor, headless at scale 1 with its test input, the app of
test/app/overlaySurfaces.tsx in a 360x240 window, with a menu at the window's bottom right. Run
twice, on the same painter: once with the menu in the window as today, once with it in a popup of
its own (KIT_OVERLAY_SURFACES=1, with the backend's `overlay-surfaces` feature).
Both with KIT_OVERLAY_TRACE=1, which prints when each overlay's first frame is out.

What it reports, for each path:

- `os.<path>.leaves`: where the menu is, against the window (the popup only: it leaves the
  window at its bottom edge);
- `os.<path>.keys`: Down then Return picks the first row;
- `os.<path>.hover`: the pointer over the fourth row, then Return, picks it;
- `os.<path>.press`: a press on the second row picks it;
- `os.<path>.escape`: Escape closes it;
- `os.<path>.outside`: a press on a button of the window closes it, and the button is not pressed;
- `os.<path>.desktop`: a press on the desktop outside the window closes it;
- `os.<path>.focus-away`: a press on another app's window while it is open closes it. In the
  window, that window gets the press and the keyboard and ours is drawn inactive. In a popup:
  `os.surface.focus-away-consumed`, the press reaches no window and ours keeps the keyboard and
  its active look (D63, our compositor since T583); `os.surface.focus-away-second`, a second
  press gives the other window the keyboard, and ours is drawn inactive;
  `os.<path>.reactivated`: its window, inactive then, pressed again: it is drawn active;
- `os.<path>.longer`: rows added while it is open: it grows to show them;
- `os.<path>.submenu`: the context menu's submenu, at the window's right edge, leaves the window
  in a popup of the menu's popup, and stays inside it in the window;
- `os.<path>.submenu-press`: a press on a row of the submenu picks it and closes both;
- `os.<path>.typeahead`: C then Return picks Charlie; `os.<path>.focus-back`: after Escape the
  trigger has the keyboard;
- `os.<path>.submenu-keys`: Right with the pointer's submenu open hands it to the keyboard, a list
  in its place in one commit: it is shown where the first was, and Down and Enter pick its second;
- `os.<path>.triangle`: with the window's right edge near the screen's (the submenu flipped by
  the display server), the pointer straight from the item to the submenu's last row, across the
  rows below the item: the submenu stays open and takes the press; `os.<path>.triangle-out`: the
  pointer straight down to another row, away from it: the submenu closes;
- `os.<path>.wider`: the submenu's labels grow while it is open: it widens to show them (in the
  window, only to the room the window leaves beside its menu);
- `os.<path>.follows`: the window made larger with the menu open: the menu stays beside its
  trigger, which moved;
- `os.surface.exit`: a menu closed with Escape is shown leaving by the compositor (T769: a picture
  made, its `leaving`); one whose choice takes away what it is on goes at once (none made);
- `os.surface.sandboxed`: in an app that came through a sandbox, which our compositor offers no exit,
  a menu goes at once, and the next one opens and picks;
- `os.<path>.closing`: the window closed with the menu open: the app ends cleanly;
- `os.surface.tree`: with the menu open in its popup, each of its items is in the window's tree once,
  in the window's points, where the pointer finds it;
- `os.surface.slide`: in the menus' test app (test/app/menus.tsx), a menu bar in an ordinary window:
  with a menu open, the pointer on the next title opens that one's in its place, with no press, and
  the keyboard is in it (Down, Return);
- `os.<path>.reader`: the menu as an assistive client has it over the accessibility bus, in a session
  of its own with the client there first: `items`, its rows in their order; `menu`, each row held by
  the menu itself, with no group between (VoiceOver's press needs it); `focus`, on the row Down
  moves to; `press`, a row pressed from the bus is picked; `gone`, the closed menu's rows answer
  nothing; `hover` and `held`, the pointer over rows of a menu opened by a click, and in a
  press held from the trigger: the menu holds its rows, the row under the pointer is the one told as
  focused, and a press or the release on it chooses; `held-after`, the focus is told in the same place
  after a choice, a release outside and Escape; `held-bar`, held on to a bar's next title, the old
  menu's row is told as focused no more; `select`, a select's options
  held by the list box itself, where Down only moves and a row pressed from the bus is chosen; `submenu-focus`, on a submenu's row as Right opens it and Down
  moves in it, and on the first menu's row again once Left has closed it; `submenu`, the submenu's
  rows, one of them pressed from the bus.

Whether a popup's menu is open is read from the backend's trace (KIT_OVERLAY_TRACE: opened, then
not closed or dismissed since), never from the inspect tree: read from the tree while a popup's items
were not in it, every "it closed" step of the popup path passed whatever the menu did (T535,
2026-12-22).
- MEASURE lines: from the press to the menu's first frame (TRIES tries), and the app's resident
  memory before and with the menu open.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor. Each check prints PASS or FAIL with what it saw; the exit
status is the number of failures.

    python3 packages/components/test/overlay_surfaces.py   # after building test/app/overlaySurfaces.tsx"""
import importlib.util, json, os, re, shutil, signal, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
# The verdicts' lines, from a module that needs no pictures: the macOS check imports this file,
# and the macOS runner's python has no PIL (behaviour.py's pictures need it).
from verdicts import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from waits import at_rest  # noqa: E402
if sys.platform != "darwin":
    # Our compositor's helpers, which need pictures; the macOS check takes only the shared names.
    from compositor import COMPOSITOR, ask, rss_of, wait_for  # noqa: E402
    from atspi import Client  # noqa: E402
    from pixels import near, pixel, png_rows  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "overlay_surfaces.mjs")
MENUS_BUNDLE = os.path.join(HERE, "app", "dist", "menus.mjs")
OUT = os.path.join(KIT, "tests", "results", "overlay-surfaces")
SCREEN = (1200, 800)
WINDOW = "360x240"
# As a part of the behaviour checks (parts/470-overlay-surfaces.sh): the checks' painter, fewer
# tries, and what the build or main does not have yet is UNJUDGED, not FAIL.
PART = os.environ.get("OS_PART") == "1"
TRIES = int(os.environ.get("OS_TRIES", "5" if PART else "20"))
PAINTER = os.environ.get("OS_PAINTER", "cpu" if PART else "gpu")
ESC, ENTER, LEFT, RIGHT, DOWN, KEY_C = 1, 28, 105, 106, 108, 46
MENU = "edge-menu"
CONTEXT = "edge-context-menu"
FOCUSED = 12  # AT-SPI's state of that name


def lines(a, needle):
    return [l.strip() for l in open(a.err_path, errors="replace") if needle in l]


def fields(line):
    return {k: v for k, v in re.findall(r"(\w+)=(\S+)", line)}


def is_open(a, node=MENU):
    """In the window: the menu is in the tree. In a popup: its items are in no tree (P2), so the
    backend's trace says it: a popup opened and not closed or dismissed since."""
    if not getattr(a, "surfaces", False):
        return find(a.tree(), node) is not None
    state = {}
    for l in open(a.err_path, errors="replace"):
        m = re.search(r"kit: overlay-(step id=(\d+) opened|closed id=(\d+)|dismissed id=(\d+))", l)
        if m:
            if m.group(2):
                state[m.group(2)] = True
            else:
                state[m.group(3) or m.group(4)] = False
    return any(state.values())


def readout(a, id):
    n = find(a.tree(), id) or {}
    for k in ("label", "name", "text"):
        v = n.get(k)
        if isinstance(v, str) and "=" in v:
            return v.split("=", 1)[1]
    return json.dumps(n)[:120]


def session(work, surfaces, purpose="", bundle=BUNDLE, size=WINDOW, sandbox=None, scale="1", more=None):
    """Our compositor, and the app in it with the menu's path chosen. `sandbox`: the app comes through
    a socket of its own, as from a sandbox (headless-check.py, `Sandbox`)."""
    path = ("sandboxed" if sandbox else "surface" if surfaces else "window") + purpose
    rt = os.path.join(work, path)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SCREEN[0]}x{SCREEN[1]}", "--scale", scale, "--renderer", "pixman",
                             "--socket", path, "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, path + ".control")
    if not wait_for(lambda: os.path.exists(ctl), 15):
        raise RuntimeError("compositor did not start: " + open(log_path, errors="replace").read()[-1500:])
    box = sandbox and sandbox(rt, "app", os.path.join(rt, path), engine="org.example.Sandbox", app="org.example.App", instance="1")
    app_env = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": box.path if box else path, "KIT_OVERLAY_TRACE": "1", "KIT_OVERLAY_SURFACES": "1" if surfaces else "0", **(more or {})}
    a = App(bundle=bundle, size=size, n=0, painter=PAINTER, cwd=KIT, env=app_env)
    a.surfaces, a.box = surfaces, box
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    return comp, log, log_path, ctl, a


def runtime_of(ctl):
    """The runtime folder of the session whose control socket is `ctl`."""
    return os.path.dirname(ctl)


def end(comp, log, log_path, a, path):
    try:
        a.stop()
    except Exception:
        pass
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
    log.close()
    os.makedirs(OUT, exist_ok=True)
    shutil.copy(log_path, os.path.join(OUT, f"compositor-{path}.log"))
    shutil.copy(a.err_path, os.path.join(OUT, f"app-{path}.err"))


def window(ctl):
    return wait_for(lambda: next((w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")), None), 10)


def button(ctl, p, state, which=None):
    r = ask(ctl, {"cmd": "test_button", "x": p[0], "y": p[1], "state": state, **({"button": which} if which else {})})
    if not r.get("ok", True):
        raise RuntimeError(f"test_button: {r}")


def click(ctl, x, y):
    # Held as long as a person holds it: a press that opens a menu is then one the menu hears held.
    button(ctl, (x, y), "press")
    time.sleep(0.1)
    button(ctl, (x, y), "release")


def key(ctl, code):
    ask(ctl, {"cmd": "test_key", "code": code})


def settle(a):
    at_rest("overlay-surfaces.idle", lambda: a.inspect.idle(3))


def open_menu(a, ctl, w, again=True):
    """Presses the trigger; returns (ms from the press to the first frame, the trace's line). A
    press that only gave the window back its focus (after one on the desktop) is made again."""
    b = find(a.tree(), "edge")["bounds"]
    n = len(lines(a, "overlay-first-frame"))
    t0 = time.time() * 1000
    click(ctl, w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)
    got = wait_for(lambda: len(lines(a, "overlay-first-frame")) > n, 5, 0.005)
    if not got:
        if again and not is_open(a):
            return open_menu(a, ctl, w, False)
        return None, None
    line = lines(a, "overlay-first-frame")[n]
    f = fields(line)
    settle(a)
    if "wall" not in f or "ms" not in f:
        # A line another thread's output cut: the try is not counted.
        print(f"NOTE os: a trace line without its times: {line[:160]}", flush=True)
        return None, None
    f["t0"] = t0
    return float(f["wall"]) - t0, f


def steps(a, f):
    """Each traced step of the overlay's opening, in ms from the check's press: `press` (to the
    view that asked for it), then the backend's steps (view-relative) shifted by it."""
    out = {}
    for l in lines(a, f"overlay-step id={f['id']} "):
        g = fields(l)
        what = l.split(f"id={f['id']} ", 1)[1].split(" ", 1)[0]
        if what == "view" and "wall" in g:
            out["press"] = float(g["wall"]) - f["t0"]
        elif "ms" in g and what not in out:
            out[what] = float(g["ms"])
    out["first-frame"] = float(f["ms"])
    return out


def close_menu(a, ctl):
    if is_open(a):
        key(ctl, ESC)
        wait_for(lambda: not is_open(a), 3)
    settle(a)


def placed(a, id=None):
    """A popup's last place (the last popup's, without `id`), its x and y against the window."""
    ls = [l for l in lines(a, "overlay-placed") if id is None or f"id={id} " in l]
    if not ls:
        return None
    p = {k: float(v) for k, v in fields(ls[-1]).items() if k != "id"}
    # A popup of a popup is placed against its parent: rx and ry are against the window.
    p["x"], p["y"] = p.get("rx", p["x"]), p.get("ry", p["y"])
    return p


def opened_ids(a):
    return [fields(l)["id"] for l in lines(a, "overlay-step") if " opened " in l and "id" in fields(l)]


def walk(n):
    """Node `n` of an inspect tree and all it holds."""
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def rect_of(a, w, surfaces, id, node):
    """An open menu's content on the screen: its popup's place (only a popup this step opened:
    `id`), or the node's bounds in the window."""
    if surfaces:
        p = placed(a, id) if id else None
        return [w["x"] + p["x"], w["y"] + p["y"], p["w"], p["h"]] if p else None
    n = find(a.tree(), node)
    return [w["x"] + n["bounds"][0], w["y"] + n["bounds"][1], n["bounds"][2], n["bounds"][3]] if n else None


def learn(a, menu, rows, offsets, prefix):
    """Each row's centre against its menu's top left, from the window path's tree."""
    t = a.tree()
    m = (find(t, menu) or {}).get("bounds")
    for v in rows:
        b = (find(t, f"{menu}-{v}") or {}).get("bounds")
        if m and b:
            offsets[f"{prefix}-{v}"] = (b[0] + b[2] / 2 - m[0], b[1] + b[3] / 2 - m[1])


def context_open(a, ctl, w, surfaces, offsets, at):
    """One right-click at `at`: the context menu, its rect on screen and its popup's id, and the
    ids opened before it (`seen`: the trace's last lines when it opened nothing)."""
    seen = {}
    before = set(opened_ids(a))
    opened = (lambda: len(set(opened_ids(a)) - before) > 0) if surfaces else (lambda: find(a.tree(), CONTEXT) is not None)
    for state in ("press", "release"):
        r = ask(ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state, "button": 273})
        if not r.get("ok", True):
            raise RuntimeError(f"test_button: {r}")
    if not wait_for(opened, 3):
        seen["log"] = lines(a, "kit:")[-4:]
    settle(a)
    new = [i for i in opened_ids(a) if i not in before]
    menu = rect_of(a, w, surfaces, new[0] if new else None, CONTEXT)
    if not surfaces and menu:
        learn(a, CONTEXT, ("transform", "cut", "copy"), offsets, "ctx")
    seen["menu"] = menu
    return menu, before, seen


def submenu_open(a, ctl, w, surfaces, offsets, menu, before):
    """The pointer on the context menu's Transformations item: its submenu, its rect on screen
    and its popup's id, and the item's centre."""
    if not menu or "ctx-transform" not in offsets:
        return None, None, None
    row = (menu[0] + offsets["ctx-transform"][0], menu[1] + offsets["ctx-transform"][1])
    ask(ctl, {"cmd": "test_motion", "x": row[0], "y": row[1]})
    node = f"{CONTEXT}-transform-menu"
    wait_for(lambda: (len(set(opened_ids(a)) - before) > 1) if surfaces else find(a.tree(), node) is not None, 3)
    time.sleep(0.15)
    settle(a)
    new = [i for i in opened_ids(a) if i not in before]
    sid = new[1] if len(new) > 1 else None
    sub = rect_of(a, w, surfaces, sid, node)
    if not surfaces and sub:
        learn(a, node, ("upper", "title"), offsets, "sub")
    return sub, sid, row


def sub_open(a, sid, surfaces):
    """Whether the submenu is open: its popup not closed since (in a popup), its node (in the window)."""
    if not surfaces:
        return find(a.tree(), f"{CONTEXT}-transform-menu") is not None
    return bool(sid) and not any(f"id={sid} " in l + " " or l.endswith(f"id={sid}") for l in lines(a, "kit: overlay-closed") + lines(a, "kit: overlay-dismissed"))


def glide(ctl, p0, p1, steps=16, gap=0.025):
    """The pointer from p0 to p1 in a straight line, a step every `gap` seconds."""
    for i in range(1, steps + 1):
        t = i / steps
        ask(ctl, {"cmd": "test_motion", "x": p0[0] + (p1[0] - p0[0]) * t, "y": p0[1] + (p1[1] - p0[1]) * t})
        time.sleep(gap)


def close_all(a, ctl):
    for _ in range(3):
        if not is_open(a, CONTEXT) and not is_open(a):
            break
        key(ctl, ESC)
        wait_for(lambda: not is_open(a, CONTEXT) and not is_open(a), 1.5)
    settle(a)


def resize(a, ctl, size):
    a.inspect.call("resize", width=size[0], height=size[1])
    wait_for(lambda: (lambda w: bool(w) and [round(w["width"]), round(w["height"])] == list(size))(window(ctl)), 5)
    settle(a)
    return window(ctl)


def menu_rect(a, w, surfaces):
    """The menu's content on the screen: the popup's place (its shadow's margin left out), or the
    in-window menu's bounds."""
    if surfaces:
        p = placed(a)
        if not p:
            return None
        return [w["x"] + p["x"], w["y"] + p["y"], p["w"], p["h"]]
    n = find(a.tree(), MENU)
    if not n:
        return None
    b = n["bounds"]
    return [w["x"] + b[0], w["y"] + b[1], b[2], b[3]]


def row_offsets(a):
    """Each row's centre, against the menu's top left, from the in-window menu's layout."""
    t = a.tree()
    m = find(t, MENU)["bounds"]
    out = {}
    for v in ("alpha", "bravo", "charlie", "delta", "echo"):
        for prefix in ("edge-menu-", "edge-"):
            n = find(t, prefix + v)
            if n:
                b = n["bounds"]
                out[v] = (b[0] + b[2] / 2 - m[0], b[1] + b[3] / 2 - m[1])
                break
    return out


def run(work, surfaces, offsets):
    path = "surface" if surfaces else "window"
    comp, log, log_path, ctl, a = session(work, surfaces)
    result = {"path": path}
    try:
        w = window(ctl)
        result["window"] = w
        bound = lines(a, "surfaces of their own")
        if PART and not bound:
            # Built without the backend's overlay-surfaces feature: no popup path, and no trace of
            # the first frame on either path (popups.rs), which every timing here waits for. The
            # checks' build has it (tests/ci/suite.sh).
            print(f"UNJUDGED os.{path}: SKIPPED, the backend is built without its overlay-surfaces feature", flush=True)
            return result
        if surfaces:
            check(f"os.{path}.bound", bool(lines(a, "overlays in surfaces of their own: on")), bound[:1])
        # The press to the first frame, TRIES times; Escape closes it each time.
        times, builds, parts, escapes = [], [], [], 0
        for _ in range(TRIES + 3):
            if len(times) == TRIES:
                break
            ms, f = open_menu(a, ctl, w)
            if ms is None:
                close_menu(a, ctl)
                continue
            times.append(ms)
            builds.append(float(f["ms"]))
            parts.append(steps(a, f))
            if len(times) <= 6:
                # To line up with the app's trace (its focus changes, its view): the click's wall.
                print(f"NOTE os.{path}.try id={f.get('id')} click-wall={f['t0']:.1f} press={parts[-1].get('press', -1):.1f}", flush=True)
            key(ctl, ESC)
            if wait_for(lambda: not is_open(a), 3):
                escapes += 1
            settle(a)
        result["press_to_frame_ms"] = times
        result["build_to_frame_ms"] = builds
        if times:
            print(f"MEASURE os.{path}.press-to-first-frame: median {statistics.median(times):.1f} ms, min {min(times):.1f}, max {max(times):.1f}, n {len(times)}", flush=True)
            print(f"MEASURE os.{path}.view-to-first-frame: median {statistics.median(builds):.1f} ms, min {min(builds):.1f}, max {max(builds):.1f}", flush=True)
            # Where the time goes: the press to the view, then each step after the view.
            names = [k for k in ("press", "window-frame", "sized", "anchored", "opened", "first-frame") if any(k in p for p in parts)]
            medians = {k: statistics.median([p[k] for p in parts if k in p]) for k in names}
            print(f"MEASURE os.{path}.steps (medians, ms; press from the check's click, the others from the view): " + ", ".join(f"{k} {v:.1f}" for k, v in medians.items()), flush=True)
        if not PART:
            # The same press with the window given the keyboard back first, by a press where it
            # has no control: what the press costs once the display server returns the keyboard
            # as a popup's grab ends (T583), and not at the next press.
            free = (w["x"] + w["width"] / 2, w["y"] + w["height"] - 12)
            again = []
            for _ in range(8):
                click(ctl, *free)
                time.sleep(0.15)
                settle(a)
                ms, f = open_menu(a, ctl, w)
                if ms is not None:
                    again.append((ms, steps(a, f).get("press", -1)))
                key(ctl, ESC)
                wait_for(lambda: not is_open(a), 3)
                settle(a)
            if again:
                print(f"MEASURE os.{path}.refocused-first: press-to-first-frame median {statistics.median(m for m, _ in again):.1f} ms, "
                      f"press to view {statistics.median(p for _, p in again):.1f} ms, n {len(again)}", flush=True)
        check(f"os.{path}.opens", len(times) == TRIES, {"opened": len(times), "tries": TRIES, "log": lines(a, "kit: overlay")[-3:]})
        check(f"os.{path}.escape", escapes == len(times) and escapes > 0, {"closed": escapes, "of": len(times)})

        # Where it is, and the memory with it open, against the same app warm with it closed.
        time.sleep(0.3)
        rss_before = rss_of(a.p.pid)
        open_menu(a, ctl, w)
        time.sleep(0.3)
        rss_open = rss_of(a.p.pid)
        r = menu_rect(a, w, surfaces)
        result["menu"] = r
        result["placed"] = placed(a)
        result["rss_kb"] = {"before": rss_before, "open": rss_open}
        print(f"MEASURE os.{path}.rss: {rss_before} kB before, {rss_open} kB with the menu open ({(rss_open or 0) - (rss_before or 0):+d} kB)", flush=True)
        bottom = w["y"] + w["height"]
        right = w["x"] + w["width"]
        if surfaces:
            check(f"os.{path}.leaves", bool(r) and r[1] + r[3] > bottom + 1, {"menu": r, "window": [w["x"], w["y"], w["width"], w["height"]]})
            # Each row of the menu once in the window's tree, where the pointer finds it.
            rows = ("alpha", "bravo", "charlie")
            told = {v: [n["bounds"] for n in walk(a.tree()) if n.get("id") in (f"{MENU}-{v}", f"edge-{v}")] for v in rows}
            at = lambda v: (r[0] - w["x"] + offsets[v][0], r[1] - w["y"] + offsets[v][1])
            there = lambda v: len(told[v]) == 1 and all(abs(told[v][0][i] + told[v][0][i + 2] / 2 - at(v)[i]) <= 1 for i in (0, 1))
            check(f"os.{path}.tree", bool(r) and all(v in offsets and there(v) for v in rows),
                  {"in the window's tree": told, "expected centers": {v: at(v) for v in rows if r and v in offsets}})
        else:
            if not offsets:
                offsets.update(row_offsets(a))
            result["rows"] = dict(offsets)
            check(f"os.{path}.inside", bool(r) and r[1] + r[3] <= bottom + 1 and r[0] + r[2] <= right + 1, {"menu": r})
        result["right"], result["bottom"] = right, bottom

        # Keys: Down, Return picks the first row.
        key(ctl, DOWN)
        settle(a)
        key(ctl, ENTER)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        check(f"os.{path}.keys", readout(a, "out-picked") == "alpha" and not is_open(a), {"picked": readout(a, "out-picked"), "open": is_open(a)})

        # Type-ahead: C, then Return, picks Charlie.
        open_menu(a, ctl, w)
        key(ctl, KEY_C)
        settle(a)
        key(ctl, ENTER)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        check(f"os.{path}.typeahead", readout(a, "out-picked") == "charlie" and not is_open(a), {"picked": readout(a, "out-picked"), "open": is_open(a)})

        # Escape gives the keyboard back to the trigger.
        open_menu(a, ctl, w)
        key(ctl, ESC)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        states = (find(a.tree(), "edge") or {}).get("states") or []
        check(f"os.{path}.focus-back", "focused" in states and not is_open(a), {"states": states, "open": is_open(a)})

        # The pointer over the fourth row, then Return: the row the pointer highlighted.
        open_menu(a, ctl, w)
        r = menu_rect(a, w, surfaces)
        if r and "delta" in offsets:
            dx, dy = offsets["delta"]
            ask(ctl, {"cmd": "test_motion", "x": r[0] + dx, "y": r[1] + dy})
            time.sleep(0.15)  # a popup's runtime takes the motion on its own frame
            settle(a)
            key(ctl, ENTER)
            wait_for(lambda: not is_open(a), 3)
            settle(a)
        check(f"os.{path}.hover", readout(a, "out-picked") == "delta", {"picked": readout(a, "out-picked"), "menu": r, "row": offsets.get("delta")})
        close_menu(a, ctl)

        # A press on the second row.
        open_menu(a, ctl, w)
        r = menu_rect(a, w, surfaces)
        if r and "bravo" in offsets:
            dx, dy = offsets["bravo"]
            click(ctl, r[0] + dx, r[1] + dy)
            wait_for(lambda: not is_open(a), 3)
            settle(a)
        check(f"os.{path}.press", readout(a, "out-picked") == "bravo", {"picked": readout(a, "out-picked")})
        close_menu(a, ctl)

        # A press on a button of the window: it closes the menu and does not press the button.
        before = readout(a, "out-presses")
        # Read before the menu opens: an open modal menu leaves the rest of the window out of
        # the tree it reports.
        b = find(a.tree(), "behind")["bounds"]
        open_menu(a, ctl, w)
        click(ctl, w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        check(f"os.{path}.outside", not is_open(a) and readout(a, "out-presses") == before,
              {"open": is_open(a), "presses": [before, readout(a, "out-presses")]})
        close_menu(a, ctl)

        # A press on the desktop, outside the window.
        open_menu(a, ctl, w)
        click(ctl, 10, 10)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        if PART and not surfaces and is_open(a):
            # Today's in-window menu stays open on a press on the desktop under our compositor.
            print(f"UNJUDGED os.{path}.desktop: still open, a fault on main (T560)", flush=True)
        else:
            check(f"os.{path}.desktop", not is_open(a), {"open": is_open(a), "window": [w["x"], w["y"]]})
        # The window's focus came back to it, if the press took it away.
        close_menu(a, ctl)

        # Another app's window pressed while the menu is open.
        # - In the window (T560): the press reaches that window, which takes the keyboard; the
        #   menu closes and ours is drawn inactive.
        # - In a popup with a grab (D63, as a classic menu): the press closes the menu and reaches
        #   no window; the keyboard goes back to ours, which stays active. A second press on the
        #   other window then gives it the press and the keyboard, and ours is drawn inactive.
        # Then ours pressed where it has no control: it is drawn active again.
        # Wide and low: the display server centres it over ours, and it shows past ours on both sides.
        other = App(bundle=BUNDLE, size="900x100", n=1, painter=PAINTER, cwd=KIT,
                    env={"XDG_RUNTIME_DIR": runtime_of(ctl), "WAYLAND_DISPLAY": os.path.basename(ctl)[:-len(".control")]})
        try:
            other.wait_first_frame(30)
            ow = wait_for(lambda: next((x for x in ask(ctl, {"cmd": "windows"}).get("windows", []) if x.get("mapped") and x["id"] != w["id"]), None), 10)
            # Ours the active window again, by a press where it has no control and the other does
            # not lie (`test_focus` moves the keyboard alone, and the look follows the window's
            # activated state: T593).
            click(ctl, w["x"] + w["width"] / 2, w["y"] + w["height"] - 12)
            wait_for(lambda: a.inspect.call("window").get("inactive") is False, 3)
            settle(a)
            # The other app's Behind button, where ours does not lie: its presses are counted.
            spot = None
            ob = (find(other.tree(), "behind") or {}).get("bounds")
            if ow and ob:
                px, py = ow["x"] + ob[0] + ob[2] / 2, ow["y"] + ob[1] + ob[3] / 2
                if not (w["x"] <= px <= w["x"] + w["width"] and w["y"] <= py <= w["y"] + w["height"]):
                    spot = (px, py)
            focused = lambda wid: any(x["id"] == wid and x.get("focused") for x in ask(ctl, {"cmd": "windows"}).get("windows", []))
            looks = lambda: a.inspect.call("window").get("inactive")
            if not spot:
                print(f"UNJUDGED os.{path}.focus-away: the other window's button lies under this one ({ow}, {ob})", flush=True)
            else:
                p0 = readout(other, "out-presses")
                open_menu(a, ctl, w)
                opened = is_open(a)
                click(ctl, *spot)
                wait_for(lambda: not is_open(a), 3)
                settle(a)
                if surfaces:
                    time.sleep(0.3)
                    first = {"opened": opened, "open": is_open(a), "other's presses": [p0, readout(other, "out-presses")],
                             "other has the keyboard": focused(ow["id"]), "ours has it": focused(w["id"]), "ours inactive": looks()}
                    check(f"os.{path}.focus-away", opened and not first["open"], first)
                    # The press consumed, the keyboard back on ours (the compositor's, T583).
                    check(f"os.{path}.focus-away-consumed", first["other's presses"][1] == p0
                          and not first["other has the keyboard"] and first["ours has it"] and first["ours inactive"] is False, first)
                    click(ctl, *spot)
                    moved = wait_for(lambda: focused(ow["id"]) and looks() is True, 3)
                    settle(a)
                    check(f"os.{path}.focus-away-second", bool(moved),
                          {"other has the keyboard": focused(ow["id"]), "ours has it": focused(w["id"]), "ours inactive": looks()})
                else:
                    gone = wait_for(lambda: focused(ow["id"]) and looks() is True, 3)
                    check(f"os.{path}.focus-away", opened and not is_open(a) and bool(gone),
                          {"opened": opened, "open": is_open(a), "other has the keyboard": focused(ow["id"]), "ours inactive": looks()})
                # Ours pressed where the other does not lie: between the select and the menu's
                # button, at the bottom, where there is no control.
                was = looks() is True
                mine = (w["x"] + w["width"] / 2, w["y"] + w["height"] - 12)
                if ow["x"] <= mine[0] <= ow["x"] + ow["width"] and ow["y"] <= mine[1] <= ow["y"] + ow["height"]:
                    print(f"UNJUDGED os.{path}.reactivated: the other window lies over {mine} ({ow})", flush=True)
                else:
                    click(ctl, *mine)
                    now = wait_for(lambda: looks() is False, 3)
                    settle(a)
                    check(f"os.{path}.reactivated", was and bool(now),
                          {"inactive before": was, "active after": bool(now), "at": mine,
                           "log": [l[4:90] for l in lines(a, "kit: overlay-window")[-6:]]})
        finally:
            other.stop()
        ask(ctl, {"cmd": "test_focus", "id": w["id"]})
        close_menu(a, ctl)

        # Rows added while it is open, with no press meanwhile: it grows to show them. The press
        # on Longer is the inspect interface's, made before the menu opens; the rows change 1.5 s
        # later (LONGER_AFTER_MS in the app).
        # The press on the desktop took the window's focus: the next press on the trigger only
        # gives it back (open_menu presses again, 5 s later). Take that press first, so that the
        # menu opens before the rows change.
        open_menu(a, ctl, w)
        close_menu(a, ctl)
        a.action("longer")
        _, f = open_menu(a, ctl, w)
        # Its height as it opened: in a popup, the popup's first placement (the check's settle
        # after opening can outlast the app's delay, on a fast painter).
        first = [l for l in lines(a, "overlay-placed") if f and f"id={f['id']} " in l + " "][:1] if surfaces else []
        h0 = float(fields(first[0])["h"]) if first else (menu_rect(a, w, surfaces) or [0, 0, 0, 0])[3]
        seen = []
        until = time.monotonic() + 4
        while time.monotonic() < until and (menu_rect(a, w, surfaces) or [0, 0, 0, 0])[3] <= h0 + 40:
            seen.append(is_open(a))
            time.sleep(0.2)
        time.sleep(0.3)
        settle(a)
        r1 = menu_rect(a, w, surfaces)
        h1 = (r1 or [0, 0, 0, 0])[3]
        check(f"os.{path}.longer", h1 > h0 + 40 and is_open(a), {"height": [h0, h1], "menu": r1, "open": is_open(a), "open-while-waiting": "".join("o" if x else "-" for x in seen), "wall": time.time() * 1e3})
        result["longer"] = [h0, h1]
        close_menu(a, ctl)

        # A submenu: the context menu's, at the window's right edge. In a popup of the menu's
        # popup, it leaves the window; in the window, it flips to stay inside. Along the item's
        # line, then down to Make Upper Case, pressed.
        right, bottom = w["x"] + w["width"], w["y"] + w["height"]
        menu, before, seen = context_open(a, ctl, w, surfaces, offsets, (right - 30, bottom - 60))
        sub, sid, row = submenu_open(a, ctl, w, surfaces, offsets, menu, before)
        seen["submenu"] = sub
        if sub and "sub-upper" in offsets:
            ux, uy = sub[0] + offsets["sub-upper"][0], sub[1] + offsets["sub-upper"][1]
            ask(ctl, {"cmd": "test_motion", "x": ux, "y": row[1]})
            time.sleep(0.15)
            ask(ctl, {"cmd": "test_motion", "x": ux, "y": uy})
            time.sleep(0.15)
            settle(a)
            click(ctl, ux, uy)
            wait_for(lambda: not is_open(a, CONTEXT), 3)
            settle(a)
        result["submenu"] = seen
        inside = bool(sub) and sub[0] >= w["x"] - 1 and sub[0] + sub[2] <= right + 1
        check(f"os.{path}.submenu", bool(sub) and (inside != surfaces), dict(seen, window=[w["x"], w["y"], w["width"], w["height"]]))
        check(f"os.{path}.submenu-press", readout(a, "out-picked") == "upper" and not is_open(a, CONTEXT), {"picked": readout(a, "out-picked"), "open": is_open(a, CONTEXT)})
        close_all(a, ctl)

        # The keyboard takes over the submenu the pointer opened: menuList.tsx draws another list
        # in its place, in one commit, against the same item and side. Judged by the popup itself:
        # the list takes the keys whether or not its popup ever opened.
        menu, before, seen = context_open(a, ctl, w, surfaces, offsets, (right - 30, bottom - 60))
        sub, sid, row = submenu_open(a, ctl, w, surfaces, offsets, menu, before)
        key(ctl, RIGHT)
        after = lambda: [i for i in opened_ids(a) if i not in before]
        if surfaces:
            wait_for(lambda: len(set(after())) > 2, 3)
        time.sleep(0.15)
        settle(a)
        new = list(dict.fromkeys(after()))
        second = new[2] if len(new) > 2 else None
        again = rect_of(a, w, surfaces, second, f"{CONTEXT}-transform-menu") if second or not surfaces else None
        key(ctl, DOWN)
        settle(a)
        key(ctl, ENTER)
        wait_for(lambda: not is_open(a, CONTEXT), 3)
        settle(a)
        check(f"os.{path}.submenu-keys", bool(sub and again) and all(abs(p - q) <= 1 for p, q in zip(sub, again)) and readout(a, "out-picked") == "lower",
              dict(seen, submenu=sub, after_right=again, popups=new, picked=readout(a, "out-picked"), steps=[l[4:120] for l in lines(a, "no-anchor")[-3:]]))
        close_all(a, ctl)

        # The safe triangle, with the window's right edge 20 points from the screen's: the
        # display server slides the menu and flips its submenu to the start side, and the
        # triangle works from where they were placed. From the item, straight to the submenu's
        # last row, across the rows below the item: the submenu stays and takes the press.
        size0 = (w["width"], w["height"])
        w = resize(a, ctl, (SCREEN[0] - w["x"] - 20, w["height"])) or w
        right, bottom = w["x"] + w["width"], w["y"] + w["height"]
        menu, before, seen = context_open(a, ctl, w, surfaces, offsets, (right - 30, bottom - 60))
        sub, sid, row = submenu_open(a, ctl, w, surfaces, offsets, menu, before)
        seen.update(submenu=sub, window=[w["x"], w["y"], w["width"], w["height"]])
        if sub and "sub-title" in offsets:
            target = (sub[0] + offsets["sub-title"][0], sub[1] + offsets["sub-title"][1])
            glide(ctl, row, target)
            time.sleep(0.15)
            settle(a)
            seen["open-after"] = sub_open(a, sid, surfaces)
            click(ctl, *target)
            wait_for(lambda: not is_open(a, CONTEXT), 3)
            settle(a)
        check(f"os.{path}.triangle", bool(sub) and seen.get("open-after") is True and readout(a, "out-picked") == "title",
              dict(seen, picked=readout(a, "out-picked")))
        close_all(a, ctl)

        # Its opposite: from the item straight down to Copy, away from the submenu: it closes.
        menu, before, seen = context_open(a, ctl, w, surfaces, offsets, (right - 30, bottom - 60))
        sub, sid, row = submenu_open(a, ctl, w, surfaces, offsets, menu, before)
        seen["submenu"] = sub
        if sub and menu and "ctx-copy" in offsets:
            glide(ctl, row, (menu[0] + offsets["ctx-copy"][0], menu[1] + offsets["ctx-copy"][1]), steps=6)
            seen["closed"] = wait_for(lambda: not sub_open(a, sid, surfaces), 1.5)
            seen["menu-open"] = is_open(a, CONTEXT) if not surfaces else any(i not in before for i in opened_ids(a))
        check(f"os.{path}.triangle-out", bool(sub) and seen.get("closed") is True, seen)
        close_all(a, ctl)
        w = resize(a, ctl, size0) or w

        # A submenu whose labels grow while it is open (Wider, pressed through the inspect
        # interface, takes effect 1.5 s later): it widens to show them.
        right, bottom = w["x"] + w["width"], w["y"] + w["height"]
        a.action("wider")
        menu, before, seen = context_open(a, ctl, w, surfaces, offsets, (right - 30, bottom - 60))
        sub, sid, row = submenu_open(a, ctl, w, surfaces, offsets, menu, before)
        w0 = sub[2] if sub else 0
        if surfaces and sid:
            first = [l for l in lines(a, "overlay-placed") if f"id={sid} " in l][:1]
            w0 = float(fields(first[0])["w"]) if first else w0
        wait_for(lambda: (rect_of(a, w, surfaces, sid, f"{CONTEXT}-transform-menu") or [0, 0, 0, 0])[2] > w0 + 20, 6, 0.2)
        settle(a)
        w1 = (rect_of(a, w, surfaces, sid, f"{CONTEXT}-transform-menu") or [0, 0, 0, 0])[2]
        # In the window, the submenu has only the window's room beside its menu: it grows to it.
        grew = w1 > w0 + 20 if surfaces else w1 > w0 + 2
        check(f"os.{path}.wider", bool(sub) and grew and sub_open(a, sid, surfaces), dict(seen, submenu=sub, width=[w0, w1]))
        close_all(a, ctl)

        # The anchor followed: the window made larger with the menu open, the trigger moves with
        # its bottom right corner, and the menu stays against it.
        open_menu(a, ctl, w)
        w = resize(a, ctl, (w["width"] + 60, w["height"] + 60)) or w
        time.sleep(0.3)
        settle(a)
        t = find(a.tree(), "edge")["bounds"]
        trig = [w["x"] + t[0], w["y"] + t[1], t[2], t[3]]
        r = menu_rect(a, w, surfaces)
        beside = bool(r) and r[0] <= trig[0] + trig[2] and r[0] + r[2] >= trig[0] and (
            abs(r[1] - (trig[1] + trig[3])) <= 4 or abs(r[1] + r[3] - trig[1]) <= 4)
        check(f"os.{path}.follows", beside and is_open(a), {"menu": r, "trigger": trig, "open": is_open(a)})
        close_menu(a, ctl)
        w = resize(a, ctl, size0) or w

        # How it goes (T769). Closed alone, the compositor shows it leaving; gone with what it is
        # on, it goes at once, as in the window (overlay.rs).
        if surfaces:
            made = lambda: ((ask(ctl, {"cmd": "leaving"}).get("leaving") or {}).get("stats") or {}).get("made")  # noqa: E731
            shows, at = [], (w["x"] + w["width"] / 2, w["y"] + w["height"] / 2)
            for how in ("escape", "cut"):
                menu, _, seen = context_open(a, ctl, w, surfaces, offsets, at)
                m0 = made()
                if how == "escape":
                    key(ctl, ESC)
                elif menu and "ctx-cut" in offsets:
                    click(ctl, menu[0] + offsets["ctx-cut"][0], menu[1] + offsets["ctx-cut"][1])
                closed = wait_for(lambda: not is_open(a, CONTEXT), 3)
                settle(a)
                time.sleep(0.4)
                shows.append((how, bool(menu) and bool(closed), None if m0 is None else made() - m0))
            if shows[0][2] is None:
                print(f"UNJUDGED os.{path}.exit: the compositor has no exit for a popup", flush=True)
            else:
                check(f"os.{path}.exit", shows == [("escape", True, 1), ("cut", True, 0)] and readout(a, "out-picked") == "cut",
                      {"closed, pictures made": shows, "picked": readout(a, "out-picked"), "compositor": ask(ctl, {"cmd": "leaving"}).get("leaving")})
        open_menu(a, ctl, w)

        # The window closed with the menu open: the app ends, cleanly.
        t = time.monotonic()
        ask(ctl, {"cmd": "close", "id": w["id"]})
        try:
            code = a.p.wait(5)
        except subprocess.TimeoutExpired:
            code = None
        bad = [l for l in open(a.err_path, errors="replace") if "panicked" in l or "protocol error" in l.lower()]
        check(f"os.{path}.closing", code == 0 and not bad, {"status": code, "ms": round((time.monotonic() - t) * 1000), "log": bad[:2]})
    finally:
        end(comp, log, log_path, a, path)
    return result


def sandboxed(work):
    """A menu in a popup, in an app that our compositor offers no exit for one: it goes at once, and
    the app goes on."""
    source = os.path.join(KIT, "..", "desktop", "compositor", "test", "headless-check.py")
    spec = importlib.util.spec_from_file_location("headless_check", source)
    helpers = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helpers)
    comp, log, log_path, ctl, a = session(work, True, sandbox=helpers.Sandbox)
    try:
        w = window(ctl)
        ms, _ = open_menu(a, ctl, w)
        key(ctl, ESC)
        closed = bool(wait_for(lambda: not is_open(a), 3))
        told = ask(ctl, {"cmd": "leaving"}).get("leaving")
        settle(a)
        open_menu(a, ctl, w)
        key(ctl, DOWN)
        settle(a)
        key(ctl, ENTER)
        picked = bool(wait_for(lambda: readout(a, "out-picked") == "alpha", 3))
        if not told:
            print("UNJUDGED os.surface.sandboxed: the compositor has no exit for a popup", flush=True)
            return
        check("os.surface.sandboxed", bool(w.get("sandbox")) and ms is not None and closed and picked and told["leaving"] == [] and told["stats"]["made"] == 0,
              {"sandbox": w.get("sandbox"), "opened": ms is not None, "closed": closed, "then picked": picked, "compositor": told, "log": lines(a, "kit:")[-3:]})
    finally:
        end(comp, log, log_path, a, "sandboxed")
        a.box.close()


def slide(work):
    """An ordinary window's menu bar, its menus in popups: the pointer goes from title to title."""
    comp, log, log_path, ctl, a = session(work, True, "-slide", MENUS_BUNDLE, "720x620")
    try:
        if not lines(a, "surfaces of their own"):
            print("UNJUDGED os.surface.slide: SKIPPED, the backend is built without its overlay-surfaces feature", flush=True)
            return
        w = window(ctl)
        # Read before a menu is open: an open one leaves the rest of the window out of the tree.
        b = {n: find(a.tree(), n)["bounds"] for n in ("bar-file", "bar-edit")}
        at = {n: (w["x"] + r[0] + r[2] / 2, w["y"] + r[1] + r[3] / 2) for n, r in b.items()}
        click(ctl, *at["bar-file"])
        first = wait_for(lambda: opened_ids(a), 5) or []
        from_ = placed(a, first[-1]) if first else None
        glide(ctl, at["bar-file"], at["bar-edit"])
        ids = wait_for(lambda: (lambda i: i if len(i) > len(first) else None)(opened_ids(a)), 3) or []
        settle(a)
        to = placed(a, ids[-1]) if ids else None
        key(ctl, DOWN)
        settle(a)
        key(ctl, ENTER)
        shut = bool(wait_for(lambda: not is_open(a), 3))
        settle(a)
        check("os.surface.slide", bool(from_ and to) and to["x"] > from_["x"] + 10 and readout(a, "out-bar") == "undo" and shut,
              {"from": from_, "to": to, "picked": readout(a, "out-bar"), "closed": shut})
    finally:
        end(comp, log, log_path, a, "surface-slide")


RIGHT_BUTTON = 273


def held(work):
    """T1550: a press on a menu's trigger, held, moved into the menu in its own surface and let go."""
    comp, log, log_path, ctl, a = session(work, True, "-held")
    try:
        if not lines(a, "surfaces of their own"):
            print("UNJUDGED os.surface.held: SKIPPED, the backend is built without its overlay-surfaces feature", flush=True)
            return
        w = window(ctl)
        desktop = (w["x"] + w["width"] + 150, w["y"] + 40)
        own = (w["x"] + w["width"] / 2, w["y"] + w["height"] / 2)  # the window, under no menu

        def centre(key_):
            b = find(a.tree(), key_)["bounds"]
            return w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2

        def rows():
            return {n.get("label"): (w["x"] + n["bounds"][0] + n["bounds"][2] / 2, w["y"] + n["bounds"][1] + n["bounds"][3] / 2)
                    for n in walk(a.tree()) if n.get("role") in ("menuitem", "option")}

        def place():
            p = placed(a, opened_ids(a)[-1])
            return (w["x"] + p["x"], w["y"] + p["y"], p["w"], p["h"])

        def picked():
            return readout(a, "out-picked")

        def shut():
            return bool(wait_for(lambda: not is_open(a), 3))

        def stays():
            settle(a)
            time.sleep(0.3)
            return is_open(a)

        def press(trigger):
            """The button down on `trigger` and left there, its menu open."""
            close_all(a, ctl)
            p = centre(trigger)
            ask(ctl, {"cmd": "test_motion", "x": p[0], "y": p[1]})
            button(ctl, p, "press")
            if not wait_for(lambda: is_open(a) and rows(), 5):
                raise RuntimeError(f"a press on {trigger} opened no menu")
            settle(a)
            return p

        def let_go(p, *way):
            for q in way:
                glide(ctl, p, q)
                p = q
            settle(a)
            button(ctl, p, "release")
            settle(a)
            return p

        def lit(name):
            """The row is drawn unlike another, from the screen: a pixel near each row's start."""
            r = rows()
            x = place()[0] + 8
            img = png_rows(ask(ctl, {"cmd": "picture"})["png"])
            other = next(k for k in r if k != name)
            return not near(pixel(img, int(x), int(r[name][1])), pixel(img, int(x), int(r[other][1])))

        p = press("edge")
        glide(ctl, p, rows()["Charlie"])
        settle(a)
        was_lit = lit("Charlie")
        button(ctl, rows()["Charlie"], "release")
        closed = shut()
        check("os.surface.held.chooses", was_lit and closed and picked() == "charlie", {"lit": was_lit, "closed": closed, "picked": picked()})

        p = press("edge")
        x, y, wd, _ = place()
        let_go(p, rows()["Bravo"], (x + wd / 2, y + 2))  # the menu's own padding, over no row
        is_kept, before = stays(), picked()
        click(ctl, *rows()["Delta"])
        closed = shut()
        check("os.surface.held.gap", is_kept and before == "charlie" and closed and picked() == "delta", {"open": is_kept, "then": picked()})

        for name, away in (("outside", desktop), ("own-window", own)):
            presses = readout(a, "out-presses")
            p = press("edge")
            let_go(p, rows()["Bravo"], away)
            closed = shut()
            check(f"os.surface.held.{name}", closed and picked() == "delta" and readout(a, "out-presses") == presses, {"closed": closed, "picked": picked()})

        close_all(a, ctl)
        r = ask(ctl, {"cmd": "test_click", "x": centre("edge")[0], "y": centre("edge")[1]})  # the one click in one breath
        is_kept = bool(wait_for(lambda: is_open(a) and rows(), 5)) and stays()
        if is_kept:  # else there is no row to click, and the check says so
            click(ctl, *rows()["Echo"])
        closed = shut()
        check("os.surface.held.quick", r.get("ok", True) and is_kept and closed and picked() == "echo", {"open": is_kept, "picked": picked()})

        p = press("edge")
        where = rows()["Bravo"]
        glide(ctl, p, where)
        key(ctl, ESC)
        was_shut = shut()
        button(ctl, where, "release")
        settle(a)
        before = picked()
        click(ctl, *centre("edge"))
        is_again = bool(wait_for(lambda: is_open(a) and rows(), 5))
        settle(a)
        if is_again:
            click(ctl, *rows()["Alpha"])
        closed = shut()
        check("os.surface.held.escape", was_shut and before == "echo" and is_again and closed and picked() == "alpha",
              {"shut": was_shut, "at release": before, "again": is_again, "picked": picked()})

        p = press("edge")
        where = rows()["Delta"]
        glide(ctl, p, where)
        button(ctl, where, "press", RIGHT_BUTTON)
        button(ctl, where, "release", RIGHT_BUTTON)
        is_kept = stays()
        button(ctl, where, "release")
        closed = shut()
        check("os.surface.held.second-button", is_kept and closed and picked() == "delta", {"open after it": is_kept, "picked": picked()})

        p = press("edge-select")
        let_go(p, rows()["Large"])
        closed = shut()
        check("os.surface.held.select", closed and picked() == "large", {"closed": closed, "picked": picked()})

        # A select's list lies over its trigger: a quick click's release lands in the list.
        for ms in (20, 100):
            close_all(a, ctl)
            at = centre("edge-select")
            before = picked()
            button(ctl, at, "press")
            time.sleep(ms / 1000)
            button(ctl, at, "release")
            is_kept = bool(wait_for(lambda: is_open(a) and rows(), 5)) and stays()
            same = picked() == before
            if is_kept:
                click(ctl, *rows()["Small" if ms == 20 else "Larger"])
            closed = shut()
            want = "small" if ms == 20 else "larger"
            check(f"os.surface.held.select-click-{ms}ms", is_kept and same and closed and picked() == want, {"open": is_kept, "unchanged": same, "picked": picked()})
    finally:
        end(comp, log, log_path, a, "surface-held")

    # The button held, on to the next title of a window's menu bar: its popup grabs again.
    comp, log, log_path, ctl, a = session(work, True, "-held-bar", more={"APP_BAR": "1"})
    try:
        if not lines(a, "surfaces of their own"):
            return
        w = window(ctl)
        centre = lambda n: (w["x"] + n["bounds"][0] + n["bounds"][2] / 2, w["y"] + n["bounds"][1] + n["bounds"][3] / 2)
        rows = lambda: {n.get("label"): centre(n) for n in walk(a.tree()) if n.get("role") == "menuitem"}
        file, edit = centre(find(a.tree(), "bar-file")), centre(find(a.tree(), "bar-edit"))
        button(ctl, file, "press")
        if not wait_for(lambda: "One" in rows(), 5):
            raise RuntimeError("a press on a title opened no menu")
        settle(a)
        glide(ctl, file, edit)
        moved = bool(wait_for(lambda: "Two of Edit" in rows(), 3))
        settle(a)
        where = rows().get("Two of Edit", edit)
        glide(ctl, edit, (where[0], edit[1]))
        glide(ctl, (where[0], edit[1]), where)
        settle(a)
        button(ctl, where, "release")
        closed = bool(wait_for(lambda: not is_open(a), 3))
        settle(a)
        check("os.surface.held.next-title", moved and closed and readout(a, "out-picked") == "edit-two",
              {"moved": moved, "closed": closed, "picked": readout(a, "out-picked")})
    finally:
        end(comp, log, log_path, a, "surface-held-bar")

    # Not built: the trigger is itself in a popup. The list stays open and is used by clicks.
    comp, log, log_path, ctl, a = session(work, True, "-held-inside", more={"APP_SELECT_INSIDE": "1"})
    try:
        if not lines(a, "surfaces of their own"):
            return
        w = window(ctl)
        centre = lambda n: (w["x"] + n["bounds"][0] + n["bounds"][2] / 2, w["y"] + n["bounds"][1] + n["bounds"][3] / 2)
        click(ctl, *centre(find(a.tree(), "edge")))
        if not wait_for(lambda: find(a.tree(), "inside"), 5):
            raise RuntimeError("no popover with a select")
        settle(a)
        trigger = centre(find(a.tree(), "inside"))
        options = lambda: {n.get("label"): centre(n) for n in walk(a.tree()) if n.get("role") == "option"}
        before = pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"]), int(trigger[0]), int(trigger[1]))
        button(ctl, trigger, "press")
        if not wait_for(options, 5):
            raise RuntimeError("a press opened no list in the popover")
        settle(a)
        where = options()["Large"]
        glide(ctl, trigger, where)
        button(ctl, where, "release")
        time.sleep(0.3)
        settle(a)
        is_kept, unchanged = bool(options()), readout(a, "out-inside") == "medium"
        if is_kept:
            click(ctl, *options()["Larger"])
        gone = bool(wait_for(lambda: not options(), 3))
        settle(a)
        after = pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"]), int(trigger[0]), int(trigger[1]))
        check("os.surface.held.inside-popup", is_kept and unchanged and gone and readout(a, "out-inside") == "larger",
              {"open": is_kept, "unchanged": unchanged, "closed by a click": gone, "picked": readout(a, "out-inside"), "trigger before and after": [before, after]})
    finally:
        end(comp, log, log_path, a, "surface-held-inside")


def assistive(on):
    """Says whether an assistive client reads. A window keeps what it found at its start."""
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if on else "off"], check=True, capture_output=True, timeout=10)


def rows_read(client, names, wait=6):
    """The menu rows of those names that a client finds on the accessibility bus, in its order."""
    now = lambda: [n for n in client.walk() if n["name"] in names and "Action" in n["ifaces"]]
    return wait_for(lambda: (lambda r: r if len(r) == len(names) else None)(now()), wait) or now()


def rows_focused(client, rows):
    """The names of those rows that the client is told have the focus."""
    return [n["name"] for n in rows if FOCUSED in client.node(n["path"])["states"]]


def holders(client, rows):
    """The role and the name of what holds each row directly, each once. Role 33 is a menu, 98 a list box."""
    above = [re.findall(r"'(/[^']*)'", client.prop(n["path"], "Accessible", "Parent")) for n in rows]
    held = [client.node(p[-1]) if p else {"role": "?", "name": ""} for p in above]
    return sorted({(n["role"], n["name"]) for n in held})


def press_row(client, row):
    """A row pressed from the bus; its answer, "" when the bus refuses the call (atspi.py)."""
    return client.call(row["path"], "org.a11y.atspi.Action.DoAction", "0")


def read(work, surfaces):
    """The window's menus as an assistive client has them."""
    path = "surface" if surfaces else "window"
    comp, log, log_path, ctl, a = session(work, surfaces, "-read")
    try:
        if not lines(a, "surfaces of their own"):
            print(f"UNJUDGED os.{path}.reader: SKIPPED, the backend is built without its overlay-surfaces feature", flush=True)
            return
        w = window(ctl)
        client = Client(a.p.pid)
        names = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        open_menu(a, ctl, w)
        rows = rows_read(client, names)
        check(f"os.{path}.reader.items", [n["name"] for n in rows] == names, {"rows": [(n["role"], n["name"]) for n in rows], "open": is_open(a)})
        # A group between a menu and its rows takes VoiceOver's own press from them (macOS).
        held = holders(client, rows)
        check(f"os.{path}.reader.menu", held == [("33", "Edge")], {"held by": held})
        moves = []
        for name in names[:2]:
            key(ctl, DOWN)
            moves.append((name, bool(wait_for(lambda: rows_focused(client, rows) == [name], 3)), rows_focused(client, rows)))
        check(f"os.{path}.reader.focus", bool(rows) and all(ok for _, ok, _ in moves), {"moves": moves})
        charlie = next((n for n in rows if n["name"] == "Charlie"), None)
        answer = press_row(client, charlie) if charlie else None
        shut = bool(wait_for(lambda: not is_open(a), 3))
        settle(a)
        check(f"os.{path}.reader.press", bool(charlie) and readout(a, "out-picked") == "charlie" and shut, {"answered": answer, "picked": readout(a, "out-picked"), "closed": shut})
        answers = lambda: [n["name"] for n in rows if client.prop(n["path"], "Accessible", "Name")]
        check(f"os.{path}.reader.gone", bool(rows) and shut and bool(wait_for(lambda: not answers(), 3)), {"still answer": answers()})
        close_all(a, ctl)

        # The pointer over two rows of a menu opened by a click, and in a press held from the
        # trigger (T1550): the reader is told the same in both.
        def middle(n):
            return w["x"] + n["bounds"][0] + n["bounds"][2] / 2, w["y"] + n["bounds"][1] + n["bounds"][3] / 2

        def told_focused():
            """What the client is told has the focus, by role and name."""
            return sorted((n["role"], n["name"]) for n in client.walk() if FOCUSED in client.node(n["path"])["states"])

        before, after = told_focused(), {}
        for way, end_ in (("hover", "chosen"), ("held", "chosen"), ("held", "outside"), ("held", "escape")):
            at = middle(find(a.tree(), "edge"))
            ask(ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})
            button(ctl, at, "press")
            if way == "hover":
                time.sleep(0.1)
                button(ctl, at, "release")
            rows = rows_read(client, names)
            held = holders(client, rows)
            shown = wait_for(lambda: (lambda m: m if len(m) == 5 else None)(
                {n.get("label"): middle(n) for n in walk(a.tree()) if n.get("role") == "menuitem"}), 5) or {}
            moves = []
            with client.events() as ev:
                for name in ("Bravo", "Delta"):
                    if name not in shown:
                        break
                    settle(a)
                    glide(ctl, at, shown[name])
                    at = shown[name]
                    moves.append((name, bool(wait_for(lambda: rows_focused(client, rows) == [name], 3)), rows_focused(client, rows)))
            events = sum("StateChanged ('focused', 1" in l for l in ev.lines)
            if end_ == "escape":
                key(ctl, ESC)
            elif end_ == "outside":
                at_new = (w["x"] + w["width"] + 150, w["y"] + 40)
                glide(ctl, at, at_new)
                at = at_new
            elif way == "hover":
                button(ctl, at, "press")
            button(ctl, at, "release")
            shut = bool(wait_for(lambda: not is_open(a), 3))
            settle(a)
            gone = bool(wait_for(lambda: not [n for n in rows if client.prop(n["path"], "Accessible", "Name")], 3))
            after[f"{way} {end_}"] = told_focused()
            if end_ == "chosen":
                print(f"MEASURE os.{path}.reader.{way} focus events for two rows={events}", flush=True)
                check(f"os.{path}.reader.{way}", held == [("33", "Edge")] and len(moves) == 2 and all(ok for _, ok, _ in moves)
                      and shut and gone and readout(a, "out-picked") == "delta",
                      {"held by": held, "moves": moves, "closed": shut, "rows gone": gone, "picked": readout(a, "out-picked")})
            close_all(a, ctl)
        # Chosen, let go outside or Escape: the focus is told where it is after a menu used by clicks.
        ended = after["hover chosen"]
        check(f"os.{path}.reader.held-after", all(f == ended for f in after.values())
              and not [f for f in ended if f[1] in names], {"before": before, "after": after})

        # A select's list: held by the list box itself, the arrows only move, a press chooses.
        b = find(a.tree(), "edge-select")["bounds"]
        click(ctl, w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)
        names = ["Small", "Medium", "Large", "Larger", "Largest"]
        rows = rows_read(client, names)
        held = holders(client, rows)
        key(ctl, DOWN)
        moved = bool(wait_for(lambda: rows_focused(client, rows) == ["Large"], 3))
        settle(a)
        # Choosing closes it. (The window's readouts are not in its tree while a list is open in it.)
        still = is_open(a, "edge-select-list")
        larger = next((n for n in rows if n["name"] == "Larger"), None)
        answer = press_row(client, larger) if larger else None
        shut = bool(wait_for(lambda: not is_open(a, "edge-select-list"), 3))
        settle(a)
        check(f"os.{path}.reader.select", [n["name"] for n in rows] == names and held == [("98", "Size")] and moved and still
              and readout(a, "out-picked") == "larger" and shut,
              {"rows": [(n["role"], n["name"]) for n in rows], "held by": held, "moved": moved, "open after Down": still, "picked": readout(a, "out-picked"), "answered": answer, "closed": shut})
        close_all(a, ctl)

        # A submenu, opened with the keys: Down to its item, the first, then Right.
        names = ["Make Upper Case", "Make Lower Case", "Capitalize"]
        context_open(a, ctl, w, surfaces, {}, (w["x"] + w["width"] - 30, w["y"] + w["height"] - 60))
        key(ctl, DOWN)
        settle(a)
        first = rows_read(client, ["Transformations"])
        moves = []
        for code, name in ((RIGHT, names[0]), (DOWN, names[1]), (LEFT, "Transformations"), (RIGHT, names[0])):
            key(ctl, code)
            if code == RIGHT:
                rows = rows_read(client, names)
            now = lambda: rows_focused(client, first + rows)
            moves.append((name, bool(wait_for(lambda: now() == [name], 3)), now()))
        check(f"os.{path}.reader.submenu-focus", bool(first) and all(ok for _, ok, _ in moves), {"moves": moves})
        lower = next((n for n in rows if n["name"] == "Make Lower Case"), None)
        answer = press_row(client, lower) if lower else None
        shut = bool(wait_for(lambda: not is_open(a, CONTEXT), 3))
        settle(a)
        check(f"os.{path}.reader.submenu", [n["name"] for n in rows] == names and readout(a, "out-picked") == "lower" and shut,
              {"rows": [(n["role"], n["name"]) for n in rows], "answered": answer, "picked": readout(a, "out-picked"), "closed": shut})
    finally:
        end(comp, log, log_path, a, path + "-read")


def read_bar(work, surfaces):
    """A window's menu bar as an assistive client has it in a press held on to the next title."""
    path = "surface" if surfaces else "window"
    comp, log, log_path, ctl, a = session(work, surfaces, "-read-bar", more={"APP_BAR": "1"})
    try:
        if not lines(a, "surfaces of their own"):
            return
        w = window(ctl)
        client = Client(a.p.pid)
        centre = lambda n: (w["x"] + n["bounds"][0] + n["bounds"][2] / 2, w["y"] + n["bounds"][1] + n["bounds"][3] / 2)
        rows = lambda: {n.get("label"): centre(n) for n in walk(a.tree()) if n.get("role") == "menuitem"}
        focused = lambda: [n["name"] for n in client.walk() if "Action" in n["ifaces"] and FOCUSED in client.node(n["path"])["states"]]
        file, edit = centre(find(a.tree(), "bar-file")), centre(find(a.tree(), "bar-edit"))
        button(ctl, file, "press")
        if not wait_for(lambda: "One" in rows(), 5):
            raise RuntimeError("a press on a title opened no menu")
        settle(a)
        at = rows()["One"]
        glide(ctl, file, at)
        first = bool(wait_for(lambda: focused() == ["One"], 3))
        glide(ctl, at, file)
        glide(ctl, file, edit)
        moved = bool(wait_for(lambda: "Two of Edit" in rows(), 3))
        settle(a)
        between = focused()
        where = rows().get("Two of Edit", edit)
        glide(ctl, edit, (where[0], edit[1]))
        glide(ctl, (where[0], edit[1]), where)
        second = bool(wait_for(lambda: focused() == ["Two of Edit"], 3))
        then = focused()
        button(ctl, where, "release")
        closed = bool(wait_for(lambda: not is_open(a), 3))
        check(f"os.{path}.reader.held-bar", first and moved and "One" not in between and second and closed,
              {"first row": first, "moved": moved, "after the title": between, "then": then, "closed": closed})
    finally:
        end(comp, log, log_path, a, path + "-read-bar")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED os: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return 0
    offsets = {}
    results = []
    with tempfile.TemporaryDirectory(prefix="kit-os-") as work:
        for surfaces in (False, True):
            try:
                results.append(run(work, surfaces, offsets))
            except Exception as e:  # one path failing still reports the other
                check(f"os.{'surface' if surfaces else 'window'}.run", False, {"error": str(e)[:600]})
        if any(r["path"] == "surface" and "window" in r and r.get("press_to_frame_ms") for r in results):
            try:
                sandboxed(work)
            except Exception as e:
                check("os.surface.sandboxed", False, {"error": str(e)[:600]})
        try:
            held(work)
        except Exception as e:
            check("os.surface.held.run", False, {"error": str(e)[:600]})
        try:
            slide(work)
        except Exception as e:
            check("os.surface.slide", False, {"error": str(e)[:600]})
        # After what is measured above, with no client there.
        assistive(True)
        try:
            for surfaces in (False, True):
                try:
                    read(work, surfaces)
                    read_bar(work, surfaces)
                except Exception as e:
                    check(f"os.{'surface' if surfaces else 'window'}.reader.run", False, {"error": str(e)[:600]})
        finally:
            assistive(False)
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "spike.json"), "w") as f:
        json.dump(results, f, indent=1)
    w = next((r for r in results if r["path"] == "window"), {})
    s = next((r for r in results if r["path"] == "surface"), {})
    if w.get("press_to_frame_ms") and s.get("press_to_frame_ms"):
        d = statistics.median(s["press_to_frame_ms"]) - statistics.median(w["press_to_frame_ms"])
        print(f"MEASURE os.difference: the popup's first frame {d:+.1f} ms after the in-window menu's (medians; {d / 16.7:+.2f} frames at 60 Hz)", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
