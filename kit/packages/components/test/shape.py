"""An app's window on our compositor declares its shape (T258, the framework's half of the
window shape protocol; docs/protocol.md, "The window's title bar"; the compositor's half is
desktop/compositor/src/shape.rs). The compositor, headless with its test input, at scale 1 and 2;
in it the components' app window (test/app/appWindow.tsx) opened with `--title-bar hidden`, read
back through the compositor's control socket (`windows`, each window's `shape`) and the app's
inspect tree:

- the window has no frame of the compositor's and a shape, its corners the window radius (18);
- the controls where the design puts them: start 16 and center 22 with the toolbar's large
  controls, 14 and 20 with regular ones, and the element that holds them 52 wide (three 12-point
  lights, 8 apart);
- the drag region is the frame's bar less the controls' element and the toolbar's controls (its
  button and its search field), to within a point along their edges;
- the window's edge (T622): a dark line one point wide just outside it, from the compositor (here
  with no painter, so in the shadow it makes itself), and a light one just inside it, from the
  framework; when the window is drawn dark, it says so and the outside line is dark's (T812); no
  line on the zoomed window, which fills the output; and a press on the toolbar's
  button reaches it, the inside line lying over the whole window;
- it is declared again when the bar changes: the toolbar's size switched, and the window zoomed by
  a double press in the region (as wide as the output);
- the app stopped (SIGSTOP: it reads nothing), a drag in the region still moves the window, at
  once (before the compositor's 3 s for a window that does not answer) and after them; a drag that
  starts on the toolbar's button does not, before the 3 s;
- the compositor reached through a proxy: when the first connection (the app's probe) gets no
  answer, the window opens anyway, with the compositor's frame and no shape, and the app says so
  in one line that names the wait, within the bound (300 ms, and less than a second); when it is
  answered, the probe's connection is closed before the window's is opened;
- a frame and its shape are shown together (T812): when the window turns dark, and light again, the
  app tells the compositor before that frame's own commit, by its own requests in their order, on
  the processor and on the GPU;
- in the compositor's own frame (T828), a window that turns dark says that, and nothing else of its shape,
  with the frame that is dark, and light again; one that has only ever been light says nothing.

Then the same app in the session's compositor, which has no such protocol: nothing changes
(the inspect interface's `window`: not shaped, not frameless).

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow, where a missing
one is a FAIL.

Linux:

    python3 packages/components/test/shape.py     # after building test/app/appWindow.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import array, glob, json, os, re, select, shutil, signal, socket, struct, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "appWindow.mjs")
OUTPUT = (1000, 700)  # points
APP_SIZE = "640x400"
RADIUS = 18
# The design's controls (windowFrame.tsx, barMetrics): their start and center line by toolbar size.
CONTROLS = {"large": (16, 22), "regular": (14, 20)}
CONTROLS_WIDTH = 52
# The bar's height by toolbar size: the controls' height and the toolbar inset (8) above and below.
BARS = {"large": 44, "regular": 40}
PROBE_BOUND_MS = 5000
# A compositor that is busy at the start of a session answers after this long.
LATE_S = 1.5
# xdg_toplevel's requests, by their place in the protocol.
SET_FULLSCREEN, UNSET_FULLSCREEN = 11, 12
# The toolbar's controls, which keep their presses.
HOLES = ("win-controls", "win-new", "win-search")
# The search field's width in appWindow.tsx's toolbar (SearchBox), as an app gives it.
SEARCH_WIDTH = 180


def start(scale, work, name, shell_folder=None):
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", f"{OUTPUT[0] * scale}x{OUTPUT[1] * scale}", "--scale", str(scale),
         "--renderer", "pixman", "--socket", name, "--control", "--wallpaper", "none",
         *(["--shell-folders", shell_folder] if shell_folder else ["--no-shell-folders"])],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    if not wait_for(lambda: os.path.exists(ctl), 15):
        raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-2000:])
    return comp, log, log_path, rt, ctl


def stop(comp, log, log_path, saved_as):
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
    log.close()
    saved = os.path.join(KIT, "tests", "results", "shape")
    os.makedirs(saved, exist_ok=True)
    shutil.copy(log_path, os.path.join(saved, saved_as))


def open_app(n, rt, display, extra_env=None, size=APP_SIZE, cwd=KIT, painter="cpu", args=("--title-bar", "hidden")):
    # Opened as the person opens one, with a token for a press (T511): in front of those open.
    # The compositor's own socket, whatever `display` goes through (a proxy).
    [control] = glob.glob(os.path.join(rt, "*.control"))
    token = ask(control, {"cmd": "test_token"})["token"]
    env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=display, XDG_ACTIVATION_TOKEN=token, **(extra_env or {}))
    a = App(bundle=BUNDLE, size=size, n=n, painter=painter, env=env, cwd=cwd, args=args)
    # The first frame can take long on a software GPU (drawn_on.py).
    a.wait_first_frame(30 if painter == "cpu" else 90)
    a.wait_sockets()
    return a


def the_window(ctl):
    ws = [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
    return ws[0] if len(ws) == 1 else None


# A request as either of the libraries' own tracing writes it: `wl_surface#23.commit()`, `wl_surface@23.commit()`.
REQUEST = re.compile(r"->\s+(\w+)[@#](\d+)\.(\w+)\s*\(([^\n]*)\)")
OBJECT = re.compile(r"(\w+)[@#](\d+)")


def outlived(log):
    """What an app told our compositor for its windows, from its own requests (WAYLAND_DEBUG=client):
    how many shape and material objects it made, those it still had (and names' objects, T1522) as their window was destroyed,
    and what it asked of a surface that was gone. The last two are empty in an app that is right."""
    made, of, gone, kept, late = {"rouge_window_shape_v1": 0, "rouge_material_v1": 0}, {}, set(), [], []
    for line in open(log, errors="replace"):
        m = REQUEST.search(line)
        if not m:
            continue
        kind, id_, what, args = m.groups()
        named = OBJECT.findall(args)
        if what in ("get_window_shape", "get_material") and len(named) == 2:
            of[named[0]] = named[1]
            made[named[0][0]] += 1
        elif what == "restore_toplevel" and len(named) == 2:
            of[named[0]] = named[1]
        elif what == "create_surface" and named:
            gone.discard(named[0])
        elif (kind, id_) in gone:
            late.append(f"{kind}.{what}")
        elif what == "destroy":
            of.pop((kind, id_), None)
            kept += [o[0] for o, window in of.items() if window == (kind, id_)]
            of = {o: window for o, window in of.items() if window != (kind, id_)}
            if kind == "wl_surface":
                gone.add((kind, id_))
    return {"made": made, "kept": kept, "late": late}


def requests(log, since=0):
    """An app's own requests (WAYLAND_DEBUG=client) from a place in its log, in order."""
    with open(log, errors="replace") as f:
        f.seek(since)
        return [m.groups() for m in map(REQUEST.search, f) if m]


def told_first(a, change, what, value):
    """`change`, made from rest: whether the compositor was told of it (the shape's request `what`, with
    `value`) before the first commit of the window's surface after that, and what was asked up to the
    third commit."""
    size = lambda: os.path.getsize(a.err_path)
    before = size()
    for _ in range(20):
        time.sleep(0.5)
        at_rest, before = size() == before, size()
        if at_rest:
            break
    # `get_xdg_surface(new id xdg_surface#5, wl_surface#4)`: the window's surface.
    window = next((OBJECT.findall(args)[1][1] for _, _, what, args in requests(a.err_path) if what == "get_xdg_surface"), None)
    change()

    def asked():
        got = []
        for kind, id_, request, args in requests(a.err_path, before):
            if (kind, request) == ("rouge_window_shape_v1", what):
                got.append(f"{what}({args})")
            elif (kind, id_, request) == ("wl_surface", window, "commit"):
                got.append("commit")
        return got
    wait_for(lambda: "commit" in asked() and any(s != "commit" for s in asked()), 10)
    got = asked()
    return at_rest and got[:2] == [f"{what}({value})", "commit"], {"window": window, "asked": got[:4], "at_rest": at_rest}


def cells(rects):
    """The 1-point cells whose centers a list of ("add"|"sub", x, y, w, h) covers, in order."""
    s = set()
    for op, x, y, w, h in rects:
        c = {(i, j) for i in range(int(x), int(x + w) + 1) for j in range(int(y), int(y + h) + 1)
             if x <= i + 0.5 < x + w and y <= j + 0.5 < y + h}
        s = s | c if op == "add" else s - c
    return s


def expected(a, tree):
    """The bar (the frame's first child in the app's tree) and the holes as drawn (the inspect
    interface's `drawn`: the controls' element has no role, so it is not in the tree), in window
    points."""
    win = find(tree, "win")
    bar = win["children"][0]["bounds"] if win and win.get("children") else None
    d = a.inspect.call("drawn", ids=list(HOLES)) or {}
    holes = [(d.get(h) or {}).get("bounds") for h in HOLES]
    return bar, holes


def compare(reported, bar, holes):
    """Cells that differ, less those within a point of an edge of the bar or a hole."""
    want = cells([("add", *bar)] + [("sub", *h) for h in holes if h])
    got = cells([tuple(r) for r in reported or []])
    edges = [bar] + [h for h in holes if h]

    def near_edge(c):
        x, y = c[0] + 0.5, c[1] + 0.5
        for ex, ey, ew, eh in edges:
            inside = ex - 1 <= x <= ex + ew + 1 and ey - 1 <= y <= ey + eh + 1
            deep = ex + 1 <= x <= ex + ew - 1 and ey + 1 <= y <= ey + eh - 1
            if inside and not deep:
                return True
        return False

    return [c for c in want ^ got if not near_edge(c)]


def grab_point(bar, holes):
    """A point of the region on the bar's middle line, 6 points from any hole and the bar's ends."""
    x0, y0, w, h = bar
    y = y0 + h / 2
    for x in range(int(x0) + 6, int(x0 + w) - 6):
        if all(not (hx - 6 <= x <= hx + hw + 6) for hx, hy, hw, hh in (hh for hh in holes if hh)):
            return (x + 0.5, y)
    return None


def declared(a, ctl, tree, tag, size):
    """The checks of one declaration: frame, radius, controls, region."""
    w = the_window(ctl)
    shape = (w or {}).get("shape") or {}
    # `decorated`: the compositor's server frame (bar and buttons above the window); `framed`
    # counts the shadow and corners a shaped window gets too, so it is not looked at.
    check(f"{tag}.{size}.no-frame", w is not None and not w.get("decorated"),
          {k: (w or {}).get(k) for k in ("decorated", "width", "height")})
    check(f"{tag}.{size}.radius", shape.get("radius") == RADIUS, {"radius": shape.get("radius"), "drawn": shape.get("radius_drawn")})
    start_, center = CONTROLS[size]
    bar, holes = expected(a, tree)
    room = holes[HOLES.index("win-controls")]
    check(f"{tag}.{size}.controls", shape.get("controls") == [start_, center] and room is not None
          and abs(room[0] - start_) <= 0.5 and abs(room[2] - CONTROLS_WIDTH) <= 0.5,
          {"declared": shape.get("controls"), "want": [start_, center], "element": room, "width": CONTROLS_WIDTH})
    off = compare(shape.get("drag"), bar, holes) if bar else ["no bar"]
    check(f"{tag}.{size}.region", bar is not None and not off,
          {"declared": shape.get("drag"), "bar": bar, "holes": dict(zip(HOLES, holes)), "differing": off[:8], "n": len(off)})
    # The search field's hole is the field as drawn, no wider than the width its app gives it,
    # and the bar between the title and the field is in the region: the room an app's bar has
    # to be moved by.
    title = (find(tree, "win-title") or {}).get("bounds")
    search = holes[HOLES.index("win-search")]
    if title and search and bar:
        room_x = title[0] + title[2]
        room = (room_x, bar[1] + 8, search[0] - room_x, bar[3] - 16)
        inside = cells([("add", *room)])
        missing = inside - cells([tuple(r) for r in shape.get("drag") or []])
    else:
        room, missing = None, {"no title or search field"}
    check(f"{tag}.{size}.search-room", search is not None and search[2] <= SEARCH_WIDTH + 0.5
          and room is not None and room[2] >= 100 and not missing,
          {"search": search, "width": SEARCH_WIDTH, "room": room, "missing": sorted(missing)[:8]})
    return w, bar, holes


def settled(a, ctl, size, want_width=None, timeout=10):
    """The app's tree, once its bar is the toolbar size's (BARS) and the declared region's added
    rectangle is the bar, within a point (or None)."""
    def ready():
        a.inspect.idle(3)
        tree = a.tree()
        win = find(tree, "win")
        bar = win["children"][0]["bounds"] if win and win.get("children") else None
        w = the_window(ctl)
        drag = ((w or {}).get("shape") or {}).get("drag") or []
        adds = [r[1:] for r in drag if r[0] == "add"]
        if not bar or abs(bar[3] - BARS[size]) > 0.5 or len(adds) != 1 or (want_width and abs(w["width"] - want_width) > 1):
            return None
        return tree if all(abs(p - q) <= 1 for p, q in zip(adds[0], bar)) else None
    return wait_for(ready, timeout, 0.2)


def edge(ctl, scale, w, bar, saved_as):
    """The top edge in the compositor's picture, on a column 40 points in from the bar's end, by
    rows: `beyond` the outside line, the line `outside`, the line `inside`, and the `body`. The
    picture is kept among the results, to be looked at."""
    png = ask(ctl, {"cmd": "picture"})["png"]
    saved = os.path.join(KIT, "tests", "results", "shape")
    os.makedirs(saved, exist_ok=True)
    with open(os.path.join(saved, saved_as), "wb") as f:
        f.write(png)
    rows = png_rows(png)
    x, y = round((w["x"] + bar[0] + bar[2] - 40) * scale), round(w["y"] * scale)
    at = {"inside": y, "body": y + 3 * scale}
    if y > scale:
        at.update({"outside": y - 1, "beyond": y - scale - 1})
    return {k: pixel(rows, x, v) for k, v in at.items()}


def run(scale, work):
    name = f"kit-shape-{scale}"
    comp, log, log_path, rt, ctl = start(scale, work, name)
    tag = f"shape.scale-{scale}"
    a = None
    try:
        a = open_app(10 + scale, rt, name)
        tree = settled(a, ctl, "large") or a.tree()
        w, bar, holes = declared(a, ctl, tree, tag, "large")
        if not w or not bar:
            return
        seen = {}

        def both_lines():
            seen.update(edge(ctl, scale, w, bar, f"edge-{scale}.png"))
            # Against the shadow a pixel further out, the line takes about a quarter of what is
            # left of the ground.
            return "outside" in seen and sum(seen["outside"]) < 0.85 * sum(seen["beyond"]) and sum(seen["inside"]) > sum(seen["body"]) + 30
        check(f"{tag}.edge", bool(wait_for(both_lines, 5)), dict(seen))
        # Drawn dark, it says so, and its outside line is dark's, nearly solid; then light's again.
        looks = {}

        def told(dark):
            shape = (the_window(ctl) or {}).get("shape") or {}
            looks[dark] = dict(edge(ctl, scale, w, bar, f"edge-{'dark' if dark else 'light'}-{scale}.png"), told=shape.get("dark"))
            solid = sum(looks[dark].get("outside", (255,) * 3)) < 0.4 * sum(looks[dark].get("beyond", (0,)))
            return shape.get("dark") is dark and solid is dark
        for dark in (True, False):
            a.inspect.call("appearance", dark=dark)
            check(f"{tag}.edge.{'dark' if dark else 'light-again'}", bool(wait_for(lambda: told(dark), 5)), looks.get(dark))
        new = (find(tree, "win-new") or {}).get("bounds")
        if new:
            ask(ctl, {"cmd": "test_click", "x": w["x"] + new[0] + new[2] / 2, "y": w["y"] + new[1] + new[3] / 2})

        def pressed():
            return (find(a.tree(), "win-presses") or {}).get("label") == "presses=1"
        check(f"{tag}.press-reaches-button", new is not None and bool(wait_for(pressed, 5)), {"button": new, "presses": (find(a.tree(), "win-presses") or {}).get("label")})
        a.action("win-size-regular")
        tree = settled(a, ctl, "regular") or a.tree()
        w, bar, holes = declared(a, ctl, tree, tag, "regular")

        # Stopped: a drag in the region moves the window, at once and after 3 s; one on the
        # toolbar's button does not, before them.
        at = grab_point(bar, holes)
        button = (find(tree, "win-new") or {}).get("bounds")
        check(f"{tag}.grab-point", at is not None and button is not None, {"at": at, "button": button})
        if at and button:
            os.kill(a.p.pid, signal.SIGSTOP)
            try:
                for when in ("at-once", "after-3s"):
                    if when == "after-3s":
                        time.sleep(3.5)
                    before = the_window(ctl)
                    x, y = before["x"] + at[0], before["y"] + at[1]
                    ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + 40, "to_y": y + 30})
                    after = wait_for(lambda: (lambda v: v if v and (v["x"], v["y"]) != (before["x"], before["y"]) else None)(the_window(ctl)), 3)
                    moved = after and (after["x"] - before["x"], after["y"] - before["y"])
                    check(f"{tag}.stopped.region-moves.{when}", moved == (40, 30),
                          {"before": [before["x"], before["y"]], "after": after and [after["x"], after["y"]], "answering": (after or before).get("answering")})
                    if when == "at-once":
                        before = the_window(ctl)
                        bx, by = before["x"] + button[0] + button[2] / 2, before["y"] + button[1] + button[3] / 2
                        ask(ctl, {"cmd": "test_drag", "x": bx, "y": by, "to_x": bx + 40, "to_y": by + 30})
                        time.sleep(0.5)
                        still = the_window(ctl)
                        check(f"{tag}.stopped.button-does-not-move", still and (still["x"], still["y"]) == (before["x"], before["y"]) and still.get("answering", True),
                              {"before": [before["x"], before["y"]], "after": still and [still["x"], still["y"]], "answering": still and still.get("answering")})
            finally:
                os.kill(a.p.pid, signal.SIGCONT)

        # Zoomed by a double press in the region: as wide as the output, the region declared again.
        if at:
            # The app was stopped just before: until the compositor has its answer to the ping
            # it sent then, the window is "not answering", and a double press on it moves it
            # instead of zooming it (D202). So the zoom waits for that answer.
            w = wait_for(lambda: (lambda v: v if v and v.get("answering", True) else None)(the_window(ctl)), 5) or the_window(ctl)
            x, y = w["x"] + at[0], w["y"] + at[1]
            ask(ctl, {"cmd": "test_click", "x": x, "y": y})
            ask(ctl, {"cmd": "test_click", "x": x, "y": y})
            tree = settled(a, ctl, "regular", want_width=OUTPUT[0], timeout=15)
            w = the_window(ctl)
            check(f"{tag}.zoomed", tree is not None and w and abs(w["width"] - OUTPUT[0]) <= 1, {"width": w and w["width"], "output": OUTPUT[0]})
            if tree:
                w, bar, _ = declared(a, ctl, tree, f"{tag}.zoomed", "regular")
                got = {}

                def no_line():
                    got.update(edge(ctl, scale, w, bar, f"edge-zoomed-{scale}.png"))
                    return near(got["inside"], got["body"])
                check(f"{tag}.zoomed.no-edge", bool(wait_for(no_line, 5)), {k: got.get(k) for k in ("inside", "body")})
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"compositor-{scale}.log")


