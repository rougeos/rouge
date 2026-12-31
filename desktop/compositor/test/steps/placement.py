"""No sequence of events loses a window (T122, D172).

Screens come, go, change size, scale and side, and leave while dark; windows are moved, resized, minimized,
zoomed, in full screen, on other desktops, and held by a drag or by Move Window meanwhile; the dock hides and
the lock comes over all of it: in an order that is random and the same for a seed. After each event, at rest:

- every window is on a desktop that there is;
- `REACH` points of its bar (of its top, for one without our bar) can be pressed on some screen, not behind
  the menu bar or the dock; one in full screen covers a screen;
- at a sequence's end every minimized window has come back to such a place, and every other mode is left.

A sequence that fails is made shorter by leaving events out for as long as it still fails, and is printed with
what each event did. `--seeds FROM-TO` goes through these seeds in place of the usual ones.

A screen cannot be turned or put elsewhere by a person yet: one that turns is one whose width and height change
places, and one changes its side when one left of it goes or changes its size."""
import json
import os
import random
import socket
import time

SECONDS = (60, 0)  # pixman and gles on a hosted runner, as the check prints them

DOCK, MENU_BAR = "org.rouge.Shell.dock", "org.rouge.Shell.bar"
DOCK_SIZE = 400, 50
# What there is to press of every window (mode.rs, MOVE_REACH), a server frame's bar, and how much of its height
# is enough to press.
REACH, BAR, ENOUGH = 40, 32, 16
# The kernel's numbers.
ESCAPE, CTRL, LEFT, RIGHT, META = 1, 29, 105, 106, 125
# An edge's bits, as the protocol has them.
TOP, BOTTOM, START, END = 1, 2, 4, 8
EDGES = [TOP, BOTTOM, START, END, TOP | START, BOTTOM | START, TOP | END, BOTTOM | END]
SCREENS = [(800, 600), (640, 480), (1024, 640), (480, 800), (1280, 720), (600, 1024)]
SCALES = [1, 1.25, 1.5, 2]
SCREENS_MAX, DESKTOPS_MAX = 3, 5
APPS = "ABCDE"
# A second of the times of a screen that goes dark, in milliseconds: dark after 30, and 10 to come back.
SECOND_MS = 50
SEEDS, EVENTS = range(1, 9), 40
# How long a sequence that fails is made shorter, in seconds.
SHORTER = 90

# How often each comes.
OFTEN = {
    "open": 5, "close": 2, "dialog": 2, "close_dialog": 1, "own_size": 4, "own_mode": 3, "zoom": 1, "minimize": 3, "bring": 3,
    "move": 7, "resize": 7, "hold": 4, "take": 2, "motion": 6, "drop": 4, "carry": 2, "escape": 1,
    "add_screen": 5, "remove_screen": 4, "set_screen": 4, "scale": 4, "dark": 1,
    "add_desktop": 2, "go": 3, "dock_hides": 2, "lock": 2, "unlock": 3,
}

# Faults that were found, each by the sequence that shows it: an event's numbers are as in `events`. And the
# side of the window that the last event leaves where it was, for an edge that a person moves.
FRAMED, OWN = ("open", [0, 0.3, 0.3, 0]), ("open", [0, 0.3, 0.3, 0.9])
TO_LEFT, TO_RIGHT = ("move", [0, 0, 0.5, 0.69]), ("move", [0, 1, 0.5, 0.31])
FOUND = {
    # (At once, by its corner: pulled slowly it is held at the bar's edge anyway, align.rs.)
    "its top edge is pulled under the menu bar": ([FRAMED, ("move", [0, 0.5, 0, 0.1])], "bottom"),
    "its top edge is pushed down behind the dock": ([FRAMED, ("own_size", [0, 0.5, 1]), ("resize", [0, 0, 0.5, 1])], "bottom"),
    "it hangs over the left side and its right edge is pushed there": ([FRAMED, TO_LEFT, ("resize", [0, 0.4, 0, 0.5])], "left"),
    "it hangs over the right side and its left edge is pushed there": ([OWN, TO_RIGHT, ("resize", [0, 0.3, 1, 0.5])], "right"),
    "it hangs over the left side and its app makes it smaller": ([OWN, TO_LEFT, ("own_size", [0, 0, 0.5])], None),
    # (To the other screen, and then up it: the first of the two stops at the first screen's bar.)
    "it is at the top of a screen that becomes the main one":
        ([OWN, ("add_screen", [0, 0]), ("move", [0, 0.69, 0.5, 0.31]), ("move", [0, 0.69, 0, 0.31]), ("remove_screen", [0])], None),
    "it is at the bottom as the dock comes back": ([OWN, ("dock_hides", []), ("move", [0, 0.4, 1, 0.31]), ("dock_hides", [])], None),
    "it is dragged down behind the dock": ([FRAMED, ("move", [0, 0.4, 1, 0.31])], None),
}


