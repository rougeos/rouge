#!/usr/bin/env python3
"""A field tells the app that the person left it (`onLeave` of TextInput and PasswordInput; T2973), in
test/app/fieldLeave.tsx, with the session's own keyboard and pointer.

  - Tab, Shift Tab, a press in another field, a press on the bare window and an Escape that takes the
    keyboard out of the field (one with no `onCancel`) each call it once;
  - typing, Return, a secondary press in the field itself and an Escape the field keeps do not;
  - nor does the window losing the keyboard and having it again, disabling the field that has it,
    removing that field, or closing the window;
  - it is given nothing;
  - what the app then says of the value shows.

Linux, in the shard's session:

    python3 packages/components/test/field_leave.py
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, centre, pointer, window_rect  # noqa: E402
from reading import node, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "fieldLeave.mjs")
SECRET = "hunter2"
FIELDS = ("Password", "Confirm password", "Computer name")


def keyboard(a):
    """The names of the fields that have the keyboard: one, or none."""
    return sorted({n["label"] for n in walk(a.tree()) if n.get("label") in FIELDS and "focused" in (n.get("states") or [])})


def calls(a):
    time.sleep(0.4)
    return (out(a, "left") or "").split()


def does(a, act, expected, name):
    """`act` adds exactly `expected` to the calls."""
    before = calls(a)
    act()
    got = calls(a)[len(before):]
    check(f"field-leave.{name}", got == expected, {"called": got, "keyboard": keyboard(a)})


def has(a, field):
    wait_for(lambda: keyboard(a) == [field])
    return keyboard(a) == [field]


def press_at(a, x, y, button="click"):
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + x), int(o["y"] + y))
    time.sleep(0.1)
    pointer(button)
    time.sleep(0.4)


def secondary(a, id):
    x, y, w, h = node(a, id)["bounds"]
    press_at(a, x + w - 20, y + h / 2, "rclick")


def sway(*words):
    subprocess.run(["swaymsg", *words], check=True, timeout=10, stdout=subprocess.DEVNULL)
    time.sleep(0.6)


def is_in_front(pid):
    """Whether the compositor gives the keyboard to the window of that process."""
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree"], check=True, timeout=10, capture_output=True, text=True).stdout)
    left = [tree]
    while left:
        n = left.pop()
        if n.get("pid") == pid:
            return n["focused"]
        left += n.get("nodes", []) + n.get("floating_nodes", [])


def main():
    a = App(bundle=BUNDLE, size="520x360", n=0, cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)

        click(a, "repeat")
        check("field-leave.starts-in-the-confirmation", has(a, "Confirm password"), keyboard(a))
        does(a, lambda: typed(SECRET), [], "typing")
        does(a, lambda: key("Return"), [], "return")
        check("field-leave.return-was-heard", out(a, "returns") == "1" and keyboard(a) == ["Confirm password"], {"returns": out(a, "returns"), "keyboard": keyboard(a)})
        does(a, lambda: key("Escape"), ["repeat[]"], "escape-takes-the-keyboard-away")
        check("field-leave.escape-left-no-field", keyboard(a) == [], keyboard(a))
        click(a, "repeat")
        does(a, lambda: secondary(a, "repeat"), [], "its-own-secondary-press")
        check("field-leave.keeps-the-keyboard-after-a-secondary-press", keyboard(a) == ["Confirm password"], keyboard(a))
        does(a, lambda: typed("x"), [], "typing-after-a-secondary-press")

        # Another workspace has the keyboard, and this window has it again.
        front = [is_in_front(a.p.pid)]
        def behind():
            sway("workspace", "2")
            front.append(is_in_front(a.p.pid))
            sway("workspace", "1")
            front.append(is_in_front(a.p.pid))
        does(a, behind, [], "window-behind-and-back")
        check("field-leave.the-window-was-behind", front == [True, False, True] and keyboard(a) == ["Confirm password"], {"in front": front, "keyboard": keyboard(a)})

        check("field-leave.not-judged-yet", out(a, "refused") == "false", out(a, "refused"))
        does(a, lambda: key("Tab"), ["repeat[]"], "tab")
        check("field-leave.tab-went-to-the-next-row", has(a, "Computer name"), keyboard(a))
        check("field-leave.the-app-judges-it", out(a, "refused") == "true", out(a, "refused"))
        does(a, lambda: typed("desk"), [], "typing-elsewhere")
        does(a, lambda: click(a, "repeat"), [], "press-into-it")
        does(a, lambda: click(a, "computer"), ["repeat[]"], "press-in-another-field")
        click(a, "repeat")
        does(a, lambda: key("shift+Tab"), ["repeat[]"], "shift-tab")
        check("field-leave.password-input-has-it", has(a, "Password"), keyboard(a))
        does(a, lambda: typed(SECRET), [], "password-input-typing")
        does(a, lambda: key("Return"), [], "password-input-return")
        does(a, lambda: key("Escape"), [], "escape-the-field-keeps")
        check("field-leave.escape-kept-the-keyboard", keyboard(a) == ["Password"], keyboard(a))
        does(a, lambda: key("Tab"), ["first[]"], "password-input-tab")
        click(a, "repeat")
        does(a, lambda: press_at(a, 500, 340), ["repeat[]"], "press-on-the-bare-window")
        check("field-leave.bare-window-took-the-keyboard", keyboard(a) == [], keyboard(a))

        click(a, "repeat")
        does(a, lambda: a.action("do-disable"), [], "disabled-with-the-keyboard")
        does(a, lambda: a.action("do-enable"), [], "enabled-again")
        check("field-leave.still-has-the-keyboard", keyboard(a) == ["Confirm password"], keyboard(a))
        a.action("do-disable")
        does(a, lambda: key("Tab"), ["repeat[]"], "tab-from-the-disabled-field")
        a.action("do-enable")

        click(a, "repeat")
        check("field-leave.back-before-removal", has(a, "Confirm password"), keyboard(a))
        does(a, lambda: a.action("do-remove"), [], "removed-with-the-keyboard")

        click(a, "computer")
        check("field-leave.has-the-keyboard-before-closing", has(a, "Computer name"), keyboard(a))
        click(a, "first")
        check("field-leave.password-has-the-keyboard-before-closing", has(a, "Password"), keyboard(a))
        before = [line for line in open(a.err_path, errors="replace") if line.startswith("LEFT ")]
        sway(f"[pid={a.p.pid}]", "kill")
        ended = wait_for(lambda: a.p.poll() is not None, 40)
        lines = [line for line in open(a.err_path, errors="replace") if line.startswith("LEFT ")]
        check("field-leave.closing-the-window", ended and lines == before, {"ended": ended, "new": lines[len(before):]})
        # Every call of the run was given nothing, so the text is in none of them.
        check("field-leave.given-nothing", lines and all(line.strip().endswith("[]") for line in lines) and SECRET not in "".join(lines), lines)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
