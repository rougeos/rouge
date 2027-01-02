"""Software's window, pressed for real. Cancel takes no press that follows Install at once (T3074).
And its keys (T3035): Find puts the keyboard in the search field,
with its words selected (T3055),
Show Sidebar runs by its own, and the View menu says which it would do (T3165),
Back goes back with the field in use and without, and Close Window and Quit end the app from both. Then the same on our desktop, under our
compositor, where the key is Command (T1796): UNJUDGED without its binary (KIT_COMPOSITOR)."""
import os
from pathlib import Path
import subprocess
import sys
import time
from types import SimpleNamespace

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
sys.path.insert(0, str(KIT / "packages/components/test"))
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from desktop_app import app_on_desktop  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer, window_rect  # noqa: E402

SEARCH = "software-search"
# The kernel's numbers of the keys.
CTRL, ALT, S = 29, 56, 31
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


def sidebar(app):
    """Whether the sidebar is drawn."""
    app.inspect.idle(3)
    return any(n.get("label") == "Updates" for n in nodes(app.tree()))


def option_command_s():
    """Option-Command-S where the shortcut key is Control (Ctrl+Alt+S), from vinput's keyboard, whose US
    keymap has Alt as a keyboard of the desktop does. wtype's own keymap does not, and the app is told
    no Alt."""
    pipe = Path(os.environ.get("SESS_STATE") or Path.home() / "kit" / "sess") / "vinput"
    for line in (f"key {CTRL} down", f"key {ALT} down", "mods 12", f"key {S} down", f"key {S} up",
                 "mods 0", f"key {ALT} up", f"key {CTRL} up", "key-stop"):
        pipe.write_text(line + "\n")
        time.sleep(0.05)
    time.sleep(0.25)


def view_keys(n):
    """Show Sidebar by its key where the shortcut key is Control, from the search field too."""
    app = App(bundle=str(BUILD / "software-window/app.mjs"), cwd=APP, size=NARROW, n=n,
              env={"KIT_LANG": "en", "XDG_CURRENT_DESKTOP": None})
    try:
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        check("software.view.hidden", not sidebar(app), "a narrow window shows the sidebar at its start")
        option_command_s()
        check("software.view.show", bool(wait_for(lambda: sidebar(app))), focused(app))
        option_command_s()
        check("software.view.hide", wait_for(lambda: not sidebar(app)), focused(app))
        key("ctrl+f")
        check("software.view.field", wait_for(lambda: searching(app)), focused(app))
        option_command_s()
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


def on_desktop(chosen, n, size="1024x724", extra=None):
    """The app on our desktop with that shortcut key (tests/lib/desktop_app.py)."""
    return app_on_desktop(chosen, str(BUILD / "software-window/app.mjs"), APP, size, n, env=extra)


def command_ends(n, name, key, isSearching):
    """One start on our desktop, ended by Command with `key`."""
    with on_desktop("command", n) as (app, press, _):
        if isSearching:
            press("f", "mod")
            check(f"software.command.{name}.field", wait_for(lambda: searching(app)), focused(app))
        press(key, "mod")
        try:
            app.p.wait(5)
        except subprocess.TimeoutExpired:
            pass
        check(f"software.command.{name}", app.p.poll() is not None, "the app is still running")


def menu_bar(n, chosen):
    """The View menu as the desktop's menu bar reads it (T3165), under either choice of shortcut key:
    Show Sidebar turns to Hide Sidebar and back, by its key with the menu closed (Control-Command-S, or
    Control-Option-S where the shortcut key is Control) and by the item itself."""
    # They need PyGObject, which the checks' container has.
    from exported_menus import DESKTOP, Menus, Of, Program
    extra = {"WAYLAND_DEBUG": "client"}
    with on_desktop(chosen, n, size=NARROW, extra=extra) as (app, press, portal):
        bar = Program(portal.env["DBUS_SESSION_BUS_ADDRESS"])
        bar.take(DESKTOP)
        told = wait_for(lambda: [t for w in Menus.addresses(SimpleNamespace(a=app)) for t in w["told"]], tries=100)
        name = "software.menu." + chosen
        check(name + ".address", bool(told), told or "the window told no address of its menus")
        if not told:
            return
        menus = Of(bar, told[0])

        def items():
            view = menus.titles()["View"]
            return {says["label"]: (id_, says.get("enabled", True), says.get("shortcut"))
                    for id_, says, _ in menus.layout(view, 1)[2]}

        def says(title, is_shown):
            holds = wait_for(lambda: title in items() and sidebar(app) == is_shown)
            return bool(holds), {"items": items(), "sidebar": sidebar(app)}

        first = wait_for(lambda: "Show Sidebar" in items() and items())
        check(name + ".items", first and list(first) == ["Show Sidebar"] and first["Show Sidebar"][1], first)
        sidebar_key = ("s", "mod", "ctrl" if chosen == "command" else "alt")
        press(*sidebar_key)
        check(name + ".key-shows", *says("Hide Sidebar", True))
        press(*sidebar_key)
        check(name + ".key-hides", *says("Show Sidebar", False))
        menus.event(items()["Show Sidebar"][0], "clicked")
        check(name + ".item-shows", *says("Hide Sidebar", True))
        menus.event(items()["Hide Sidebar"][0], "clicked")
        check(name + ".item-hides", *says("Show Sidebar", False))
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
    for n, (name, key_, isSearching) in enumerate([
        ("quit", "q", False), ("quit-in-field", "q", True), ("close", "w", False), ("close-in-field", "w", True),
    ], 75):
        command_ends(n, name, key_, isSearching)
    menu_bar(80, "command")
    menu_bar(81, "control")
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
