#!/usr/bin/env python3
"""Where the keyboard enters a group of options, a RadioGroup's or a SegmentedControl's (T915), in
test/app/radioTab.tsx, with real keys.

- `.enters.*`: Tab goes to the chosen option of each group, to the first one where none is chosen or
  the chosen one is disabled, and out of the group again; Shift+Tab goes the same way back. Going
  there chooses nothing.
- `.enters.after-arrows`: from a segment the arrows went to, Tab leaves, and coming back is on the
  chosen one, not on the one left.
- `.enters.changed-by-the-app`: the same once the app has chosen others by itself.
- `.quick`: with an app that takes half a second to accept a choice, three arrow keys pressed before
  its first answer go one option each, the focus never goes back while the answers arrive, and the
  app is asked for each option once, in order.
- `.held`: the same with the key held down, for as long as it repeats.

Linux, in the headless session: python3 radio_tab.py. Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from behaviour import focused, out, walk  # noqa: E402

# The app's answer takes 0.5 s (radioTab.tsx): what follows the last one is waited for this long.
SETTLED_S = 1.5
DOWN = 108  # evdev's KEY_DOWN, for a key held down (tests/tools/vinput)
HELD_S = 0.9


def chosen(a, group):
    return [n["id"] for n in walk(find(a.tree(), group)) if "checked" in (n.get("states") or [])]


def at(a, name):
    """The focus is on `name`, waiting for it a moment; where it is otherwise."""
    wait_for(lambda: focused(a) == [name], tries=4)
    return focused(a)


def tabs(a, stops, press):
    """Presses the key once a stop; the stops where the focus was elsewhere."""
    wrong = []
    for want in stops:
        key(press)
        got = at(a, want)
        if got != [want]:
            wrong.append({"key": press, "want": want, "got": got})
    return wrong


def follow(a, seconds):
    """Each option the focus is on for `seconds`, in order, without repeats."""
    seen, end = [], time.monotonic() + seconds
    while time.monotonic() < end:
        f = focused(a)
        if f and (not seen or seen[-1] != f[0]):
            seen.append(f[0])
        time.sleep(0.02)
    return seen


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "radioTab.mjs"), size="700x900")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)

        a.action("change", "focus")
        stops = ["radio-c", "segment-c", "none-a", "off-a", "end"]
        wrong = tabs(a, stops, "Tab")
        check("radio-tab.enters.forward", not wrong, {"stops": stops, "wrong": wrong})
        back = stops[-2::-1] + ["change"]
        wrong = tabs(a, back, "shift+Tab")
        now = [chosen(a, g) for g in ("radio", "segment", "none", "off")]
        check("radio-tab.enters.back", not wrong and now == [["radio-c"], ["segment-c"], [], ["off-c"]], {"stops": back, "wrong": wrong, "chosen": now})

        wrong = tabs(a, ["radio-c", "segment-c"], "Tab") + tabs(a, ["segment-d"], "Right") + tabs(a, ["none-a"], "Tab") + tabs(a, ["segment-c"], "shift+Tab")
        check("radio-tab.enters.after-arrows", not wrong and chosen(a, "segment") == ["segment-c"], {"wrong": wrong, "chosen": chosen(a, "segment")})

        a.action("change", "focus")
        key("space")
        wait_for(lambda: chosen(a, "radio") == ["radio-e"])
        wrong = tabs(a, ["radio-e", "segment-b"], "Tab")
        check("radio-tab.enters.changed-by-the-app", not wrong, {"wrong": wrong, "chosen": chosen(a, "radio") + chosen(a, "segment")})

        a.action("end", "focus")
        wrong = tabs(a, ["slow-a"], "Tab")
        # Not `key`, which waits after each call: these three are sent within 0.2 s.
        for _ in range(3):
            pointer("key", DOWN, "down")
            pointer("key", DOWN, "up")
        path = follow(a, SETTLED_S)
        order = [f"slow-{v}" for v in "abcdef"]
        forward = path == sorted(path, key=order.index)
        check("radio-tab.quick", not wrong and forward and path[-1:] == ["slow-d"] and out(a, "asked") == "bcd" and chosen(a, "slow") == ["slow-d"],
              {"wrong": wrong, "focus": path, "asked": out(a, "asked"), "chosen": chosen(a, "slow")})

        key("Home")
        time.sleep(SETTLED_S)
        before = out(a, "asked")
        pointer("key", DOWN, "down")
        path = follow(a, HELD_S)
        pointer("key", DOWN, "up")
        path += [p for p in follow(a, SETTLED_S) if p != path[-1]]
        asked = (out(a, "asked") or "")[len(before or ""):]
        # From the first option on, one at a time, and round again after the last.
        steps = ("bcdefa" * 20)[: len(asked)]
        check("radio-tab.held", len(asked) >= 3 and asked == steps and focused(a) == chosen(a, "slow") == [f"slow-{asked[-1]}"],
              {"asked": asked, "focus": path, "at_the_end": focused(a), "chosen": chosen(a, "slow")})
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
