#!/usr/bin/env python3
"""The dock by the keyboard (T2613), with real keys in our compositor, in the desktop's one program as it ships: a
window, the launcher's button, the four kept apps, the Downloads folder and a minimized window. What the key itself
does is the compositor's check's (desktop/compositor/test/steps/dock_key.py); here is the dock:

- `dock-keys.brings`: Control-F3 puts the keyboard on the first item, which has the ring and its name over it; the
  window is not sent the key.
- `dock-keys.arrows`: Right goes through every item as drawn, past the lines, and round; Left back; Home and End.
- `dock-keys.letters`: a letter goes to the next item whose name begins with it.
- `dock-keys.follows`: an app that comes to the dock makes the row grow, and the keyboard and its ring stay on
  the item.
- `dock-keys.menu`: Up and the menu key open the item's menu on its first line; after Escape the keyboard is on the
  item again.
- `dock-keys.folder`: Return opens a folder's card, and as a list its menu; Escape comes back to the folder.
- `dock-keys.open`: Return and Space open the item as a press does, and the window that comes has the keyboard.
- `dock-keys.leaves`: Escape, the key again and a press elsewhere give the window the keyboard back, and the ring
  and the name go.
- `dock-keys.reader`: what a screen reader is told over AT-SPI: the item's name, whether it runs, and its place.
- `dock-keys.hides`: a dock that hides comes out with the key and stays.

With KIT_JOB_FILES set, pictures of the dock with the keyboard on an item are left there, light and dark.

Without the compositor's binary all of it is UNJUDGED, except where the workflow requires one. Linux:

    python3 ../desktop/apps/shell-dock/test/keys.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import dock  # noqa: E402 (it sets the paths to the rest)
from dock import COMPOSITOR, FILES, KEPT, KIT, MAIL, NOTES, OTHER, RIGHT, SETTINGS, Dock, within  # noqa: E402
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import ask, wait_for  # noqa: E402
from pixels import pixel  # noqa: E402

ESC, TAB, ENTER, CTRL, SPACE, F3, KEY_M, HOME, UP, LEFT, ARROW_RIGHT, END, LOGO, MENU = 1, 15, 28, 29, 57, 61, 50, 102, 103, 105, 106, 107, 125, 127
LETTERS = {"a": 30, "f": 33, "m": 50, "n": 49, "s": 31, "d": 32}
FOLDER = "folder-downloads"
# AT-SPI's state, by number.
FOCUSED = 12


class Keys(Dock):
    def focused(self):
        """The dock's items that have the focus, by their ids in it."""
        def walk(node):
            found = [node["id"].removeprefix("dock-")] if "focused" in (node.get("states") or []) and str(node.get("id", "")).startswith("dock-") else []
            return found + [id for child in node.get("children") or [] for id in walk(child)]
        return walk(self.tree())

    def is_on(self, id, timeout=5):
        wait_for(lambda: self.focused() == [id], timeout, 0.02)
        return self.focused() == [id]

    def in_dock(self):
        return self.front() is None and self.node("dock-launcher") is not None

    def key_to_dock(self):
        self.hold(CTRL, F3)

    def brought(self):
        """The key, and the dock's first item has the keyboard: what is typed before then is nobody's."""
        self.key_to_dock()
        return self.is_on("launcher")

    def click(self, x, y):
        for state in ("press", "release"):
            ask(self.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})

    def goes(self, code, id):
        self.key(code)
        return self.is_on(id)

    def ring(self, id):
        """Whether the tile has the ring: the accent in its start edge, halfway down. (Not for a tile that has
        a color of its own there, as a folder's.)"""
        x, y = self.place(id)
        side = min((self.node(f"dock-{id}") or {}).get("bounds", [0, 0, 48, 48])[2:])
        r, g, b = pixel(self.picture(), round(x - side / 2 + 1), round(y))[:3]
        return max(r, g, b) - min(r, g, b) > 30

    def name_of(self, id):
        return self.node(f"dock-{id}-name-tip") is not None

    def save(self, name):
        folder = os.environ.get("KIT_JOB_FILES")
        if folder:
            for look in ("light", "dark"):
                self.app.call("appearance", dark=look == "dark")
                time.sleep(1.5)
                with open(os.path.join(folder, f"dock-keys-{name}-{look}.png"), "wb") as f:
                    f.write(ask(self.ctl, {"cmd": "picture"})["png"])
            self.app.call("appearance", dark=False)
            time.sleep(1)


def downloads(desktop):
    for name in ("first.txt", "second.txt"):
        with open(os.path.join(desktop.downloads(), name), "w") as f:
            f.write("x")


