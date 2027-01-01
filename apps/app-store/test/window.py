"""Software's window, pressed for real. Cancel takes no press that follows Install at once (T3074).
And its keys (T3035): Find puts the keyboard in the search field,
with its words selected (T3055),
Back goes back with the field in use and without, and Close Window and Quit end the app from both.
Open and Check for Updates are pressed by the keyboard (T3034). Then the same on our desktop, under our
compositor, where the key is Command (T1796): UNJUDGED without its binary (KIT_COMPOSITOR)."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
sys.path.insert(0, str(KIT / "packages/components/test"))
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer, window_rect  # noqa: E402

SEARCH = "software-search"
# The kernel's numbers of the keys.
LOGO, Q, W, F = 125, 16, 17, 33


def nodes(value):
    if isinstance(value, dict):
        yield value
        value = list(value.values())
    if isinstance(value, list):
        for child in value:
            yield from nodes(child)


def page(app):
    """The name of the page shown."""
    app.inspect.idle(3)
    return next((n.get("label") for n in nodes(app.tree()) if n.get("role") == "main"), None)


def searching(app):
    app.inspect.idle(3)
    return "focused" in ((find(app.tree(), SEARCH) or {}).get("states") or [])


def words(app):
    app.inspect.idle(3)
    return (find(app.tree(), SEARCH) or {}).get("value")


def focused(app):
    app.inspect.idle(3)
    return [(n.get("id"), n.get("role"), n.get("label")) for n in nodes(app.tree()) if "focused" in (n.get("states") or [])]


def start(n):
    app = App(bundle=str(BUILD / "software-window/app.mjs"), cwd=APP, size="1024x724", n=n,
              env={"KIT_LANG": "en", "XDG_CURRENT_DESKTOP": None})
    app.wait_first_frame(30)
    app.wait_sockets()
    app.inspect.idle(5)
    return app


def library(app):
    """The Library, with the keyboard in the sidebar: one step from Discover."""
    item = next(n for n in nodes(app.tree()) if n.get("label") == "Library" and n.get("id"))
    click(app, item["id"])
    return wait_for(lambda: page(app) == "Library")


def keys(app):
    first = page(app)
    check("software.keys.library", library(app), page(app))
    key("ctrl+bracketleft")
    check("software.keys.back", wait_for(lambda: page(app) == first), page(app))
    check("software.keys.library-again", library(app), page(app))

    before = page(app)
    key("ctrl+f")
    check("software.keys.find", wait_for(lambda: searching(app)), "the search field has no keyboard")
    typed("a")
    results = wait_for(lambda: page(app) != before and page(app))
    check("software.keys.field-takes-text", bool(results), page(app))
    key("ctrl+f")
    check("software.keys.find-in-field", searching(app), "the keyboard left the field")
    # The words there are selected (T3055): from the field, and from outside it.
    typed("b")
    check("software.keys.find-replaces-in-field", wait_for(lambda: words(app) == "b"), words(app))
    key("tab")
    check("software.keys.tab-leaves-field", wait_for(lambda: not searching(app)), focused(app))
    key("ctrl+f")
    check("software.keys.find-from-outside", wait_for(lambda: searching(app)), focused(app))
    typed("c")
    check("software.keys.find-replaces-from-outside", wait_for(lambda: words(app) == "c"), words(app))
    key("ctrl+bracketleft")
    check("software.keys.back-in-field", wait_for(lambda: page(app) == before), page(app))


def button(app, label):
    return next((n for n in nodes(app.tree()) if n.get("role") == "button" and n.get("label") == label), None)


def press_at(app, node):
    x, y = centre(app, node["id"]) if node.get("id") else spot(app, node)
    pointer("move", int(x), int(y))
    pointer("click")


def spot(app, node):
    b, o = node["bounds"], window_rect(app.p.pid)
    return o["x"] + b[0] + b[2] / 2, o["y"] + b[1] + b[3] / 2


def twice(app):
    """A press that follows Install at once, where Cancel has come, does not cancel (T3074)."""
    key("ctrl+f")
    typed("Fresco")
    tile = wait_for(lambda: next((n for n in nodes(app.tree()) if n.get("label") == "Fresco"
                                  and n.get("role") == "button"), None))
    press_at(app, tile)
    install = wait_for(lambda: button(app, "Install"))
    check("software.cancel.page", bool(install), page(app))
    if not install:
        return
    x, y = spot(app, install)
    pointer("move", int(x), int(y))
    pointer("click")
    pressed = time.monotonic()
    cancel = wait_for(lambda: button(app, "Cancel"))
    check("software.cancel.offered", bool(cancel), page(app))
    if not cancel:
        return
    # A double click's second press, where Install was, then one on Cancel itself.
    pointer("click")
    press_at(app, cancel)
    late = time.monotonic() - pressed > 0.9
    time.sleep(0.5)
    if late:
        print("UNJUDGED software.cancel.at-once: the second press was made too late here", flush=True)
    else:
        check("software.cancel.at-once", bool(button(app, "Cancel")) and not button(app, "Install"),
              "the install was canceled")
    time.sleep(0.8)
    cancel = button(app, "Cancel")
    check("software.cancel.still-offered", bool(cancel), page(app))
    if cancel:
        press_at(app, cancel)
        check("software.cancel.later", bool(wait_for(lambda: button(app, "Install"))), "still installing")
    # And by key, once it has been there for a moment.
    install = wait_for(lambda: button(app, "Install"))
    if not install:
        return
    # Install is back where Cancel was, and waits as Cancel does.
    time.sleep(1.1)
    press_at(app, install)
    time.sleep(1.2)
    for _ in range(12):
        if any(label == "Cancel" for _, _, label in focused(app)):
            break
        key("tab")
    check("software.cancel.key-focus", any(label == "Cancel" for _, _, label in focused(app)), focused(app))
    key("space")
    check("software.cancel.by-key", bool(wait_for(lambda: button(app, "Install"))), "still installing")


def says(app, words):
    app.inspect.idle(3)
    # A tile says its status in its description, a page in a line of its own.
    return words in json.dumps(app.tree(), ensure_ascii=False)


def tab_to(app, label):
    """Tab until the button whose name starts so has the keyboard."""
    for _ in range(40):
        if any(str(seen).startswith(label) for _, _, seen in focused(app)):
            return True
        key("Tab")
    return False


def presses(app):
    """Open and Check for Updates by the keyboard (T3034), from the Library and from Updates."""
    check("software.keys.open.library", library(app), page(app))
    check("software.keys.open.focus", tab_to(app, "Open "), focused(app))
    key("space")
    check("software.keys.open", wait_for(lambda: says(app, "Couldn’t open")), focused(app))
    item = next(n for n in nodes(app.tree()) if n.get("label") == "Updates" and n.get("id"))
    click(app, item["id"])
    check("software.keys.updates", wait_for(lambda: page(app) == "Updates"), page(app))
    check("software.keys.check.focus", tab_to(app, "Check for Updates"), focused(app))
    key("space")
    check("software.keys.check", wait_for(lambda: says(app, "You’re offline")), focused(app))


def done(app):
    """Open, where a finished install leaves it, takes no press that was on its way (T3034)."""
    # Cancel by key has left the page as it was before the install.
    install = wait_for(lambda: button(app, "Install"))
    if not install:
        check("software.open.page", False, page(app))
        return
    time.sleep(1.1)
    press_at(app, install)
    end = time.monotonic() + 40
    absent, node = time.monotonic(), None
    while time.monotonic() < end:
        looked = time.monotonic()
        node = button(app, "Open")
        if node:
            break
        absent = looked
        time.sleep(0.1)
    check("software.open.offered", bool(node), page(app))
    if not node:
        return
    press_at(app, node)
    late = time.monotonic() - absent > 0.9
    time.sleep(0.5)
    if late:
        print("UNJUDGED software.open.at-once: the press was made too late here", flush=True)
    else:
        check("software.open.at-once", not says(app, "couldn’t open"), "it was opened by a press made at once")
    time.sleep(0.8)
    press_at(app, button(app, "Open"))
    check("software.open.later", wait_for(lambda: says(app, "couldn’t open")), page(app))


def ends(n, name, stroke, isSearching):
    app = start(n)
    try:
        if isSearching:
            key("ctrl+f")
            check(f"software.keys.{name}.field", wait_for(lambda: searching(app)), "no keyboard in the field")
        else:
            check(f"software.keys.{name}.sidebar", library(app), page(app))
        key(stroke)
        try:
            app.p.wait(5)
        except subprocess.TimeoutExpired:
            pass
        check(f"software.keys.{name}", app.p.poll() is not None, "the app is still running")
    finally:
        app.stop()


def command_ends(work, n, name, code, isSearching):
    """One start under a compositor of its own, ended by Command with the key `code`."""
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    control = os.path.join(rt, name + ".control")
    with open(os.path.join(rt, "compositor.log"), "w") as log:
        compositor = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "1280x800", "--renderer", "pixman", "--socket", name, "--control",
             "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
    app = None

    def command(key_code):
        ask(control, {"cmd": "test_key", "code": LOGO, "state": "press"})
        ask(control, {"cmd": "test_key", "code": key_code})
        ask(control, {"cmd": "test_key", "code": LOGO, "state": "release"})

    try:
        if not wait_for(lambda: os.path.exists(control), tries=60):
            said = Path(rt, "compositor.log").read_text(errors="replace")[-1500:]
            raise RuntimeError(f"the compositor did not start (exit {compositor.poll()}): {said}")
        token = ask(control, {"cmd": "test_token"})["token"]
        app = App(bundle=str(BUILD / "software-window/app.mjs"), cwd=APP, size="1024x724", n=n,
                  args=("--title-bar", "hidden"), env={
                      "KIT_LANG": "en", "XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name,
                      "XDG_ACTIVATION_TOKEN": token, "XDG_CURRENT_DESKTOP": "Rouge"})
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        if isSearching:
            command(F)
            check(f"software.command.{name}.field", wait_for(lambda: searching(app)), focused(app))
        command(code)
        try:
            app.p.wait(5)
        except subprocess.TimeoutExpired:
            pass
        check(f"software.command.{name}", app.p.poll() is not None, "the app is still running")
    finally:
        if app:
            app.stop()
        compositor.terminate()
        compositor.wait(10)


def main():
    app = start(69)
    try:
        twice(app)
        done(app)
    finally:
        app.stop()
    app = start(70)
    try:
        keys(app)
    finally:
        app.stop()
    app = start(79)
    try:
        presses(app)
    finally:
        app.stop()
    for n, (name, stroke, isSearching) in enumerate([
        ("close", "ctrl+w", False), ("close-in-field", "ctrl+w", True),
        ("quit", "ctrl+q", False), ("quit-in-field", "ctrl+q", True),
    ], 71):
        ends(n, name, stroke, isSearching)
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED software.command: no compositor at {COMPOSITOR}", flush=True)
        return len(failures)
    with tempfile.TemporaryDirectory(prefix="sw-") as work:
        for n, (name, code, isSearching) in enumerate([
            ("quit", Q, False), ("quit-in-field", Q, True), ("close", W, False), ("close-in-field", W, True),
        ], 75):
            command_ends(work, n, name, code, isSearching)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
