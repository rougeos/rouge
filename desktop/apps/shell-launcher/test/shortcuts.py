#!/usr/bin/env python3
"""The list of shortcuts, in the launcher's panel (T741): the desktop's one program under our compositor with
`rouge-menus`, and an app of ours whose windows say what has run in them (commands.py, whose desktop this is). Which
of its two views the panel is to show is the compositor's, and its own check's (launcher_views); here is what is drawn:

- `shortcuts.first-picture`: at Command-? the first picture of the panel is the whole list, with the app's shortcuts;
  `.of-a-slow-app`: also when the app answers a few milliseconds late. `.the-apps-again`: at Command-Space right
  after it, the first picture is the apps.
- `.sheet`: with nothing typed the app's shortcuts are there with their places, and the desktop's own; one that cannot
  run now is there too, and one without a shortcut is not.
- `.runs`: what is typed finds one, and Return runs it in the window that is in front again. `.cannot-run`: not one
  that cannot.
- `.each-key`: from the list the launcher's key goes to the apps, and back with the list's, each with its field empty
  and the keyboard in it. `.the-button`: so does the button beside the field. `.its-row`: and the launcher's row.
- `.changed-in-front`: the app's go with its window, and Return does not run the one that is then the first.
- `.none`: with no menus in front, or an app that does not answer, the desktop's own are there as quickly.

Linux:

    python3 ../desktop/apps/shell-launcher/test/shortcuts.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, signal, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from commands import APPS, Commands, Writer, missing_for_commands, settled  # noqa: E402
from checks import check, failures  # noqa: E402
from launcher import ENTER, ESC, LOGO, PLATE, SCREEN, SHIFT, SPACE  # noqa: E402
from compositor import ask, wait_for  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402

SLASH = 53
OWN = ["Launcher", "Shortcuts", "Go to the Dock", "Screen Reader"]


class Shortcuts(Commands):
    # (Here the panel waits 0.6 s for its picture, not the 50 ms of `PICTURE` in launcher.rs: what comes sooner came for the word.)
    compositor = {**Commands.compositor, "ROUGE_COMPOSITOR_TEST_OPENING_MS": "3000"}

    def list_key(self):
        self.key(LOGO, "press")
        self.hold(SHIFT, SLASH)
        self.key(LOGO, "release")

    def list_key_of_a_slow_app(self, process):
        """The same, and the app in front says nothing for some milliseconds: it answers within the time it has."""
        self.key(LOGO, "press")
        self.key(SHIFT, "press")
        os.kill(process, signal.SIGSTOP)
        try:
            self.key(SLASH, "press")
            time.sleep(0.012)
        finally:
            os.kill(process, signal.SIGCONT)
        for code in (SLASH, SHIFT, LOGO):
            self.key(code, "release")

    def sheet(self, prefix="shortcuts-command-"):
        """The shortcuts in the list, in order: the name, the place with the keys, and the state of each."""
        out = []

        def walk(node):
            if (node.get("id") or "").startswith(prefix):
                out.append((node.get("label"), node.get("description"), sorted(node.get("states") or [])))
            for child in node.get("children") or []:
                walk(child)
        walk(self.tree())
        return out

    def called(self):
        return [name for name, *_ in self.sheet()]

    def has(self, *names, timeout=5):
        return bool(wait_for(lambda: self.called() == list(names), timeout, 0.02))

    def text_in(self, view):
        node = self.node(f"{view}-field")
        return None if node is None else node.get("value", "")

    def shown(self):
        """Which of the two is there, once one is."""
        return wait_for(lambda: next((v for v in ("launcher", "shortcuts") if self.text_in(v) is not None), None), 5, 0.02)

    def comes(self, view):
        """It is there, and its field has the keyboard: that goes to a new field with its first picture."""
        return bool(wait_for(lambda: "focused" in ((self.node(f"{view}-field") or {}).get("states") or []), 5, 0.02)) and self.now()["open"]

    def away(self):
        """The panel is away, and drawn with the apps again."""
        now = self.now()
        if now["open"]:
            self.list_key() if now["view"] == "shortcuts" else self.chord()
        return self.is_closed() and bool(wait_for(lambda: self.text_in("launcher") == "", 5, 0.01))

    def presses(self, id):
        # (`launcher` is the surface, which has the room for the shadow too.)
        node, panel = self.node(id), self.node("launcher")
        (x, y, width, height), size = node["bounds"], panel["bounds"]
        at = {"x": (SCREEN[0] - size[2]) / 2 + x + width / 2, "y": (SCREEN[1] - size[3]) / 2 + y + height / 2}
        ask(self.ctl, {"cmd": "test_motion", **at})
        for state in ("press", "release"):
            ask(self.ctl, {"cmd": "test_button", **at, "state": state})

    def first(self, key):
        """The panel's first picture after a key, which of its frames it is, and the picture a moment later."""
        key()
        answer = {}
        wait_for(lambda: answer.update(ask(self.ctl, {"cmd": "picture"})) or answer["launcher_frames"], 5, 0)
        time.sleep(0.6)
        return png_rows(answer["png"]), answer["launcher_frames"], self.picture()