def walk():
    d = Keys(downloads=downloads)
    try:
        is_there = d.is_there()
        check("dock-keys.set-up", is_there and bool(wait_for(lambda: d.row() == KEPT and d.node(f"dock-{FOLDER}"), 15)), {"row": d.row()})
        other = d.open(OTHER)
        notes = d.open(NOTES, "-first")
        wait_for(lambda: d.front() == NOTES, 5)
        d.key(LOGO, "press")
        d.key(KEY_M)
        d.key(LOGO, "release")
        minimized = wait_for(lambda: next((n["id"].removeprefix("dock-") for n in within(d.bar() or {}) if (n.get("id") or "").startswith("dock-window-") and n["id"].count("-") == 2), None), 5)
        wait_for(lambda: d.front() == OTHER, 5)
        time.sleep(1)
        order = ["launcher", *KEPT, OTHER, FOLDER, minimized]

        d.key_to_dock()
        on = d.is_on("launcher")
        check("dock-keys.brings", on and d.front() is None and bool(wait_for(lambda: d.ring("launcher") and d.name_of("launcher"), 3)) and not d.ring(FILES),
              {"focused": d.focused(), "front": d.front(), "ring": d.ring("launcher"), "name": d.name_of("launcher")})

        went = [d.goes(ARROW_RIGHT, id) for id in (*order[1:], order[0])]
        back = [d.goes(LEFT, order[-1]), d.goes(LEFT, order[-2]), d.goes(HOME, order[0]), d.goes(END, order[-1])]
        check("dock-keys.arrows", all(went) and all(back), {"order": order, "right": went, "left_home_end": back, "focused": d.focused()})

        d.goes(HOME, "launcher")
        got = [d.goes(LETTERS["m"], MAIL), d.goes(LETTERS["n"], NOTES), d.goes(LETTERS["f"], FILES), d.goes(LETTERS["d"], FOLDER), d.goes(LETTERS["a"], "launcher")]
        d.goes(LETTERS["s"], SETTINGS)
        second = d.goes(LETTERS["s"], OTHER)
        round_again = d.goes(LETTERS["s"], SETTINGS)
        check("dock-keys.letters", all(got) and second and round_again, {"got": got, "the_next_of_that_name": [second, round_again], "focused": d.focused()})

        d.goes(HOME, "launcher")
        d.goes(LETTERS["d"], FOLDER)
        d.still(FOLDER)
        was = d.place(FOLDER)
        d.save("folder")
        more = d.open("org.example.TaskManager")
        grew = bool(wait_for(lambda: "org.example.TaskManager" in d.row(), 5))
        d.still(FOLDER)
        front = d.front()
        if front is None:
            d.key(ESC)
            wait_for(lambda: d.front() is not None, 3)
        d.brought()
        d.goes(LETTERS["d"], FOLDER)
        d.still(FOLDER)
        moved = d.place(FOLDER)
        check("dock-keys.follows", grew and moved != was and bool(wait_for(lambda: d.name_of(FOLDER), 3)),
              {"was": was, "is": moved, "grew": grew, "front_as_it_opened": front, "row": d.row(), "focused": d.focused()})
        more.close()
        wait_for(lambda: "org.example.TaskManager" not in d.row(), 5)
        check("dock-keys.stays-as-the-row-shrinks", d.is_on(FOLDER), {"focused": d.focused()})

        d.goes(HOME, "launcher")
        d.goes(LETTERS["m"], MAIL)
        menus = {}
        for name, code in (("up", UP), ("menu-key", MENU)):
            d.key(code)
            opened = bool(wait_for(lambda: d.node(f"dock-{MAIL}-place-menu"), 5, 0.02))
            first = wait_for(lambda: "focused" in ((d.node(f"dock-{MAIL}-place-menu-open") or {}).get("states") or []) or "focused" in ((d.node(f"dock-{MAIL}-place-menu") or {}).get("states") or []), 3)
            if name == "up":
                d.save("menu")
            d.key(ESC)
            gone = bool(wait_for(lambda: d.node(f"dock-{MAIL}-place-menu") is None, 5, 0.02))
            menus[name] = (opened, bool(first), gone, d.is_on(MAIL), bool(wait_for(lambda: d.ring(MAIL), 3)), d.goes(ARROW_RIGHT, NOTES), d.goes(LEFT, MAIL))
        check("dock-keys.menu", all(all(m) for m in menus.values()), menus)

        d.goes(END, order[-1])
        d.goes(LEFT, FOLDER)
        d.key(ENTER)
        card = f"dock-{FOLDER}-card"
        opened = bool(wait_for(lambda: d.node(card), 5, 0.02))
        time.sleep(0.5)
        inside = [d.focused()]
        d.key(ARROW_RIGHT)
        time.sleep(0.3)
        inside.append(d.focused())
        d.key(TAB)
        time.sleep(0.3)
        inside.append(d.focused())
        d.save("card")
        d.key(ESC)
        gone = bool(wait_for(lambda: d.node(card) is None, 5, 0.02))
        check("dock-keys.folder", opened and gone and d.is_on(FOLDER) and d.goes(LEFT, OTHER) and d.goes(ARROW_RIGHT, FOLDER),
              {"opened": opened, "gone": gone, "focus_in_the_card": inside, "focused": d.focused()})
        # As a list, from the folder's own menu.
        d.key(UP)
        wait_for(lambda: d.node(f"dock-{FOLDER}-place-menu"), 5, 0.02)
        d.app.act(f"dock-{FOLDER}-place-menu-list", surface="dock")
        wait_for(lambda: d.node(f"dock-{FOLDER}-place-menu") is None, 5, 0.02)
        # (The view is kept after the menu has closed: judged once it has had time to be, not at once.)
        time.sleep(1.5)
        stays = d.is_on(FOLDER)
        d.key(ENTER)
        listed = bool(wait_for(lambda: d.node(f"dock-{FOLDER}-menu"), 5, 0.02))
        d.key(ESC)
        shut = bool(wait_for(lambda: d.node(f"dock-{FOLDER}-menu") is None, 5, 0.02))
        check("dock-keys.folder-as-a-list", stays and listed and shut and d.is_on(FOLDER) and d.goes(LEFT, OTHER), {"stays": stays, "listed": listed, "shut": shut, "focused": d.focused()})

        left = {}
        for name, leave in (("escape", lambda: d.key(ESC)), ("key-again", d.key_to_dock), ("press-elsewhere", lambda: d.click(600, 14))):
            if d.front() is not None:
                d.brought()
            leave()
            came = bool(wait_for(lambda: d.front() == OTHER, 3, 0.02))
            clear = bool(wait_for(lambda: not d.ring("launcher") and not d.ring(OTHER) and not d.name_of("launcher") and not d.name_of(OTHER), 3))
            left[name] = (came, clear)
        check("dock-keys.leaves", all(all(v) for v in left.values()), left)

        reader(d)

        # Return on one that does not run, and Space on one behind.
        d.brought()
        d.goes(LETTERS["m"], MAIL)
        d.key(ENTER)
        started = d.token(MAIL)
        back = bool(wait_for(lambda: d.front() is not None or "opening" in (d.said(MAIL) or ""), 3, 0.02))
        mail = d.open(MAIL)
        front = bool(wait_for(lambda: d.front() == MAIL, 5, 0.02))
        check("dock-keys.open.return", bool(started) and back and front, {"token": bool(started), "front": d.front(), "said": d.said(MAIL)})
        d.brought()
        d.goes(LETTERS["s"], SETTINGS)
        d.goes(LETTERS["s"], OTHER)
        d.key(SPACE)
        came = bool(wait_for(lambda: d.front() == OTHER, 5, 0.02))
        check("dock-keys.open.space", came, {"front": d.front()})
        d.brought()
        d.goes(END, order[-1])
        d.key(ENTER)
        came = bool(wait_for(lambda: d.front() == f"{NOTES}-first", 5, 0.02))
        check("dock-keys.open.a-minimized-window", came, {"front": d.front()})
        d.brought()
        d.key(ENTER)
        opened = bool(wait_for(lambda: d.now()["open"], 5, 0.02))
        d.key(ESC)
        shut = d.is_closed()
        check("dock-keys.open.the-launcher", opened and shut and bool(wait_for(lambda: d.front() == f"{NOTES}-first", 3)), {"opened": opened, "shut": shut, "front": d.front()})
        mail.close()
        notes.close()
        other.close()
    finally:
        d.stop("keys")


