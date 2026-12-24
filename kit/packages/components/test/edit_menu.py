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
  own window, and an edit goes to that field and never to the other window's.

On Linux in the shard's session, twice: menus drawn in the window (`edit-menu.window.…`) and in
surfaces of their own (`edit-menu.surface.…`). On macOS (`edit-menu.mac.…`) with input posted through
the system, menus drawn in the window: UNJUDGED where the session takes none.

    python3 packages/components/test/edit_menu.py   # after building test/app/editMenu.tsx

Exit status: the number of failures; on macOS 1 with a failure, 2 when a check could not be judged,
else 0."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, send_input, window_rect  # noqa: E402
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


class LinuxHand:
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
        # Of the session's one keyboard: with a new one (wtype), sway takes the keyboard from an open
        # popup and gives it back, and the key is lost between.
        send_input("key 1 down\nkey 1 up\n")

    def copy_key(self):
        self.driving.key("ctrl+c")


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
        self.until(lambda: focused(self.app) != [], True)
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


def steps(p, judge):
    hand = p.hand

    menu = p.open("bar-edit")
    got = [p.can(menu, "")]
    p.leave(menu)
    got.append(p.until(lambda: focused(p.app), ["bar-edit"]))
    judge("no-field", got, ["", ["bar-edit"]])

    p.focus("first")
    hand.type("one")
    p.until(lambda: p.text("first"), "one")
    menu = p.open("bar-edit")
    judge("typed", p.can(menu, "undo paste selectAll"), "undo paste selectAll")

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


def windows(app):
    """What `windows` sees, and what it must."""
    from several_windows import Sway
    side, names = Sway(), ("Window a", "Window b")
    end = time.time() + 10
    while not all(name in side.windows(app) for name in names):
        if time.time() > end:
            raise Stuck(f"windows: {sorted(side.found(app))}")
        time.sleep(0.05)
    places = side.windows(app)
    a, b = (Person(OneOf(app, name[-1]), LinuxHand(places[name])) for name in names)
    texts = lambda want: a.until(lambda: [a.text("first"), b.text("first")], want)

    b.focus("first")
    b.hand.type("two")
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


def linux():
    from checks import check, failures
    if not os.path.exists(BUNDLE):
        check("edit-menu.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    for path, surfaces in (("window", "0"), ("surface", "1")):
        app = App(bundle=BUNDLE, size=SIZE, cwd=KIT, env={"KIT_OVERLAY_SURFACES": surfaces})
        try:
            app.wait_first_frame(30)
            app.wait_sockets()
            app.inspect.idle(5)
            ask(Person(app, LinuxHand(window_rect(app.p.pid))), lambda name, ok, seen: check(f"edit-menu.{path}.{name}", ok, seen))
        finally:
            app.stop()
        app = App(bundle=BUNDLE, size=None, cwd=KIT, env={"KIT_OVERLAY_SURFACES": surfaces, "EDIT_MENU_WINDOWS": "a,b"})
        try:
            app.wait_first_frame(30)
            app.wait_sockets()
            got, want = windows(app)
            check(f"edit-menu.{path}.windows", got == want, {"got": got, "want": want} if got != want else got)
        except Stuck as e:
            check(f"edit-menu.{path}.windows", False, {"stopped": str(e)})
        finally:
            app.stop()
    return len(failures)


def mac():
    from mac_input import main

    def judge(window, verdict):
        ask(Person(window.app, MacHand(window)), verdict)

    return main("edit-menu.mac", NAMES, BUNDLE, SIZE, judge, {"KIT_SYSTEM_MENUS": "0"})


if __name__ == "__main__":
    sys.exit(mac() if sys.platform == "darwin" else linux())
