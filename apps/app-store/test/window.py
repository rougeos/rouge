"""Software's keys in a window, pressed for real (T3035): Find puts the keyboard in the search field,
Back goes back with the field in use and without, and Close Window and Quit end the app from both."""
import os
from pathlib import Path
import subprocess
import sys

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
sys.path.insert(0, str(KIT / "packages/components/test"))
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, find, pointer, window_rect  # noqa: E402

SEARCH = "software-search"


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


def focused(app):
    app.inspect.idle(3)
    return [(n.get("id"), n.get("role"), n.get("label")) for n in nodes(app.tree()) if "focused" in (n.get("states") or [])]


def click_page(app):
    """A press in an empty corner of the page: it takes the keyboard out of the sidebar."""
    box = next(n["bounds"] for n in nodes(app.tree()) if n.get("role") == "main" and n.get("bounds"))
    window = window_rect(app.p.pid)
    pointer("move", int(window["x"] + box[0] + box[2] - 8), int(window["y"] + box[1] + box[3] - 8))
    pointer("click")
    app.inspect.idle(3)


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
    # Out of the sidebar, which takes an arrow whatever Alt says (the kit's claims_key).
    click_page(app)
    print("NOTE software.keys.back-alternate: the keyboard is on", focused(app), flush=True)
    key("alt+Left")
    check("software.keys.back-alternate", wait_for(lambda: page(app) == first), (page(app), focused(app)))

    before = page(app)
    key("ctrl+f")
    check("software.keys.find", wait_for(lambda: searching(app)), "the search field has no keyboard")
    typed("a")
    results = wait_for(lambda: page(app) != before and page(app))
    check("software.keys.field-takes-text", bool(results), page(app))
    key("ctrl+f")
    check("software.keys.find-in-field", searching(app), "the keyboard left the field")
    key("ctrl+bracketleft")
    check("software.keys.back-in-field", wait_for(lambda: page(app) == before), page(app))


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


def main():
    app = start(70)
    try:
        keys(app)
    finally:
        app.stop()
    for n, (name, stroke, isSearching) in enumerate([
        ("close", "ctrl+w", False), ("close-in-field", "ctrl+w", True),
        ("quit", "ctrl+q", False), ("quit-in-field", "ctrl+q", True),
    ], 71):
        ends(n, name, stroke, isSearching)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
