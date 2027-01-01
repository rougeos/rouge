#!/usr/bin/env python3
"""The menus of the app in front, in the desktop's bar (T2369; docs/proposals/app-commands-on-the-desktop.md): the
desktop's one program under our compositor, `rouge-menus` as it ships, a bus of the check's own, and first an app of
ours whose windows say what has run in them (packages/components/test/app/exportedMenus.tsx), then Files itself.

- `app-menus.titles`: the titles are in the bar after the app's name, in the app's order.
- `.opens`: a press opens a menu under its title, with its keys, its check, what cannot run now and the menu in it.
  `.keeps-the-front`: the window is still the one in front meanwhile.
- `.runs`: a press on a row runs it once, in the window that has the keyboard again, and the menu is away.
  `.a-menu-in-it`: so does a row of a menu in the menu. `.cannot-run`: one that cannot run now does nothing, and the menu stays.
- `.changes-while-open`: what the app changes meanwhile is there at once.
- `.keys`: from the system menu Right goes on to the app's name and its menus, title by title, and to what is after them; Return runs the
  row that is chosen. `.escape`: the window has the keyboard again, and nothing ran.
- `.of-the-window-in-front`: with two windows the menus are of the one in front, and run in it.
- `.follows` (T3007): with a menu of the bar's start open (the mark's, the name's, a title's), the pointer on
  another of the three opens that one, alone. `.follows-from-the-keys`: also where the keys opened it; a press
  switches, and on the open one's title closes. `.follows-held`: a press held goes along them too.
- `.held-row` (T3019): a press held from a title to a row, also after other titles, runs the row once and closes the
  menu, and the next press opens. `.held-row-system-menu`: so does a row of the system menu; `name-menu.held-row`:
  and one of the menu under the name.
- `.another-in-front`: another window comes to the front while a menu is open: it closes, and nothing runs.
  `.where-its-row-was`: nor by a press on that place at once. `.window-went`: so too where the window itself goes.
- `.none`: a window without menus has its app's name alone.
- `name-menu.*` (T2537): the menu under the name, for apps without menus. Hide takes the app's windows away and no
  other, one minimized before stays so, the dock gets no item; Show All, Command-H, the switcher, Hide Others, Quit.
- `quit-key.*` (T3030): a menu that holds only Quit is no title beside the app's name, and one with an item more is;
  Command-Q quits the app with either, with no such menu, and with no commands at all. It does nothing to the
  desktop's own programs: not with no window, nor with the bar's menu open.
- `.slow`: the app does not answer: the menu that was open stays for a moment, then the next one says so, and it is
  whole at its next opening.
- `files.new-window`: Files with two windows in two folders. New Window in the bar's File menu opens the folder of the
  window in front, whichever it is, as the shortcut does. `files.a-question`: while Files asks something in a window,
  its New Window cannot be chosen, and by the keys it does nothing. `files.closed`: with the window in front closed,
  the menu is the other one's.

The desktop is the launcher's commands' (../desktop/apps/shell-launcher/test/commands.py), and so is what is needed for it. Linux:

    python3 ../desktop/apps/shell-menubar/test/app_menus.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, signal, sys, tempfile, time
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
FILES = os.path.join(KIT, "..", "apps", "files")
sys.path.insert(0, os.path.join(KIT, "..", "desktop", "apps", "shell-launcher", "test"))
from commands import ONCE, QUIET_S, WRITER, Commands, Writer, missing_for_commands, settled  # noqa: E402 (it sets the paths to the rest)
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from launcher import ENTER, ESC, LOGO, ask_ok  # noqa: E402
from painter import ask, wait_for  # noqa: E402

CTRL, KEY_N, GRAVE, LEFT, RIGHT, UP = 29, 49, 41, 105, 106, 103
TAB, KEY_H, KEY_M, KEY_Q = 15, 35, 50, 16
WINDOW_ITEM = re.compile(r"^dock-window-\d+$")
SYSTEM = "menu-bar-system"
TITLE = re.compile(r"^menu-bar-app-menu-(-?\d+)$")
MENU = re.compile(r"^menu-bar-app-menu--?\d+-menu$")
# The fewest of the 1600 watched pixels that a menu changes: its words and its tone.
MENU_PIXELS = 40
# Longer than a frame, and shorter than the compositor waits for a menu that replaces another.
LATE_MS = 25
ROW = re.compile(r"^menu-bar-app-menu--?\d+-menu(-row:-?\d+-menu)*-row:-?\d+$")


def walk(node):
    yield node
    for child in node.get("children") or []:
        yield from walk(child)


class Bar(Commands):
    """The desktop, and its bar's part at the start."""

    # (The compositor says each order to hide or show that the bar gives it, and why it did nothing: T3104.)
    compositor = {**Commands.compositor, "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::minimize=debug,rouge_compositor::feed=debug"}

    def titles(self, tree=None):
        """The titles in their order, each with its id."""
        return [(n.get("label"), n["id"]) for n in walk(tree or self.tree()) if TITLE.match(n.get("id") or "")]

    def has(self, *titles, timeout=5):
        return bool(wait_for(lambda: [title for title, _ in self.titles()] == list(titles), timeout, 0.01))

    def title(self, name):
        return next((id for title, id in self.titles() if title == name), None)

    def open(self, tree=None):
        """The titles whose menus are open, and the key of a menu that is open and has no title in the bar."""
        tree = tree or self.tree()
        titles = {f"{id}-menu": title for title, id in self.titles(tree)}
        return [titles.get(n["id"], n["id"]) for n in walk(tree) if MENU.match(n.get("id") or "")]

    def rows(self):
        """The rows of the open menu: each one's words, and its states."""
        return [(n.get("label"), n.get("states") or []) for n in walk(self.tree()) if (n.get("role") or "") == "menuitem" and "menu-bar-app-menu" in (n.get("id") or "")]

    def row(self, name):
        return next((n for n in walk(self.tree()) if n.get("label") == name and ROW.match(n.get("id") or "")), None)

    def click(self, node):
        """(The bar's surface begins at the screen's corner: its points are the screen's.)"""
        x, y, w, h = node["bounds"]
        ask_ok(self.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def opens_menu(self, name, row=None):
        """A press on this title: whether its menu comes, with this row in it."""
        id = self.title(name)
        if id is None:
            return False
        self.click(self.node(id))
        return bool(wait_for(lambda: self.open() == [name] and (row is None or self.row(row)), 5, 0.005))

    def is_shut(self, title):
        """No menu is open, and this window has the keyboard."""
        return bool(wait_for(lambda: self.open() == [] and self.in_front() == title, 5, 0.01))

    def from_the_keys(self):
        """The system menu, by the key to the bar."""
        self.key(CTRL, "press")
        self.key(ESC)
        self.key(CTRL, "release")
        return bool(wait_for(lambda: self.node(f"{SYSTEM}-menu"), 5, 0.01))

    def windows(self):
        return ask(self.ctl, {"cmd": "windows"})["windows"]


def watch(d):
    """Has the compositor count, in each frame from now on, the pixels that are not as now, where the menu under
    Text and the one under Edit both lie: under Edit's title, in their first row."""
    x, y, _, height = d.node(d.title("Edit"))["bounds"]
    time.sleep(QUIET_S)
    ask_ok(d.ctl, {"cmd": "watch", "rect": [round(x) + 4, round(y + height) + 8, 80, 20]})


def watched(d):
    time.sleep(QUIET_S)
    return ask(d.ctl, {"cmd": "watch"})["differing"]


def is_one_step(frames):
    """From the first frame with a menu on, every frame has one. (The counts that were read with none are all 0.)"""
    first = next((n for n, pixels in enumerate(frames) if pixels >= MENU_PIXELS), None)
    return first is not None and min(frames[first:]) >= MENU_PIXELS


def point_at(d, name):
    x, y, width, height = d.node(d.title(name))["bounds"]
    ask(d.ctl, {"cmd": "test_motion", "x": x + width / 2, "y": y + height / 2})


# The left end of the bar, whose menus follow the pointer among themselves (T3007): the system menu's mark, the
# app's name, the app's titles.
MARK, NAME = SYSTEM, "menu-bar-app-menu-name"


def left_open(d):
    """The menus of the bar's start that are open: the system menu's, the name's, the app's by title."""
    tree = d.tree()
    return [what for what, key in (("mark", f"{MARK}-menu"), ("name", f"{NAME}-menu")) if find(tree, key)] + d.open(tree)


def left_id(d, what):
    return {"mark": MARK, "name": NAME}.get(what) or d.title(what)


def middle(d, id):
    x, y, width, height = d.node(id)["bounds"]
    return round(x + width / 2), round(y + height / 2)


def point(d, x, y):
    ask(d.ctl, {"cmd": "test_motion", "x": x, "y": y})


def button(d, x, y, state):
    ask_ok(d.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})


