"""The header of a Settings page lies over the window's empty bar, which moves the window (T3013).
On our compositor, which takes a press in the declared drag region for itself: Back goes back, a
drag that starts on it does not move the window, and a drag on the title beside it does. At the
usual size and the smallest. Only our compositor is told the region, so the checks in the session's
compositor (check.py) cannot see any of this.

UNJUDGED without the compositor's binary (KIT_COMPOSITOR), as shape.py."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import time

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
BUNDLE = BUILD / "settings-header/app.mjs"
RESULTS = KIT / "tests/results/settings-header"
sys.path.insert(0, str(KIT / "packages/components/test"))
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402
from shape import cells, start, stop, the_window  # noqa: E402

DRAG = (40, 30)


def bounds(app, id):
    app.inspect.idle(3)
    return (find(app.tree(), id) or {}).get("bounds")


def label(app, id):
    app.inspect.idle(3)
    return (find(app.tree(), id) or {}).get("label")


def centre(box):
    return box[0] + box[2] / 2, box[1] + box[3] / 2


def click(ctl, app, id):
    box = wait_for(lambda: bounds(app, id), 10)
    if not box:
        raise RuntimeError("not in the window: " + id)
    window, (x, y) = the_window(ctl), centre(box)
    # Two presses close together in the bar would be a double press.
    time.sleep(0.8)
    ask(ctl, {"cmd": "test_click", "x": window["x"] + x, "y": window["y"] + y})


def drag(ctl, at):
    """A drag from a point of the window: how far the window went."""
    time.sleep(0.8)
    before = the_window(ctl)
    # Back and forth, so that the window stays on the screen.
    dx, dy = DRAG if before["x"] < 60 else (-DRAG[0], -DRAG[1])
    x, y = before["x"] + at[0], before["y"] + at[1]
    ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
    time.sleep(0.6)
    after = the_window(ctl)
    return (after["x"] - before["x"], after["y"] - before["y"]), (dx, dy)


def region(ctl):
    return ((the_window(ctl) or {}).get("shape") or {}).get("drag") or []


def moves(ctl, name, at):
    went, want = drag(ctl, at)
    check(name, went == want, {"at": at, "window moved": went, "want": want})


def stays(ctl, name, at):
    went, _ = drag(ctl, at)
    check(name, went == (0, 0), {"at": at, "window moved": went})


def run(work, tag, size, n):
    name = "settings-header-" + tag
    comp, log, log_path, rt, ctl = start(1, work, name)
    home = Path(work) / (tag + "-home")
    data = home / "apps/com.rougeos.Settings/data"
    for folder in (data, data.parent / "reserved"):
        folder.mkdir(mode=0o700, parents=True)
    (home / "readings.json").write_text("{}")
    tag = "settings.header." + tag
    RESULTS.mkdir(parents=True, exist_ok=True)
    app = None
    try:
        token = ask(ctl, {"cmd": "test_token"})["token"]
        app = App(bundle=str(BUNDLE), cwd=APP, size=size, n=n, args=("--title-bar", "hidden"), env={
            "XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token,
            "HOME": str(home), "XDG_DATA_HOME": str(data), "KIT_LANG": "en", "KIT_APP_ID": data.parent.name,
            "ROUGE_RESERVED_DIR": str(data.parent / "reserved"), "XDG_CURRENT_DESKTOP": None,
            "KIT_SYSTEM_HELPER": str(KIT / "packages/system/test/fakeHelper.mjs"),
            "FAKE_HELPER_PLAN": str(home / "readings.json"), "FAKE_HELPER_LOG": str(home / "readings.log"),
        })
        app.wait_first_frame(30)
        app.wait_sockets()
        shaped = wait_for(lambda: region(ctl), 10)
        window = the_window(ctl)
        check(tag + ".shaped", bool(shaped) and not window.get("decorated"),
              {"size": [window.get("width"), window.get("height")], "drag": shaped})

        # A page with nothing under the bar but its title, and the sidebar under it.
        click(ctl, app, "settings-area-apps")
        moves(ctl, tag + ".apps.title-moves", centre(bounds(app, "settings-header-title")))
        search = bounds(app, "settings-search")
        covered = cells([tuple(r) for r in region(ctl)])
        inside = cells([("add", *search)]) & covered
        check(tag + ".search-outside-region", not inside, {"search": search, "cells in the region": len(inside)})
        stays(ctl, tag + ".search-does-not-move", centre(search))

        click(ctl, app, "settings-area-account")
        click(ctl, app, "settings-tabs-environments")
        click(ctl, app, "settings-environments-tools")
        back = wait_for(lambda: bounds(app, "settings-nav-back"), 10)
        title = bounds(app, "settings-header-title")
        check(tag + ".environment-opened", bool(back) and label(app, "settings-header-title") is not None,
              {"back": back, "title": title, "name": label(app, "settings-header-title"), "drag": region(ctl)})
        if not back or not title:
            return
        app.inspect.idle(5)
        app.inspect.snapshot(str(RESULTS / (tag + ".environment.png")))
        (RESULTS / (tag + ".tree.json")).write_text(json.dumps(app.tree(), indent=2))

        moves(ctl, tag + ".title-moves", centre(title))
        # The room after the title, to the page's right edge.
        moves(ctl, tag + ".beside-title-moves", (title[0] + title[2] + 60, title[1] + title[3] / 2))
        stays(ctl, tag + ".drag-on-back-stays", centre(back))
        check(tag + ".drag-on-back-keeps-page", bool(bounds(app, "settings-environments-rename")), "released outside it")

        # A dialog lies over the bar too: its own button takes its press.
        click(ctl, app, "settings-environments-rename")
        cancel = wait_for(lambda: bounds(app, "settings-environments-edit-cancel"), 10)
        print(f"NOTE {tag}.dialog: cancel {cancel}, drag {region(ctl)}", flush=True)
        click(ctl, app, "settings-environments-edit-cancel")
        check(tag + ".dialog-cancel", bool(wait_for(lambda: not bounds(app, "settings-environments-edit-cancel"), 10)), cancel)

        click(ctl, app, "settings-nav-back")
        went = wait_for(lambda: bounds(app, "settings-environments-tools"), 10)
        check(tag + ".back-click-goes-back", bool(went), {"title": label(app, "settings-header-title")})
        if went:
            moves(ctl, tag + ".list.title-moves", centre(bounds(app, "settings-header-title")))
    except Exception as e:  # noqa: BLE001
        check(tag + ".ran", False, repr(e))
    finally:
        if app:
            app.stop()
            shutil.copy(app.err_path, RESULTS / (tag + ".app.log"))
        stop(comp, log, log_path, name + "-compositor.log")


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED settings.header: no compositor at {COMPOSITOR}", flush=True)
        return 1 if os.environ.get("CI") and os.uname().machine == "aarch64" else 0
    with tempfile.TemporaryDirectory(prefix="sh-") as work:
        run(work, "usual", "900x600", 60)
        run(work, "smallest", "720x480", 61)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
