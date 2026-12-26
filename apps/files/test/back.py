"""After a restart Files brings back the window it had (T426): under our compositor, on the shipped
bundle's own start. The first session opens a folder; the next starts Files with nothing to open, as the
desktop does at a sign-in, and the window shows that folder again, by the row it had.

UNJUDGED without our compositor's binary."""
import json
import os
from pathlib import Path
import sys
import tempfile

from check import APP, KIT, MANIFEST, App, rows, check, failures, launch_env
from reopen import opened

sys.path[:0] = [str(KIT / "packages/components/test")]
from painter import COMPOSITOR, wait_for
from restore import Desk

ID = MANIFEST["kit"]["id"]


def files(root, desk, *args):
    app = App(bundle=str(APP / "dist/app.mjs"), cwd=APP, size=None, args=args,
              env={**launch_env(root), "XDG_RUNTIME_DIR": desk.rt, "WAYLAND_DISPLAY": desk.name})
    app.wait_sockets()
    return app


def shows(app, desk, want):
    """One window, with these rows in it."""
    def now():
        return len(desk.mapped()) == 1 and rows(app) == want
    try:
        return bool(wait_for(now, 10, .05))
    except Exception:  # noqa: BLE001  (no table yet)
        return False


def run(root):
    work = root / "user/Work"
    work.mkdir(parents=True)
    (work / "first").touch()
    (root / "entries").mkdir()
    (root / "entries" / (ID + ".desktop")).touch()
    (root / "state").mkdir(mode=0o700)
    record = root / "state/windows.json"

    desk = Desk(str(root), app=ID)
    app = None
    try:
        app = files(root, desk, "--open", str(work))
        app.wait_first_frame()
        app.inspect.idle(5)
        check("files-restore.opened", shows(app, desk, ["first"]), desk.mapped())
        was = opened(root)
        name = "id/" + was[0][0]
        written = lambda: record.exists() and [e["name"]["name"] for e in json.loads(record.read_text())["entries"]] == [name]
        check("files-restore.recorded", wait_for(written, 5, .02), was)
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
        is_shown = shows(app, desk, ["first"])
        check("files-restore.back", is_shown and opened(root) == was and wait_for(lambda: desk.coming() == [], 5, .02),
              {"was": was, "rows": opened(root), "coming": desk.coming()})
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
    (KIT / "build").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="fr-", dir=KIT / "build") as root:
        run(Path(root).resolve())
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
