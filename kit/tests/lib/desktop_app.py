"""An app on our desktop, for a check that presses its keys (T3165): started under our compositor,
headless with its test input, and a settings portal of the check's own that says which key is the
shortcut key. The keys then go the way a person's do: what the compositor takes never reaches the app.
Needs the compositor's binary (compositor.py)."""
from contextlib import contextmanager
import json, os, subprocess, sys, tempfile
from pathlib import Path

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))

from command_key import Portal  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App  # noqa: E402

# The kernel's numbers of the keys.
LOGO, CTRL, SHIFT, ALT = 125, 29, 42, 56
KEY = {"esc": 1, "backspace": 14, "up": 103, "[": 26, "]": 27, "-": 12, "=": 13, ".": 52, "/": 53, ",": 51, ";": 39, "enter": 28,
       **{c: 2 + i for i, c in enumerate("1234567890")},
       **{c: base + i for base, row in ((16, "qwertyuiop"), (30, "asdfghjkl"), (44, "zxcvbnm")) for i, c in enumerate(row)}}


@contextmanager
def app_on_desktop(chosen, bundle, cwd, size, n, env=None, args=(), painter="cpu", screen="1280x800"):
    """Yields the app, a `press` and the portal, whose bus is the app's. `chosen`: "command" or
    "control". `press(key, *held)`: held of "mod" (the chosen key), "ctrl", "shift", "alt"; `key` is a name of
    KEY, or a character of an address. `press.click(x, y)` clicks in the window. `args`: after the app's own, `--files PATH` last."""
    with tempfile.TemporaryDirectory(prefix="dk-") as rt:
        os.chmod(rt, 0o700)
        name = f"desk-{n}"
        environment = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        environment.pop("WAYLAND_DISPLAY", None)
        environment.pop("NOTIFY_SOCKET", None)
        control = os.path.join(rt, name + ".control")
        with open(os.path.join(rt, "compositor.log"), "w") as log:
            compositor = subprocess.Popen(
                [COMPOSITOR, "--headless", "--size", screen, "--renderer", "pixman", "--socket", name, "--control",
                 "--no-shell-folders", "--wallpaper", "none"], env=environment, stdout=log, stderr=subprocess.STDOUT)
        app = portal = None
        mod = LOGO if chosen == "command" else CTRL

        def press(key, *held):
            codes = [{"mod": mod, "ctrl": CTRL, "shift": SHIFT, "alt": ALT}[h] for h in held]
            for code in codes:
                ask(control, {"cmd": "test_key", "code": code, "state": "press"})
            ask(control, {"cmd": "test_key", "code": KEY[key]})
            for code in reversed(codes):
                ask(control, {"cmd": "test_key", "code": code, "state": "release"})

        def write(text):
            """An address, typed a key at a time (US layout)."""
            for char in text:
                press(";", "shift") if char == ":" else press(char)

        def click(x, y):
            """A click at a point of the app's window, as its inspect tree measures it."""
            window = next(w for w in ask(control, {"cmd": "windows"})["windows"] if w["mapped"])
            ask(control, {"cmd": "test_click", "x": int(window["x"] + x), "y": int(window["y"] + y)})

        press.write = write
        press.click = click
        try:
            if not wait_for(lambda: os.path.exists(control)):
                said = Path(rt, "compositor.log").read_text(errors="replace")[-1500:]
                raise RuntimeError(f"the compositor did not start (exit {compositor.poll()}): {said}")
            portal = Portal(rt, chosen)
            token = ask(control, {"cmd": "test_token"})["token"]
            app = App(bundle=bundle, cwd=cwd, size=size, n=n, painter=painter, args=("--title-bar", "hidden", *args), env={
                "KIT_LANG": "en", "XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token,
                "XDG_CURRENT_DESKTOP": "Rouge", **portal.env, **(env or {})})
            try:
                app.wait_first_frame(30)
                app.wait_sockets()
                app.inspect.idle(5)
            except Exception:
                print(f"the app did not come up (exit {app.p.poll()}):\n" + Path(app.err_path).read_text(errors="replace")[-3000:], flush=True)
                raise
            yield app, press, portal
        finally:
            if app:
                app.stop()
            if portal:
                portal.stop()
            compositor.terminate()
            compositor.wait(10)
