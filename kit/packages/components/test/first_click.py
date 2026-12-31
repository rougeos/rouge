#!/usr/bin/env python3
"""The press that brings a window forward (D213). On Linux on our compositor, which sends that press
before the window has the keyboard; on macOS with input posted through the system, whose own word on
the press the renderer takes. The app is test/app/firstClick.tsx: a window `a` and a window `b` put
in front of it, apart from it, before each step. Linux's names begin `first-click.`, macOS's
`os.mac.activating-press.`.

- `.caret`: the press leaves the focused field's caret where it was. `.selection`: and the text
  selected in it. `.field`: it gives another field no focus, and the next press does. `.long`: nor a
  multi-line field, pressed on its box's edge. `.word`: a quick double press into a field selects the
  word, the press that brought the window forward being the first of the two.
- `.destructive`: it runs no destructive button, and the next press does, once.
- `.text`: it keeps the selection of selectable text. `.link`: a link in such text acts.
  `.holder`: a control that holds selectable text acts.
- `.plain`: a plain button and an element of the app's own act on it. `.marked.*`: and both are told
  which press it was (`isActivating`), the next one not.
- `.menu`: a right press opens its menu at once, on a destructive button too.
- `.front`: a press in the window that is already in front waits for nothing.
- `.surface.*`, with the checks' build of the native module, whose producer says what it gets: a surface
  (a web view's) gets no press and no release of a press that brings the window forward, `.press` held
  and moved, `.secondary` (on macOS, where it brings none forward, a right press reaches the surface); `.focus`: nor does that press give it the keyboard; `.double`: the press after it is a first one and the third a second;
  `.behind`: the pointer's place (and on our compositor the wheel) reach it in the window behind.
- `.late.*` (our compositor): a press and release on a window behind that the compositor sends at once,
  to an app held still or running, so that the app may hear of the keyboard before it judges the press, still takes that press for the one that brought
  the window forward: a destructive button does not run, a caret stays, a plain button acts, a surface gets
  neither the left button's (`.late.surface`) nor the right one's (`.late.secondary`). `.late.after-key`:
  and a press after the window got the keyboard without one, read together with that, is an ordinary one.

X11 is not judged here: no X server is driven by this check.

    python3 packages/components/test/first_click.py   # after building test/app/firstClick.tsx

Exit status: on Linux the number of failures; on macOS 1 with a failure, 2 when a check could not be
judged, else 0."""
import os, re, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
IS_MAC = sys.platform == "darwin"
if IS_MAC:
    sys.path.append(os.path.join(KIT, "tests", "conformance"))
    from verdicts import check, failures, not_judged, unjudged  # noqa: E402
else:
    from checks import check, failures  # noqa: E402
    from compositor import COMPOSITOR, ask  # noqa: E402
from compositor import wait_for  # noqa: E402
from edit_menu import OneOf, OursHand  # noqa: E402
from kitapp import App, find  # noqa: E402
from reading import focused, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "first_click.mjs")
NAME = "os.mac.activating-press" if IS_MAC else "first-click"
POINTER_SRC = os.path.join(KIT, "..", "tools", "tasks", "test", "macpointer.swift")
# The height that tells window `a` (600 and its title bar) from `b` (400), as firstClick.tsx has them.
TALL = 520


# The presses made for each of the two ways a late press is made (`late_steps`).
LATE_TRIES = 4
# And of the right button's.
LATE_RIGHT = 20


