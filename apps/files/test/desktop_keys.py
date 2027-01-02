"""T3165. Each key of Files' menu bar, pressed once under our compositor, which takes the desktop's
own keys before any app: once with Command as the shortcut key and once with Control."""
from pathlib import Path
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check
from compositor import COMPOSITOR, ask, wait_for
from kitapp import App, CLI, NODE
from reading import node

# The kernel's numbers of the keys.
CTRL, ALT, SHIFT, LOGO = 29, 56, 42, 125
ESCAPE, ONE, TWO, THREE, E, O, S, H, BACKSPACE, UP = 1, 2, 3, 4, 18, 24, 31, 35, 14, 103


class Desktop:
    def __init__(self, control, held):
        self.control, self.held = control, held

    def ask(self, **request):
        reply = ask(self.control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")
        return reply

    def press(self, app, code, *modifiers):
        for modifier in modifiers:
            self.ask(cmd="test_key", code=modifier, state="press")
        self.ask(cmd="test_key", code=code)
        for modifier in reversed(modifiers):
            self.ask(cmd="test_key", code=modifier, state="release")
        app.inspect.idle(5)
        time.sleep(0.2)

    def click(self, app, target):
        found = wait_for(lambda: node(app, target).get("bounds"), 5)
        window = next(w for w in self.ask(cmd="windows")["windows"] if w["mapped"])
        x, y, wide, high = found
        self.ask(cmd="test_click", x=int(window["x"] + x + wide / 2), y=int(window["y"] + y + high / 2))
        app.inspect.idle(5)
        # Two presses close together on a row would open it.
        time.sleep(0.8)


def session(root, desktop, env, bundle, steps):
    """One start of `bundle` under a compositor of its own, on the desktop named."""
    place = tempfile.mkdtemp(prefix="fk-")
    inside = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    for name in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "XKB_DEFAULT_LAYOUT"):
        inside.pop(name, None)
    with open(os.path.join(place, "compositor.log"), "w") as log:
        compositor = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "1200x800", "--renderer", "pixman", "--socket", "files-keys", "--control",
             "--no-shell-folders", "--wallpaper", "none"], env=inside, stdout=log, stderr=subprocess.STDOUT)
        control = os.path.join(place, "files-keys.control")
        app = None
        try:
            wait_for(lambda: os.path.exists(control))
            app = App(bundle=bundle, cwd=APP, size=None, n=0, painter="cpu",
                      env={**env, "XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "files-keys", "XDG_CURRENT_DESKTOP": desktop})
            app.wait_first_frame(30)
            app.wait_sockets()
            app.inspect.idle(5)
            steps(app, Desktop(control, LOGO if desktop == "Rouge" else CTRL))
        finally:
            if app:
                app.stop()
            compositor.send_signal(signal.SIGTERM)
            compositor.wait(10)
            shutil.rmtree(place, ignore_errors=True)


def browser_keys(name, account, app, desktop):
    home, payloads = account / "files", account / "trash" / "files"
    held = desktop.held
    sidebar = (CTRL, LOGO) if held == LOGO else (CTRL, ALT)

    def has(target):
        return bool(wait_for(lambda: node(app, target), 5))

    def gone(target):
        return bool(wait_for(lambda: not node(app, target), 5))

    def trashed():
        return sorted(path.name for path in payloads.iterdir())

    def says(key, ok):
        check(f"files-keys.{name}.{key}", ok, [sorted(os.listdir(home)), trashed()])

    desktop.click(app, "files-table-Z.txt")
    for code, key, shown in ((ONE, "icons", "files-icons"), (THREE, "columns", "files-columns"), (TWO, "list", "files-table")):
        desktop.press(app, code, held)
        says(f"view-{key}", has(shown))
    desktop.press(app, S, *sidebar)
    says("hide-sidebar", gone("files-split-divider-sidebar"))
    desktop.press(app, S, *sidebar)
    says("show-sidebar", has("files-split-divider-sidebar"))

    desktop.click(app, "files-table-Documents")
    desktop.press(app, O, held)
    says("open", has("files-table-Guide.md"))
    desktop.press(app, UP, held)
    says("enclosing-folder", has("files-table-Z.txt"))
    desktop.click(app, "files-table-Documents")
    desktop.press(app, O, held)
    has("files-table-Guide.md")
    desktop.press(app, H, SHIFT, held)
    says("go-files", has("files-table-Z.txt"))

    def move():
        desktop.click(app, "files-table-Z.txt")
        desktop.press(app, BACKSPACE, held)
        return bool(wait_for(lambda: trashed() == ["Z.txt"], 5))

    def in_trash():
        desktop.click(app, "files-sidebar-/trash")
        desktop.click(app, "files-trash-Z.txt")

    says("move-to-trash", move())
    in_trash()
    desktop.press(app, BACKSPACE, held)
    says("put-back", bool(wait_for(lambda: (home / "Z.txt").is_file() and trashed() == [], 5)))
    time.sleep(0.8)
    move()
    in_trash()
    desktop.press(app, BACKSPACE, SHIFT, held)
    says("empty-trash-asks", has("files-removal") and trashed() == ["Z.txt"])
    desktop.press(app, ESCAPE)
    gone("files-removal")
    desktop.click(app, "files-trash-Z.txt")
    desktop.press(app, BACKSPACE, ALT, held)
    says("delete-immediately-asks", has("files-removal") and trashed() == ["Z.txt"])


def eject_key(name, app, desktop):
    studio = "files-sidebar-disk-v1"
    desktop.click(app, studio)
    wait_for(lambda: node(app, "files-toolbar-eject"), 5)
    desktop.press(app, E, desktop.held)
    check(f"files-keys.{name}.eject", bool(wait_for(lambda: not node(app, studio), 20)), node(app, "files-toolbar-title"))


def run(root, bundle, account_env):
    """`account_env(account)` makes a generated account folder and gives the environment in it."""
    disks = str(root / "disks-keys.mjs")
    subprocess.run([NODE, CLI, "build", "--entry", "test/disks.tsx", "--css", "src/app.css", "--out", disks],
                   cwd=APP, check=True, timeout=60)
    for name, desktop in (("command", "Rouge"), ("control", "other")):
        account = root / name
        (account / "files" / "Documents").mkdir(parents=True)
        (account / "files" / "Documents" / "Guide.md").write_bytes(b"guide")
        (account / "files" / "Z.txt").write_bytes(b"last")
        with account_env(account) as env:
            session(root, desktop, env, bundle, lambda app, keys: browser_keys(name, account, app, keys))
        with account_env(root / f"{name}-disks") as env:
            session(root, desktop, {**env, "FILES_DISK_SCENE": "browse"}, disks,
                    lambda app, keys: eject_key(name, app, keys))
