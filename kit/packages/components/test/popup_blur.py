#!/usr/bin/env python3
"""The blur behind a menu that leaves its window (T1529; docs/proposals/overlay-surfaces.md, section
8): our compositor draws it behind the menu's popup, told by the app through `rouge_material_v1`.

Our compositor, headless with its test input, at scale 1 and 2. Behind, a window of narrow red and
blue stripes (test/app/overlaySurfaces.tsx with APP_STRIPES); in front of it the menus' window, its
menus in popups (KIT_OVERLAY_SURFACES=1). What a menu shows over the stripes is read from the
output's picture, along a line in its padding, past its window's edge:

- `bare`: the stripes, no menu there;
- `sharp`: the menu's translucent tint over stripes nothing blurred: never allowed;
- `blurred`: the tint over blurred stripes, which keeps their color;
- `opaque`: the menu painted opaque.

Each line is asserted to be bare before its menu opens: it is over the stripes and nothing covers it.

- `<tag>.<menu>.first`: the menu, a context menu, its submenu and a select's list, each blurred in
  every picture from the first that shows it, with its content whole from that one;
- `<tag>.off`: the compositor's blur turned off with the menu open: it is painted opaque, and no
  picture after that has the stripes; `<tag>.on`: turned on again, blurred again;
- `<tag>.off-first`: opened with the blur off: opaque from the first picture;
- `<tag>.leaving`, `<tag>.leaving-at-once`: the picture the compositor fades out of a menu closed at
  rest, or at once after its first picture, held at its start, keeps the blur, and that menu is the
  one picture leaving;
- `<tag>.grows`: rows added while open: no picture shows the new part sharp;
- `fitted.scale-<s>.<menu>`: at 1.5 and 2, a menu, a select's list and a submenu open at the size
  they keep; `rescaled.menu`: the scale changed under an app that runs, its open menu is dismissed
  and the next one opens at the size it keeps;
- `wire.*`, from the app's own requests (WAYLAND_DEBUG=client): a popup's rectangle is told before
  its first buffer; told again when the menu grows; our object is destroyed before the popup's
  surface, unless the compositor dismissed the popup, and nothing else is asked of it after; for a
  menu chosen from, closed by Escape, by a press on its window or on the desktop, and by its window
  closing with it open;
- `flick`: a finger's flick in a list in a popover's popup goes on after the lift;
- `gone`: the compositor killed with a menu open: the app ends as with no menu (status 1, T1522).

Pictures of each, and of the same menu drawn in its window, are kept in tests/results/popup-blur/.
Not as a part (no OS_PART): also the press to the menu's first frame with the blur and without.

    python3 packages/components/test/popup_blur.py   # after building test/app/overlaySurfaces.tsx"""
import os, re, signal, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
import overlay_surfaces as menus  # noqa: E402
from verdicts import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import png_rows  # noqa: E402
from shape import REQUEST, OBJECT  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "popup-blur")
SCREEN = (1200, 900)
BEHIND = "800x800"
PART = os.environ.get("OS_PART") == "1"
TRIES = int(os.environ.get("OS_TRIES", "20"))
PAINTER = os.environ.get("OS_PAINTER", "cpu")
# Past the app's own wait before its rows change (overlaySurfaces.tsx, LONGER_AFTER_MS).
LONGER_S = 1.8