class Desk:
    """The two windows, and a hand on them. A subclass says where they are and posts the input."""

    def __init__(self, app):
        self.app, self.a = app, OneOf(app, "a")

    def rest(self):
        for name in ("a", "b"):
            self.app.inspect.idle(5, surface=name)

    def node(self, id):
        node = find(self.a.tree(), id)
        if not node or not node.get("bounds"):
            raise RuntimeError(f"{id} is not in window a")
        return node

    def value(self, id):
        return self.node(id).get("value") or ""

    def out(self, id):
        return out(self.a, id) or ""

    def focus(self):
        return focused(self.a)

    def has(self, id):
        return bool(find(self.a.tree(), id))

    def press(self, id, at=0.5, down=0.5, times=1):
        """A press in `id` of window a, `at` of its width and `down` of its height."""
        x, y, w, h = self.node(id)["bounds"]
        self.click("a", x + w * at, y + h * down, times)
        self.rest()

    def behind(self):
        """Window b gets the keyboard: a is behind it."""
        # Longer than a double press, so that the next press is the first of its run.
        time.sleep(0.8)
        self.take_b()
        self.rest()

    def front(self):
        """Window a has the keyboard, by a press on its empty top."""
        time.sleep(0.8)
        self.click("a", 200, 24, 1)
        self.wait_front("a")
        self.rest()

    def got(self):
        """What the surface's producer has got, in order."""
        return re.findall(r"kit: test surface told got (.*)\n", open(self.app.err_path, errors="replace").read())

    def type(self, text):
        self.send_text(text)
        self.rest()

    def chord(self, key):
        self.send_chord(key)
        self.rest()

    def close_menu(self):
        """For the reading of a window behind a menu; the system's menu hides nothing."""


class OursDesk(Desk):
    def __init__(self, side, app):
        super().__init__(app)
        self.side = side

    def window(self, name):
        return self.side.windows(self.app)[f"Window {name}"]

    def request(self, req):
        answer = ask(self.side.ctl, req)
        if not answer.get("ok"):
            raise RuntimeError(f"{req}: {answer}")
        return answer

    def hand(self, name):
        return OursHand(self.request, self.window(name))

    def apart(self):
        if not wait_for(lambda: len(self.side.windows(self.app)) == 2, 10):
            raise RuntimeError(f"two windows: {sorted(self.side.windows(self.app))}")
        # They open over each other, in whichever order they happened to draw. So the one in front, which has
        # the keyboard, goes to its side first. The other is then taken by a point that is not under it: `b` by
        # its right end.
        places = [("b", 560, 380), ("a", 10, 100)]
        for name, x, grab in sorted(places, key=lambda p: not self.window(p[0])["focused"]):
            before = self.window(name)
            hand = self.hand(name)
            for code in (OursHand.CTRL, OursHand.LOGO):
                self.request({"cmd": "test_key", "code": code, "state": "press"})
            self.request({"cmd": "test_drag", **hand.at(grab, 100), "to_x": x + grab, "to_y": 40 + 100})
            for code in (OursHand.LOGO, OursHand.CTRL):
                self.request({"cmd": "test_key", "code": code, "state": "release"})
            wait_for(lambda: self.window(name)["x"] != before["x"], 3, 0.02)
        a, b = self.window("a"), self.window("b")
        if a["x"] + a["size"][0] > b["x"]:
            raise RuntimeError(f"the windows cover each other: {a} {b}")

    def click(self, name, x, y, times):
        hand = self.hand(name)
        for _ in range(times):
            # Held for a moment, as a hand does it: with the release on the wire behind the press, the app
            # may read the keyboard's coming, which the release brings, before the press.
            for state in ("press", "release"):
                self.request({"cmd": "test_button", "state": state, **hand.at(x, y)})
                time.sleep(0.06)

    def menu_is_open(self):
        return self.has("ctx-menu")

    def drag(self, id, start, end):
        """A press in `id` of window a at `start` of its width, held, moved to `end` and let go."""
        x, y, w, h = self.node(id)["bounds"]
        hand = self.hand("a")
        at = lambda part: hand.at(x + w * part, y + h / 2)
        self.request({"cmd": "test_button", "state": "press", **at(start)})
        for i in range(1, 6):
            time.sleep(0.03)
            self.request({"cmd": "test_motion", **at(start + (end - start) * i / 5)})
        self.request({"cmd": "test_button", "state": "release", **at(end)})
        self.rest()

    def move_over(self, id, at):
        x, y, w, h = self.node(id)["bounds"]
        self.request({"cmd": "test_motion", **self.hand("a").at(x + w * at, y + h / 2)})
        self.rest()

    def wheel(self):
        """Where the pointer is."""
        for dy in (14.0, 0.0):
            self.request({"cmd": "test_scroll", "source": "finger", "dy": dy, "time_us": int(time.monotonic() * 1e6)})
            time.sleep(0.02)
        self.rest()

    def late(self, id, held, at=0.5, first=None, button=None):
        """A press and release in `id` of window a that the compositor sends at once, so that the app has
        the keyboard's coming by the time it judges the press. `held`: the app is held still until all
        is sent. `first`: asked of the compositor before the press. `button`: another than the left one, in
        two requests, one right after the other."""
        x, y, w, h = self.node(id)["bounds"]
        hand = self.hand("a")
        if held:
            os.kill(self.app.p.pid, signal.SIGSTOP)
        try:
            if first:
                self.request(first)
            where = hand.at(x + w * at, y + h / 2)
            if button is None:
                self.request({"cmd": "test_click", **where})
            else:
                for state in ("press", "release"):
                    self.request({"cmd": "test_button", "button": button, "state": state, **where})
        finally:
            if held:
                os.kill(self.app.p.pid, signal.SIGCONT)
        self.rest()

    def secondary(self, id):
        x, y, w, h = self.node(id)["bounds"]
        self.hand("a").secondary(x + w / 2, y + h / 2)
        self.rest()

    def right_click(self, id):
        """Held for a moment, as `click` is and for its reason."""
        x, y, w, h = self.node(id)["bounds"]
        hand = self.hand("a")
        for state in ("press", "release"):
            self.request({"cmd": "test_button", "button": hand.RIGHT, "state": state, **hand.at(x + w / 2, y + h / 2)})
            time.sleep(0.06)
        self.rest()

    def take_b(self):
        self.request({"cmd": "test_focus", "id": self.window("b")["id"]})
        if not wait_for(lambda: self.window("b")["focused"] and not self.window("a")["focused"], 5, 0.02):
            raise RuntimeError("window a kept the keyboard")

    def wait_front(self, name):
        if not wait_for(lambda: self.window(name)["focused"], 5, 0.02):
            raise RuntimeError(f"window {name} did not get the keyboard")

    def send_text(self, text):
        self.hand("a").type(text)

    def send_chord(self, key):
        self.hand("a").key(OursHand.KEYS[key], OursHand.CTRL)

    def backspace(self):
        self.hand("a").key(14)
        self.rest()

    def close_menu(self):
        self.escape()

    def escape(self):
        self.hand("a").escape()
        self.rest()