def run_titled(work):
    """A window with its title in the bar and no toolbar (T2047): the title is centered in the
    window, with the compositor's controls over it and, in full screen, with none and no balance
    kept for them. Nothing outside an app puts its window in full screen here, so the request is
    written into the app's own connection, through a proxy."""
    name = "kit-shape-titled"
    comp, log, log_path, rt, ctl = start(1, work, name)
    proxy = Proxy(os.path.join(rt, name + "-proxy"), os.path.join(rt, name), False)
    a = None
    try:
        a = open_app(30, rt, name + "-proxy", {"APP_WINDOW_LAYOUT": "titled", "WAYLAND_DEBUG": "client"}, size="400x200")

        def title():
            a.inspect.idle(3)

            def walk(n):
                if n.get("role") == "text" and n.get("label") == "Window":
                    return n
                return next((r for r in map(walk, n.get("children", [])) if r), None)
            window = find(a.tree(), "win")
            text = window and walk(window)
            return text and (text["bounds"][0], text["bounds"][2], window["bounds"][2])
        def centered(wide):
            g = title()
            return g if g and g[2] == wide and abs(g[0] - (wide - g[1] + 1) / 2) <= 1 else None

        def shot(saved_as):
            saved = os.path.join(KIT, "tests", "results", "shape")
            os.makedirs(saved, exist_ok=True)
            with open(os.path.join(saved, saved_as), "wb") as f:
                f.write(ask(ctl, {"cmd": "picture"})["png"])

        def controls():
            return ((the_window(ctl) or {}).get("shape") or {}).get("controls") or []
        first = wait_for(lambda: centered(400), 5)
        check("shape.titled.centered-with-controls", bool(first) and len(controls()) == 2,
              {"title begins, wide, window": first or title(), "controls": controls()})
        shot("titled.png")

        [toplevel] = [int(OBJECT.findall(args)[0][1]) for _, _, what, args in requests(a.err_path) if what == "get_toplevel"]
        proxy.ask_toplevel(toplevel, SET_FULLSCREEN, 0)  # no output named
        full = wait_for(lambda: centered(OUTPUT[0]), 5)
        check("shape.titled.fullscreen.centered", bool(full), {"title begins, wide, window": full or title()})
        shot("titled-fullscreen.png")
        proxy.ask_toplevel(toplevel, UNSET_FULLSCREEN)
        back = wait_for(lambda: centered(400), 5)
        check("shape.titled.fullscreen.back", bool(back) and back == first and len(controls()) == 2,
              {"title begins, wide, window": back or title(), "first": first, "controls": controls()})
    except Exception as e:  # noqa: BLE001
        check("shape.titled.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        proxy.close()
        stop(comp, log, log_path, "compositor-titled.log")


class Proxy:
    """A socket in front of the compositor's: with `hold_first`, the first connection is accepted
    and never answered, and with `late_first` answered that many seconds late; every other is forwarded both ways, file descriptors included. Notes when
    each connection opens and closes, in the client's order (T348).

    The order is the list's, not the threads': a connection's close is read by its own thread and
    the next one's open by the accepting thread, and when the app closes one and opens the next
    within microseconds, either thread may note first (seen twice: "2 open" before "1 closed" in
    the same millisecond). So when a connection is accepted, every earlier one whose client has
    already hung up is noted closed first: the kernel holds that hang-up from the client's close,
    which came before its connect, whichever thread has read it yet. A close is noted once."""

    def __init__(self, path, target, hold_first, late_first=0):
        self.path, self.target, self.hold_first, self.late_first = path, target, hold_first, late_first
        self.events = []  # (time, n, "open" | "closed"), in the client's order
        self.lock = threading.Lock()
        self.sending = (threading.Lock(), threading.Lock())  # to the clients, to the compositor
        self.clients = {}  # n: the client's end of connection n
        self.ups = {}  # n: the compositor's end of connection n
        self.closed = set()  # the connections noted closed
        self.ours = set()  # the connections whose client's end we shut down ourselves
        self.srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.srv.bind(path)
        self.srv.listen(8)
        threading.Thread(target=self.accept, daemon=True).start()

    def ask_toplevel(self, id_, opcode, *args):
        """A request on an xdg_toplevel, sent as the app's own on its latest open connection.
        The app must be at rest: it goes between two of its pieces."""
        with self.lock:
            n = max(m for m in self.ups if m not in self.closed)
        words = struct.pack(f"<{2 + len(args)}I", id_, (8 + 4 * len(args)) << 16 | opcode, *args)
        with self.sending[True]:
            self.ups[n].sendall(words)

    def note(self, n, what):
        # With the lock held.
        if what == "closed":
            if n in self.closed:
                return
            self.closed.add(n)
        self.events.append((time.monotonic(), n, what))

    def hung_up(self, s):
        p = select.poll()
        p.register(s, select.POLLRDHUP)
        return any(ev & (select.POLLRDHUP | select.POLLHUP) for _, ev in p.poll(0))

    def accept(self):
        n = 0
        while True:
            try:
                c, _ = self.srv.accept()
            except OSError:
                return
            n += 1
            with self.lock:
                for m, s in self.clients.items():
                    if m not in self.closed and m not in self.ours and self.hung_up(s):
                        self.note(m, "closed")
                self.clients[n] = c
                self.note(n, "open")
            if n == 1 and self.hold_first:
                threading.Thread(target=self.hold, args=(c, n), daemon=True).start()
                continue
            if n == 1 and self.late_first:
                time.sleep(self.late_first)
            up = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            up.connect(self.target)
            self.ups[n] = up
            threading.Thread(target=self.pump, args=(c, up, n, True), daemon=True).start()
            threading.Thread(target=self.pump, args=(up, c, n, False), daemon=True).start()

    def hold(self, c, n):
        # Reads what the client sends and answers nothing, until it closes.
        while True:
            try:
                if not c.recv(4096):
                    break
            except OSError:
                break
        with self.lock:
            self.note(n, "closed")

    def passing(self, data, n, from_client):
        """What goes on of a piece from connection `n`: all of it. A check that holds something
        back says so here (content_size.py)."""
        return data

    def pump(self, src, dst, n, from_client):
        size = socket.CMSG_SPACE(28 * array.array("i").itemsize)
        fds = array.array("i")
        while True:
            try:
                data, anc, _, _ = src.recvmsg(65536, size)
            except OSError:
                break
            if not data:
                break
            for level, kind, d in anc:
                if level == socket.SOL_SOCKET and kind == socket.SCM_RIGHTS:
                    fds.frombytes(d[:len(d) - len(d) % fds.itemsize])
            try:
                with self.sending[from_client]:
                    if from_client:
                        self.sent_fds = fds  # for a check that reads what they hold
                    data = self.passing(data, n, from_client)
                    if not data:
                        continue  # its descriptors go with the next piece
                    if fds:
                        dst.sendmsg([data], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, fds)])
                    else:
                        dst.sendall(data)
            except OSError:
                break
            for f in fds:
                os.close(f)
            fds = array.array("i")
        for f in fds:
            os.close(f)
        with self.lock:
            if from_client:
                self.note(n, "closed")
            else:
                # The compositor's end closed first: the hang-up that follows is ours.
                self.ours.add(n)
            for s in (src, dst):
                try:
                    s.shutdown(socket.SHUT_RDWR)
                except OSError:
                    pass

    def close(self):
        self.srv.close()