def differ(one, other):
    """How many of the points under the field, 4 apart, are of another color."""
    left, top = (SCREEN[0] - PLATE[0]) // 2 + 4, (SCREEN[1] - PLATE[1]) // 2 + 64
    points = [(x, y) for y in range(top, top + PLATE[1] - 76, 4) for x in range(left, left + PLATE[0] - 8, 4)]
    return sum(not near(pixel(one, *p), pixel(other, *p)) for p in points)


def pictures(d):
    w = Writer(d, d.address, {"key": "a", "count": 40})
    try:
        wait_for(lambda: d.in_front() == "Window a", 10, 0.05) or d.front("Window a")
        settled(d)
        d.is_ready()
        d.first(d.chord)  # (The first of each has the fonts and the material to make.)
        d.away()
        whole, slow, back, took = [], [], [], []
        for _ in range(6):
            d.is_ready()
            time.sleep(0.3)
            before = len(d.now()["shown_us"])
            first, frame, later = d.first(d.list_key)
            whole.append((frame, differ(first, later)))
            took += [round(us / 1000) for us in d.now()["shown_us"][before:]]
            d.list_key()
            first, frame, later = d.first(d.chord)
            back.append((frame, differ(first, later)))
            d.away()
            d.is_ready()
            time.sleep(0.3)
            first, frame, later = d.first(lambda: d.list_key_of_a_slow_app(w.a.p.pid))
            slow.append((frame, differ(first, later)))
            d.away()
        print(f"MEASURE shortcuts: from the key to the list on the screen, ms: {took}", flush=True)
        is_told = max(took) < 400
        is_right = lambda seen: is_told and all(n < 20 for frame, n in seen if frame == 1) and sum(frame == 1 for frame, _ in seen) >= 3
        check("shortcuts.first-picture", is_right(whole), {"(frame, points that are others later)": whole})
        # (A machine that is held up for a moment may miss it once or twice.)
        check("shortcuts.of-a-slow-app", sum(n < 20 for frame, n in slow if frame == 1) >= 3, {"(frame, points that are others later)": slow})
        check("shortcuts.the-apps-again", is_right(back), {"(frame, points that are others later)": back})
    finally:
        w.a.stop()


