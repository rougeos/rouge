#!/usr/bin/env python3
"""An open dialog takes the window's commands (T3058; docs/commands.md, "Scopes and handlers"), in
test/app/dialogCommands.tsx, with real keys, the menu bar's items run as the desktop's bar runs
them (inspect `menuitem`), and what the window publishes (`commands`).

- `.behind.*`: with a dialog open, the window's key and menu item do nothing and the item is off; so
  do Close Window's, and the window is not closed;
- `.inside`: the dialog's own command runs;
- `.field.*`: Select All, Copy, Paste and Undo in the dialog's field, by their keys and by the Edit
  menu, and the app's own Select All does not run;
- `.off-field`: with the focus on a button of the dialog, the app's Select All does not run either;
- `.over.*`: a second dialog over the first, with a surface of its own and unasked, takes the first
  one's commands too, and gives them back;
- `.after.*`: closed, the key and the item run again;
- `.panel`: keys go to the same panel after a dialog as before it;
- `.returns`: the focus goes back to the command button that opened the dialog;
- `.close`: with no dialog, Close Window's key closes the window, and with it the app;
- `.quit.*`: Command-Q with a dialog open runs the app's own Quit, or quits.

Linux, in the headless session. Exit status: the number of failures."""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from reading import focused  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "dialogCommands.mjs")


def said(a):
    lines = [l for l in open(a.err_path, errors="replace").read().split("\n")[:-1] if l.startswith('{"event":"state"')]
    return [json.loads(l) for l in lines]


def state(a, name):
    lines = said(a)
    return lines[-1][name] if lines else None


def becomes(a, name, want):
    wait_for(lambda: state(a, name) == want)
    return state(a, name)


def item(a, id):
    """The menu bar's item of a command, as the window publishes it."""
    for menu in a.inspect.call("commands")["menus"]:
        for i in menu["items"]:
            if i.get("id") == id:
                return i
    return {}


def choose(a, id):
    a.inspect.call("menuitem", number=item(a, id)["number"])
    time.sleep(0.3)
    a.inspect.idle(5)


def press(a, *names):
    key(*names)
    a.inspect.idle(5)


def value(a):
    return (find(a.tree(), "ask-field") or {}).get("value") or ""


def opened(a):
    press(a, "ctrl+o")
    wait_for(lambda: find(a.tree(), "ask"))
    a.inspect.idle(5)
    time.sleep(0.2)


def closed(a, id="ask"):
    press(a, "Escape")
    wait_for(lambda: not find(a.tree(), id))
    a.inspect.idle(5)


def behind(a):
    opened(a)
    press(a, "ctrl+n")
    time.sleep(0.3)
    check("dialog-commands.behind.key", state(a, "new") == 0, state(a, "new"))
    off = item(a, "file.new").get("isEnabled")
    choose(a, "file.new")
    check("dialog-commands.behind.item", off is False and state(a, "new") == 0, [off, state(a, "new")])
    off = item(a, "window.close").get("isEnabled")
    choose(a, "window.close")
    press(a, "ctrl+w")
    time.sleep(0.5)
    # The app's only window: closed, the app ends.
    check("dialog-commands.behind.close", off is False and a.p.poll() is None, [off, a.p.poll()])
    press(a, "ctrl+i")
    check("dialog-commands.inside", becomes(a, "inside", 1) == 1, state(a, "inside"))


def field(a):
    typed("abc")
    for name in ("ctrl+a", "ctrl+c", "ctrl+v", "ctrl+v"):
        press(a, name)
    check("dialog-commands.field.keys", value(a) == "abcabc", value(a))
    press(a, "ctrl+z")
    check("dialog-commands.field.undo-key", value(a) == "abc", value(a))
    on = [item(a, id).get("isEnabled") for id in ("edit.selectAll", "edit.paste")]
    for id in ("edit.selectAll", "edit.copy", "edit.paste", "edit.paste"):
        choose(a, id)
    check("dialog-commands.field.menu", on == [True, True] and value(a) == "abcabc", [on, value(a)])
    choose(a, "edit.undo")
    check("dialog-commands.field.undo-menu", value(a) == "abc" and state(a, "selected") == 0, [value(a), state(a, "selected")])
    press(a, "Tab")
    press(a, "ctrl+a")
    off = item(a, "edit.selectAll").get("isEnabled")
    choose(a, "edit.selectAll")
    check("dialog-commands.off-field", off is False and state(a, "selected") == 0 and focused(a) != ["ask-field"], [off, state(a, "selected"), focused(a)])


def over(a):
    click(a, "over-open")
    wait_for(lambda: find(a.tree(), "over"))
    a.inspect.idle(5)
    # Its keys take a press once it has been in sight for half a second.
    time.sleep(1)
    press(a, "ctrl+i")
    press(a, "ctrl+n")
    time.sleep(0.3)
    check("dialog-commands.over.behind", [state(a, "inside"), state(a, "new")] == [1, 0], [state(a, "inside"), state(a, "new")])
    closed(a, "over")
    press(a, "ctrl+i")
    check("dialog-commands.over.back", becomes(a, "inside", 2) == 2, state(a, "inside"))


def after(a):
    closed(a)
    press(a, "ctrl+n")
    check("dialog-commands.after.key", becomes(a, "new", 1) == 1, state(a, "new"))
    on = item(a, "file.new").get("isEnabled")
    choose(a, "file.new")
    check("dialog-commands.after.item", on is True and becomes(a, "new", 2) == 2, [on, state(a, "new")])


def panel(a):
    click(a, "right")
    a.inspect.idle(5)
    press(a, "ctrl+d")
    first = becomes(a, "steps", "r")
    opened(a)
    press(a, "ctrl+d")
    time.sleep(0.3)
    during = state(a, "steps")
    closed(a)
    press(a, "ctrl+d")
    check("dialog-commands.panel", [first, during, becomes(a, "steps", "rr")] == ["r", "r", "rr"], [first, during, state(a, "steps")])


def returns(a):
    click(a, "ask-button")
    wait_for(lambda: find(a.tree(), "ask"))
    a.inspect.idle(5)
    closed(a)
    wait_for(lambda: focused(a) == ["ask-button"])
    check("dialog-commands.returns", focused(a) == ["ask-button"], focused(a))


def quits(name, env):
    a = App(bundle=BUNDLE, size=None, n=1, painter="cpu", cwd=KIT, env=env)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        opened(a)
        key("ctrl+q")
        if env:
            check(f"dialog-commands.quit.{name}", becomes(a, "quit", 1) == 1, state(a, "quit"))
            choose(a, "app.quit")
            check(f"dialog-commands.quit.{name}-item", becomes(a, "quit", 2) == 2, state(a, "quit"))
        else:
            wait_for(lambda: a.p.poll() is not None, 30)
            check(f"dialog-commands.quit.{name}", a.p.poll() is not None, a.p.poll())
    finally:
        a.stop()


def main():
    a = App(bundle=BUNDLE, size=None, n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        for step in (behind, field, over, after, panel, returns):
            try:
                step(a)
            except Exception as e:
                check(f"dialog-commands.{step.__name__}.run", False, repr(e))
        # The window goes with it: nothing is left to ask.
        key("ctrl+w")
        wait_for(lambda: a.p.poll() is not None, 60)
        check("dialog-commands.close", a.p.poll() == 0, a.p.poll())
    finally:
        a.stop()
    for name, env in (("own", {"DIALOG_COMMANDS_QUIT": "1"}), ("menu", None)):
        try:
            quits(name, env)
        except Exception as e:
            check(f"dialog-commands.quit.{name}", False, repr(e))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
