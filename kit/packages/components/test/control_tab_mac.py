#!/usr/bin/env python3
"""Control-Tab and Shift-Control-Tab as an app's shortcuts on macOS (T991), in test/app/controlTab.tsx:
a window with two fields, whose next and previous tab are on these keys. AppKit moves among a window's
views with them, so a window hears them only because our renderer hands them on.

- `os.mac.control-tab.next` and `.previous`: with a field focused, each runs its command once, and the
  field keeps its text and the focus.
- `os.mac.control-tab.no-field`: so it does with nothing focused.
- `os.mac.control-tab.tab-as-before`: Tab and Shift-Tab move between the fields and run nothing.

    KIT_ADDON=… python3 packages/components/test/control_tab_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mac_input import ESCAPE, TAB, Stopped, main  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "controlTab.mjs")
NAMES = ("next", "previous", "tab-as-before", "no-field")


def ask(w, verdict):
    def now():
        """The tab the app says it is at, the focus and the first field's text."""
        return int(w.said("at", "label").split()[1]), w.focus(), w.said("first")

    def after(by, focus, *keys):
        """What is so after `keys`, which must go `by` tabs from here and leave the focus in `focus`,
        and whether it is. Read once the app rests, so that a key that runs twice shows."""
        want = (now()[0] + by, focus, "q")
        w.post(*keys)
        w.until(now, lambda seen: seen == want)
        w.app.inspect.idle(5)
        got = now()
        return got == want, {"tab, focus, text": got, "want": want}

    w.press("first")
    w.post("type", "q")
    if w.until(lambda: w.said("first"), lambda text: text == "q") != "q":
        raise Stopped("no typed letter reached the field", now())
    verdict("next", *after(1, ["first"], "heldkey", "control", TAB))
    verdict("previous", *after(-1, ["first"], "heldkey", "control+shift", TAB))
    # From the field again, wherever the keys above went.
    w.press("first")
    (is_on, on), (is_back, back) = after(0, ["second"], "key", TAB), after(0, ["first"], "heldkey", "shift", TAB)
    verdict("tab-as-before", is_on and is_back, {"Tab": on, "Shift-Tab": back})
    is_out, out = after(0, [], "key", ESCAPE)
    is_next, got = after(1, [], "heldkey", "control", TAB)
    verdict("no-field", is_out and is_next, {"Escape": out, "Control-Tab": got})


if __name__ == "__main__":
    sys.exit(main("os.mac.control-tab", NAMES, BUNDLE, "420x240", ask))
