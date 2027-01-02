"""Software's window, pressed for real. Cancel takes no press that follows Install at once (T3074).
And its keys (T3035): Find puts the keyboard in the search field,
with its words selected (T3055),
Reload and Show Sidebar run by theirs, and the View menu says which it would do (T3165),
Back goes back with the field in use and without, and Close Window and Quit end the app from both. Then the same on our desktop, under our
compositor, where the key is Command (T1796): UNJUDGED without its binary (KIT_COMPOSITOR)."""
from contextlib import contextmanager
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace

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
LOGO, ALT, Q, W, R, F, S = 125, 56, 16, 17, 19, 33, 31
# A window too narrow for the sidebar, which Show Sidebar then shows (T3165).
NARROW = "700x600"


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


def reloads(app):
    return Path(app.err_path).read_text(errors="replace").count("software.reload ")


def sidebar(app):
    """Whether the sidebar is drawn."""
    app.inspect.idle(3)
    return any(n.get("label") == "Updates" for n in nodes(app.tree()))


def view_keys(n):
    """Reload and Show Sidebar by their keys where the shortcut key is Control, from the search field too."""
    app = App(bundle=str(BUILD / "software-window/app.mjs"), cwd=APP, size=NARROW, n=n,
              env={"KIT_LANG": "en", "XDG_CURRENT_DESKTOP": None, "SOFTWARE_LIVE": "1"})
    try:
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        check("software.view.hidden", not sidebar(app), "a narrow window shows the sidebar at its start")
        key("ctrl+alt+s")
        check("software.view.show", bool(wait_for(lambda: sidebar(app))), focused(app))
        key("ctrl+alt+s")
        check("software.view.hide", wait_for(lambda: not sidebar(app)), focused(app))
        key("ctrl+r")
        check("software.view.reload", wait_for(lambda: reloads(app) == 1), reloads(app))
        key("ctrl+f")
        check("software.view.field", wait_for(lambda: searching(app)), focused(app))
        key("ctrl+r")
        check("software.view.reload-in-field", wait_for(lambda: reloads(app) == 2), reloads(app))
        key("ctrl+alt+s")
        check("software.view.show-in-field", bool(wait_for(lambda: sidebar(app))), focused(app))
    finally:
        app.stop()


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
    press_at(app, install)
    time.sleep(1.2)
    for _ in range(12):
        if any(label == "Cancel" for _, _, label in focused(app)):
            break
        key("tab")
    check("software.cancel.key-focus", any(label == "Cancel" for _, _, label in focused(app)), focused(app))
    key("space")
    check("software.cancel.by-key", bool(wait_for(lambda: button(app, "Install"))), "still installing")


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


@contextmanager
def desktop(work, n, name, size="1024x724", extra=None):
    """The app under a compositor of its own, as on our desktop: yields it and a press of Command
    with a key (and with Option)."""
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

    def command(key_code, *also):
        held = (LOGO, *also)
        for code in held:
            ask(control, {"cmd": "test_key", "code": code, "state": "press"})
        ask(control, {"cmd": "test_key", "code": key_code})
        for code in reversed(held):
            ask(control, {"cmd": "test_key", "code": code, "state": "release"})

    try:
        if not wait_for(lambda: os.path.exists(control), tries=60):
            said = Path(rt, "compositor.log").read_text(errors="replace")[-1500:]
            raise RuntimeError(f"the compositor did not start (exit {compositor.poll()}): {said}")
        token = ask(control, {"cmd": "test_token"})["token"]
        app = App(bundle=str(BUILD / "software-window/app.mjs"), cwd=APP, size=size, n=n,
                  args=("--title-bar", "hidden"), env={
                      "KIT_LANG": "en", "XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name,
                      "XDG_ACTIVATION_TOKEN": token, "XDG_CURRENT_DESKTOP": "Rouge", **(extra or {})})
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        yield app, command
    finally:
        if app:
            app.stop()
        compositor.terminate()
        compositor.wait(10)


def command_ends(work, n, name, code, isSearching):
    """One start under a compositor of its own, ended by Command with the key `code`."""
    with desktop(work, n, name) as (app, command):
        if isSearching:
            command(F)
            check(f"software.command.{name}.field", wait_for(lambda: searching(app)), focused(app))
        command(code)
        try:
            app.p.wait(5)
        except subprocess.TimeoutExpired:
            pass
        check(f"software.command.{name}", app.p.poll() is not None, "the app is still running")


def menu_bar(work, n):
    """The View menu as the desktop's menu bar reads it (T3165): Show Sidebar turns to Hide Sidebar
    and back, by its key with the menu closed and by the item itself, and Reload runs."""
    # They need PyGObject, which the checks' container has.
    from exported_menus import DESKTOP, Menus, Of, Program, session_bus
    rt = os.path.join(work, "bus")
    os.mkdir(rt, 0o700)
    with session_bus(rt) as (address, _), desktop(work, n, "menus", size=NARROW, extra={
            "DBUS_SESSION_BUS_ADDRESS": address, "SOFTWARE_LIVE": "1", "WAYLAND_DEBUG": "client"}) as (app, command):
        bar = Program(address)
        bar.take(DESKTOP)
        told = wait_for(lambda: [t for w in Menus.addresses(SimpleNamespace(a=app)) for t in w["told"]], tries=100)
        check("software.menu.address", bool(told), "the window told no address of its menus")
        if not told:
            return
        menus = Of(bar, told[0])

        def items():
            view = menus.titles()["View"]
            return {says["label"]: (id_, says.get("enabled", True), says.get("shortcut"))
                    for id_, says, _ in menus.layout(view, 1)[2]}

        first = wait_for(lambda: "Show Sidebar" in items() and items())
        check("software.menu.items", first and list(first) == ["Reload", "Show Sidebar"]
              and first["Reload"][1:] == (True, [["Super", "R"]]) and first["Show Sidebar"][1] is True, first)
        command(S, ALT)
        check("software.menu.key-shows", bool(wait_for(lambda: "Hide Sidebar" in items() and sidebar(app))), items())
        command(S, ALT)
        check("software.menu.key-hides", bool(wait_for(lambda: "Show Sidebar" in items() and not sidebar(app))), items())
        menus.event(items()["Show Sidebar"][0], "clicked")
        check("software.menu.item-shows", bool(wait_for(lambda: "Hide Sidebar" in items() and sidebar(app))), items())
        menus.event(items()["Hide Sidebar"][0], "clicked")
        check("software.menu.item-hides", bool(wait_for(lambda: "Show Sidebar" in items() and not sidebar(app))), items())
        command(R)
        check("software.menu.key-reloads", wait_for(lambda: reloads(app) == 1), reloads(app))
        menus.event(items()["Reload"][0], "clicked")
        check("software.menu.item-reloads", wait_for(lambda: reloads(app) == 2), reloads(app))
        bar.close()


def main():
    app = start(69)
    try:
        twice(app)
    finally:
        app.stop()
    app = start(70)
    try:
        keys(app)
    finally:
        app.stop()
    view_keys(79)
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
        menu_bar(work, 80)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