def becomes(d, what):
    """That this menu of the start comes, alone. What is open instead, or None."""
    return None if wait_for(lambda: left_open(d) == [what], 3, 0.01) else left_open(d)


def follows(d, w):
    """With a menu of the bar's start open, the pointer on another of its titles opens that one (T3007)."""
    settled(d)
    # Each of the start's to each kind of other, and far jumps: the mark to a title past the name, and back.
    way = ["name", "Text", "Edit", "Text", "name", "mark", "name", "mark", "Text", "mark", "Edit", "mark"]
    ask_ok(d.ctl, {"cmd": "test_click", "x": middle(d, MARK)[0], "y": middle(d, MARK)[1]})
    said = [("mark", becomes(d, "mark"))]
    for what in way:
        point(d, *middle(d, left_id(d, what)))
        said.append((what, becomes(d, what)))
        time.sleep(QUIET_S)
        if left_open(d) != [what]:
            said.append((what, "did not stay", left_open(d)))
    d.key(ESC)
    check("app-menus.follows", all(one[1] is None for one in said) and d.is_shut("Window a"), {"said": said, "in front": d.in_front(), "open": left_open(d)})

    # Opened by the keys, the same. A press on another one's title switches too (a screen reader or a
    # tablet's pen may press with no motion first), and a press on the open one's closes.
    by_keys = [d.from_the_keys()]
    point(d, *middle(d, left_id(d, "Edit")))
    by_keys.append(becomes(d, "Edit") is None)
    x, y = middle(d, MARK)
    ask_ok(d.ctl, {"cmd": "test_click", "x": x, "y": y})
    by_keys.append(becomes(d, "mark") is None)
    ask_ok(d.ctl, {"cmd": "test_click", "x": x, "y": y})
    by_keys.append(d.is_shut("Window a"))
    check("app-menus.follows-from-the-keys", all(by_keys), {"from the keys, to Edit, to the mark, shut by the mark": by_keys, "open": left_open(d)})

    ran = len(w.ran())
    # A press on the mark, held and dragged along the titles: each one's menu opens, and where it is let go on a
    # title that menu stays. (A row chosen by the same press: `held_row`.)
    x, y = middle(d, MARK)
    button(d, x, y, "press")
    said = [("mark", becomes(d, "mark"))]
    for what in ("name", "Edit", "Text"):
        point(d, *middle(d, left_id(d, what)))
        said.append((what, becomes(d, what)))
    button(d, *middle(d, left_id(d, "Text")), "release")
    time.sleep(QUIET_S)
    said.append(("Text, released", becomes(d, "Text")))
    d.key(ESC)
    shut = d.is_shut("Window a")
    # From a title to the mark, and released there.
    x, y = middle(d, left_id(d, "Edit"))
    button(d, x, y, "press")
    said.append(("Edit", becomes(d, "Edit")))
    point(d, *middle(d, MARK))
    said.append(("mark", becomes(d, "mark")))
    button(d, *middle(d, MARK), "release")
    time.sleep(QUIET_S)
    said.append(("mark, released", becomes(d, "mark")))
    d.key(ESC)
    stayed = d.is_shut("Window a")
    # Dragged to the mark and let go on nothing: closed.
    button(d, x, y, "press")
    point(d, *middle(d, MARK))
    away_from = becomes(d, "mark")
    point(d, 900, 600)
    button(d, 900, 600, "release")
    away = d.is_shut("Window a")
    check("app-menus.follows-held", all(one[1] is None for one in said) and shut and stayed and away_from is None and away and len(w.ran()) == ran,
          {"said": said, "shut": [shut, stayed], "let go on nothing": [away_from, away], "ran": w.ran()[ran:], "open": left_open(d)})


