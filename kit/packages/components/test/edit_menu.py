#!/usr/bin/env python3
"""The edits of a menu and the text field with the focus (T1094; kit/docs/commands.md, "The field with
the focus"), in test/app/editMenu.tsx, with real presses and keys. What a menu can do is read from its
rows, as the person sees them.

- `no-field`: with nothing focused, every edit is disabled, and what opened the menu has the focus once
  it has closed;
- `typed`: after typing, Undo, Paste and Select All can be done, and nothing else;
- `undo-redo`: they do what their keys do, and the field has the focus after each;
- `escape`: a menu closed without a choice gives the focus back, and typing goes on at the caret;
- `copy-paste`: Select All and Copy in one field, Paste in another;
- `cut`: Cut takes the selection out, and Undo gives it back;
- `another-title`: the pointer goes to another title of the menu bar and back: the field keeps its edits;
- `submenu`, `button`, `context-menu`: the edits from a submenu, a button's menu and a context menu;
- `secure`: a secure field takes a Paste, gives no Copy and no Cut, and keeps no step to undo;
- `list`: with the focus in a list that copies in its own way, Copy is the list's;
- `copy-key`: the Copy key in a field with nothing selected is not the list's Copy;
- `long`: Undo and Paste in a long text that is scrolled away from its caret bring the caret into view;
- `focus-moved`: a command that moves the focus leaves it there, and the edits go to that field;
- `windows` (Linux): with two windows open, of the same ids, Edit's items are those of the field in its
  own window, and an edit goes to that field and never to the other window's;
- `pointer-leaves` (our compositor): Copy pressed in the menu bar's menu and the pointer moved off
  the menu at once: the text is pasted in the app's other window. The menu carries the Copy out only
  once it has gone, by when its surface has no pointer (T2293);
- `another-app` (our compositor): what one app copies is pasted in another, by the keys, from the menu
  bar and from a context menu, and in a secure field: the compositor gives an app what is copied right
  after a press in it alone (T781).

On Linux twice: on sway, menus drawn in the window (`edit-menu.window.…`), and on our compositor, in
surfaces of their own (`edit-menu.surface.…`; UNJUDGED without its binary, except where the run must
have one, painter.py). On macOS (`edit-menu.mac.…`) with input posted through
the system, menus drawn in the window: UNJUDGED where the session takes none.

    python3 packages/components/test/edit_menu.py   # after building test/app/editMenu.tsx

Exit status: the number of failures; on macOS 1 with a failure, 2 when a check could not be judged,
else 0."""
import json, os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from reading import focused, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "editMenu.mjs")
SIZE = "420x500"
EDITS = ("undo", "redo", "cut", "copy", "paste", "selectAll")
NAMES = ("no-field", "typed", "undo-redo", "escape", "copy-paste", "cut", "another-title", "submenu", "button",
         "context-menu", "secure", "list", "copy-key", "focus-moved", "long")


class Stuck(Exception):
    """What a step needs did not come: the steps after it cannot be asked."""


class OneOf:
    """One window of an app of several, read as an app of one is."""

    def __init__(self, app, id):
        self.app, self.id, self.inspect = app, id, self

    def tree(self):
        return self.app.inspect.call("tree", surface=self.id)

    def idle(self, timeout):
        self.app.inspect.idle(timeout, surface=self.id)


class SwayHand:
    """The session's own keyboard and pointer, at the points of the window at `corner`."""

    def __init__(self, corner):
        import driving
        self.driving, self.corner = driving, corner

    def over(self, x, y):
        self.driving.pointer("move", int(self.corner["x"] + x), int(self.corner["y"] + y))

    def press(self, x, y, button="click"):
        self.over(x, y)
        self.driving.pointer(button)

    def secondary(self, x, y):
        self.press(x, y, "rclick")

    def type(self, text):
        self.driving.typed(text)

    def escape(self):
        self.driving.key("Escape")

    def copy_key(self):
        self.driving.key("ctrl+c")


