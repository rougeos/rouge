#!/usr/bin/env python3
"""The press that brings a window forward (D213), on our compositor, which sends that press before the
window has the keyboard. The app is test/app/firstClick.tsx: a window `a` and a window `b` put in
front of it, apart from it, before each step.

- `first-click.caret`: it leaves the focused field's caret where it was. `.selection`: and the text
  selected in it. `.field`: it gives another field no focus, and the next press does. `.long`: nor a
  multi-line field, pressed on its box's edge.
- `.destructive`: it runs no destructive button, and the next press does.
- `.text`: it keeps the selection of selectable text. `.link`: a link in such text acts.
- `.plain`: a plain button and an element of the app's own act on it. `.marked`: and both are told
  which press it was (`isActivating`), the next one not.

    python3 packages/components/test/first_click.py   # after building test/app/firstClick.tsx

Exit status: the number of failures."""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from edit_menu import OneOf, OursHand  # noqa: E402
from kitapp import App, find  # noqa: E402
from reading import focused  # noqa: E402
from several_windows import Ours  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "first_click.mjs")


class Desk:
    """The two windows, and a hand on them."""

    def __init__(self, side, app):
        self.side, self.app, self.a = side, app, OneOf(app, "a")

    def window(self, name):
        return self.side.windows(self.app)[f"Window {name}"]

    def apart(self):
        if not wait_for(lambda: len(self.side.windows(self.app)) == 2, 10):
            raise RuntimeError(f"two windows: {sorted(self.side.windows(self.app))}")
        for name, x in (("b", 560), ("a", 10)):
            before = self.window(name)
            self.hand(name).move_to(x, 60)
            wait_for(lambda: self.window(name)["x"] != before["x"], 3, 0.02)
        a, b = self.window("a"), self.window("b")
        if a["x"] + a["size"][0] > b["x"]:
            raise RuntimeError(f"the windows cover each other: {a} {b}")

    def hand(self, name):
        return OursHand(lambda req: self.request(req), self.window(name))

    def request(self, req):
        answer = ask(self.side.ctl, req)
        if not answer.get("ok"):
            raise RuntimeError(f"{req}: {answer}")
        return answer

    def node(self, id):
        node = find(self.a.tree(), id)
        if not node or not node.get("bounds"):
            raise RuntimeError(f"{id} is not in window a")
        return node

    def value(self, id):
        return self.node(id).get("value") or ""

    def out(self, id):
        return self.node(f"out-{id}").get("name", "").split("=", 1)[-1]

    def focus(self):
        return focused(self.a)

    def rest(self):
        for name in ("a", "b"):
            self.app.inspect.idle(5, surface=name)

    def press(self, id, at=0.5, down=0.5, times=1):
        """A press in `id` of window a, `at` of its width and `down` of its height."""
        x, y, w, h = self.node(id)["bounds"]
        for _ in range(times):
            self.hand("a").press(x + w * at, y + h * down)
        self.rest()

    def behind(self):
        """Window b gets the keyboard: a is behind it."""
        # Longer than a double press, so that the next press is the first of its run.
        time.sleep(0.7)
        self.request({"cmd": "test_focus", "id": self.window("b")["id"]})
        if not wait_for(lambda: self.window("b")["focused"] and not self.window("a")["focused"], 5, 0.02):
            raise RuntimeError("window a kept the keyboard")
        self.rest()

    def front(self):
        """A press on window a's empty top, so that it has the keyboard."""
        self.hand("a").press(200, 24)
        if not wait_for(lambda: self.window("a")["focused"], 5, 0.02):
            raise RuntimeError("window a did not get the keyboard")
        self.rest()

    def type(self, text):
        self.hand("a").type(text)
        self.rest()

    def chord(self, key):
        self.hand("a").key(OursHand.KEYS[key], OursHand.CTRL)
        self.rest()

    def clear(self, id):
        self.front()
        self.press(id)
        self.chord("a")
        self.hand("a").key(14)  # Backspace
        self.rest()


def steps(desk):
    desk.front()
    desk.press("first")
    desk.type("ab")
    check("first-click.arrives", desk.value("first") == "ab" and desk.focus() == ["first"], [desk.value("first"), desk.focus()])

    desk.behind()
    desk.press("first", at=0.01)
    desk.type("c")
    check("first-click.caret", desk.value("first") == "abc", desk.value("first"))

    desk.chord("a")
    desk.behind()
    desk.press("first", at=0.9)
    desk.type("e")
    check("first-click.selection", desk.value("first") == "e", desk.value("first"))

    desk.behind()
    desk.press("second")
    one = desk.focus()
    desk.press("second")
    check("first-click.field", [one, desk.focus()] == [["first"], ["second"]], [one, desk.focus()])

    desk.behind()
    desk.press("long", down=0.04)
    check("first-click.long", desk.focus() == ["second"], desk.focus())

    desk.behind()
    desk.press("delete")
    one = desk.out("deleted")
    desk.press("delete")
    check("first-click.destructive", [one, desk.out("deleted")] == ["0", "1"], [one, desk.out("deleted")])

    for id, readout, want in (("act", "tracked", ["1", "10"]), ("plain", "pressed", ["1", "10"])):
        desk.behind()
        desk.press(id)
        one = desk.out(readout)
        desk.press(id)
        check(f"first-click.marked.{id}", [one, desk.out(readout)] == want, [one, desk.out(readout)])
    desk.behind()
    desk.press("tile")
    check("first-click.plain", desk.out("acted") == "1", desk.out("acted"))

    # A word of the selectable text, copied after the press from behind and pasted into a field.
    desk.clear("second")
    desk.press("words", at=0.05, times=2)
    desk.behind()
    desk.press("words", at=0.95)
    desk.chord("c")
    desk.press("second")
    desk.chord("v")
    check("first-click.text", desk.value("second") == "alpha", desk.value("second"))

    desk.behind()
    desk.press("help")
    check("first-click.link", desk.out("linked") == "1", desk.out("linked"))


def main():
    os.chdir(KIT)
    if not os.path.exists(BUNDLE):
        check("first-click.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return 1
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("first-click.app", False, "no compositor, and this run must have one")
            return 1
        print("UNJUDGED first-click: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return 0
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="fc-", dir=os.path.join(KIT, "build")) as work:
        side = Ours(work)
        app = App(bundle=BUNDLE, cwd=KIT, env=side.env)
        try:
            app.wait_first_frame(30)
            app.wait_sockets()
            desk = Desk(side, app)
            desk.apart()
            steps(desk)
        except RuntimeError as e:
            check("first-click.steps", False, str(e))
        finally:
            app.stop()
            side.end()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