def a_row(d, label):
    """The row of the open menu that says this, also of the system menu and the name's."""
    return next((n for n in walk(d.tree()) if n.get("label") == label and (n.get("role") or "") == "menuitem"), None)


def holds_to(d, press, row, over=()):
    """A press on `press`, held over the titles `over` and on to this row, and let go there. Whether the row was there."""
    x, y = middle(d, left_id(d, press))
    button(d, x, y, "press")
    becomes(d, press)
    for what in over:
        point(d, *middle(d, left_id(d, what)))
        becomes(d, what)
    found = wait_for(lambda: a_row(d, row), 3, 0.01)
    if not found:
        button(d, x, y, "release")
        return False
    x, y = middle(d, found["id"])
    point(d, x, y)
    time.sleep(QUIET_S)
    button(d, x, y, "release")
    return True


def held_row(d, w):
    """A press held from a title to a row runs the row, and the menu is away (T3019)."""
    settled(d)
    ran = len(w.ran())
    said = []
    for press, over, row, runs in (("Text", (), "Bold", "a bold"), ("Edit", (), "Erase_All", "a erase"),
                                    ("Edit", ("Text",), "Bold", "a bold"), ("mark", ("name", "Edit"), "Erase_All", "a erase")):
        before = len(w.ran())
        found = holds_to(d, press, row, over)
        shut = d.is_shut("Window a")
        wait_for(lambda: len(w.ran()) > before, 3, 0.02)
        time.sleep(QUIET_S)
        said.append((press, over, row, found and shut and w.ran()[before:] == [runs], w.ran()[before:], left_open(d)))
        d.key(ESC)
        d.is_shut("Window a")
    # The press after such a one opens, and does not only close what was left.
    opened = d.opens_menu("Text", "Bold")
    d.key(ESC)
    d.is_shut("Window a")
    check("app-menus.held-row", all(one[3] for one in said) and opened and len(w.ran()) == ran + 4, {"said": said, "the next press opens": opened, "open": left_open(d)})

    # The system menu's too: Settings, which here only says that it was started. (The row is there only for the
    # system's own: `image=True`.)
    command, told = d.marks("com.rougeos.Settings")
    d.install("com.rougeos.Settings", "Settings", command, image=True)
    said = []
    for press, over in (("mark", ()), ("Text", ("name", "mark"))):
        if os.path.exists(told):
            os.remove(told)
        found = holds_to(d, press, "Settings…", over)
        started = bool(found) and bool(wait_for(lambda: os.path.exists(told), 5, 0.02))
        said.append((press, over, bool(found), started, left_open(d)))
        d.key(ESC)
        d.is_shut("Window a")
        time.sleep(QUIET_S)
    check("app-menus.held-row-system-menu", all(one[2] and one[3] and one[4] == [] for one in said), {"said": said})