class OursHand:
    """Our compositor's test input, at the points of the window at `corner`."""
    # Evdev's codes.
    KEYS = {"a": 30, "b": 48, "c": 46, "e": 18, "f": 33, "h": 35, "l": 38, "n": 49, "p": 25, " ": 57, "o": 24, "r": 19, "t": 20, "u": 22, "v": 47, "w": 17, "x": 45}
    ESCAPE, CTRL, LOGO, RIGHT = 1, 29, 125, 0x111

    def __init__(self, ask, corner):
        self.ask, self.corner = ask, corner

    def at(self, x, y):
        return {"x": self.corner["x"] + x, "y": self.corner["y"] + y}

    def over(self, x, y):
        self.ask({"cmd": "test_motion", **self.at(x, y)})

    def press(self, x, y):
        self.ask({"cmd": "test_click", **self.at(x, y)})

    def secondary(self, x, y):
        for state in ("press", "release"):
            self.ask({"cmd": "test_button", "button": self.RIGHT, "state": state, **self.at(x, y)})

    def key(self, code, *held):
        for k in held:
            self.ask({"cmd": "test_key", "code": k, "state": "press"})
        self.ask({"cmd": "test_key", "code": code})
        for k in reversed(held):
            self.ask({"cmd": "test_key", "code": k, "state": "release"})

    def type(self, text):
        for c in text:
            self.key(self.KEYS[c])

    def escape(self):
        self.key(self.ESCAPE)

    def copy_key(self):
        self.key(self.KEYS["c"], self.CTRL)

    def paste_key(self):
        self.key(self.KEYS["v"], self.CTRL)

    def move_to(self, x, y):
        """Moves the window by a drag anywhere in it, with Control and the logo key held."""
        for k in (self.CTRL, self.LOGO):
            self.ask({"cmd": "test_key", "code": k, "state": "press"})
        here = self.at(100, 100)
        self.ask({"cmd": "test_drag", **here, "to_x": x + 100, "to_y": y + 100})
        for k in (self.LOGO, self.CTRL):
            self.ask({"cmd": "test_key", "code": k, "state": "release"})


class MacHand:
    """Input posted through the system, at the window's points (mac_input.py)."""

    def __init__(self, window):
        self.window = window

    def over(self, x, y):
        self.window.post("move", *self.window.on_screen(x, y))

    def press(self, x, y):
        self.window.post("click", *self.window.on_screen(x, y))

    def secondary(self, x, y):
        self.window.post("rclick", *self.window.on_screen(x, y))

    def type(self, text):
        self.window.post("type", text)

    def escape(self):
        self.window.post("key", 53)

    def copy_key(self):
        self.window.post("cmdkey", 8)


class Person:
    """What a person does, and what they see."""

    def __init__(self, app, hand):
        self.app, self.hand = app, hand
        # Under an open menu the titles are not in the tree.
        self.titles = {id: self.node(id)["bounds"] for id in ("bar-edit", "bar-go")}

    def do(self, what, id):
        """`over`, `press` or `secondary`, in the middle of `id`."""
        bounds = self.node(id).get("bounds") or self.titles.get(id)
        if not bounds:
            raise Stuck(f"{id} is not there")
        x, y, w, h = bounds
        getattr(self.hand, what)(x + w / 2, y + h / 2)

    def node(self, id):
        return find(self.app.tree(), id) or {}

    def text(self, id):
        return self.node(id).get("value") or ""

    def until(self, look, want, timeout=3.0):
        """What `look()` gives once it is `want`, or after `timeout` seconds."""
        end = time.time() + timeout
        while True:
            seen = look()
            if seen == want or time.time() > end:
                return seen
            time.sleep(0.05)

    def focus(self, id):
        """A press in a field or a row: the focus."""
        self.do("press", id)
        # A list's row, or the list itself.
        if not self.until(lambda: any(id.startswith(f) for f in focused(self.app)), True):
            raise Stuck(f"{id} did not get the focus")
        self.app.inspect.idle(5)

    def open(self, id, by="press"):
        """Opens a menu from `id`, and gives the menu's id."""
        menu = f"{id}-menu"
        self.do(by, id)
        if not self.until(lambda: bool(self.node(menu)), True):
            raise Stuck(f"{menu} did not open")
        self.app.inspect.idle(5)
        return menu

    def shown(self, menu):
        """The edits that a menu shows as ones it can do."""
        tree = self.app.tree()
        rows = [(e, find(tree, f"{menu}-edit.{e}")) for e in EDITS]
        return " ".join(e for e, row in rows if row and "disabled" not in (row.get("states") or []))

    def can(self, menu, want):
        """The same, once it is `want`, or after a while."""
        return self.until(lambda: self.shown(menu), want)

    def closed(self, menu):
        if self.until(lambda: bool(self.node(menu)), False):
            raise Stuck(f"{menu} did not close")
        self.app.inspect.idle(5)

    def pick(self, menu, edit, top=None):
        """Presses the row of `edit`; `top`: the menu that closes with it, for a submenu."""
        self.do("press", f"{menu}-edit.{edit}")
        self.closed(top or menu)

    def edit(self, *edits):
        """Picks each of these from Edit in the menu bar."""
        for e in edits:
            self.pick(self.open("bar-edit"), e)

    def leave(self, menu):
        self.hand.escape()
        self.closed(menu)