class Unasked(RuntimeError):
    """The session does not take what the check posts."""


class MacDesk(Desk):
    # The keys' codes on every Mac keyboard.
    CODES = {"a": 0, "c": 8, "v": 9}

    def __init__(self, app, pointer):
        super().__init__(app)
        self.pointer = pointer

    def run(self, *args):
        return subprocess.run([self.pointer, *map(str, args)], capture_output=True, text=True, timeout=30).stdout

    def post(self, *args):
        front = self.run("front").strip()
        if front != str(self.app.p.pid):
            raise Unasked(f"another app is in front ({front}): {args} not posted")
        self.run(*args)

    def stacked(self):
        """The app's windows on the screen, front to back: name, x, y, width, height."""
        found = []
        for line in self.run("own", self.app.p.pid).splitlines():
            layer, x, y, w, h = (float(v) for v in line.split())
            if layer == 0 and int(w) == 420:
                found.append(("a" if h > TALL else "b", x, y, w, h))
        return found

    def window(self, name):
        for found in self.stacked():
            if found[0] == name:
                return found[1:]
        raise RuntimeError(f"window {name} is not on the screen: {self.stacked()}")

    def on_screen(self, name, x, y):
        left, top, _, h = self.window(name)
        # The frame has the title bar above the content.
        x, y = left + x, top + h - OneOf(self.app, name).tree()["bounds"][3] + y
        there = self.run("top", x, y).strip()
        if there != str(self.app.p.pid):
            raise Unasked(f"another window is over ours at {x},{y}: {there}")
        return x, y

    def apart(self):
        if not wait_for(lambda: len(self.stacked()) == 2, 10):
            raise RuntimeError(f"two windows: {self.stacked()}")
        self.run("activate", self.app.p.pid)
        for name, to in (("b", 520), ("a", 40)):
            left, top, _, _ = self.window(name)
            # By the title bar, right of its three buttons.
            self.post("drag", left + 200, top + 14, to + 200, 60 + 14)
            wait_for(lambda: abs(self.window(name)[0] - to) < 3, 3, 0.02)
        a, b = self.window("a"), self.window("b")
        if a[0] + a[2] > b[0]:
            raise RuntimeError(f"the windows cover each other: {a} {b}")

    def click(self, name, x, y, times):
        self.post("click", *self.on_screen(name, x, y), times)

    def secondary(self, id):
        x, y, w, h = self.node(id)["bounds"]
        self.post("rclick", *self.on_screen("a", x + w / 2, y + h / 2))
        self.rest()

    def menu_is_open(self):
        # A context menu on macOS is the system's: a window of ours above the others' layer.
        return any(float(line.split()[0]) > 0 for line in self.run("own", self.app.p.pid).splitlines())

    def drag(self, id, start, end):
        x, y, w, h = self.node(id)["bounds"]
        self.post("drag", *self.on_screen("a", x + w * start, y + h / 2), *self.on_screen("a", x + w * end, y + h / 2))
        self.rest()

    def move_over(self, id, at):
        x, y, w, h = self.node(id)["bounds"]
        self.post("move", *self.on_screen("a", x + w * at, y + h / 2))
        self.rest()

    def take_b(self):
        self.click("b", 200, 200, 1)
        self.wait_front("b")

    def wait_front(self, name):
        if not wait_for(lambda: self.stacked()[0][0] == name, 5, 0.02):
            raise RuntimeError(f"window {name} did not come to the front: {self.stacked()}")

    def send_text(self, text):
        self.post("type", text)

    def send_chord(self, key):
        self.post("cmdkey", self.CODES[key])

    def backspace(self):
        self.post("key", 51)
        self.rest()

    def escape(self):
        self.post("key", 53)
        self.rest()