def reader(d):
    """The same over AT-SPI."""
    assistive(True)
    try:
        client = Client(d.pid())
        d.brought()
        d.goes(LETTERS["s"], SETTINGS)
        d.goes(LETTERS["s"], OTHER)

        def heard():
            for n in client.walk():
                if FOCUSED in n["states"]:
                    return (n["name"], client.prop(n["path"], "Accessible", "Description"))
            return None
        said = wait_for(lambda: (lambda h: h if h and "Running" in h[1] and " of " in h[1] else None)(heard()), 6, 0.1)
        check("dock-keys.reader", bool(said), {"said": heard()})
        d.key(ESC)
        wait_for(lambda: d.front() is not None, 3)
    except (LookupError, RuntimeError) as e:
        check("dock-keys.reader", False, {"error": str(e)})
    finally:
        assistive(False)


def hides():
    d = Keys(rows=[("isHiding", "yes")])
    try:
        wait_for(lambda: d.row() == KEPT, 30)
        d.height = dock.TALL
        window = d.open(NOTES)
        wait_for(lambda: d.front() == NOTES, 5)
        away = bool(wait_for(lambda: d.node("dock-launcher") is not None and d.usable() == 0, 5))
        time.sleep(1.5)
        # (The dock's part of the screen alone: the bar's clock turns meanwhile.)
        low = {"cmd": "picture", "rect": [0, dock.SCREEN[1] - 130, dock.SCREEN[0], 130]}
        before = ask(d.ctl, low)["png"]
        d.key_to_dock()
        on = d.is_on("launcher")
        time.sleep(1.5)
        stays = bool(d.has_come() and d.ring("launcher"))
        d.save("hiding")
        d.key(ESC)
        time.sleep(1.5)
        goes = bool(wait_for(lambda: ask(d.ctl, low)["png"] == before, 3, 0.2))
        check("dock-keys.hides", away and on and stays and goes, {"away": away, "on": on, "stays": stays, "goes": goes, "usable": d.usable()})
        window.close()
    finally:
        d.stop("keys-hides")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} dock-keys: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    for part in (walk, hides):
        part()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
