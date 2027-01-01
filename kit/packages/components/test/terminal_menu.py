#!/usr/bin/env python3
"""What a context menu around a terminal needs (`terminal-menu`; T2989), test/app/terminalMenu.tsx,
with the session's real pointer and keyboard.

- `.plain`: a right press opens the menu while the program has not asked for the mouse, and the app
  is told that it opened and closed (`CommandContextMenu`'s `onOpenChange`).
- `.selected`: the app hears that something is selected, draws once for a drag over many cells, and
  hears that nothing is after a press.
- `.handed`: once the program asked for the mouse, a right press is the program's: it gets the press
  and the release, and no menu opens.
- `.shift`: with Shift the menu opens and the program hears nothing.
- `.menu-key`: the menu key opens it, and the program hears nothing. (Shift-F10 is a key of the
  program's, as F10 is: the terminal takes it.)
- `.over`: after the app answered that its input is over, a right press opens the menu.
- `.arrow`, `.press`: a tab's `onSelect` says `"arrow"` for the arrow keys, Home and End, and
  `"press"` for the pointer, Space and an assistive press.

It runs with whichever engine the module has and says which. Linux, in the headless session.
  python3 terminal_menu.py"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key  # noqa: E402


def said(a):
    return [json.loads(line.split("tm: ", 1)[1]) for line in open(a.err_path) if line.startswith("tm: ") or " tm: " in line]


def until(value, timeout=10):
    end = time.time() + timeout
    while time.time() < end:
        got = value()
        if got:
            return got
        time.sleep(0.05)
    return None


def since(a, mark, name):
    """What was said since `mark` that has `name`."""
    return [line for line in said(a)[mark:] if name in line]


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.5)


def at(a, dx=0.5, dy=0.5):
    """The pointer over a part of the terminal."""
    b = find(a.tree(), "body")["bounds"]
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + b[0] + b[2] * dx), int(o["y"] + b[1] + b[3] * dy))
    time.sleep(0.15)


def asked_by(a, how):
    """Whether the menu opened and what the program was sent when it was asked for by `how`; the menu
    is closed again."""
    mark = len(said(a))
    how()
    time.sleep(0.4)
    settle(a)
    is_open = any(line.get("isOpen") for line in since(a, mark, "isOpen")) and bool(find(a.tree(), "menu-menu"))
    sent = "".join(line["input"] for line in since(a, mark, "input"))
    is_closed = None
    if is_open:
        key("Escape")
        settle(a)
        is_closed = since(a, mark, "isOpen")[-1] == {"isOpen": False} and not find(a.tree(), "menu-menu")
    return is_open, is_closed, sent


def right(a):
    at(a)
    pointer("rclick")


def shift_right(a):
    at(a)
    held = subprocess.Popen(["wtype", "-M", "shift", "-s", "700", "-m", "shift"])
    time.sleep(0.3)
    pointer("rclick")
    held.wait(timeout=5)


def chosen(a, how):
    mark = len(said(a))
    how()
    until(lambda: since(a, mark, "tab"), 3)
    settle(a)
    return [(line["tab"], line["by"]) for line in since(a, mark, "tab")]


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "terminalMenu.mjs"), size="640x460", n=65)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        engine = until(lambda: [line for line in said(a) if "engine" in line])
        print(f"terminal-menu: the engine is {engine and engine[0]['engine']}", flush=True)
        settle(a)

        is_open, is_closed, sent = asked_by(a, lambda: right(a))
        check("terminal-menu.plain", is_open and is_closed and not sent, [is_open, is_closed, sent])

        a.action("all")
        all_of_it = until(lambda: said(a) and [line for line in said(a) if "drawn" in line][-1]["drawn"], 3)
        at(a, 0.8, 0.8)
        pointer("click")
        settle(a)
        mark = len(said(a))
        cleared = [line for line in said(a) if "drawn" in line][-1]["drawn"] is False
        # A drag across the words, cell after cell.
        at(a, 0.03, 0.04)
        pointer("down")
        for step in range(1, 9):
            at(a, 0.03 + step * 0.04, 0.04)
        pointer("up")
        settle(a)
        drawn = [line["drawn"] for line in since(a, mark, "drawn")]
        mark = len(said(a))
        at(a, 0.8, 0.8)
        time.sleep(0.6)
        pointer("click")
        settle(a)
        gone = [line["drawn"] for line in since(a, mark, "drawn")]
        check("terminal-menu.selected", bool(all_of_it) and cleared and drawn == [True] and gone == [False],
              {"after_all": all_of_it, "cleared": cleared, "drag": drawn, "press": gone})

        a.action("ask")
        settle(a)
        is_open, is_closed, sent = asked_by(a, lambda: right(a))
        is_pair = ("<2;" in sent and sent.count("<2;") == 2) or ("mouse press right" in sent and "mouse release right" in sent)
        check("terminal-menu.handed", not is_open and is_pair, [is_open, sent])
        is_open, is_closed, sent = asked_by(a, lambda: shift_right(a))
        check("terminal-menu.shift", is_open and is_closed and not sent, [is_open, is_closed, sent])
        a.action("term", "focus")
        settle(a)
        is_open, is_closed, sent = asked_by(a, lambda: key("Menu"))
        check("terminal-menu.menu-key", is_open and is_closed and not sent, [is_open, is_closed, sent])

        a.action("end")
        settle(a)
        # The first press still goes to the app, which answers that input is over.
        first = asked_by(a, lambda: right(a))
        time.sleep(0.6)
        second = asked_by(a, lambda: right(a))
        check("terminal-menu.over", not first[0] and second[0] and not second[2], [first, second])

        a.action("tabs-one", "focus")
        settle(a)
        def held(code):
            # A key where it sits on the keyboard (vinput, evdev's code): wtype's own keymap puts
            # its keys anywhere, and an arrow is known by where it is.
            pointer("key", code, "down")
            pointer("key", code, "up")
            time.sleep(0.25)

        # evdev's KEY_RIGHT, KEY_LEFT, KEY_END and KEY_HOME.
        arrows = [chosen(a, lambda: held(code)) for code in (106, 105, 107, 102)]
        pointer("key-stop")
        check("terminal-menu.arrow", arrows == [[("two", "arrow")], [("one", "arrow")], [("two", "arrow")], [("one", "arrow")]], arrows)
        presses = [chosen(a, lambda: key("space"))]

        def pointed():
            b = find(a.tree(), "tabs-two")["bounds"]
            o = window_rect(a.p.pid)
            pointer("move", int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2))
            time.sleep(0.15)
            pointer("click")

        presses.append(chosen(a, pointed))
        presses.append(chosen(a, lambda: a.action("tabs-one")))
        check("terminal-menu.press", presses == [[("one", "press")], [("two", "press")], [("one", "press")]], presses)
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
