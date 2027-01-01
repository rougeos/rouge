#!/usr/bin/env python3
"""A dialog with no default button and one that comes by itself (T2538; design/components.md, section
13), in test/app/dialogUnasked.tsx.

- `.no-default.*`: no button is told as the default, the focus rests on the buttons' row, Return does
  nothing, Tab goes on to Cancel, Escape cancels, a click still presses.
- `.early.*`: in the first half second on the screen, Return, Escape and a click do nothing.
- `.late.*`: after it, each does what it does in any dialog.
- `.on-its-way.*`: a button or a key that was down before the dialog came, or went down in that half
  second and came up after it, does nothing.
- `.from-shown`: the half second is counted from the first frame on the screen. The compositor is
  stopped while the dialog is made, so that the frame comes a second later.

Linux, in the headless session: python3 dialog_unasked.py. Exit status: the number of failures."""
import os, signal, socket, struct, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, centre, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import focused  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "dialogUnasked.mjs")
# Well inside the half second, and well past it.
EARLY = 0.15
LATE = 0.9


def presses(a):
    return (find(a.tree(), "presses") or {}).get("label", "").partition(":")[2]


def closed(a):
    if find(a.tree(), "dialog"):
        time.sleep(LATE)
        key("Escape")
        wait_for(lambda: not find(a.tree(), "dialog"))
    a.action("clear")


def opened(a, kind, after=LATE):
    closed(a)
    a.action(f"open-{kind}")
    wait_for(lambda: find(a.tree(), "dialog"))
    time.sleep(after)


def press_of(name):
    """One key now: no wait after it, as `driving.key` has."""
    subprocess.run(["wtype", "-k", name], check=True, timeout=10)


def then(a):
    time.sleep(0.3)
    return presses(a), bool(find(a.tree(), "dialog"))


def places(a):
    """Where the dialog's buttons come: it is put up once to see."""
    opened(a, "plain")
    at = {name: [int(v) for v in centre(a, f"dialog-{name}")] for name in ("cancel", "confirm")}
    closed(a)
    return at


def no_default(a, at):
    for kind in ("noDefault", "noDefaultChosen", "warned"):
        opened(a, kind)
        states = [find(a.tree(), f"dialog-{n}").get("states", []) for n in ("cancel", "confirm")]
        check(f"dialog-unasked.no-default.told.{kind}", not any("default" in s for s in states), states)
        on = focused(a)
        check(f"dialog-unasked.no-default.focus.{kind}", on == ["dialog-actions"], on)
        # What is read as it opens: the title, and the words.
        dialog = find(a.tree(), "dialog")
        said = (dialog.get("label"), dialog.get("description"))
        check(f"dialog-unasked.no-default.read.{kind}", said == ("Pair This Device?", "A device wants to connect."), said)
        key("Return")
        got = then(a)
        check(f"dialog-unasked.no-default.return.{kind}", got == ("", True), got)
    key("Tab")
    on = focused(a)
    check("dialog-unasked.no-default.tab", on == ["dialog-cancel"], on)
    key("Escape")
    got = then(a)
    check("dialog-unasked.no-default.escape", got == ("cancel;", False), got)
    opened(a, "noDefault")
    pointer("move", *at["confirm"])
    pointer("click")
    got = then(a)
    check("dialog-unasked.no-default.click", got == ("confirm;", False), got)
    opened(a, "plain")
    states = find(a.tree(), "dialog-confirm").get("states", [])
    key("Return")
    got = then(a)
    # What the lines above are held to: a dialog as before has a default, and Return presses it.
    check("dialog-unasked.no-default.plain-has-one", "default" in states and got == ("confirm;", False), [states, got])


def early(a, at):
    for name in ("Return", "Escape"):
        opened(a, "unasked", EARLY)
        press_of(name)
        got = then(a)
        check(f"dialog-unasked.early.{name.lower()}", got == ("", True), got)
    for name in ("cancel", "confirm"):
        closed(a)
        pointer("move", *at[name])
        opened(a, "unasked", EARLY)
        pointer("click")
        got = then(a)
        check(f"dialog-unasked.early.click-{name}", got == ("", True), got)


def late(a, at):
    for name, want in (("Return", "confirm;"), ("Escape", "cancel;")):
        opened(a, "unasked")
        press_of(name)
        got = then(a)
        check(f"dialog-unasked.late.{name.lower()}", got == (want, False), got)
    for name in ("cancel", "confirm"):
        closed(a)
        pointer("move", *at[name])
        opened(a, "unasked")
        pointer("click")
        got = then(a)
        check(f"dialog-unasked.late.click-{name}", got == (f"{name};", False), got)
    opened(a, "unaskedNoDefault")
    press_of("Return")
    got = then(a)
    check("dialog-unasked.late.no-default-return", got == ("", True), got)


def on_its_way(a, at):
    # Down in the half second, up after it.
    closed(a)
    pointer("move", *at["confirm"])
    opened(a, "unasked", EARLY)
    pointer("down")
    time.sleep(LATE)
    pointer("up")
    got = then(a)
    check("dialog-unasked.on-its-way.straddles", got == ("", True), got)
    pointer("click")
    got = then(a)
    check("dialog-unasked.on-its-way.straddles-then-a-click", got == ("confirm;", False), got)
    # Down where the button will be, before the dialog is there.
    closed(a)
    pointer("move", *at["confirm"])
    pointer("down")
    a.action("open-unasked")
    wait_for(lambda: find(a.tree(), "dialog"))
    time.sleep(LATE)
    pointer("up")
    got = then(a)
    check("dialog-unasked.on-its-way.button-held", got == ("", True), got)
    # Return held down from before the dialog came, so that it repeats.
    closed(a)
    held = subprocess.Popen(["wtype", "-P", "Return", "-s", "2500", "-p", "Return"])
    time.sleep(0.1)
    a.action("open-unasked")
    held.wait(timeout=10)
    got = then(a)
    check("dialog-unasked.on-its-way.return-held", got == ("", True), got)


def compositor():
    """The process at the other end of the session's display socket."""
    name = os.environ["WAYLAND_DISPLAY"]
    with socket.socket(socket.AF_UNIX) as s:
        s.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], name))
        return struct.unpack("3i", s.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))[0]


def from_shown(a, at):
    closed(a)
    pointer("move", *at["confirm"])
    pid = compositor()
    os.kill(pid, signal.SIGSTOP)
    try:
        a.action("open-unasked")
        time.sleep(1.2)
    finally:
        os.kill(pid, signal.SIGCONT)
    time.sleep(EARLY)
    pointer("click")
    got = then(a)
    check("dialog-unasked.from-shown", got == ("", True), got)
    time.sleep(LATE)
    pointer("click")
    got = then(a)
    check("dialog-unasked.from-shown.then", got == ("confirm;", False), got)


def main():
    a = App(bundle=BUNDLE, size="680x480")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(1)
        at = places(a)
        for step in (no_default, early, late, on_its_way, from_shown):
            step(a, at)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