def ask(p, verdict):
    """Every check, in the order of NAMES: one that gets stuck fails, and ends the rest."""
    left = list(NAMES)

    def judge(name, got, want):
        assert name == left.pop(0), name
        verdict(name, got == want, {"got": got, "want": want} if got != want else got)

    try:
        steps(p, judge)
    except Stuck as e:
        verdict(left[0], False, {"stopped": str(e), "focus": focused(p.app), "not asked": left[1:]})


def timeline(p, seen):
    """`seen`, what the check read, and the window's own trace (KIT_TRACE_WINDOW), by time in ms
    since the epoch: whether it had the keyboard, and since when, is its `keyboard` lines."""
    with open(p.app.err_path) as err:
        traced = [json.loads(line) for line in err if line.startswith('{"event":"trace-window","side":"backend"')]
    lines = [(t["at"], " ".join([t["what"], *(f"{k}={v}" for k, v in t.items() if k not in ("event", "side", "what", "at"))]))
             for t in traced if t["what"] == "keyboard"]
    return [f"{at:.0f} {what}" for at, what in sorted(lines + seen)]


def no_field(p):
    """With nothing focused, a menu from the bar, closed with Escape: the edits it shows, and the
    focus after. And what was read on the way, with its times."""
    seen = []

    def note(what):
        seen.append((time.time() * 1000, what))

    note(f"focus before {focused(p.app)}")
    menu = p.open("bar-edit")
    note(f"open, focus {focused(p.app)}")
    got = [p.can(menu, "")]
    note("escape")
    p.hand.escape()
    p.closed(menu)
    note(f"closed, focus {focused(p.app)}")
    got.append(p.until(lambda: focused(p.app), ["bar-edit"]))
    note(f"focus at the end {got[1]}")
    return got, seen