def judge(name, ok, seen):
    check(f"{NAME}.{name}", ok, seen)


def steps(desk):
    desk.front()
    desk.press("first")
    desk.type("ab")
    judge("arrives", desk.value("first") == "ab" and desk.focus() == ["first"], [desk.value("first"), desk.focus()])

    desk.behind()
    desk.press("first", at=0.01)
    desk.type("c")
    judge("caret", desk.value("first") == "abc", desk.value("first"))

    desk.chord("a")
    desk.behind()
    desk.press("first", at=0.9)
    desk.type("e")
    judge("selection", desk.value("first") == "e", desk.value("first"))

    desk.behind()
    desk.press("second")
    one = desk.focus()
    time.sleep(0.8)
    desk.press("second")
    judge("field", [one, desk.focus()] == [["first"], ["second"]], [one, desk.focus()])

    desk.behind()
    desk.press("long", down=0.04)
    judge("long", desk.focus() == ["second"], desk.focus())

    desk.front()
    desk.press("first")
    desk.chord("a")
    desk.backspace()
    desk.type("alpha bravo")
    desk.behind()
    desk.press("first", at=0.05, times=2)
    desk.type("e")
    judge("word", desk.value("first") == "e bravo", desk.value("first"))

    desk.behind()
    desk.press("delete")
    one = desk.out("deleted")
    time.sleep(0.8)
    desk.press("delete")
    judge("destructive", [one, desk.out("deleted")] == ["0", "1"], [one, desk.out("deleted")])

    for id, readout in (("act", "tracked"), ("plain", "pressed")):
        desk.behind()
        desk.press(id)
        one = desk.out(readout)
        time.sleep(0.8)
        desk.press(id)
        judge(f"marked.{id}", [one, desk.out(readout)] == ["1", "10"], [one, desk.out(readout)])
    desk.behind()
    desk.press("tile")
    judge("plain", desk.out("acted") == "1", desk.out("acted"))
    desk.behind()
    desk.press("inside", at=0.1)
    judge("holder", desk.out("held") == "1", desk.out("held"))

    # A word of the selectable text, copied after the press from behind and pasted into a field.
    desk.front()
    desk.press("second")
    desk.chord("a")
    desk.backspace()
    desk.press("words", at=0.05, times=2)
    desk.behind()
    desk.press("words", at=0.95)
    desk.chord("c")
    desk.press("second")
    desk.chord("v")
    wait_for(lambda: desk.value("second") == "alpha", 3, 0.05)
    judge("text", desk.value("second") == "alpha", desk.value("second"))

    desk.behind()
    desk.press("help")
    judge("link", desk.out("linked") == "1", desk.out("linked"))

    desk.behind()
    desk.secondary("delete")
    is_open = wait_for(desk.menu_is_open, 3, 0.05)
    # The kit's own menu hides the window's readouts while it is open.
    desk.close_menu()
    judge("menu", bool(is_open) and desk.out("deleted") == "1", [bool(is_open), desk.out("deleted")])
    desk.escape()
    wait_for(lambda: not desk.menu_is_open(), 3, 0.05)

    desk.front()
    before = desk.out("deleted")
    desk.press("delete")
    time.sleep(0.8)
    desk.press("second")
    judge("front", [desk.out("deleted"), desk.focus()] == [str(int(before) + 1), ["second"]], [before, desk.out("deleted"), desk.focus()])