def the_list(d):
    w = Writer(d, d.address, {"key": "a", "canErase": False}, {"key": "b", "isBold": True}, n=1)
    try:
        d.opened(2)
        d.front("Window a")
        settled(d)
        d.is_ready()
        d.list_key()
        there = d.has("Bold", "Erase_All", *OWN)
        rows = d.sheet()
        places = [where for _, where, _ in rows]
        dimmed = [name for name, _, states in rows if "disabled" in states]
        check("shortcuts.sheet", there and places[:2] == ["Text, ⌘B", "Edit, ⇧⌘⌫"] and places[2].startswith("⌘") and places[3] == "⌘?" and dimmed == ["Erase_All"],
              {"rows": rows})
        d.type("eras")
        only = d.has("Erase_All")
        d.key(ENTER)
        time.sleep(0.5)
        check("shortcuts.cannot-run", only and w.ran() == [] and d.now()["open"], {"listed": d.called(), "ran": w.ran(), "now": d.now()})
        d.key(ESC)
        wait_for(lambda: d.text_in("shortcuts") == "", 5, 0.01)
        d.type("bol")
        d.has("Bold")
        d.key(ENTER)
        closed = d.is_closed()
        wait_for(w.ran, 5, 0.02)
        time.sleep(0.5)
        check("shortcuts.runs", closed and w.ran() == ["a bold"] and d.in_front() == "Window a", {"closed": closed, "ran": w.ran(), "in front": d.in_front()})

        # From one to the other.
        d.away()
        d.is_ready()
        d.list_key()
        steps = [d.comes("shortcuts")]
        d.type("bo")
        steps.append(d.has("Bold"))
        d.chord()
        steps += [d.comes("launcher"), d.text_in("launcher") == ""]
        d.type("tas")
        steps.append(d.lists("org.example.TaskManager"))
        d.list_key()
        steps += [d.comes("shortcuts"), d.text_in("shortcuts") == "", d.has("Bold", "Erase_All", *OWN)]
        d.type("bo")
        steps.append(d.has("Bold"))
        d.list_key()
        steps.append(d.is_closed())
        check("shortcuts.each-key", all(steps), {"steps": steps, "now": d.now()})

        d.away()
        d.is_ready()
        d.chord()
        d.comes("launcher")
        d.presses("launcher-field-switch")
        steps = [d.comes("shortcuts")]
        d.type("bo")
        steps.append(d.has("Bold"))
        d.presses("shortcuts-field-switch")
        steps.append(d.comes("launcher"))
        d.type("tas")
        steps.append(d.lists("org.example.TaskManager"))
        check("shortcuts.the-button", all(steps), {"steps": steps, "now": d.now()})

        d.list_key()
        d.comes("shortcuts")
        d.type("laun")
        steps = [d.has("Launcher")]
        d.key(ENTER)
        steps += [d.comes("launcher"), d.now()["open"], d.shows(APPS)]
        check("shortcuts.its-row", all(steps), {"steps": steps, "now": d.now()})
        d.away()

        # An app that does not answer, and a window with no menus.
        took = {}
        for name, end in (("answers", None), ("is silent", signal.SIGSTOP)):
            took[name] = []
            for _ in range(5):
                d.is_ready()
                if end:
                    os.kill(w.a.p.pid, end)
                try:
                    start = time.monotonic()
                    d.list_key()
                    is_there = d.has(*(OWN if end else ["Bold", "Erase_All", *OWN]))
                    took[name].append(round((time.monotonic() - start) * 1000) if is_there else 5000)
                finally:
                    os.kill(w.a.p.pid, signal.SIGCONT)
                d.away()

        # The window in front goes, with one of its commands selected and one of the desktop's under it.
        w.set({"key": "a"}, {"key": "b"})
        d.opened(2)
        d.front("Window b")
        settled(d)
        d.is_ready()
        since = len(w.ran())
        d.list_key()
        d.comes("shortcuts")
        d.type("er")
        both = d.has("Erase_All", "Launcher", "Screen Reader") and "selected" in d.sheet()[0][2]
        w.set({"key": "a"})
        left = d.has("Launcher", "Screen Reader")
        rows = d.sheet()
        d.key(ENTER)
        time.sleep(1)
        stays = d.now()["open"] and d.text_in("shortcuts") == "er"
        check("shortcuts.changed-in-front", both and left and "selected" not in rows[0][2] and stays and w.ran()[since:] == [],
              {"both": both, "after": rows, "stays": stays, "ran": w.ran()[since:]})
        d.away()

        w.set({"key": "none", "hasMenus": False})
        wait_for(lambda: d.in_front() == "Window none", 5, 0.02) or d.front("Window none")
        settled(d)
        d.is_ready()
        d.list_key()
        none = d.has(*OWN)
        check("shortcuts.none", none and max(took["is silent"]) < 500 and statistics.median(took["is silent"]) < statistics.median(took["answers"]) + 60,
              {"ms": took, "no menus": d.called()})
        d.away()
    finally:
        w.a.stop()


def main():
    if missing_for_commands("shortcuts"):
        return len(failures)
    d = Shortcuts()
    try:
        d.is_ready()
        d.shows(APPS)
        pictures(d)
        the_list(d)
    finally:
        d.stop("shortcuts")
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