def steps(p, judge):
    hand = p.hand

    got, seen = no_field(p)
    want = ["", ["bar-edit"]]
    if got != want:
        print("edit-menu no-field: " + "; ".join(timeline(p, seen)), flush=True)
    judge("no-field", got, want)

    p.focus("first")
    hand.type("one")
    got = [p.until(lambda: p.text("first"), "one")]
    menu = p.open("bar-edit")
    got.append(p.can(menu, "undo paste selectAll"))
    judge("typed", got, ["one", "undo paste selectAll"])

    p.pick(menu, "undo")
    got = [p.until(lambda: p.text("first"), ""), focused(p.app)]
    menu = p.open("bar-edit")
    got.append(p.can(menu, "redo paste"))
    p.pick(menu, "redo")
    got += [p.until(lambda: p.text("first"), "one"), focused(p.app)]
    judge("undo-redo", got, ["", ["first"], "redo paste", "one", ["first"]])

    p.leave(p.open("bar-edit"))
    hand.type("x")
    judge("escape", [p.until(lambda: p.text("first"), "onex"), focused(p.app)], ["onex", ["first"]])

    p.edit("selectAll")
    menu = p.open("bar-edit")
    got = [p.can(menu, "undo cut copy paste selectAll")]
    p.pick(menu, "copy")
    got.append(p.text("first"))
    p.focus("second")
    p.edit("paste")
    got += [p.until(lambda: p.text("second"), "onex"), p.text("first"), focused(p.app)]
    judge("copy-paste", got, ["undo cut copy paste selectAll", "onex", "onex", "onex", ["second"]])

    p.focus("first")
    p.edit("selectAll", "cut")
    got = [p.until(lambda: p.text("first"), "")]
    p.edit("undo")
    got.append(p.until(lambda: p.text("first"), "onex"))
    judge("cut", got, ["", "onex"])

    menu = p.open("bar-edit")
    before = p.shown(menu)
    p.open("bar-go", by="over")
    p.open("bar-edit", by="over")
    got = [p.can(menu, before) == before and before != ""]
    p.pick(menu, "selectAll")
    hand.type("two")
    got += [p.until(lambda: p.text("first"), "two"), focused(p.app)]
    judge("another-title", got, [True, "two", ["first"]])

    menu = p.open("bar-edit")
    more = p.open(f"{menu}-menu:more")
    got = [p.can(more, "undo paste selectAll")]
    p.pick(more, "selectAll", top=menu)
    hand.type("three")
    got += [p.until(lambda: p.text("first"), "three"), focused(p.app)]
    judge("submenu", got, ["undo paste selectAll", "three", ["first"]])

    menu = p.open("tools")
    got = [p.can(menu, "undo paste selectAll")]
    p.pick(menu, "selectAll")
    p.pick(p.open("tools"), "copy")
    hand.type("four")
    got += [p.until(lambda: p.text("first"), "four"), focused(p.app)]
    judge("button", got, ["undo paste selectAll", "four", ["first"]])

    menu = p.open("area", by="secondary")
    got = [p.can(menu, "undo paste selectAll")]
    p.pick(menu, "paste")
    got += [p.until(lambda: p.text("first"), "fourthree"), focused(p.app)]
    judge("context-menu", got, ["undo paste selectAll", "fourthree", ["first"]])

    p.focus("secret")
    hand.type("ab")
    p.until(lambda: out(p.app, "secret"), "2")
    p.edit("selectAll")
    menu = p.open("bar-edit")
    got = [p.can(menu, "paste selectAll")]
    p.pick(menu, "paste")
    got += [p.until(lambda: out(p.app, "secret"), "5"), focused(p.app)]
    judge("secure", got, ["paste selectAll", "5", ["secret"]])

    p.focus("rows-r1")
    menu = p.open("bar-edit")
    got = [p.can(menu, "copy")]
    p.pick(menu, "copy")
    got += [p.until(lambda: out(p.app, "copied"), "1"), p.text("first")]
    judge("list", got, ["copy", "1", "fourthree"])

    p.focus("second")
    hand.copy_key()
    time.sleep(0.5)
    p.app.inspect.idle(5)
    judge("copy-key", out(p.app, "copied"), "1")

    p.focus("first")
    p.do("press", f"{p.open('bar-go')}-go.secondField")
    p.closed("bar-go-menu")
    got = [p.until(lambda: focused(p.app), ["second"])]
    p.edit("selectAll", "paste")
    got += [p.until(lambda: p.text("second"), "three"), p.text("first"), focused(p.app)]
    judge("focus-moved", got, [["second"], "three", "fourthree", ["second"]])

    # Focused, a field has its caret at the end of its text.
    def scrolled():
        tree = p.app.tree()
        return round(find(tree, "long/box")["bounds"][1] - find(tree, "long")["bounds"][1])

    p.app.inspect.act("long", "focus")
    hand.type("x")
    p.until(lambda: p.text("long").endswith("Line 40x"), True)
    p.app.inspect.idle(5)
    end = scrolled()
    got = [end > 100]
    for edit, last in (("undo", "Line 40"), ("paste", "Line 40three")):
        p.app.inspect.call("scroll", id="long/box", y=0)
        got.append(p.until(scrolled, 0))
        p.edit(edit)
        got += [p.until(lambda: p.text("long").endswith(last), True), p.until(scrolled, end)]
    judge("long", got, [True, 0, True, end, 0, True, end])


