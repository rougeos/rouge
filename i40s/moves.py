"""Starting an app from the launcher as a person does, and reading it. Beside common.py."""
import time

from common import say

SANDBOXED = ("Cosmos", "Notes", "Terminal", "Store", "Preview")


def windows(p, app):
    return [w for w in p.u["windows"] if w["app_id"] == app]


def shell_node(p, test):
    return next((n for n in p.u["shell"] if test(n)), None)


def press_shell(p, n):
    x, y, w, h = n[3]
    p.d.click(x + w / 2, y + h / 2)


def launch(p, app, word, seconds=60, wait_window=True):
    """The seconds from Return to the window, or None."""
    short = app.split(".")[-1]
    if short in SANDBOXED:
        p.sh(f"systemctl --user set-environment KIT_INSPECT=$XDG_RUNTIME_DIR/app/{app}/inspect.sock")
    p.ui()
    p.d.key("meta_l+spc")
    time.sleep(1.2)
    p.d.type(word)
    time.sleep(1.2)
    p.d.key("ret")
    began = time.monotonic()
    took = None
    asked = False
    while wait_window and time.monotonic() - began < seconds:
        p.ui()
        if windows(p, app):
            took = round(time.monotonic() - began, 1)
            break
        button = shell_node(p, lambda n: n[1] == "button" and n[2] == "Open")
        if button and not asked:
            say("a question at the first start:", [n[2] for n in p.u["shell"] if n[2]][-12:])
            p.shot("first-question-" + short)
            press_shell(p, button)
            asked = True
        time.sleep(0.4)
    if short in SANDBOXED:
        time.sleep(1.5)
        p.sh("systemctl --user unset-environment KIT_INSPECT")
    return took


def gone(p, app, seconds=20):
    end = time.monotonic() + seconds
    while True:
        p.ui()
        if not windows(p, app):
            return True
        if time.monotonic() > end:
            return False
        time.sleep(0.7)


def press(p, app, nid, seconds=20):
    tree = app.split(".")[-1]
    p.until(nid, lambda u: p.node(nid, tree), seconds)
    win = windows(p, app)[-1]
    p.d.click(*p.point(win, p.node(nid, tree)))
    time.sleep(0.8)
    p.ui()