class Scene:
    """Our compositor, the striped window, and the menus' window in front of it."""

    def __init__(self, work, name, scale=1, dark=False, hidden=False, surfaces=True, debug=False, menu_env=None):
        self.scale, self.name = scale, name
        rt = os.path.join(work, name)
        os.mkdir(rt, 0o700)
        env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("NOTIFY_SOCKET", None)
        self.log_path = os.path.join(rt, "compositor.log")
        self.log = open(self.log_path, "w")
        self.comp = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", f"{round(SCREEN[0] * scale)}x{round(SCREEN[1] * scale)}", "--scale", str(scale), "--renderer", "pixman",
             "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "none"], cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self.ctl = os.path.join(rt, name + ".control")
        self.apps = []
        if not wait_for(lambda: os.path.exists(self.ctl), 15):
            raise RuntimeError("the compositor did not start: " + open(self.log_path, errors="replace").read()[-1500:])
        base = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name}
        self.behind = self.open(dict(base, APP_STRIPES="1", KIT_OVERLAY_SURFACES="0"), BEHIND, 0)
        more = dict({"WAYLAND_DEBUG": "client"} if debug else {}, **(menu_env or {}))
        self.a = self.open(dict(base, KIT_OVERLAY_TRACE="1", KIT_OVERLAY_SURFACES="1" if surfaces else "0", **more), menus.WINDOW, 1,
                           ("--title-bar", "hidden") if hidden else ())
        self.a.surfaces = surfaces
        for app in (self.behind, self.a):
            app.inspect.call("appearance", dark=dark)
        menus.settle(self.a)
        ws = [w for w in ask(self.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
        self.w = next(w for w in ws if round(w["width"]) == 360)
        self.under = next(w for w in ws if round(w["width"]) == 800)

    def open(self, env, size, n, args=()):
        token = ask(self.ctl, {"cmd": "test_token"})["token"]
        a = App(bundle=menus.BUNDLE, size=size, n=n, painter=PAINTER, cwd=KIT, env=dict(env, XDG_ACTIVATION_TOKEN=token), args=args)
        self.apps.append(a)
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        return a

    def end(self):
        for app in reversed(self.apps):
            try:
                app.stop()
            except Exception:  # noqa: BLE001
                pass
        self.comp.send_signal(signal.SIGTERM)
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        self.log.close()
        os.makedirs(OUT, exist_ok=True)
        with open(os.path.join(OUT, f"{self.name}.app.err"), "w") as f:
            f.write(open(self.a.err_path, errors="replace").read()[-200000:])

    def material(self, on):
        r = ask(self.ctl, {"cmd": "set_material", "on": on})
        if not r.get("ok", True):
            raise RuntimeError(f"set_material: {r}")

    def picture(self, what):
        os.makedirs(OUT, exist_ok=True)
        with open(os.path.join(OUT, f"{self.name}-{what}.png"), "wb") as f:
            f.write(ask(self.ctl, {"cmd": "picture"})["png"])

    def line_of(self, r):
        """A line in the padding at the bottom of the menu at `r` (screen points), where it is over
        the stripes and not over its own window: (x0, x1, y), or None."""
        x0, x1, y = r[0] + 14, r[0] + r[2] - 14, r[1] + r[3] - 2
        w, u = self.w, self.under
        if y <= w["y"] + w["height"]:
            x0 = max(x0, w["x"] + w["width"] + 1)
        x0, x1 = max(x0, u["x"]), min(x1, u["x"] + u["width"])
        return (x0, x1, y) if x1 - x0 >= 24 and u["y"] < y < u["y"] + u["height"] else None

    def read(self, line):
        """What the output shows along `line`, and the numbers behind that."""
        x0, x1, y = line
        s = self.scale
        rect = [round(x0 * s), round(y * s), round((x1 - x0) * s), 1]
        row = png_rows(ask(self.ctl, {"cmd": "picture", "rect": rect})["png"])[0]
        px = [row[i:i + 3] for i in range(0, len(row), 4)]
        step = max(max(abs(p[k] - q[k]) for k in range(3)) for p, q in zip(px, px[1:]))
        tint = sum(p[0] - p[1] for p in px) / len(px)
        state = "bare" if step > 150 else "sharp" if step > 12 else "blurred" if tint > 8 else "opaque"
        return state, (step, round(tint, 1))

    def wait_state(self, line, want, timeout=6):
        wait_for(lambda: self.read(line)[0] == want, timeout, 0.02)
        return self.read(line)

    def at_rest(self):
        """Until the compositor has drawn no frame for a tenth of a second."""
        last = [None]

        def is_still():
            was, last[0] = last[0], ask(self.ctl, {"cmd": "frames"})["frames"]["drawn"]
            return was == last[0]
        wait_for(is_still, 3, 0.1)

    def watch(self, line, act, seconds=0.5):
        """`act`, then every picture's reading from the first that is not bare, for `seconds`."""
        # Not until the last menu's fading picture has gone: the line is bare as `act` is made.
        before = self.wait_state(line, "bare")
        if before[0] != "bare":
            return [("not-bare-before", before[1])]
        act()
        got, first, end = [], None, time.time() + 6
        while time.time() < end:
            s = self.read(line)
            if first is None and s[0] != "bare":
                first = time.time()
                end = first + seconds
            if first is not None:
                got.append(s)
        return got


def states(got):
    return sorted({s for s, _ in got})


def few(got):
    """Readings without their repeats, for a line."""
    return [g for i, g in enumerate(got) if i == 0 or g[0] != got[i - 1][0]][:8]


def placed_rect(sc, id):
    p = menus.placed(sc.a, id)
    return [sc.w["x"] + p["x"], sc.w["y"] + p["y"], p["w"], p["h"]] if p else None


def new_id(sc, before, n=1):
    wait_for(lambda: len([i for i in menus.opened_ids(sc.a) if i not in before]) >= n, 5, 0.01)
    new = [i for i in menus.opened_ids(sc.a) if i not in before]
    if len(new) < n:
        return None
    wait_for(lambda: menus.placed(sc.a, new[n - 1]), 5, 0.01)
    menus.settle(sc.a)
    return new[n - 1]


def click_node(sc, id):
    b = find(sc.a.tree(), id)["bounds"]
    menus.click(sc.ctl, sc.w["x"] + b[0] + b[2] / 2, sc.w["y"] + b[1] + b[3] / 2)


def right_click(sc, at):
    for state in ("press", "release"):
        r = ask(sc.ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state, "button": 273})
        if not r.get("ok", True):
            raise RuntimeError(f"test_button: {r}")


def context_point(sc):
    return (sc.w["x"] + sc.w["width"] - 40, sc.w["y"] + sc.w["height"] / 2 + 20)


def close_all(sc):
    menus.close_all(sc.a, sc.ctl)


def learn(sc, open_it):
    """Opens a menu once to know where it goes: its rect on screen, then closed."""
    before = set(menus.opened_ids(sc.a))
    n = open_it()
    id = new_id(sc, before, n or 1)
    r = id and placed_rect(sc, id)
    time.sleep(0.1)
    close_all(sc)
    return r


def open_menu(sc):
    click_node(sc, "edge")


def open_select(sc):
    click_node(sc, "edge-select")


def open_context(sc):
    right_click(sc, context_point(sc))


def arm_submenu(sc):
    """The context menu, open, with the keys on its first item, which has the submenu: a key opens
    it, where a pointer would have to be led to an item whose place is in a popup."""
    before = set(menus.opened_ids(sc.a))
    open_context(sc)
    new_id(sc, before)
    menus.key(sc.ctl, menus.DOWN)
    menus.settle(sc.a)


def open_submenu(sc):
    arm_submenu(sc)
    menus.key(sc.ctl, menus.RIGHT)
    return 2


def is_whole(got):
    """Every reading is the last one: the menu's content did not fade in."""
    return bool(got) and all(s == got[-1][0] and abs(n[1] - got[-1][1][1]) <= 4 for s, n in got)


def first(sc, tag, name, open_it, prepare=None, act=None):
    """The menu `name`: blurred from the first picture that shows it. `open_it` opens it all; where that is in steps, `prepare` and then `act`, whose frame is the one watched."""
    r = learn(sc, lambda: open_it(sc))
    line = r and sc.line_of(r)
    if not line:
        check(f"{tag}.{name}.first", False, {"no line over the stripes for": r, "window": sc.w, "behind": sc.under})
        return None
    sc.wait_state(line, "bare")
    if prepare:
        prepare()
    got = sc.watch(line, act or (lambda: open_it(sc)))
    check(f"{tag}.{name}.first", states(got) == ["blurred"] and is_whole(got), {"seen": few(got), "n": len(got), "menu": r, "last": got[-1:]})
    return line


def sizes(sc, open_it, n):
    """Opens what `open_it` does, `n` popups, and gives their ids."""
    before = set(menus.opened_ids(sc.a))
    open_it(sc)
    new_id(sc, before, n)
    return [i for i in menus.opened_ids(sc.a) if i not in before]


def told(sc, id, word):
    """The sizes of popup `id` in the app's trace: `fitted`, what it opened at; `resized`, after."""
    said = menus.lines(sc.a, f"overlay-step id={id} {'opened' if word == 'fitted' else word}")
    return [l.split(f"{word}=")[1].split()[0] for l in said]


def fitted(work, scale):
    """A popup is fitted at the display's scale: it opens at the size it keeps (T1560)."""
    sc = Scene(work, f"fitted-{round(scale * 100)}", scale)
    try:
        for name, open_it, n in (("menu", open_menu, 1), ("select", open_select, 1), ("submenu", open_submenu, 2)):
            ids = sizes(sc, open_it, n)
            seen = [(told(sc, i, "fitted"), told(sc, i, "resized")) for i in ids]
            check(f"fitted.scale-{scale}.{name}", len(ids) == n and all(f and not r for f, r in seen), seen)
            close_all(sc)
    finally:
        sc.end()


def rescaled(work):
    """The scale changed under an app that runs: our compositor dismisses its menu (scale.rs), and
    the next one opens at the size it keeps."""
    sc = Scene(work, "rescaled", 1)
    try:
        sizes(sc, open_menu, 1)
        r = ask(sc.ctl, {"cmd": "set_scale", "scale": 2})
        if not r.get("ok", True):
            raise RuntimeError(f"set_scale: {r}")
        shut = wait_for(lambda: not menus.is_open(sc.a), 3, 0.05)
        menus.settle(sc.a)
        # The screen has half the points it had: the window is where the compositor put it now.
        ws = [w for w in ask(sc.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
        sc.w = next(w for w in ws if round(w["width"]) == 360)
        ids = sizes(sc, open_menu, 1)
        seen = [(told(sc, i, "fitted"), told(sc, i, "resized")) for i in ids]
        check("rescaled.menu", bool(shut) and len(ids) == 1 and all(f and not r for f, r in seen), {"shut": shut, "next": seen, "window": sc.w})
    finally:
        sc.end()


def pictures(work, scale, dark, hidden):
    tag = f"blur.scale-{scale}.{'dark' if dark else 'light'}{'.hidden-bar' if hidden else ''}"
    sc = Scene(work, tag.replace(".", "-"), scale, dark, hidden)
    try:
        line = first(sc, tag, "menu", open_menu)
        if line:
            sc.picture("menu")
            sc.material(False)
            off = []
            wait_for(lambda: off.append(sc.read(line)) or off[-1][0] == "opaque", 6, 0.01)
            after = [sc.read(line) for _ in range(5)]
            sc.picture("menu-off")
            check(f"{tag}.off", states(after) == ["opaque"], {"on the way": few(off), "after": few(after)})
            sc.material(True)
            on = sc.wait_state(line, "blurred")
            check(f"{tag}.on", on[0] == "blurred", on)
            close_all(sc)

            sc.material(False)
            got = sc.watch(line, lambda: open_menu(sc))
            check(f"{tag}.off-first", states(got) == ["opaque"] and is_whole(got), {"seen": few(got), "n": len(got), "last": got[-1:]})
            close_all(sc)
            sc.material(True)

            # Closed at once after its first picture, and after it has rested (T1560).
            for name, is_rested in (("leaving-at-once", False), ("leaving", True)):
                # A popup still fading out is held too, at full strength, under the next menu, which
                # then shows that and not the stripes: none is left before the menu that is judged.
                wait_for(lambda: not ask(sc.ctl, {"cmd": "leaving"})["leaving"]["leaving"], 3, 0.02)
                open_menu(sc)
                opened = sc.wait_state(line, "blurred")
                made = ask(sc.ctl, {"cmd": "leaving"})["leaving"]["stats"]["made"]
                if is_rested:
                    sc.at_rest()
                ask(sc.ctl, {"cmd": "hold_leaving", "ms": 0})
                start, at = time.time(), []
                menus.key(sc.ctl, menus.ESC)
                wait_for(lambda: not menus.is_open(sc.a), 3)
                at.append(round(time.time() - start, 3))
                menus.settle(sc.a)
                at.append(round(time.time() - start, 3))
                # The app's tree is without the menu before the compositor has its popup destroyed.
                wait_for(lambda: ask(sc.ctl, {"cmd": "leaving"})["leaving"]["stats"]["made"] > made or sc.read(line)[0] == "bare", 3, 0.02)
                at.append(round(time.time() - start, 3))
                held = sc.read(line)
                told = ask(sc.ctl, {"cmd": "leaving"})["leaving"]
                ask(sc.ctl, {"cmd": "hold_leaving", "ms": None})
                check(f"{tag}.{name}", opened[0] == "blurred" and len(told["leaving"]) == 1 and told["stats"]["made"] == made + 1 and held[0] == "blurred",
                      {"open": opened, "before": made, "held": held, "leaving": told, "shut, settled, destroyed at": at})
                wait_for(lambda: sc.read(line)[0] == "bare", 3, 0.02)

        close_all(sc)
        first(sc, tag, "select", open_select)
        close_all(sc)
        first(sc, tag, "context", open_context)
        close_all(sc)
        first(sc, tag, "submenu", open_submenu, prepare=lambda: arm_submenu(sc), act=lambda: menus.key(sc.ctl, menus.RIGHT))
        close_all(sc)
        for name, open_it in (("select", open_select), ("submenu", open_submenu)):
            before = set(menus.opened_ids(sc.a))
            new_id(sc, before, open_it(sc) or 1)
            time.sleep(0.2)
            sc.picture(name)
            close_all(sc)

        # Rows added while it is open: where the longer menu reaches, bare or blurred, never sharp.
        sc.a.inspect.act("longer")
        time.sleep(LONGER_S)
        r = learn(sc, lambda: open_menu(sc))
        line = r and sc.line_of(r)
        sc.a.inspect.act("longer")
        time.sleep(LONGER_S)
        sc.wait_state(line, "bare") if line else None
        sc.a.inspect.act("longer")
        t0 = time.time()
        open_menu(sc)
        got = []
        while line and time.time() < t0 + 3.5:
            got.append(sc.read(line))
        check(f"{tag}.grows", bool(line) and got and got[0][0] == "bare" and got[-1][0] == "blurred" and "sharp" not in states(got) and "opaque" not in states(got),
              {"seen": few(got), "n": len(got), "menu": r})
        sc.picture("grown")
        close_all(sc)
    finally:
        sc.end()


def in_window(work, scale, dark):
    """The same menu drawn in its window, to look at beside the popup's."""
    sc = Scene(work, f"window-scale-{scale}-{'dark' if dark else 'light'}", scale, dark, surfaces=False)
    try:
        open_menu(sc)
        wait_for(lambda: menus.is_open(sc.a), 3)
        menus.settle(sc.a)
        time.sleep(0.3)
        sc.picture("menu")
    finally:
        sc.end()


def popups_of(err):
    """What the app's own requests say of its popups, in order: for each, its surface's events."""
    popups, surface_of, live, of_material, by_popup, last_gone = [], {}, {}, {}, {}, None
    for line in open(err, errors="replace"):
        m = REQUEST.search(line)
        if not m:
            # The renderer's own dismissal (a press it saw outside the popup): said once it is done.
            if line.startswith("kit: overlay-dismissed") and last_gone:
                last_gone["dismissed"] = True
            done = re.search(r"(xdg_popup[@#]\d+)\.popup_done", line)
            if done and done.group(1).replace("@", "#") in by_popup:
                by_popup[done.group(1).replace("@", "#")]["dismissed"] = True
            continue
        kind, id_, what, args = m.groups()
        me, named = f"{kind}#{id_}", [f"{k}#{i}" for k, i in OBJECT.findall(args)]
        if what == "get_xdg_surface" and len(named) == 2:
            surface_of[named[0]] = named[1]
        elif what == "get_popup" and me in surface_of:
            p = {"events": [], "dismissed": False, "material": None, "destroyed": False}
            popups.append(p)
            live[surface_of[me]] = by_popup[named[0]] = p
        elif what == "get_material" and len(named) == 2:
            of_material[named[0]] = live.get(named[1])
            if live.get(named[1]):
                live[named[1]]["material"] = named[0]
                live[named[1]]["events"].append("made")
        elif kind == "rouge_material_v1" and of_material.get(me):
            p = of_material[me]
            p["events"].append("late" if p["destroyed"] and what != "destroy" else what)
        elif me in live and what in ("attach", "commit", "destroy"):
            p = live[me]
            if what == "attach" and not args.startswith(("nil", "null", "wl_buffer#0")):
                p["events"].append("buffer")
            elif what == "commit":
                p["events"].append("commit")
            elif what == "destroy":
                p["events"].append("surface-destroy")
                p["destroyed"] = True
                last_gone = p
                del live[me]
    return popups


def told_first(events):
    """Told before the first commit that has a buffer."""
    at = events.index("commit", events.index("buffer"))
    return "set_rects" in events[:at]


def let_go_first(p):
    e = p["events"]
    if "late" in e:
        return False
    if p["dismissed"]:
        return "destroy" in e
    return "destroy" in e and "surface-destroy" in e and e.index("destroy") < e.index("surface-destroy")


def wire(work):
    sc = Scene(work, "wire", debug=True)
    try:
        def opened():
            before = set(menus.opened_ids(sc.a))
            open_menu(sc)
            new_id(sc, before)
            time.sleep(0.15)

        def closed():
            wait_for(lambda: not menus.is_open(sc.a), 3)
            menus.settle(sc.a)

        def chosen():
            menus.key(sc.ctl, menus.DOWN)
            menus.settle(sc.a)
            menus.key(sc.ctl, menus.ENTER)

        # Chosen from, Escape, a press on its window, a press on the desktop.
        for close in (chosen, lambda: menus.key(sc.ctl, menus.ESC), lambda: click_node(sc, "behind"),
                      lambda: menus.click(sc.ctl, 20, SCREEN[1] - 20)):
            opened()
            close()
            closed()
        # A press on the desktop left the window inactive: pressed again where it has no control.
        menus.click(sc.ctl, sc.w["x"] + sc.w["width"] / 2, sc.w["y"] + sc.w["height"] - 12)
        menus.settle(sc.a)
        sc.a.inspect.act("longer")
        opened()
        time.sleep(LONGER_S)
        menus.settle(sc.a)
        menus.key(sc.ctl, menus.ESC)
        closed()
        opened()
        r = ask(sc.ctl, {"cmd": "close", "id": sc.w["id"]})
        if not r.get("ok", True):
            raise RuntimeError(f"close: {r}")
        wait_for(lambda: sc.a.p.poll() is not None, 8)
        status = sc.a.p.poll()
        popups = popups_of(sc.a.err_path)
        seen = [{"dismissed": p["dismissed"], "events": squeeze(p["events"])} for p in popups]
        # Six openings, and one more each time a dismissed menu is opened again for the moment
        # before the app has closed it (popups.rs, `sync`), which the trace does not say.
        # One gone before its first buffer showed nothing: it is not one of the six, nor judged on
        # when its rectangle was told.
        drawn = [p for p in popups if "buffer" in p["events"]]
        check("wire.counted", len(drawn) >= 6 and all(p["material"] for p in popups), {"popups": len(popups), "seen": seen})
        check("wire.told-first", bool(drawn) and all(told_first(p["events"]) for p in drawn), seen)
        again = max((p["events"].count("set_rects") for p in popups), default=0)
        check("wire.told-again", again >= 2, {"most told of one popup": again, "seen": seen})
        check("wire.let-go-first", bool(popups) and all(let_go_first(p) for p in popups), seen)
        errors = [l.strip()[:200] for l in open(sc.a.err_path, errors="replace") if re.search(r"protocol error|wl_display[@#]1\.error", l, re.I)]
        check("wire.ended", status == 0 and not errors, {"status": status, "errors": errors[:5]})
    finally:
        sc.end()


def squeeze(events):
    """Events with runs of the same buffer and commit said once."""
    out = []
    for e in events:
        if out[-2:] == ["buffer", "commit"] and e == "buffer":
            del out[-2:]
        out.append(e)
    return out[:24]


def gone(work):
    sc = Scene(work, "gone")
    try:
        before = set(menus.opened_ids(sc.a))
        open_menu(sc)
        new_id(sc, before)
        time.sleep(0.2)
        sc.comp.kill()
        wait_for(lambda: sc.a.p.poll() is not None, 10)
        check("gone", sc.a.p.poll() == 1, {"status": sc.a.p.poll(), "log": menus.lines(sc.a, "kit:")[-4:]})
    finally:
        sc.end()


def flick(work):
    """A finger's flick in a list that scrolls in a popup: it goes on after the lift."""
    sc = Scene(work, "flick", menu_env={"APP_SCROLL": "1"})
    try:
        before = set(menus.opened_ids(sc.a))
        open_menu(sc)
        r = placed_rect(sc, new_id(sc, before))
        ask(sc.ctl, {"cmd": "test_motion", "x": r[0] + r[2] / 2, "y": r[1] + r[3] / 2})
        time.sleep(0.3)

        def at():
            return find(sc.a.tree(), "rows")["bounds"][1]

        start = at()
        for _ in range(8):
            ask(sc.ctl, {"cmd": "test_scroll", "source": "finger", "dy": 14.0, "time_us": int(time.monotonic() * 1e6)})
            time.sleep(0.008)
        ask(sc.ctl, {"cmd": "test_scroll", "source": "finger", "dy": 0.0, "time_us": int(time.monotonic() * 1e6)})
        time.sleep(0.1)
        lifted = at()
        time.sleep(0.8)
        later = at()
        sc.picture("list")
        check("flick.moves", start - lifted > 20, {"rows' top": [start, lifted, later]})
        check("flick.glides", lifted - later > 40, {"rows' top": [start, lifted, later]})
    finally:
        sc.end()


def price(work):
    """From the press to the menu's first frame, with the blur offered and not, the same app."""
    sc = Scene(work, "price")
    try:
        got = {True: [], False: []}
        for turn in range(TRIES + 2):
            for on in (True, False) if turn % 2 else (False, True):
                sc.material(on)
                time.sleep(0.15)
                menus.settle(sc.a)
                ms, _ = menus.open_menu(sc.a, sc.ctl, sc.w)
                if ms is not None and turn >= 2:
                    got[on].append(ms)
                menus.close_menu(sc.a, sc.ctl)
                time.sleep(0.3)
        for on, times in got.items():
            print(f"MEASURE blur.price.{'blurred' if on else 'opaque'} ({PAINTER}): median {statistics.median(times):.1f} ms, "
                  f"min {min(times):.1f}, max {max(times):.1f}, n {len(times)}", flush=True)
    finally:
        sc.end()


def main():
    if not os.path.exists(COMPOSITOR):
        print("UNJUDGED blur: SKIPPED, no compositor's binary", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="kit-blur-") as work:
        runs = [(f"blur.scale-{s}.{'dark' if d else 'light'}", lambda s=s, d=d, h=h: pictures(work, s, d, h))
                for s, d, h in ((1, False, False), (1, True, True), (2, False, True), (2, True, False))]
        runs += [(f"window.scale-{s}.dark-{d}", lambda s=s, d=d: in_window(work, s, d)) for s in (1, 2) for d in (False, True)]
        runs += [(f"fitted.scale-{s}", lambda s=s: fitted(work, s)) for s in (1.5, 2)]
        runs += [("rescaled", lambda: rescaled(work))]
        runs += [("wire", lambda: wire(work)), ("gone", lambda: gone(work)), ("flick", lambda: flick(work))]
        if not PART:
            runs.append(("price", lambda: price(work)))
        only = os.environ.get("BLUR_ONLY")
        for name, run in runs:
            if only and not re.search(only, name):
                continue
            try:
                run()
            except Exception as e:  # noqa: BLE001
                check(f"{name}.ran", False, {"error": repr(e)[:600]})
    print(f"{'PASS' if not failures else 'FAIL'}: {len(failures)} failed", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