def events(seed):
    """What is asked for, each with four numbers from 0 to 1 that say of what and how: so that an event means
    something whichever of those before it are left out."""
    pick = random.Random(seed)
    names = pick.choices(list(OFTEN), OFTEN.values(), k=EVENTS)
    return [("open", [0, 0.3, 0.3, 0]), ("open", [0, 0.5, 0.4, 0.9])] + [(n, [round(pick.random(), 3) for _ in range(4)]) for n in names] + [("end", [])]


def nth(some, r):
    return some[min(int(r * len(some)), len(some) - 1)] if some else None


def far(r, low, high):
    """A place from `low` to `high`, often one of the two."""
    return low if r < 0.3 else high if r > 0.7 else low + (r - 0.3) / 0.4 * (high - low)


def overlap(a, b):
    x, y = max(a[0], b[0]), max(a[1], b[1])
    return x, y, max(0, min(a[0] + a[2], b[0] + b[2]) - x), max(0, min(a[1] + a[3], b[1] + b[3]) - y)


class World:
    """A desktop with a menu bar, a dock and apps, and what a person, an app or a cable does to it. An event
    says what it did, or None if there was nothing to do it to."""

    def __init__(self, hc, renderer, target, rt):
        self.hc, self.target, self.rt = hc, target, rt
        folder, self.home = os.path.join(rt, "shell.d"), os.path.join(rt, "home")
        for d in (folder, self.home):
            os.makedirs(d, 0o700)
        self.goes_dark(False)
        probe, listeners = os.path.abspath(os.path.join(target, "examples", "probe-client")), []
        for name, more in (("dock", f"dock = {DOCK}\n"), ("bar", "")):
            path = os.path.join(rt, name + ".sock")
            listeners.append(socket.socket(socket.AF_UNIX, socket.SOCK_STREAM))
            listeners[-1].bind(path)
            listeners[-1].listen(1)
            with open(os.path.join(folder, name + ".shell"), "w") as f:
                f.write(f"command = {probe} --connect {path}\nfeed = yes\n{more}")
        self.apps, self.pieces = {}, []
        self.held = None  # "drag" or "dock"
        self.is_locked = self.is_bare = self.is_hiding = False
        self.serial = 0
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": self.home, "ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS": str(SECOND_MS)}
        self.comp, self.ctl, self.env, self.log = hc.start(renderer, target, rt, "wayland-placement", env, ("--shell-folders", folder))
        try:
            self.pieces = [hc.ShellProbe(l) for l in listeners]
            self.dock, bar = self.pieces
            bar(f"layer {MENU_BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
            self.dock(f"layer {DOCK} top {DOCK_SIZE[0]} {DOCK_SIZE[1]} 222222 anchor=b exclusive={DOCK_SIZE[1]} keyboard=none")
            assert hc.wait_for(lambda: self.screens()[0]["usable"] == [0, 28, 800, 522], 5), "the bar and the dock are not there"
        except BaseException:
            self.close()
            raise
        finally:
            for l in listeners:
                l.close()

    def close(self):
        for p in [a["p"] for a in self.apps.values()] + self.pieces:
            p.close()
        self.hc.stop(self.comp, self.log)

    # What there is.

    def ask(self, cmd, **more):
        return self.hc.told_to(self.ctl, {"cmd": cmd, **more})

    def screens(self):
        return self.ask("scale")["outputs"]

    def rows(self):
        return self.ask("desktops")["rows"]

    def windows(self):
        return [w for w in self.ask("windows")["windows"] if w["mapped"]]

    def win(self, title):
        return next((w for w in self.windows() if w["title"] == title), None)

    def app(self, r, want=lambda w: True):
        """An app whose own window is such a one, and that window."""
        ws = [w for w in self.windows() if w["title"] in self.apps and want(w)]
        w = nth(ws, r)
        return (self.apps[w["title"]], w) if w else (None, None)

    def is_free(self):
        """Whether a person can press on something."""
        return not (self.held or self.is_locked or self.is_bare)

    def seen(self, w):
        """The largest part of a window that a screen shows, its bar included."""
        rect = outline(w)
        return max((overlap(rect, area(s)) for s in self.screens()), key=lambda r: r[2] * r[3])

    def point(self, rx, ry):
        areas = [area(s) for s in self.screens()]
        return far(rx, 0, max(a[0] + a[2] for a in areas) - 1), far(ry, 0, max(a[1] + a[3] for a in areas) - 1)

    def grip(self, w, r):
        """Where a window is taken: at a side, where the keys that move it resize it, or close to one and to its top, so
        that most of it can go out of sight."""
        x, y, width, height = self.seen(w)
        if r < 0.3 or r > 0.7:
            return far(r, x + 1, x + width - 2), y + height * (r * 10 % 1)
        return far(r, x + 12, x + width - 13), y + (height / 2 if r > 0.5 else BAR + 12 if w["decorated"] else 12)

    # A person's hands.

    def lit(self):
        """The first input on a dark screen only lights it."""
        if self.ask("test_idle")["screen"]["is_off"]:
            self.ask("test_motion", dx=0, dy=0)

    def button(self, x, y, state):
        self.ask("test_button", x=x, y=y, state=state)

    def moving(self, do):
        """`do` with a press moving the window under it."""
        self.ask("test_take_out", on=True)
        do()
        self.ask("test_take_out", on=False)

    def with_keys(self, do):
        for c in (CTRL, META):
            self.ask("test_key", code=c, state="press")
        do()
        for c in (META, CTRL):
            self.ask("test_key", code=c, state="release")

    def says(self, word, came):
        """The dock's word, after a press on it."""
        s = self.screens()[0]
        x, y, w, h = area(s)
        self.lit()
        for state in ("press", "release"):
            self.button(x + w / 2, y + h - DOCK_SIZE[1] / 2, state)
        self.dock("feed-write " + (json.dumps(word) + "\n").encode().hex())
        return self.hc.wait_for(came, 0.6)

    # Events: windows.

    def open(self, r):
        n = next((n for n in APPS if n not in self.apps), None)
        if n:
            size, is_framed = (130 + int(r[1] * 500), 90 + int(r[2] * 400)), r[3] < 0.7
            p = self.hc.Probe(self.target, self.env)
            self.apps[n] = {"p": p, "asked": (0, 0), "size": size, "more": []}
            p(f"toplevel {size[0]} {size[1]} {0x3355AA + 0x1F0911 * APPS.index(n):06x} app=org.example.{n}" + " server" * is_framed)
            p(f"title {n}")
            return f"{n} opens, {size[0]}x{size[1]}, {'with our bar' if is_framed else 'with a bar of its own'}"

    def close_(self, r):
        a, w = self.app(r[0])
        if a:
            self.apps.pop(w["title"])["p"].close()
            return f"{w['title']} closes"

    def dialog(self, r):
        a, w = self.app(r[0], lambda w: len(self.apps[w["title"]]["more"]) < 2)
        if a:
            self.serial += 1
            n, size, is_modal = f"{w['title']}{self.serial}", (100 + int(r[1] * 300), 80 + int(r[2] * 250)), r[3] < 0.5
            a["p"](f"d open {n} {size[0]} {size[1]} aa5533 over=main server" + " modal" * is_modal)
            a["more"].append(n)
            return f"{w['title']} opens {'a modal' if is_modal else 'a'} dialog {n}, {size[0]}x{size[1]}"

    def close_dialog(self, r):
        a, w = self.app(r[0], lambda w: self.apps[w["title"]]["more"])
        if a:
            n = a["more"].pop()
            a["p"](f"d close {n}")
            return f"the dialog {n} closes"

    def own_size(self, r):
        a, w = self.app(r[0], lambda w: w["mode"]["mode"] == "normal")
        if a:
            a["size"] = size = int(far(r[1], 60, 700)), int(far(r[2], 60, 600))
            a["p"](f"buffer {size[0]} {size[1]}")
            return f"{w['title']} makes itself {size[0]}x{size[1]}"

    def own_mode(self, r):
        a, w = self.app(r[0], lambda w: not w["minimized"])
        if a:
            how = nth(["maximize", "unmaximize", "fullscreen on", "fullscreen off"], r[1])
            a["p"](how)
            return f"{w['title']} asks: {how}"

    def zoom(self, r):
        _, w = self.app(r[0], lambda w: w["decorated"] and w["in_sight"] and not w["minimized"] and w["mode"]["mode"] != "fullscreen")
        if w and self.is_free():
            self.lit()
            for state in ("press", "release"):
                self.button(w["x"] + 56, w["y"] - 16, state)
            return f"a press on {w['title']}'s zoom button"

    def minimize(self, r):
        a, w = self.app(r[0], lambda w: not w["minimized"])
        if a:
            a["p"]("minimize")
            return f"{w['title']} is minimized: {self.win(w['title'])['minimized']}"

    def bring(self, r):
        _, w = self.app(r[0], lambda w: w["minimized"])
        if w and self.is_free() and not self.is_hiding:
            return f"{w['title']} is brought from the dock: {bool(self.says({'bring': w['id']}, lambda: not self.win(w['title'])['minimized']))}"

    def move(self, r):
        w = nth([w for w in self.windows() if w["in_sight"] and not w["minimized"]], r[0])
        if w and self.is_free():
            self.lit()
            at, to = self.grip(w, r[3]), self.point(r[1], r[2])
            self.moving(lambda: self.ask("test_drag", x=at[0], y=at[1], to_x=to[0], to_y=to[1]))
            return f"what is at {at[0]:.0f},{at[1]:.0f} is dragged to {to[0]:.0f},{to[1]:.0f} (meant: {w['title']})"

    def resize(self, r):
        w = nth([w for w in self.windows() if w["in_sight"] and not w["minimized"] and w["mode"]["mode"] == "normal"], r[0])
        if w and self.is_free():
            self.lit()
            edges, to = nth(EDGES, r[1]), self.point(r[2], r[3])
            (x, y, width, height), (sx, sy, sw, sh) = outline(w), self.seen(w)
            along = lambda low, high, first, last, middle: low + 1 if edges & first else high - 2 if edges & last else middle
            at = along(x, x + width, START, END, sx + sw / 2), along(y, y + height, TOP, BOTTOM, sy + sh / 2)
            if not (sx <= at[0] < sx + sw and sy <= at[1] < sy + sh):
                return None  # that edge is on no screen
            a = self.apps.get(w["title"])
            self.button(*at, "press")
            if a and not w["decorated"]:  # it asks for its resize itself
                a["p"]("serial")
                a["p"](f"resize {edges}")
            self.ask("test_motion", x=(at[0] + to[0]) / 2, y=(at[1] + to[1]) / 2)
            self.follow()
            self.ask("test_motion", x=to[0], y=to[1])
            self.follow()
            self.button(*to, "release")
            names = "".join(n for bit, n in ((TOP, " top"), (BOTTOM, " bottom"), (START, " left"), (END, " right")) if edges & bit)
            return f"{w['title']}'s{names} edge is dragged from {at[0]:.0f},{at[1]:.0f} to {to[0]:.0f},{to[1]:.0f}"

    # Events: a window held over what comes after.

    def hold(self, r):
        w = nth([w for w in self.windows() if w["in_sight"] and not w["minimized"]], r[0])
        if w and self.is_free():
            self.lit()
            x, y = self.grip(w, r[1])
            self.moving(lambda: self.button(x, y, "press"))
            self.held = "drag"
            return f"a drag begins at {x:.0f},{y:.0f} (meant: {w['title']})"

    def take(self, r):
        _, w = self.app(r[0], lambda w: not w["minimized"])
        if w and self.is_free() and not self.is_hiding:
            if self.says({"move": w["id"]}, lambda: self.ask("info")["grabs"]["pointer"]):
                self.held = "dock"
                return f"{w['title']} is taken by Move Window"

    def motion(self, r):
        if not self.is_bare:
            to = self.point(r[0], r[1])
            self.lit()
            self.ask("test_motion", x=to[0], y=to[1])
            return f"the pointer goes to {to[0]:.0f},{to[1]:.0f}"

    def drop(self, r):
        if self.held:
            for state in ("press", "release")[self.held == "drag":]:
                self.ask("test_button", x=0, y=0, state=state, still=True)
            self.held = None
            return "it is let go"

    def carry(self, r):
        if self.held and not self.is_locked:
            way = nth([LEFT, RIGHT], r[0])
            self.with_keys(lambda: self.ask("test_key", code=way))
            return f"the desktop {'before' if way == LEFT else 'after'} is asked for with it"

    def escape(self, r):
        if self.held:
            self.ask("test_key", code=ESCAPE)
            return "Escape"

    # Events: screens.

    def add_screen(self, r):
        if self.is_bare or len(self.screens()) < SCREENS_MAX:
            (w, h), scale = nth(SCREENS, r[0]), nth(SCALES, r[1])
            name = self.ask("test_screen_add", width=w, height=h, scale=1)["output"]
            self.is_bare = False
            if scale != 1:
                self.ask("set_scale", output=name, scale=scale, nudge=True)
            return f"the screen {name} comes, {w}x{h} at {scale}"

    def remove_screen(self, r):
        if not self.is_bare:
            names = [s["name"] for s in self.screens()]
            self.ask("test_screen_remove", output=(name := nth(names, r[0])))
            self.is_bare = len(names) == 1
            return f"the screen {name} goes" + ", the last" * self.is_bare

    def set_screen(self, r):
        if not self.is_bare:
            s, (w, h) = nth(self.screens(), r[0]), nth(SCREENS, r[1])
            if r[2] < 0.5:
                h, w = s["size"]
            self.ask("test_screen_set", output=s["name"], width=w, height=h)
            return f"the screen {s['name']} is {w}x{h}, was {s['size'][0]}x{s['size'][1]}"

    def scale(self, r):
        if not self.is_bare:
            s, scale = nth(self.screens(), r[0]), nth(SCALES, r[1])
            self.ask("set_scale", output=s["name"], scale=scale, nudge=True)
            return f"the scale of {s['name']} is {scale}, was {s['scale']:.2f}"

    def goes_dark(self, does):
        """The person's choice of when, of which none is short enough to wait for but the least."""
        new = os.path.join(self.home, "screen.new")
        with open(new, "w") as f:
            f.write(json.dumps({"lockAfter": 30 if does else "never"}))
        os.rename(new, os.path.join(self.home, "screen.json"))

    def dark(self, r):
        """Dark, a screen leaves, and is back while it is dark, soon after the lighting, or not in time."""
        names = [s["name"] for s in self.screens()]
        if not self.is_free() or len(names) < 2:
            return None
        self.goes_dark(True)
        assert self.hc.wait_for(lambda: self.ask("test_idle")["screen"]["is_off"], 5), "the screens are not dark"
        name, back = nth(names, r[0]), nth(["while it is dark", "soon after", "not in time"], r[1])
        self.ask("test_screen_leaves", output=name)
        meanwhile = ""
        if back == "while it is dark":
            self.ask("test_screen_back", output=name)
        elif r[2] < 0.4:
            meanwhile = f", and meanwhile {self.set_screen([r[3], r[2] / 0.4, 1])}"
        self.goes_dark(False)
        self.ask("test_motion", dx=0, dy=0)
        # (Late on a slow machine, it has gone for good by then: no error of anyone's.)
        is_back = back == "while it is dark" or back == "soon after" and self.hc.ask(self.ctl, {"cmd": "test_screen_back", "output": name})["ok"]
        if not is_back:
            assert self.hc.wait_for(lambda: name not in [s["name"] for s in self.screens()], 5), f"{name} is still held"
        return f"dark, the screen {name} leaves, and is back {back}{meanwhile}"

    # Events: the rest.

    def add_desktop(self, r):
        rows = self.rows()
        if not self.is_bare and sum(len(row["desktops"]) for row in rows) < DESKTOPS_MAX:
            on = nth(rows, r[0])["output"]
            return f"the desktop {self.ask('test_desktop_add', output=on)['desktop']} is added on {on}"

    def go(self, r):
        row = nth(self.rows(), r[0])
        to = nth(row["desktops"], r[1])
        if to != row["in_sight"] and not self.is_bare:
            self.hc.ask(self.ctl, {"cmd": "test_desktop_go", "desktop": to})
            return f"{row['output']} shows the desktop {to}"

    def dock_hides(self, r):
        self.is_hiding = not self.is_hiding
        self.dock(f"layer-zone {DOCK} {0 if self.is_hiding else DOCK_SIZE[1]}")
        return "the dock hides" if self.is_hiding else "the dock hides no more"

    def lock(self, r):
        if not self.is_locked:
            self.ask("lock")
            assert self.hc.stage_is(self.ctl, "locked"), "not locked"
            self.is_locked = True
            return "it is locked"

    def unlock(self, r):
        if self.is_locked:
            self.ask("unlock")
            assert self.hc.stage_is(self.ctl, "open"), "not open"
            self.is_locked = False
            return "it is unlocked"

    def end(self, r):
        """Everything is let go, every mode left, and what is minimized brought back."""
        if self.is_bare:
            self.add_screen([0, 0])
        self.unlock(r)
        self.drop(r)
        if self.is_hiding:
            self.dock_hides(r)
        for a in self.apps.values():
            a["p"]("fullscreen off")
            a["p"]("unmaximize")
        self.follow()
        for n in self.apps:
            w = self.win(n)
            if w["minimized"]:
                assert self.says({"bring": w["id"]}, lambda: not self.win(n)["minimized"]), f"{n} stays minimized"
                self.apps[n]["p"]("fullscreen off")
                self.apps[n]["p"]("unmaximize")
        return "all is let go, every mode is left and every window is out of the dock"

    # What holds.

    def follow(self):
        """The apps draw what they were asked for since, until they are asked for nothing more."""
        for _ in range(4):
            changed = False
            for a in self.apps.values():
                a["p"].p.stdin.write("states\n")
                a["p"].p.stdin.flush()
            for a in self.apps.values():
                said = a["p"].p.stdout.readline().split()
                asked = tuple(int(v) for v in said[-2:])
                if asked != a["asked"]:
                    a["asked"], changed = asked, True
                    if 0 not in asked and asked != a["size"]:
                        a["size"] = asked
                        a["p"](f"buffer {asked[0]} {asked[1]}")
                    else:
                        a["p"]("frame 1")
            if not changed:
                return

    def rests(self):
        self.follow()
        # (With no screen nothing is drawn, and a row that moves does so once there is one.)
        assert self.is_bare or self.hc.wait_for(lambda: not self.ask("desktops")["moving"], 5), "a row still moves"

    def wrong(self):
        """What does not hold: [(which rule, what is seen)]."""
        screens, ws = self.screens(), self.windows()
        desktops = {d for row in self.rows() for d in row["desktops"]}
        is_dock = not self.is_hiding
        found = []
        want = sorted([*self.apps, *(d for a in self.apps.values() for d in a["more"])])
        if (got := sorted(w["title"] for w in ws)) != want:
            found.append(("there", f"the windows are {got}, and {want} are meant"))
        for w in ws:
            if w["desktop"] not in desktops:
                found.append(("desktop", f"{told(w)} is on the desktop {w['desktop']}, of {sorted(desktops)}"))
            if w["minimized"]:
                continue
            if w["mode"]["mode"] == "fullscreen":
                if [w["x"], w["y"]] not in [s["at"] for s in screens]:
                    found.append(("full screen", f"{told(w)} is at the start of no screen"))
            elif (free := max(pressable(w, s, i == 0, is_dock) for i, s in enumerate(screens))) < REACH:
                found.append(("reach", f"of {told(w)} {free} points of its top can be pressed"))
        return found


def area(s):
    return (*s["at"], *s["logical"])


def outline(w):
    bar = BAR if w["decorated"] and w["mode"]["mode"] != "fullscreen" else 0
    return w["x"], w["y"] - bar, w["width"], w["height"] + bar


def told(w):
    x, y, width, height = outline(w)
    return f"{w['title']} ({w['mode']['mode']}, {'our bar' if w['decorated'] else 'its own bar'}, {width}x{height} at {x},{y})"


def pressable(w, s, is_main, is_dock):
    """How many points side by side of a window's top this screen shows, behind neither the bar nor the dock."""
    x, y, width, height = outline(w)
    left, top, right, bottom = s["at"][0], s["usable"][1], s["at"][0] + s["logical"][0], s["at"][1] + s["logical"][1]
    first, last = max(x, left), min(x + width, right)
    high = min(BAR, height)
    tall = min(y + high, bottom) - max(y, top)
    if tall < ENOUGH or last <= first:
        return 0
    if is_main and is_dock and min(y + high, bottom - DOCK_SIZE[1]) - max(y, top) < ENOUGH:
        middle = (left + right) / 2
        return max(min(last, middle - DOCK_SIZE[0] / 2) - first, last - max(first, middle + DOCK_SIZE[0] / 2), 0)
    return last - first


def step(hc, renderer, target, work):
    if renderer != "pixman":  # nothing of it depends on the renderer
        return
    runs, did_all = [0], {}  # how often each event did something

    def run(events, says=None):
        """Goes through them until something does not hold: (the events up to there that did something, the
        rule, what is seen), or None."""
        runs[0] += 1
        rt = os.path.join(work, f"pl{runs[0]}")
        os.mkdir(rt, 0o700)
        done = []
        world = World(hc, renderer, target, rt)
        try:
            for name, r in events:
                try:
                    did = getattr(world, "close_" if name == "close" else name)(r)
                    if did is None:
                        continue
                    did_all[name] = did_all.get(name, 0) + 1
                    done.append((name, r))
                    world.rests()
                    found = world.wrong()
                    if found:  # what is on its way has 0.3 s
                        time.sleep(0.3)
                        world.rests()
                        found = world.wrong()
                    if says:
                        says(did, world)
                    if world.comp.poll() is not None:
                        raise AssertionError("the compositor ended")
                    if found:
                        return done, *found[0]
                except (OSError, AssertionError, ValueError, IndexError) as e:
                    if (name, r) not in done[-1:]:
                        done.append((name, r))
                    return done, "goes on", f"{name}: {type(e).__name__} {e}"
            return None
        finally:
            world.close()

    def shorter(events, rule, until):
        size = max(len(events) // 2, 1)
        while time.monotonic() < until:
            before, at = len(events), 0
            while at < len(events) and time.monotonic() < until:
                less = events[:at] + events[at + size:]
                got = run(less) if less else None
                if got and got[1] == rule:
                    events = got[0]
                else:
                    at += size
            if size == 1 and len(events) == before:
                break
            size = max(size // 2, 1)
        return events

    side = {"left": lambda x, y, w, h: x, "right": lambda x, y, w, h: x + w, "bottom": lambda x, y, w, h: y + h}
    for what, (some, stays) in FOUND.items():
        places = []
        got = run(some, lambda did, world: places.append(outline(world.win("A"))))
        seen = got[2] if got else f"{places[-2:]}, its {stays} is to stay" if stays and side[stays](*places[-2]) != side[stays](*places[-1]) else ""
        hc.check(not seen, f"{renderer}: a window stays in reach when {what}" + (f": {seen}" if seen else "") + " (T122)")

    seeds, begun, count = hc.SEEDS[0] or SEEDS, time.monotonic(), 0
    for seed in seeds:
        all_ = events(seed)
        got = run(all_)
        count += 1
        hc.check(not got, f"{renderer}: placement, seed {seed}: " + (f"after {len(got[0])} events, {got[2]}" if got else f"{len(all_)} events, every window in reach") + " (T122)")
        if got:
            least = shorter(got[0], got[1], time.monotonic() + SHORTER)

            def says(did, world):
                print(f"      - {did}\n          " + "; ".join([told(w) + " minimized" * w["minimized"] for w in world.windows()]))
                print("          screens " + "; ".join(f"{s['name']} {area(s)}, usable {tuple(s['usable'])}" for s in world.screens()), flush=True)
            print(f"    seed {seed}, the shortest sequence that does it ({len(least)} events):")
            again = run(least, says)
            print(f"    {again[2] if again else 'it does not do it each time'}\n    {least}", flush=True)
    print(f"    placement: {count} sequences, {runs[0]} runs, {time.monotonic() - begun:.0f} s; what was done: {did_all}", flush=True)