def along_the_bar(d, first, *then):
    """A menu opened, and the pointer on to the next titles with it open: what was drawn."""
    watch(d)
    d.opens_menu(first)
    for name in then:
        time.sleep(QUIET_S)
        point_at(d, name)
        wait_for(lambda: d.open() == [name] and d.rows(), 5, 0.01)
    frames = watched(d)
    d.key(ESC)
    d.is_shut("Window a")
    return frames


def not_answering_along(d, w):
    """The same, to a menu of an app that does not answer: what the tree said, and what was drawn."""
    watch(d)
    d.opens_menu("Text", "Bold")
    os.kill(w.a.p.pid, signal.SIGSTOP)
    said, start = [], time.monotonic()
    try:
        point_at(d, "Edit")
        while time.monotonic() < start + 2:
            tree = d.tree()
            now = [*d.open(tree), *(n.get("label") for n in walk(tree) if (n.get("role") or "") == "menuitem" and "app-menu" in (n.get("id") or ""))]
            # (The new menu is a surface of its own, whose elements are in the tree from its first layout: for a
            # moment the tree may hold neither. What is seen is what was drawn, below.)
            if now and (not said or said[-1] != now):
                said.append(now)
            time.sleep(0.005)
        frames = watched(d)
    finally:
        os.kill(w.a.p.pid, signal.SIGCONT)
    d.key(ESC)
    d.is_shut("Window a")
    return said, frames