def surface_steps(desk):
    seen = len(desk.got())

    def new(kinds=("down", "up")):
        """What of these kinds came since the last call."""
        nonlocal seen
        got = desk.got()
        since, seen = got[seen:], len(got)
        return [line for line in since if line.startswith(kinds)]

    one = ["down Primary 1", "up Primary 1"]
    desk.front()
    desk.press("page")
    first = new()
    judge("surface.front", first == one, first)

    desk.behind()
    new()
    desk.drag("page", 0.2, 0.8)
    held = new()
    time.sleep(0.8)
    desk.press("page")
    after = new()
    judge("surface.press", [held, after] == [[], one], [held, after])

    desk.front()
    desk.press("first")
    desk.behind()
    new()
    desk.press("page")
    got = [new(("focus",)), desk.focus()]
    judge("surface.focus", got == [[], ["first"]], got)

    desk.behind()
    new()
    desk.press("page", times=3)
    run = new()
    judge("surface.double", run == one + ["down Primary 2", "up Primary 2"], run)

    # On macOS a right press brings no window forward, so each one reaches the page. There the system counts
    # it into a run by itself.
    right = desk.secondary if IS_MAC else desk.right_click
    one_right = ["down Secondary 1", "up Secondary 1"]
    desk.behind()
    new()
    right("page")
    held = new()
    time.sleep(0.8)
    right("page")
    after = new()
    judge("surface.secondary", [held, after] == [one_right if IS_MAC else [], one_right], [held, after])

    desk.behind()
    new()
    desk.move_over("page", 0.3)
    desk.move_over("page", 0.7)
    wanted = ["move"]
    if not IS_MAC:
        desk.wheel()
        wanted.append("wheel")
    came = new(("move", "wheel", "down", "up"))
    judge("surface.behind", sorted(set(came)) == wanted, came)


