"""A reading of T2885 in the running window: what a held or a quick Return does to the question, a very
long name in it, and its German and Korean. Everything is generated here. Lines start with PROBE."""
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from check import APP, KIT, App, capture, centre, click, focused, key, node, pointer, trash_account, wait_for, walk

OUT = Path(os.environ.get("FILES_TEST_ROOT", KIT.parent / "build"))
QUESTION = "files-removal"


def say(name, *words):
    print("PROBE window " + name + " | " + " | ".join(json.dumps(w, ensure_ascii=False) for w in words), flush=True)


def words(app):
    found = node(app, QUESTION)
    return [n.get("label") for n in walk(found) if n.get("label")] if found else None


def started(bundle, env, language="en"):
    app = App(bundle=bundle, cwd=APP, size=None, args=[], env={**env, "KIT_LANG": language})
    app.wait_first_frame()
    app.wait_sockets()
    app.inspect.idle(5)
    wait_for(lambda: node(app, "files-sidebar-/trash"))
    click(app, "files-sidebar-/trash")
    return app


def fill(files):
    for name in ("A.txt", "B.txt", "C.txt"):
        (files / name).write_bytes(name.encode())
    (files / "Photos").mkdir(exist_ok=True)
    (files / "Photos" / "in").write_bytes(b"in")


def menu(app, name):
    x, y = centre(app, "files-trash-" + name)
    pointer("move", int(x), int(y))
    pointer("rclick")
    return wait_for(lambda: node(app, "files-trash-context-menu-delete"))


def keys(app, files):
    held = lambda: sorted(p.name[:12] for p in files.iterdir())
    wait_for(lambda: node(app, "files-trash-A.txt"))
    click(app, "files-trash-A.txt")
    say("row pressed", {"focus": focused(app), "states": node(app, "files-trash-A.txt").get("states", [])})
    for stroke in ("ctrl+alt+BackSpace", "alt+ctrl+BackSpace"):
        key(stroke)
        time.sleep(0.6)
        say("the shortcut " + stroke, {"asking": bool(node(app, QUESTION)), "focus": focused(app)})
        key("Escape")
        time.sleep(0.3)

    # Return is down from before the question, and repeats.
    menu(app, "A.txt")
    x, y = centre(app, "files-trash-context-menu-delete")
    pointer("move", int(x), int(y))
    down = subprocess.Popen(["wtype", "-P", "Shift_L", "-P", "Return", "-s", "2500", "-p", "Return", "-p", "Shift_L"])
    down.wait(timeout=10)
    key("Escape")
    time.sleep(0.5)
    say("nothing lost by the set-up", held())

    # The question and a new Return at once, before anybody can have read it.
    if "A.txt" in held() and not node(app, QUESTION):
        menu(app, "A.txt")
        click_then_return(app)
        time.sleep(1.5)
        say("a new Return right after the press", {"stillAsking": bool(node(app, QUESTION)), "held": held()})
        key("Escape")
        time.sleep(0.5)

    # Space as the question comes up: the focus is on Cancel.
    wait_for(lambda: node(app, "files-trash-B.txt"))
    menu(app, "B.txt")
    click(app, "files-trash-context-menu-delete")
    on = wait_for(lambda: words(app)) and focused(app)
    key("space")
    time.sleep(0.8)
    say("Space on the question", {"focus": on, "stillAsking": bool(node(app, QUESTION)), "held": held()})

    # Return in the search field, with the question up.
    key("ctrl+f")
    time.sleep(0.4)
    on = focused(app)
    key("ctrl+alt+BackSpace")
    time.sleep(0.6)
    say("with the search field focused", {"focus": on, "asking": bool(node(app, QUESTION))})
    key("Escape")
    time.sleep(0.4)


def click_then_return(app):
    x, y = centre(app, "files-trash-context-menu-delete")
    pointer("move", int(x), int(y))
    pointer("click")
    subprocess.run(["wtype", "-k", "Return"], check=True, timeout=10)


def main(bundle):
    for language in ("en", "de", "ko"):
        with tempfile.TemporaryDirectory(dir=OUT, prefix="files-review-") as root:
            account = Path(root).resolve()
            with trash_account(account) as env:
                files = account / "trash" / "files"
                fill(files)
                if language == "en":
                    long = "A very long name that goes on " * 8 + ".txt"
                    (files / long[:250]).write_bytes(b"long")
                app = started(bundle, env, language)
                try:
                    if language == "en":
                        keys(app, files)
                        menu(app, long[:250])
                        click(app, "files-trash-context-menu-delete")
                        say("long name", wait_for(lambda: words(app)))
                        capture(app, "trash-review-long")
                        key("Escape")
                        continue
                    wait_for(lambda: node(app, "files-trash-Photos"))
                    menu(app, "B.txt")
                    click(app, "files-trash-context-menu-delete")
                    say(f"{language} one", wait_for(lambda: words(app)))
                    (files / "other").write_bytes(b"another")
                    (files / "other").rename(files / "B.txt")
                    key("Return")
                    time.sleep(1)
                    say(f"{language} replaced, no record", words(app), sorted(p.name for p in files.iterdir()))
                    capture(app, f"trash-review-{language}-problem")
                    key("Return")
                    time.sleep(0.5)
                    click(app, "files-toolbar-empty-trash")
                    say(f"{language} empty", wait_for(lambda: words(app)))
                    capture(app, f"trash-review-{language}-empty")
                    key("Escape")
                finally:
                    app.stop()


main(str(APP / "dist" / "app.mjs"))