def an_app(d):
    w = Writer(d, d.address, {"key": "a", "isBold": True, "canErase": False}, {"key": "b"})
    try:
        ready = d.opened(2) and d.front("Window a") and d.has("Text", "Edit", timeout=30)
        tree = d.tree()
        name = find(tree, "menu-bar-app-menu-name") or {}
        places = [find(tree, id)["bounds"] for _, id in d.titles(tree)]
        after = name.get("bounds", [0, 0, 0, 0])
        check("app-menus.titles", ready and name.get("label") == "Writer" and after[0] + after[2] <= places[0][0] < places[1][0],
              {"titles": d.titles(tree), "name": name, "places": places})
        if not ready:
            print(d.text()[-3000:], flush=True)
            return

        settled(d)
        start = time.monotonic()
        came = d.opens_menu("Text", "Bold")
        took = round((time.monotonic() - start) * 1000)
        rows, bold = d.rows(), d.row("Bold")
        at = d.node(d.title("Text"))["bounds"]
        check("app-menus.opens", came and [r[0] for r in rows] == ["Bold", "Recent"] and "checked" in rows[0][1] and "disabled" not in rows[0][1]
              and bold["bounds"][1] >= at[1] + at[3] and abs(bold["bounds"][0] - at[0]) < 16, {"rows": rows, "row": bold, "title": at, "ms": took})
        print(f"MEASURE app-menus: from the press to its rows in the tree: {took} ms", flush=True)
        check("app-menus.keeps-the-front", d.has("Text", "Edit", timeout=0.1) and d.node("menu-bar-app-menu-name").get("label") == "Writer", {"titles": d.titles()})
        d.click(d.row("Bold"))
        shut = d.is_shut("Window a")
        wait_for(w.ran, 5, 0.02)
        time.sleep(QUIET_S)
        check("app-menus.runs", shut and w.ran() == ["a bold"], {"shut": shut, "ran": w.ran(), "in front": d.in_front()})
        d.opens_menu("Text", "Recent")
        d.click(d.row("Recent"))
        inside = wait_for(lambda: d.row("One"), 5, 0.01)
        if inside:
            d.click(inside)
        d.is_shut("Window a")
        wait_for(lambda: len(w.ran()) == 2, 5, 0.02)
        check("app-menus.a-menu-in-it", bool(inside) and w.ran()[1:] == ["a one"], {"row": inside, "ran": w.ran()})

        d.opens_menu("Edit", "Erase_All")
        gray = d.row("Erase_All")
        d.click(gray)
        time.sleep(QUIET_S)
        still = d.open()
        check("app-menus.cannot-run", "disabled" in gray["states"] and still == ["Edit"] and len(w.ran()) == 2, {"row": gray, "open": still, "ran": w.ran()})
        w.set({"key": "a", "isBold": True, "canErase": True}, {"key": "b"})
        lit = wait_for(lambda: "disabled" not in (d.row("Erase_All") or {"states": ["disabled"]}).get("states", []), 3, 0.01)
        d.click(d.row("Erase_All"))
        d.is_shut("Window a")
        ran = wait_for(lambda: len(w.ran()) == 3, 5, 0.02)
        check("app-menus.changes-while-open", bool(lit) and bool(ran) and w.ran()[2:] == ["a erase"], {"lit": bool(lit), "ran": w.ran()})

        # The keys.
        walked, chosen = [d.from_the_keys()], []
        # (The menu under the app's name is the first of them.)
        d.key(RIGHT)
        walked.append(bool(wait_for(lambda: d.node("menu-bar-app-menu-name-menu"), 5, 0.01)))
        for name in ("Text", "Edit"):
            d.key(RIGHT)
            walked.append(bool(wait_for(lambda: d.open() == [name] and not d.node(f"{SYSTEM}-menu"), 5, 0.01)))
        d.key(LEFT)
        walked.append(bool(wait_for(lambda: d.open() == ["Text"], 5, 0.01)))
        chosen = d.rows()
        d.key(ENTER)
        shut = d.is_shut("Window a")
        wait_for(lambda: len(w.ran()) == 4, 5, 0.02)
        check("app-menus.keys", all(walked) and shut and w.ran()[3:] == ["a bold"], {"walked": walked, "rows": chosen, "shut": shut, "ran": w.ran()})
        d.from_the_keys()
        d.key(RIGHT)
        wait_for(lambda: d.node("menu-bar-app-menu-name-menu"), 5, 0.01)
        d.key(RIGHT)
        wait_for(lambda: d.open() == ["Text"], 5, 0.01)
        d.key(ESC)
        shut = d.is_shut("Window a")
        time.sleep(QUIET_S)
        check("app-menus.escape", shut and len(w.ran()) == 4, {"shut": shut, "ran": w.ran()})

        follows(d, w)
        held_row(d, w)
        # (What has run up to here: how much of it was follows' does not matter from now on.)
        before = len(w.ran())

        d.front("Window b")
        settled(d)
        d.opens_menu("Text", "Bold")
        rows = d.rows()
        d.click(d.row("Bold"))
        d.is_shut("Window b")
        wait_for(lambda: len(w.ran()) == before + 1, 5, 0.02)
        time.sleep(QUIET_S)
        check("app-menus.of-the-window-in-front", "checked" not in rows[0][1] and w.ran()[before:] == ["b bold"], {"rows": rows, "ran": w.ran()})

        # Another in front, by the key to the app's next window, with a menu of the first open.
        d.opens_menu("Text", "Bold")
        d.hold(LOGO, GRAVE)
        away = d.is_shut("Window a") and d.has("Text", "Edit")
        time.sleep(QUIET_S)
        check("app-menus.another-in-front", bool(away) and w.ran()[before + 1:] == [], {"away": bool(away), "ran": w.ran()[before + 1:], "in front": d.in_front(), "open": d.open()})
        # The same, and a press at once where its row was. (It is on the desktop by then, and leaves no window in front.)
        # Not seen to fail by a fault of its own: several things each see to it. The bar's menus are another window's, a
        # menu ends as it loses the keyboard, what was read of it counts no more, and the compositor refuses a press for
        # a window that is not in front.
        d.front("Window b")
        settled(d)
        d.opens_menu("Text", "Bold")
        where = d.row("Bold")
        d.hold(LOGO, GRAVE)
        if where:
            d.click(where)
        gone = wait_for(lambda: d.open() == [], 5, 0.01)
        d.key(ENTER)
        time.sleep(1)
        check("app-menus.where-its-row-was", bool(where) and bool(gone) and w.ran()[before + 1:] == [], {"row": where, "gone": bool(gone), "ran": w.ran()[before + 1:], "in front": d.in_front()})
        d.front("Window b")
        settled(d)
        d.opens_menu("Text", "Bold")
        # (Not seen to fail by a fault of its own either: a menu that is made to stay is seen in `another-in-front`.)
        w.set({"key": "a", "isBold": True})
        away = wait_for(lambda: d.open() == [], 5, 0.01)
        d.key(ENTER)
        time.sleep(1)
        mine = d.is_shut("Window a") and d.has("Text", "Edit")
        ran = w.ran()[before + 1:]
        settled(d)
        d.opens_menu("Text", "Bold")
        its = d.rows()
        d.key(ESC)
        d.is_shut("Window a")
        check("app-menus.window-went", bool(away) and mine and ran == [] and bool(its) and "checked" in its[0][1], {"away": bool(away), "in front": mine, "ran": ran, "rows": its})

        # An app that does not answer: the menu before stays until the next one says so, and in the end.
        d.is_shut("Window a")
        # (Each new menu is told its size late, so that there is a moment with no picture of it for certain.)
        ask_ok(d.ctl, {"cmd": "late_popups", "ms": LATE_MS})
        along = [along_the_bar(d, "Text", "Edit", "Text", "Edit") for _ in range(3)]
        check("app-menus.along-the-bar", all(is_one_step(frames) for frames in along), {"pixels of a menu, a frame each": along})
        said, frames = not_answering_along(d, w)
        ask_ok(d.ctl, {"cmd": "late_popups", "ms": None})
        settled(d)
        again = d.opens_menu("Edit", "Erase_All")
        d.key(ESC)
        check("app-menus.slow", said == [["Text", "Bold", "Recent"], ["Edit", "Loading…"], ["Edit", "Not Answering"]] and is_one_step(frames) and again,
              {"said": said, "pixels of a menu, a frame each": frames, "then": again})

        w.set({"key": "none", "hasMenus": False})
        wait_for(lambda: d.in_front() == "Window none", 5, 0.02) or d.front("Window none")
        check("app-menus.none", d.has() and (d.node("menu-bar-app-menu-name") or {}).get("label") == "Writer", {"titles": d.titles(), "name": d.node("menu-bar-app-menu-name")})
    finally:
        w.a.stop()