def run_probe(work):
    name = "kit-shape-probe"
    comp, log, log_path, rt, ctl = start(1, work, name)
    tag = "shape.probe"
    a = None
    try:
        for i, (mode, hold, late) in enumerate((("silent", True, 0), ("late", False, LATE_S), ("answered", False, 0))):
            proxy_name = f"{name}-{mode}"
            proxy = Proxy(os.path.join(rt, proxy_name), os.path.join(rt, name), hold, late)
            try:
                t0 = time.monotonic()
                a = open_app(20 + i, rt, proxy_name)
                opened = time.monotonic() - t0
                a.inspect.idle(3)
                w = wait_for(lambda: the_window(ctl), 5)
                lines = [l.strip() for l in open(a.err_path, errors="replace") if "shape probe" in l]
                with proxy.lock:
                    events = list(proxy.events)
                # By place in the list, which is the client's order; times can tie.
                closes = [i for i, (_, n, what) in enumerate(events) if n == 1 and what == "closed"]
                second = [i for i, (_, n, what) in enumerate(events) if n == 2 and what == "open"]
                order = bool(closes and second and closes[0] < second[0])
                if hold:
                    waited = None
                    if len(lines) == 1:
                        digits = [int(p) for p in lines[0].replace("ms", " ").split() if p.isdigit()]
                        waited = digits[-1] if digits else None
                    check(f"{tag}.silent.opens", w is not None and opened < 20, {"opened_s": round(opened, 2)})
                    check(f"{tag}.silent.one-line", len(lines) == 1 and waited is not None and PROBE_BOUND_MS <= waited < PROBE_BOUND_MS + 1000,
                          {"lines": lines, "waited_ms": waited})
                    check(f"{tag}.silent.unshaped", w is not None and w.get("decorated") and not ((w.get("shape") or {}).get("radius")),
                          {"decorated": w and w.get("decorated"), "shape": w and w.get("shape")})
                else:
                    check(f"{tag}.{mode}.shaped", w is not None and not lines and not w.get("decorated") and ((w.get("shape") or {}).get("radius")) == RADIUS,
                          {"decorated": w and w.get("decorated"), "shape": w and w.get("shape"), "lines": lines})
                check(f"{tag}.{mode}.closed-before-window", order, {"events": [(round(t - t0, 3), n, what) for t, n, what in events]})
            finally:
                if a:
                    a.stop()
                    a = None
                proxy.close()
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        stop(comp, log, log_path, "compositor-probe.log")


