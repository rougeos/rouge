#!/usr/bin/env python3
"""Return where nothing is chosen in a List, a Table or a Sidebar (T3071), in
test/app/defaultReturn.tsx, with real keys:

- `.on.*`: beside a default button, Return presses it, drawn pressed, and chooses nothing; Space and Down still choose
  the first row;
- `.off`, `.none`: with the button disabled, or none, Return chooses the first row;
- `.later`: a button enabled after the control was drawn counts;
- `.held.*`: a Return held down as the keyboard comes to the control presses nothing and chooses
  nothing, also where the control has no rows;
- `.dialog-plain`: a control in a dialog with no default button never presses the window's;
- `.dialog-default`: it presses the dialog's;
- `.popover-plain`, `.popover-default`: in a popover, whose surface has no window-level keys, the same,
  and the window's own listeners hear nothing of it.

Linux, in the headless session (tests/lib/session.sh), after building test/app/defaultReturn.tsx.
Exit status: the number of failures."""
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from press_hold import held_for, record  # noqa: E402
from reading import focused  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "defaultReturn.mjs")


REST = {"chosen": "", "saves": "0", "confirms": "0", "heard": "0"}


def settle(a):
    time.sleep(0.4)
    a.inspect.idle(5)


def said(a):
    """The app's last line of what came of the keys: the inspect tree leaves out what is under a
    dialog."""
    lines = [l for l in open(a.err_path, errors="replace").read().split("\n")[:-1] if l.startswith('{"event":"state"')]
    return {id: str(value) for id, value in json.loads(lines[-1]).items() if id != "event"} if lines else {}


def show(a, kind, case):
    """The case drawn anew, and the keyboard on its control."""
    a.inspect.act(f"show-{kind}-{case}")
    wait_for(lambda: said(a) == {**REST})
    settle(a)
    if case.startswith("popover"):
        wait_for(lambda: focused(a) == ["control"], tries=20)
    elif case.startswith("dialog"):
        # The control is the dialog's first: the keyboard starts on it.
        wait_for(lambda: focused(a) == ["control"])
    else:
        click(a, "before")
        key("Return")
        wait_for(lambda: focused(a) == ["control"])
    settle(a)


def then(a, name, press, want):
    key(press)
    wait_for(lambda: said(a) == {**said(a), **want}, tries=4)
    settle(a)
    got = said(a)
    check(name, got == {**REST, **want}, got)


def drawn_pressed(a, kind):
    """Return presses the button: it is drawn pressed, as where no list is there (T3071)."""
    show(a, kind, "on")
    frames, _ = record(a, lambda: subprocess.run(["wtype", "-k", "Return"], check=True, timeout=10))
    ms = held_for(frames, "save")
    check(f"default-return.{kind}.on.button-drawn-pressed", ms is not None, ms)


def arriving(a, kind):
    """Return held where there are no rows yet, which come while it is down: it picks none."""
    show(a, kind, "arriving")
    down = subprocess.Popen(["wtype", "-P", "Return", "-s", "2500", "-p", "Return"])
    time.sleep(0.2)
    a.inspect.act("fill")
    down.wait(timeout=10)
    settle(a)
    # The first press, with no row yet, is the window's; those that repeat are the list's.
    check(f"default-return.{kind}.held.arriving", said(a) == {**REST, "heard": "1"}, said(a))


def held(a, kind, case):
    """Return pressed in the field before the control, which takes the keyboard there, and held."""
    a.inspect.act(f"show-{kind}-{case}")
    settle(a)
    click(a, "before")
    subprocess.run(["wtype", "-P", "Return", "-s", "1500", "-p", "Return"], check=True, timeout=10)
    settle(a)
    got = said(a)
    check(f"default-return.{kind}.held.{case}", focused(a) == ["control"] and got == REST,
          {**got, "focused": focused(a)})


def control(a, kind):
    name = f"default-return.{kind}"
    show(a, kind, "on")
    then(a, f"{name}.on.return-presses-the-button", "Return", {"saves": "1"})
    drawn_pressed(a, kind)
    show(a, kind, "on")
    then(a, f"{name}.on.space-chooses-the-row", "space", {"chosen": "r0"})
    show(a, kind, "on")
    then(a, f"{name}.on.down-chooses-the-row", "Down", {"chosen": "r0"})
    for case in ("off", "none"):
        show(a, kind, case)
        then(a, f"{name}.{case}.return-chooses-the-row", "Return", {"chosen": "r0"})
    show(a, kind, "later")
    a.inspect.act("enable")
    settle(a)
    then(a, f"{name}.later.return-presses-the-button", "Return", {"saves": "1"})
    held(a, kind, "on")
    held(a, kind, "empty")
    arriving(a, kind)
    show(a, kind, "dialog-plain")
    then(a, f"{name}.dialog-plain.return-chooses-the-row", "Return", {"chosen": "r0"})
    key("Escape")
    show(a, kind, "dialog-default")
    then(a, f"{name}.dialog-default.return-confirms", "Return", {"confirms": "1"})
    key("Escape")
    show(a, kind, "popover-plain")
    then(a, f"{name}.popover-plain.return-chooses-the-row", "Return", {"chosen": "r0"})
    key("Escape")
    show(a, kind, "popover-default")
    then(a, f"{name}.popover-default.return-confirms", "Return", {"confirms": "1"})
    key("Escape")


def main():
    if not os.path.exists(BUNDLE):
        check("default-return.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        print(f"\n{len(failures)} failures: {', '.join(failures)}")
        return len(failures)
    a = App(bundle=BUNDLE, size="720x620", n=0, painter="cpu", cwd=KIT, env={"KIT_WATCH_DRAWN": "save"})
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for kind in ("list", "table", "side"):
            try:
                control(a, kind)
            except Exception as e:  # noqa: BLE001
                check(f"default-return.{kind}", False, {"error": repr(e)[:800]})
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