def windows(app, side):
    """What `windows` sees, and what it must."""
    names = ("Window a", "Window b")
    a, b = (Person(OneOf(app, name[-1]), hand) for name, hand in zip(names, side.apart(app, names)))
    texts = lambda want: a.until(lambda: [a.text("first"), b.text("first")], want)

    # The press that brings a window forward puts no caret in its field (D213): the field takes the
    # focus from the next one.
    b.do("press", "first")
    b.app.inspect.idle(5)
    b.focus("first")
    b.hand.type("two")
    a.do("press", "first")
    a.app.inspect.idle(5)
    a.focus("first")
    a.hand.type("one")
    got = [texts(["one", "two"])]
    a.edit("selectAll", "copy")
    # Nothing is selected in this one's field, whatever is in the other's.
    menu = b.open("bar-edit")
    got.append(b.can(menu, "undo paste selectAll"))
    b.pick(menu, "paste")
    got.append(texts(["one", "twoone"]))
    menu = a.open("bar-edit")
    got.append(a.can(menu, "undo cut copy paste selectAll"))
    a.pick(menu, "cut")
    got += [texts(["", "twoone"]), focused(a.app), focused(b.app)]
    return got, [["one", "two"], "undo paste selectAll", ["one", "twoone"], "undo cut copy paste selectAll", ["", "twoone"], ["first"], ["first"]]


class Place:
    """Where the app runs on Linux: the display server, and a hand on it."""

    def __init__(self, side, path, surfaces, hand):
        self.side, self.path, self.hand = side, path, hand
        self.env = {**side.env, "KIT_OVERLAY_SURFACES": surfaces}

    def all(self, app, count):
        """The app's windows by title, once there are `count`."""
        end = time.time() + 10
        while len(found := self.side.windows(app)) < count:
            if time.time() > end:
                raise Stuck(f"{count} windows: {sorted(found)}")
            time.sleep(0.05)
        return found

    def one(self, app):
        """A hand on the app's one window."""
        return self.hand(next(iter(self.all(app, 1).values())))

    def apart(self, app, names):
        """A hand on each window, with none over another: sway's are put apart as they are found."""
        if self.side.name == "ours":
            # The one in front first, or it would be in the way of the other.
            for name, x in zip(reversed(names), (560, 10)):
                before = self.all(app, len(names))[name]
                self.hand(before).move_to(x, 60)
                end = time.time() + 3
                while self.all(app, len(names))[name]["x"] == before["x"] and time.time() < end:
                    time.sleep(0.02)
        found = self.all(app, len(names))
        return [self.hand(found[name]) for name in names]


def started(place, size, env):
    app = App(bundle=BUNDLE, size=size, cwd=KIT, env={**place.env, **env})
    app.wait_first_frame(30)
    app.wait_sockets()
    return app


def pointer_leaves(place, request):
    """What `pointer-leaves` sees, and what it must."""
    names = ("Window a", "Window b")
    app = started(place, None, {"EDIT_MENU_WINDOWS": "a,b"})
    try:
        a, b = (Person(OneOf(app, name[-1]), hand) for name, hand in zip(names, place.apart(app, names)))
        # As in `windows`: the press that brings a window forward puts no caret in its field (D213).
        for p, text in ((b, "two"), (a, "one")):
            p.do("press", "first")
            p.app.inspect.idle(5)
            p.focus("first")
            p.hand.type(text)
        got = [a.until(lambda: [a.text("first"), b.text("first")], ["one", "two"])]
        a.edit("selectAll")
        menu = a.open("bar-edit")
        x, y, w, h = a.node(f"{menu}-edit.copy")["bounds"]
        # A point of the window that the menu does not cover.
        width, height = place.all(app, 2)["Window a"]["size"]
        away = (width - 30, height - 30)
        mx, my, mw, mh = a.node(menu)["bounds"]
        assert not (mx <= away[0] <= mx + mw and my <= away[1] <= my + mh), (away, (mx, my, mw, mh))
        a.hand.press(x + w / 2, y + h / 2)
        a.hand.over(*away)
        a.closed(menu)
        b.pick(b.open("bar-edit"), "paste")
        got.append(b.until(lambda: b.text("first"), "twoone"))
        # What the app says of a copy that was not made (field_edits.rs).
        with open(app.err_path, errors="replace") as said:
            got.append(sum("was not put on the clipboard" in line for line in said))
        return got, [["one", "two"], "twoone", 0]
    finally:
        app.stop()