def run_order(work):
    """T812: what a frame changes in the shape is told before that frame's own commit."""
    for n, painter in ((40, "cpu"), (41, "gpu")):
        name, tag = f"kit-shape-order-{painter}", f"shape.order.{painter}"
        comp, log, log_path, rt, ctl = start(1, work, name)
        a = None
        try:
            a = open_app(n, rt, name, extra_env={"WAYLAND_DEBUG": "client"}, painter=painter)
            settled(a, ctl, "large")
            for dark in (True, False):
                ok, seen = told_first(a, lambda: a.inspect.call("appearance", dark=dark), "set_appearance", int(dark))
                on = (a.inspect.call("window").get("drawnOn") or {}).get("on") or ""
                check(f"{tag}.{'dark' if dark else 'light-again'}", ok and on.startswith(painter), dict(seen, drawn_on=on))
        except Exception as e:  # noqa: BLE001
            check(f"{tag}.ran", False, repr(e))
        finally:
            if a:
                a.stop()
            stop(comp, log, log_path, f"compositor-order-{painter}.log")


def run_framed(work):
    """T828: a window in the compositor's own frame says that it is dark, which the frame follows."""
    name = "kit-shape-framed"
    comp, log, log_path, rt, ctl = start(1, work, name)
    a = None
    try:
        a = open_app(42, rt, name, extra_env={"WAYLAND_DEBUG": "client"}, args=())
        w = wait_for(lambda: the_window(ctl), 10)
        time.sleep(0.5)
        said = [r for r in requests(a.err_path) if "rouge_window_shape" in r]
        check("shape.framed.light", w and w.get("decorated") is True and not said and (w.get("shape") or {}).get("dark", False) is False, {"window": w, "said": said[:4]})
        shape = lambda: (the_window(ctl) or {}).get("shape") or {}
        for dark in (True, False):
            ok, seen = told_first(a, lambda: a.inspect.call("appearance", dark=dark), "set_appearance", int(dark))
            now = wait_for(lambda: shape() if shape().get("dark") is dark else None, 5) or shape()
            check(f"shape.framed.{'dark' if dark else 'light-again'}", ok and now.get("dark") is dark and not now.get("radius") and the_window(ctl).get("decorated") is True,
                  dict(seen, shape=now))
    except Exception as e:  # noqa: BLE001
        check("shape.framed.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, "compositor-framed.log")


def run_elsewhere():
    """The session's compositor, which has no shape protocol: the window as before."""
    a = None
    try:
        a = App(bundle=BUNDLE, size=APP_SIZE, n=30, painter="cpu", cwd=KIT, args=("--title-bar", "hidden"))
        a.wait_first_frame(30)
        a.wait_sockets()
        r = a.inspect.call("window")
        lines = [l.strip() for l in open(a.err_path, errors="replace") if "shape probe" in l]
        check("shape.elsewhere.unchanged", r.get("shaped") is False and r.get("frameless") is False and not lines,
              {"window": r, "lines": lines})
    except Exception as e:  # noqa: BLE001
        check("shape.elsewhere.ran", False, repr(e))
    finally:
        if a:
            a.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("shape.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED shape: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    if not os.path.exists(BUNDLE):
        check("shape.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-shape-", dir="/tmp")
    try:
        for scale in (1, 2):
            run(scale, work)
        run_titled(work)
        run_probe(work)
        run_order(work)
        run_framed(work)
        run_elsewhere()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
