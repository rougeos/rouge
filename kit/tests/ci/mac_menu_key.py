#!/usr/bin/env python3
"""Trial only (T991): does a menu's key equivalent come before the window's content? The standard
menu's Hide item is given a key in the user's defaults (NSUserKeyEquivalents, by mac-trial.list), the
app of controlTab.tsx has a field focused, and the key is posted: `mac_menu_key.py NAME CODE`.

- `NAME`: the item ran (the app is hidden, so another is in front), and the content did not hear it."""
import os, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "packages", "components", "test"))
from control_tab_mac import BUNDLE  # noqa: E402
from mac_input import Stopped, main  # noqa: E402

NAME, CODE = sys.argv[1], int(sys.argv[2])


def ask(w, verdict):
    w.press("first")
    w.post("type", "q")
    if w.until(lambda: w.said("first"), lambda text: text == "q") != "q":
        raise Stopped("no typed letter reached the field", w.said("first"))
    ours = str(w.app.p.pid)
    w.post("heldkey", "control", CODE)
    front = w.until(lambda: w.run("front").stdout.strip(), lambda front: front != ours)
    time.sleep(0.3)
    seen = {"in front": front, "ours": ours, "tab": w.said("at", "label"), "text": w.said("first")}
    verdict(NAME, front != ours and seen["tab"] == "Tab 0" and seen["text"] == "q", seen)


if __name__ == "__main__":
    sys.exit(main("trial.menu-key", (NAME,), BUNDLE, "420x240", ask))