def late_steps(desk):
    """Our compositor's alone: macOS says of each press whether it activates."""
    # In which order the app judges such a press and hears of the keyboard is a matter of timing, so
    # each is made several times, with the app held still and with it running.
    tries = [True, False] * LATE_TRIES
    desk.front()
    desk.press("first")
    desk.chord("a")
    desk.backspace()
    desk.type("ab")
    typed = []
    for held in tries:
        desk.behind()
        desk.late("first", held, at=0.01)
        desk.type("c")
        typed.append(desk.value("first"))
    judge("late.caret", typed == ["ab" + "c" * n for n in range(1, len(tries) + 1)], typed)

    before = desk.out("deleted")
    for held in tries:
        desk.behind()
        desk.late("delete", held)
    # Nothing shows that the app has taken a press that did nothing. So one more, with the window in front,
    # which runs: the app takes its events in order, and the count then holds every press before it.
    time.sleep(0.8)
    desk.press("delete")
    wait_for(lambda: desk.out("deleted") != before, 3, 0.05)
    desk.rest()
    judge("late.destructive", desk.out("deleted") == str(int(before) + 1), [before, desk.out("deleted")])

    before = desk.out("tracked")
    for held in tries:
        desk.behind()
        desk.late("act", held)
    marked = before + "1" * len(tries)
    wait_for(lambda: desk.out("tracked") == marked, 3, 0.05)
    judge("late.plain", desk.out("tracked") == marked, [before, desk.out("tracked")])

    before = desk.out("deleted")
    for held in (True, False):
        desk.behind()
        desk.late("delete", held, first={"cmd": "test_focus", "id": desk.window("a")["id"]})
    # The count comes a moment after the press that a running app is still taking.
    ran = str(int(before) + 2)
    wait_for(lambda: desk.out("deleted") == ran, 3, 0.05)
    judge("late.after-key", desk.out("deleted") == ran, [before, desk.out("deleted")])

    before = len(desk.got())
    for held in tries:
        desk.behind()
        desk.late("page", held)
    # One more with the window in front, as above.
    time.sleep(0.8)
    desk.press("page")
    wait_for(lambda: "up Primary 1" in desk.got()[before:], 3, 0.05)
    presses = [line for line in desk.got()[before:] if line.startswith(("down", "up"))]
    judge("late.surface", presses == ["down Primary 1", "up Primary 1"], presses)

    before = len(desk.got())
    for n in range(LATE_RIGHT):
        # (No wait for a run's end: no press of these is to be counted.)
        desk.take_b()
        desk.rest()
        desk.late("page", n % 4 != 3, button=OursHand.RIGHT)
    time.sleep(0.8)
    desk.right_click("page")
    wait_for(lambda: "up Secondary 1" in desk.got()[before:], 3, 0.05)
    presses = [line for line in desk.got()[before:] if line.startswith(("down", "up"))]
    reached = sum(line.startswith("down") for line in presses) - 1
    judge("late.secondary", presses == ["down Secondary 1", "up Secondary 1"], f"{reached} of {LATE_RIGHT} reached the page: {presses}")


def linux():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check(f"{NAME}.app", False, "no compositor, and this run must have one")
            return 1
        print(f"UNJUDGED {NAME}: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return 0
    from several_windows import Ours
    with tempfile.TemporaryDirectory(prefix="fc-", dir=os.path.join(KIT, "build")) as work:
        side = Ours(work)
        # No --size: it would go over the size that the app gives `a`. The painter as shipped: the checks'
        # own draws no surface, and the window ends.
        app = App(bundle=BUNDLE, size=None, cwd=KIT, env=side.env, painter="shipped")
        try:
            app.wait_first_frame(30)
            app.wait_sockets()
            desk = OursDesk(side, app)
            desk.apart()
            steps(desk)
            late_steps(desk)
            surface_steps(desk)
        except RuntimeError as e:
            check(f"{NAME}.steps", False, str(e))
        finally:
            app.stop()
            side.end()
    return len(failures)


def mac():
    with tempfile.TemporaryDirectory(prefix="fc-", dir=os.path.join(KIT, "build")) as work:
        pointer = os.path.join(work, "macpointer")
        subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], check=True, timeout=120)
        app = App(bundle=BUNDLE, size=None, cwd=KIT)
        try:
            app.wait_first_frame(30)
            app.wait_sockets()
            desk = MacDesk(app, pointer)
            desk.apart()
            steps(desk)
            if desk.has("page"):
                surface_steps(desk)
        except Unasked as e:
            not_judged(NAME, "the session did not take what was posted", str(e))
        except RuntimeError as e:
            check(f"{NAME}.steps", False, str(e))
        finally:
            app.stop()
    return 1 if failures else 2 if unjudged else 0


def main():
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    if not os.path.exists(BUNDLE):
        check(f"{NAME}.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return 1
    return mac() if IS_MAC else linux()


if __name__ == "__main__":
    sys.exit(main())
