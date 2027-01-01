#!/usr/bin/env python3
"""A menu that a key opens and closes (`Menu`'s `openRequest`, T1790), in test/app/menuKey.tsx.

- `menu-key.mounted`: mounted when three requests have been, no menu; the next one opens it.
- `menu-key.first`: opened by the key, Return takes the first entry that can be chosen.
- `menu-key.arrows`: Down and Return take the one after it.
- `menu-key.escape`: Escape closes it, nothing is chosen, and the field has the keyboard again.
- `menu-key.same-key`: the key again closes it, and the field has the keyboard again.
- `menu-key.again`: after that the key opens it again.
- `menu-key.bar`: a menu bar's key opens its first menu, and Return takes the first entry that can be chosen.
- `menu-key.bar-closes`: the same key closes it, and the field has the keyboard again.

Linux, in the headless session: python3 menu_key.py. Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key  # noqa: E402
from reading import focused  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "menuKey.mjs")


def is_open(a):
    return bool(find(a.tree(), "menu-menu"))


def press(a, *names):
    for name in names:
        key(name)
        time.sleep(0.3)


def picked(a):
    return (find(a.tree(), "picked") or {}).get("label", "").partition(":")[2]


def chosen(want, *keys):
    """What is chosen by these keys, in an app of its own."""
    a = App(bundle=BUNDLE, size="400x300")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        press(a, "ctrl+period", *keys)
        return picked(a) == want and not is_open(a), [picked(a), is_open(a)]
    finally:
        a.stop()


def mounted():
    a = App(bundle=BUNDLE, size="400x300", env={"MENU_KEY_FROM": "3"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        before = is_open(a)
        press(a, "ctrl+period")
        check("menu-key.mounted", not before and is_open(a), [before, is_open(a)])
    finally:
        a.stop()


def bar_opens():
    a = App(bundle=BUNDLE, size="400x300")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        start = focused(a)
        press(a, "ctrl+comma")
        opened = bool(find(a.tree(), "bar-app-menu"))
        press(a, "ctrl+comma")
        check("menu-key.bar-closes", opened and not find(a.tree(), "bar-app-menu") and focused(a) == start, [opened, focused(a)])
        press(a, "ctrl+comma", "Return")
        check("menu-key.bar", picked(a) == "about" and not find(a.tree(), "bar-app-menu"), [picked(a)])
    finally:
        a.stop()


def main():
    mounted()
    check("menu-key.first", *chosen("about", "Return"))
    check("menu-key.arrows", *chosen("settings", "Down", "Return"))
    bar_opens()
    a = App(bundle=BUNDLE, size="400x300")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        start = focused(a)
        # What the steps below start from.
        assert start == ["field"] and not is_open(a), [start, is_open(a)]
        for name, closing in (("escape", "Escape"), ("same-key", "ctrl+period")):
            press(a, "ctrl+period")
            was_open = is_open(a)
            press(a, closing)
            check(f"menu-key.{name}", was_open and not is_open(a) and focused(a) == start and picked(a) == "", [was_open, is_open(a), focused(a), picked(a)])
        press(a, "ctrl+period")
        check("menu-key.again", is_open(a), focused(a))
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