def another_app(place, request):
    """What `another-app` sees, and what it must."""
    apps = []
    shown = lambda: [w for w in request({"cmd": "windows"})["windows"] if w["mapped"]]
    try:
        apps.append(started(place, SIZE, {}))
        a = Person(apps[0], place.one(apps[0]))
        a.focus("first")
        a.hand.type("one")
        a.edit("selectAll")
        a.hand.copy_key()
        a.app.inspect.idle(5)
        # (With a token, as one the person opens: in front.)
        own = [w["id"] for w in shown()]
        apps.append(started(place, SIZE, {"KIT_NEW_INSTANCE": "1", "XDG_ACTIVATION_TOKEN": request({"cmd": "test_token"})["token"]}))
        b = Person(apps[1], place.hand(next(w for w in shown() if w["id"] not in own)))
        b.focus("first")
        b.hand.paste_key()
        got = [b.until(lambda: b.text("first"), "one")]
        b.edit("paste")
        got.append(b.until(lambda: b.text("first"), "oneone"))
        b.pick(b.open("area", by="secondary"), "paste")
        got.append(b.until(lambda: b.text("first"), "oneoneone"))
        b.focus("secret")
        b.hand.paste_key()
        got.append(b.until(lambda: out(b.app, "secret"), "3"))
        return got, ["one", "oneone", "oneoneone", "3"]
    finally:
        for app in apps:
            app.stop()


def judged(place):
    """Every check in one place."""
    from checks import check

    app = started(place, SIZE, {})
    try:
        app.inspect.idle(5)
        ask(Person(app, place.one(app)), lambda name, ok, seen: check(f"edit-menu.{place.path}.{name}", ok, seen))
    finally:
        app.stop()
    app = started(place, None, {"EDIT_MENU_WINDOWS": "a,b"})
    try:
        got, want = windows(app, place)
        check(f"edit-menu.{place.path}.windows", got == want, {"got": got, "want": want} if got != want else got)
    except Stuck as e:
        check(f"edit-menu.{place.path}.windows", False, {"stopped": str(e)})
    finally:
        app.stop()


def linux():
    from checks import check, failures
    from compositor import COMPOSITOR, ask as request
    from several_windows import Ours, Sway
    if not os.path.exists(BUNDLE):
        check("edit-menu.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    judged(Place(Sway(), "window", "0", SwayHand))
    if os.access(COMPOSITOR, os.X_OK):
        os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="em-", dir=os.path.join(KIT, "build")) as work:
            side = Ours(work)
            asked = lambda req: request(side.ctl, req)
            place = Place(side, "surface", "1", lambda corner: OursHand(asked, corner))
            try:
                judged(place)
                try:
                    got, want = pointer_leaves(place, asked)
                    check("edit-menu.surface.pointer-leaves", got == want, {"got": got, "want": want} if got != want else got)
                except Stuck as e:
                    check("edit-menu.surface.pointer-leaves", False, {"stopped": str(e)})
                try:
                    got, want = another_app(place, asked)
                    check("edit-menu.surface.another-app", got == want, {"got": got, "want": want} if got != want else got)
                except Stuck as e:
                    check("edit-menu.surface.another-app", False, {"stopped": str(e)})
            finally:
                side.end()
    elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
        check("edit-menu.surface", False, {"error": "no compositor, and this run must have one"})
    else:
        print("UNJUDGED edit-menu.surface: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
    return len(failures)


def mac():
    from mac_input import main

    def judge(window, verdict):
        ask(Person(window.app, MacHand(window)), verdict)

    return main("edit-menu.mac", NAMES, BUNDLE, SIZE, judge, {"KIT_SYSTEM_MENUS": "0", "KIT_TRACE_WINDOW": "1"})


if __name__ == "__main__":
    sys.exit(mac() if sys.platform == "darwin" else linux())
