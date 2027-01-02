"""After a restart Files brings back the window it had (T426): under our compositor, on the shipped
bundle's own start. The first session opens a folder; the next starts Files with nothing to open, as the
desktop does at a sign-in, and the window shows that folder again, by the row it had. T1709 repeats
this with two windows, opened with Mod+N and then taken to different folders, and first quits Files
(T3033): by Command-Q and by the desktop's own closes for a quit, each time opened again by a second start.

UNJUDGED without our compositor's binary."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from check import APP, KIT, MANIFEST, App, rows, check, failures, launch_env
from kitapp import CLI, NODE, bar_grab, find
from reading import walk
from reopen import opened

sys.path[:0] = [str(KIT / "packages/components/test")]
from command_key import LOGO, N, Q, Person
from compositor import COMPOSITOR, wait_for
from restore import Desk

ID = MANIFEST["kit"]["id"]
UP = 103  # Linux KEY_UP


def files(root, desk, *args):
    app = App(bundle=str(APP / "dist/app.mjs"), cwd=APP, size=None, args=args,
              env={**launch_env(root), "XDG_RUNTIME_DIR": desk.rt, "WAYLAND_DISPLAY": desk.name,
                   "XDG_CURRENT_DESKTOP": "Rouge"})
    app.wait_sockets()
    return app


def shows(app, desk, title, want):
    """One window, with this title and these rows in it."""
    def now():
        return [w["title"] for w in desk.mapped()] == [title] and rows(app) == want
    try:
        return bool(wait_for(now, 10, .05))
    except Exception:  # noqa: BLE001  (no table yet)
        return False


def places(desk):
    """Front to back, including the title at each saved place."""
    return [(w["x"], w["y"], w["width"], w["height"], w["focused"], w["title"]) for w in desk.mapped()]


def settled(pred, desk, timeout=10, still=1.5):
    """`pred()` holds, and has held for `still` seconds with no window moved: what is right for a
    moment only does not count (T3057)."""
    since, was = None, None

    def now():
        nonlocal since, was
        here = places(desk) if pred() else None
        if here is None or here != was:
            since, was = time.monotonic(), here
        return here is not None and time.monotonic() - since >= still

    return bool(wait_for(now, timeout, .05))


def contents(app, window, name, selected=None):
    table = find(app.inspect.call("tree", surface=window), "files-table-list") or {}
    items = [item for item in walk(table) if item.get("role") == "row"]
    return ([item["id"] for item in items] == ["files-table-" + name]
            and (selected is None or ("selected" in items[0].get("states", [])) == selected))


def two_windows(root, desk, app):
    person = Person(app, desk.ctl)
    first = opened(root)[0][0]
    # Give the first browser a place other than the one a fresh start would give it.
    window, = desk.mapped()
    grip = bar_grab(app.tree(), "files")
    if grip:
        x, y = int(window["x"] + grip[0]), int(window["y"] + grip[1])
        desk.asked(cmd="test_drag", x=x, y=y, to_x=x, to_y=y - 30)
    moved = grip and wait_for(lambda: desk.mapped()[0]["y"] != window["y"], 5, .02)
    check("files-restore.move-first", moved, {"grip": grip, "places": places(desk)})
    person.click("files-table-first")
    person.key(N, LOGO)

    def together():
        windows = desk.mapped()
        if len(windows) != 2 or not windows[0]["focused"] or windows[1]["id"] != window["id"]:
            return False
        # Same folder, same title even though the windows have different identities.
        if [w["title"] for w in windows] != ["Work", "Work"]:
            return False
        saved = opened(root)
        if len(saved) != 2 or saved[0] != (first, "Work", '["first"]') or saved[1][1:] != ("Work", "[]"):
            return False
        second = saved[1][0]
        return (app.inspect.call("window")["windows"] == [first, second]
                and contents(app, first, "first", True) and contents(app, second, "first", False))

    created = wait_for(together, 10, .05)
    check("files-restore.new-window", created, {"rows": opened(root), "places": places(desk)})
    if not created:
        return False
    second = opened(root)[1][0]
    ids = [w["id"] for w in desk.mapped()]
    person.key(UP, LOGO)

    def apart():
        windows = desk.mapped()
        return ([w["id"] for w in windows] == ids and [w["title"] for w in windows] == ["Files", "Work"]
                and opened(root, with_proof=True) == [(first, "Work", '["first"]'), (second, "", '["Work"]')]
                and contents(app, first, "first", True) and contents(app, second, "Work", True))

    navigated = wait_for(apart, 5, .05)
    check("files-restore.navigate-second", navigated, {"rows": opened(root), "places": places(desk)})
    return navigated


def quit_and_back(root, desk, app):
    """Quit leaves no window and every row. Opening Files again brings the same windows back."""
    first, second = (row[0] for row in opened(root))

    def command_q():
        desk.asked(cmd="test_key", code=LOGO, state="press")
        desk.asked(cmd="test_key", code=Q)
        desk.asked(cmd="test_key", code=LOGO, state="release")

    def by_desktop():
        # Front first, one at a time, as the dock's Quit has them.
        for window in [w["id"] for w in desk.mapped()]:
            desk.asked(cmd="close", id=window, quit=True)
            wait_for(lambda: window not in [w["id"] for w in desk.mapped()], 5, .02)

    for way, quits in (("command-q", command_q), ("desktop", by_desktop)):
        was, before = opened(root), places(desk)
        quits()
        gone = wait_for(lambda: desk.mapped() == [], 5, .02)
        time.sleep(.5)  # Time for a wrong deletion to be written.
        kept = bool(gone) and app.p.poll() is None and opened(root) == was
        check(f"files-restore.quit-{way}.kept", kept, {"was": was, "rows": opened(root), "places": places(desk)})
        if not kept:
            return False
        subprocess.run([NODE, CLI, "start", "--bundle", str(APP / "dist/app.mjs")], cwd=APP, check=True,
                       timeout=10, env={**os.environ, **launch_env(root), "XDG_RUNTIME_DIR": desk.rt,
                                        "WAYLAND_DISPLAY": desk.name})

        def back():
            return (places(desk) == before and set(app.inspect.call("window")["windows"]) == {first, second}
                    and contents(app, first, "first", True) and contents(app, second, "Work", True))

        returned = settled(back, desk)
        check(f"files-restore.quit-{way}.back", returned and opened(root) == was,
              {"was": was, "rows": opened(root), "before": before, "now": places(desk)})
        if not returned:
            return False
    return True


def run(root, multiple):
    work = root / "files/Work"
    work.mkdir(parents=True)
    (work / "first").touch()
    (root / "entries").mkdir()
    (root / "entries" / (ID + ".desktop")).touch()
    (root / "state").mkdir(mode=0o700)
    record = root / "state/windows.json"
    tag = "files-restore.two" if multiple else "files-restore"

    desk = Desk(str(root), app=ID)
    app = None
    try:
        app = files(root, desk, "--open", str(work))
        app.wait_first_frame()
        app.inspect.idle(5)
        shown = shows(app, desk, "Work", ["first"])
        check(f"{tag}.opened", shown, places(desk))
        if not shown or (multiple and not (two_windows(root, desk, app) and quit_and_back(root, desk, app))):
            return
        was = opened(root)
        before = places(desk)
        names = ["id/" + row[0] for row in reversed(was)]
        written = lambda: record.exists() and [e["name"]["name"] for e in json.loads(record.read_text())["entries"]] == names
        check(f"{tag}.recorded", wait_for(written, 5, .02), {"rows": was, "places": before})
        # The compositor goes first: what is open then is what comes back.
        desk.end()
        desk = None
    finally:
        if app:
            app.stop()
        if desk:
            desk.end()

    desk = Desk(str(root), app=ID)
    app = None
    try:
        app = files(root, desk)
        app.wait_first_frame()
        app.inspect.idle(5)
        if multiple:
            first, second = (row[0] for row in was)

            def both():
                return (places(desk) == before and set(app.inspect.call("window")["windows"]) == {first, second}
                        and contents(app, first, "first", True) and contents(app, second, "Work", True))

            is_shown = settled(both, desk)
        else:
            is_shown = shows(app, desk, "Work", ["first"])
        check(f"{tag}.back", is_shown and opened(root) == was and wait_for(lambda: desk.coming() == [], 5, .02),
              {"was": was, "rows": opened(root), "coming": desk.coming(), "before": before, "now": places(desk)})
        if multiple and is_shown:
            desk.asked(cmd="close", id=desk.mapped()[0]["id"])

            def alone():
                return (len(desk.mapped()) == 1 and opened(root) == was[:1]
                        and app.inspect.call("window")["windows"] == [first] and contents(app, first, "first", True))

            check(f"{tag}.close-front", wait_for(alone, 5, .05), opened(root))
    finally:
        if app:
            app.stop()
        desk.end()


def main():
    os.chdir(KIT)
    if not os.access(COMPOSITOR, os.X_OK):
        if (KIT / "target/compositor/required").exists():
            check("files-restore", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED files-restore: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    # Each app is the one process of its id on the session bus, so that a second start reaches it.
    os.environ.pop("KIT_NEW_INSTANCE", None)
    (KIT / "build").mkdir(exist_ok=True)
    # Independent sessions. Stopping a desktop just after a restore leaves its crash guard armed.
    for multiple in (False, True):
        with tempfile.TemporaryDirectory(prefix="fr-", dir=KIT / "build") as root:
            run(Path(root).resolve(), multiple)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