def name_menu(d):
    """The menu under the app's name, for apps that have no menus (T2537). `Writer` runs in the unit of its app,
    and so can be asked to quit, though the image only declares it, with no desktop entry (T3083); `Once`, started
    in the same unit, says that it is another and is a program by itself."""
    entries = tempfile.mkdtemp(prefix="entries-", dir=d.stand)
    Path(entries, ONCE + ".desktop").touch()
    declarations = tempfile.mkdtemp(prefix="declared-", dir=d.stand)
    Path(declarations, "writer").mkdir()
    Path(declarations, "writer", "package.json").write_text(json.dumps({"kit": {"id": WRITER, "hasWindow": True}}))
    ask_ok(d.ctl, {"cmd": "test_units", "entries": entries, "declarations": declarations, "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{WRITER}@1.service"})
    apps = []
    # What each choice of a row did, the newest last: the name and the rows it found, and where it pressed.
    choices = []

    def window(title):
        return next((w for w in d.windows() if w["title"] == title), None)

    def state():
        """For each window: `hidden`, `minimized` or `there`."""
        return {w["title"]: "hidden" if w["hidden"] else "minimized" if w["minimized"] else "there" for w in d.windows()}

    def becomes(**windows):
        want = {f"Window {key}": how for key, how in windows.items()}
        return bool(wait_for(lambda: state() == want, 5, 0.02))

    def front(title):
        # A menu that is still open keeps the keyboard, so that the window does not get it: said, as all that
        # comes after goes to another window (T3104).
        if not d.front(title):
            check("name-menu.front", False, {"wanted": title, "in front": d.in_front(), "windows": state(),
                  "menu open": bool(d.node("menu-bar-app-menu-name-menu"))})
        settled(d)

    def opens(name):
        """A press on the name: its menu's rows."""
        if not wait_for(lambda: (d.node("menu-bar-app-menu-name") or {}).get("label") == name, 5, 0.02):
            return []
        d.click(d.node("menu-bar-app-menu-name"))
        wait_for(lambda: d.node("menu-bar-app-menu-name-menu"), 5, 0.01)
        return [label for label, _ in d.rows()]

    def chooses(name, row):
        rows = opens(name)
        node = next((n for n in walk(d.tree()) if n.get("label") == row and "menu-bar-app-menu-name-menu" in (n.get("id") or "")), None)
        choices.append({"name": name, "row": row, "name then": (d.node("menu-bar-app-menu-name") or {}).get("label"),
                        "rows": rows, "at": node and node["bounds"]})
        if node:
            d.click(node)
        return bool(node)

    def dock_windows():
        return len([n for n in walk(d.tree()) if WINDOW_ITEM.match(n.get("id") or "")])

    try:
        apps.append(Writer(d, d.address, {"key": "a", "hasMenus": False}, {"key": "b", "hasMenus": False}, n=3))
        d.opened(2)
        apps.append(Writer(d, d.address, {"key": "c", "hasMenus": False}, n=4, app=ONCE))
        d.opened(3)
        front("Window a")
        rows = opens("Writer")
        d.key(ESC)
        time.sleep(QUIET_S)
        check("name-menu.rows", rows == ["Hide Writer", "Hide Others", "Show All", "Quit Writer"] and d.titles() == []
              and becomes(a="there", b="there", c="there"), {"rows": rows, "windows": state()})

        # The same by a press held from the name to the row (T3019).
        settled(d)
        x, y = middle(d, "menu-bar-app-menu-name")
        button(d, x, y, "press")
        row = wait_for(lambda: a_row(d, "Hide Writer"), 3, 0.01)
        if row:
            x, y = middle(d, row["id"])
            point(d, x, y)
            time.sleep(QUIET_S)
        button(d, x, y, "release")
        held = becomes(a="hidden", b="hidden", c="there")
        check("name-menu.held-row", bool(row) and held, {"row": row, "windows": state()})
        d.key(ESC)
        front("Window c")
        # Looked at (T3104): with the two still hidden, all that comes after goes wrong, and says nothing of why.
        mark = len(d.text())
        chosen = chooses("Once", "Show All")
        back = becomes(a="there", b="there", c="there")
        # The windows are back before the menu has gone: until it has, it keeps the keyboard, and another window
        # cannot be put in front.
        shut = d.is_shut("Window c")
        check("name-menu.show-all-after-held", chosen and back and shut, {
            "choice": choices[-1] if choices else None, "windows": state(), "in front": d.in_front(),
            "menu still open": bool(d.node("menu-bar-app-menu-name-menu")),
            "log": [line for line in d.text()[mark:].splitlines() if any(w in line for w in ("hide", "hidden", "press", "menu"))][-20:]})

        front("Window b")
        d.hold(LOGO, KEY_M)
        minimized = becomes(a="there", b="minimized", c="there")
        front("Window a")
        chosen = chooses("Writer", "Hide Writer")
        hidden = becomes(a="hidden", b="minimized", c="there")
        next_in_front = bool(wait_for(lambda: d.in_front() == "Window c", 5, 0.02))
        check("name-menu.hide", minimized and chosen and hidden and next_in_front, {"windows": state(), "in front": d.in_front()})
        time.sleep(QUIET_S)
        check("name-menu.no-dock-item", dock_windows() == 1, {"items of minimized windows": dock_windows()})

        rows = opens("Once")
        d.key(ESC)
        check("name-menu.no-quit-for-a-program", rows == ["Hide Once", "Hide Others", "Show All"], {"rows": rows})
        settled(d)
        chooses("Once", "Show All")
        # (The menu keeps the keyboard until it is shut, and then gives it back to the window that had it.)
        check("name-menu.show-all", becomes(a="there", b="minimized", c="there") and bool(wait_for(lambda: d.in_front() == "Window c", 5, 0.02)),
              {"windows": state(), "in front": d.in_front()})

        front("Window a")
        d.hold(LOGO, KEY_H)
        by_key = becomes(a="hidden", b="minimized", c="there")
        settled(d)
        d.hold(LOGO, TAB)
        check("name-menu.key-and-switcher", by_key and becomes(a="there", b="minimized", c="there")
              and bool(wait_for(lambda: d.in_front() == "Window a", 5, 0.02)), {"by the key": by_key, "windows": state(), "in front": d.in_front()})

        settled(d)
        chooses("Writer", "Hide Others")
        others = becomes(a="there", b="minimized", c="hidden") and bool(wait_for(lambda: d.in_front() == "Window a", 5, 0.02))
        settled(d)
        chooses("Writer", "Show All")
        check("name-menu.hide-others", others and becomes(a="there", b="minimized", c="there"), {"others": others, "windows": state()})

        settled(d)
        chosen = chooses("Writer", "Quit Writer")
        gone = bool(wait_for(lambda: [w["title"] for w in d.windows()] == ["Window c"], 10, 0.05))
        check("name-menu.quit", chosen and gone, {"windows": state()})
    finally:
        for app in apps:
            app.a.stop()


