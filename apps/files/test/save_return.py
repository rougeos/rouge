"""Return in the Save dialog after Browse (T3071), with real keys in Kit's headless Linux session:
with nothing picked it saves under the name shown; on a picked folder it goes into it; on a picked file
it takes that name and saves nothing yet; a name that is refused, or none, saves nothing."""
import json
import os
import sys
import tempfile
import time
from pathlib import Path

from check import APP, App, check, click, failures, key, launch_env, typed, wait_for
from kitapp import find
from reading import focused


def events(root):
    path = Path(root) / "events"
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


def chosen(root):
    return [(e["folder"], e["names"]) for e in events(root) if "folder" in e]


def browse(app, root, turn):
    """The dialog of this turn, compact, opened out with Browse: the keyboard is on the list."""
    wait_for(lambda: {"asked": turn} in events(root), tries=20)
    wait_for(lambda: find(app.tree(), "file-dialog-browse"), tries=20)
    app.inspect.idle(5)
    click(app, "file-dialog-browse")
    wait_for(lambda: focused(app) == ["file-dialog-table"], tries=20)
    app.inspect.idle(5)
    # A press that confirms is refused in a window's first half second on the screen.
    time.sleep(0.8)


def press(app, name):
    key(name)
    app.inspect.idle(5)


def closed(root, turn):
    wait_for(lambda: len([e for e in events(root) if "result" in e]) > turn, tries=20)
    return len([e for e in events(root) if "result" in e]) > turn


def main():
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder).resolve()
        files = root / "files"
        (files / "Documents").mkdir(parents=True)
        (files / "other.txt").write_text("other")
        env = {**launch_env(root), "KIT_LANG": "en", "FILES_TRIAL": str(root)}
        os.environ.update(env)
        app = App(bundle=str(APP / "dist" / "saveReturn.mjs"), cwd=APP, size=None, env=env, args=["--windowless"])
        try:
            browse(app, root, 0)
            before = (focused(app), find(app.tree(), "file-dialog-save"))
            press(app, "Return")
            check("files.save-return.nothing-picked-saves", closed(root, 0) and chosen(root) == [(str(files), ["note.txt"])],
                  {"events": events(root), "before": before, "after": (focused(app), find(app.tree(), "file-dialog-table")),
                   "said": [l for l in open(app.err_path, errors="replace").read().split("\n") if "react" in l][-8:]})

            browse(app, root, 1)
            press(app, "Down")
            press(app, "Return")
            wait_for(lambda: not find(app.tree(), "file-dialog-table-Documents"), tries=20)
            check("files.save-return.folder-goes-into-it", not find(app.tree(), "file-dialog-table-Documents") and len(chosen(root)) == 1, chosen(root))
            press(app, "Return")
            check("files.save-return.then-saves-there", closed(root, 1) and chosen(root)[1:] == [(str(files / "Documents"), ["note.txt"])], chosen(root))

            for turn, (case, name) in enumerate((("refused-name", "Documents"), ("empty-name", "")), 2):
                browse(app, root, turn)
                click(app, "file-dialog-name")
                press(app, "ctrl+a")
                if name:
                    typed(name)
                else:
                    press(app, "BackSpace")
                click(app, "file-dialog-table")
                wait_for(lambda: focused(app) == ["file-dialog-table"])
                press(app, "Return")
                count = len(chosen(root))
                check(f"files.save-return.{case}-saves-nothing", count == 2 and len([e for e in events(root) if "result" in e]) == turn, events(root))
                press(app, "Escape")
                closed(root, turn)

            browse(app, root, 4)
            press(app, "Down")
            press(app, "Down")
            before = (focused(app), (find(app.tree(), "file-dialog-name") or {}).get("value"))
            key("Return")
            for n in range(6):
                time.sleep(2)
                try:
                    app.inspect.idle(2)
                    print("probe idle", n, "at rest", flush=True)
                    break
                except Exception as e:
                    print("probe idle", n, e, before, focused(app), (find(app.tree(), "file-dialog-name") or {}).get("value"),
                          events(root)[-2:], open(app.err_path, errors="replace").read()[-900:].replace("\n", " / "), flush=True)
            field = find(app.tree(), "file-dialog-name") or {}
            check("files.save-return.picked-file-gives-its-name",
                  field.get("value") == "other.txt" and len(chosen(root)) == 2 and len([e for e in events(root) if "result" in e]) == 4,
                  {"field": field.get("value"), "events": events(root)[-3:]})
        finally:
            app.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
