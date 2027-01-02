"""Where an Open or Save dialog begins (T3241), in Kit's headless Linux session with real keys and the
system's MIME database: by the kind of what is asked for, then where the app last confirmed, also after
Files was started again; one app's memory is not another's."""
import json
import os
import sys
import tempfile
from pathlib import Path

from check import APP, App, check, failures, key, launch_env, wait_for
from save_return import browse, closed, events, press
from kitapp import find

MAIL, CODE, OTHER, PHOTOS = "org.example.Mail", "org.example.Code", "org.example.Other", "org.example.Photos"


def run(root, env, requests, checks):
    (root / "events").unlink(missing_ok=True)
    env = {**env, "FILES_REQUESTS": json.dumps(requests)}
    os.environ.update(env)
    app = App(bundle=str(APP / "dist" / "dialogFolder.mjs"), cwd=APP, size=None, env=env, args=["--windowless"])
    try:
        checks(app)
    finally:
        app.stop()


def saved(app, root, turn, name, folder, into=False):
    """The Save dialog of this turn saves with Return, first going into the folder that is first listed."""
    browse(app, root, turn)
    if into:
        press(app, "Down")
        press(app, "Return")
        wait_for(lambda: not find(app.tree(), "file-dialog-table-Sub"), tries=20)
    # The confirming press closes the window: after the last dialog there is none to wait on.
    key("Return")
    closed(root, turn)
    got = [e["folder"] for e in events(root) if "folder" in e]
    check(f"files.dialog-folder.{name}", got[-1:] == [str(folder)], {"expected": str(folder), "events": events(root)})


def opened(app, root, turn, name, marker):
    """The Open dialog of this turn lists `marker`, and is cancelled."""
    wait_for(lambda: {"asked": turn} in events(root), tries=20)
    found = wait_for(lambda: find(app.tree(), "file-dialog-table-" + marker), tries=20)
    check(f"files.dialog-folder.{name}", bool(found), events(root))
    app.inspect.idle(5)
    key("Escape")


def main():
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder).resolve()
        files = root / "files"
        documents, sub = files / "Documents", files / "Documents" / "Sub"
        sub.mkdir(parents=True)
        (sub / "inside.txt").write_text("inside")
        (files / "Projects").mkdir()
        (files / "Pictures").mkdir()
        (files / "Pictures" / "marker.png").write_bytes(b"png")
        config = root / "config"
        config.mkdir()
        (config / "user-dirs.dirs").write_text("".join(
            f'XDG_{kind}_DIR="$HOME/files/{name}"\n'
            for kind, name in (("DOCUMENTS", "Documents"), ("PROJECTS", "Projects"), ("PICTURES", "Pictures"))))
        env = {**launch_env(root), "XDG_CONFIG_HOME": str(config), "KIT_LANG": "en", "FILES_TRIAL": str(root)}

        def first(app):
            saved(app, root, 0, "a-text-name-begins-in-documents", sub, into=True)
            saved(app, root, 1, "the-app-gets-its-folder-again", sub)
            opened(app, root, 2, "open-shares-the-save-memory", "inside.txt")
            saved(app, root, 3, "another-app-does-not-get-it", documents)
            saved(app, root, 4, "code-begins-in-projects", files / "Projects")
            opened(app, root, 5, "a-picture-filter-begins-in-pictures", "marker.png")

        run(root, env, [{"app": MAIL, "name": "note.txt"}, {"app": MAIL, "name": "other.txt"}, {"app": MAIL},
                        {"app": OTHER, "name": "note.txt"}, {"app": CODE, "name": "main.py"},
                        {"app": PHOTOS, "kind": "image/png"}], first)
        run(root, env, [{"app": MAIL, "name": "third.txt"}],
            lambda app: saved(app, root, 0, "kept-over-a-restart", sub))
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