def quit_key(d):
    cases = (("alone", {"quitMenu": "alone"}, ("Text", "Edit")), ("with-one-more", {"quitMenu": "more"}, ("Writer", "Text", "Edit")),
             ("no-menu", {}, ("Text", "Edit")), ("no-commands", {"hasCommands": False}, ()))
    for n, (name, said, titles) in enumerate(cases):
        app = Writer(d, d.address, {"key": "a", **said}, n=10 + n)
        try:
            there = bool(wait_for(lambda: d.in_front() == "Window a", 10, 0.02))
            settled(d)
            shown = d.has(*titles, timeout=10)
            read = [title for title, _ in d.titles()]
            d.hold(LOGO, KEY_Q)
            gone = bool(wait_for(lambda: d.windows() == [] and app.a.p.poll() is not None, 10, 0.05))
            check(f"quit-key.{name}", there and shown and gone, {"titles": read, "gone": gone, "windows": [w["title"] for w in d.windows()]})
        finally:
            app.a.stop()
    settled(d)
    d.hold(LOGO, KEY_Q)
    opened = d.from_the_keys()
    d.hold(LOGO, KEY_Q)
    time.sleep(1)
    d.key(ESC)
    time.sleep(QUIET_S)
    stays = bool(d.node("menu-bar")) and d.from_the_keys()
    d.key(ESC)
    check("quit-key.not-the-desktop", opened and stays, {"opened": opened, "the bar after": stays})


def folders(root):
    """The folders of Files' windows, in the order that they were opened in."""
    from reopen import opened
    try:
        return [row[1] for row in opened(root)]
    except Exception:  # noqa: BLE001  (No window was saved yet.)
        return []


def files_itself(d):
    sys.path[:0] = [os.path.join(FILES, "test")]
    from check import MANIFEST, launch_env
    root = Path(tempfile.mkdtemp(prefix="files-", dir=d.stand))
    home = root / "files"
    for name in ("Letters", "Plans"):
        (home / name).mkdir(parents=True)
        (home / name / "first.txt").touch()
    app = App(bundle=os.path.join(FILES, "dist", "app.mjs"), cwd=FILES, size=None, args=("--open", str(home / "Letters")),
              env={**launch_env(root), **d.ours, "XDG_CURRENT_DESKTOP": "Rouge", "DBUS_SESSION_BUS_ADDRESS": d.address, "KIT_APP_ID": MANIFEST["kit"]["id"]})
    try:
        app.wait_sockets()
        # (On the screen too: a window takes the keyboard as it comes.)
        there = lambda *paths: bool(wait_for(lambda: sorted(folders(root)) == sorted(paths), 10, 0.05)) and d.opened(len(paths))
        # The second window, by the shortcut, and then up to the folder that holds both.
        first = there("Letters") and d.has("File", "Edit", timeout=20)
        d.hold(LOGO, KEY_N)
        by_key = there("Letters", "Letters")
        d.hold(LOGO, UP)
        apart = there("Letters", "") and d.has("File", "Edit")
        settled(d)
        came = d.opens_menu("File", "New Window")
        rows = d.rows()
        d.click(d.row("New Window"))
        of_the_second = there("Letters", "", "")
        # The one in Letters, which is behind the two others.
        letters = d.front("Letters") and d.has("File", "Edit")
        settled(d)
        d.opens_menu("File", "New Window")
        d.click(d.row("New Window"))
        of_the_first = there("Letters", "", "", "Letters")
        check("files.new-window", first and by_key and apart and came and of_the_second and letters and of_the_first,
              {"by the key": by_key, "apart": apart, "rows": rows, "of the second": of_the_second, "Letters in front": letters, "of the first": of_the_first, "folders": folders(root),
               "windows": [(w["title"], w["focused"]) for w in d.windows()]})

        # A question in the window in front: New Folder asks for a name.
        settled(d)
        before = folders(root)
        d.opens_menu("File", "New Folder")
        d.click(d.row("New Folder"))
        asked = wait_for(lambda: any((n.get("role") or "") in ("dialog", "alertdialog") for n in walk(app.tree())), 5, 0.02)
        settled(d)
        d.opens_menu("File", "New Window")
        gray = d.row("New Window") or {}
        if gray:
            d.click(gray)
        time.sleep(QUIET_S)
        d.key(ESC)
        d.hold(LOGO, KEY_N)
        time.sleep(1)
        check("files.a-question", bool(asked) and "disabled" in gray.get("states", []) and folders(root) == before, {"asked": bool(asked), "row": gray, "before": before, "after": folders(root)})
        d.key(ESC)
        time.sleep(QUIET_S)

        # The window in front closes while its menu is open.
        in_front = d.in_front()
        d.opens_menu("File", "Close Window")
        d.click(d.row("Close Window"))
        closed = wait_for(lambda: len(d.windows()) == len(before) - 1, 5, 0.02)
        d.has("File", "Edit")
        settled(d)
        left = folders(root)
        now = d.in_front()
        d.opens_menu("File", "New Window")
        d.click(d.row("New Window"))
        more = wait_for(lambda: len(folders(root)) == len(left) + 1, 10, 0.05)
        opened = folders(root)[-1] if more else None
        check("files.closed", in_front == "Letters" and bool(closed) and opened == ("Letters" if now == "Letters" else ""), {"closed": in_front, "then": now, "opened": opened, "folders": folders(root)})
    finally:
        if failures:
            print(json.dumps(d.titles()), d.text()[-2000:], flush=True)
        app.stop()


def main():
    if missing_for_commands("app-menus"):
        return len(failures)
    for name, step in (("an-app", an_app), ("files", files_itself), ("name-menu", name_menu), ("quit-key", quit_key)):
        d = Bar()
        try:
            wait_for(lambda: d.node("menu-bar"), 30, 0.05)
            step(d)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check(f"app-menus.{name}.ran-to-its-end", False, repr(e))
            print(d.text()[-3000:], flush=True)
        finally:
            d.stop(f"app-menus-{name}")
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
