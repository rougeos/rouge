"""The key into the menu bar (T2200, T1790), with the desktop's program as it ships under our
compositor, started from a piece file that names its bar (`menu = …`; desktop/compositor/src/
menu_key.rs), and an ordinary window with a field in front (the shell part's test window):

- Control-Escape in the window opens the system menu, with Sleep in it, and the window no longer has
  the keyboard;
- Escape closes it, the window has the keyboard again and what is typed goes to its field;
- the same key closes it too.

KIT_COMPOSITOR, or target/compositor/rouge-compositor; without one the part prints UNJUDGED.

    python3 apps/shell-menubar/test/menu_key.py   # after building the bar and test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
COMPONENTS_TEST = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, COMPONENTS_TEST)
from kitapp import CLI, NODE, RUN, App, Inspect, InspectError, find, inspect_path  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

PROGRAM = os.path.join(KIT, "apps", "shell")
WINDOW = os.path.join(COMPONENTS_TEST, "app", "dist", "shell.mjs")
SCREEN = (1200, 800)
ESC, CTRL, KEY_A, KEY_B = 1, 29, 30, 48
MENU = "menu-bar-system-menu"


def labels(node, out=None):
    """The labels of the menu's rows."""
    out = [] if out is None else out
    if node.get("role") == "menuitem":
        out.append(node.get("label"))
    for child in node.get("children", []):
        labels(child, out)
    return out


def run(work):
    rt, home, folder = (os.path.join(work, d) for d in ("run", "home", "shell.d"))
    for d in (rt, home, folder):
        os.mkdir(d, 0o700)
    inspect = inspect_path(os.path.join(RUN, "inspect-menu-key-bar.sock"))
    addon = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
    with open(os.path.join(folder, "shell.shell"), "w") as f:
        # A piece's program gets few variables of the compositor's (src/shell.rs, PASSED), so the two
        # this check needs are given in its command.
        f.write(f"command = /usr/bin/env KIT_INSPECT={inspect} KIT_ADDON={addon} {NODE} {CLI} start --app {PROGRAM} --bundle {PROGRAM}/dist/app.mjs\n"
                "order = 20\nreserves = yes\nfeed = yes\nmay_lock = yes\nmenu = com.rougeos.Shell.menu-bar\n")
    name = "menu-key"
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, HOME=home, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SCREEN[0]}x{SCREEN[1]}", "--scale", "1", "--renderer", "pixman",
                             "--socket", name, "--control", "--shell-folders", folder, "--wallpaper", "none"],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    window = None
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            raise RuntimeError("compositor did not start")
        bar = Inspect(inspect)

        def tree():
            try:
                return bar.tree()
            except (InspectError, OSError):
                return {}

        if not wait_for(lambda: find(tree(), "menu-bar-system"), 40):
            raise RuntimeError("the menu bar did not come")

        def key(code, state=None):
            ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

        def chord():
            key(CTRL, "press")
            key(ESC)
            key(CTRL, "release")

        token = ask(ctl, {"cmd": "test_token"})["token"]
        window = App(bundle=WINDOW, size="400x300", painter="cpu", cwd=KIT,
                     env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token})
        window.wait_first_frame(30)
        window.wait_sockets()

        def focused():
            return any(w.get("focused") for w in ask(ctl, {"cmd": "windows"}).get("windows", []))

        def typed():
            return find(window.tree(), "sh-field").get("value") or ""

        if not wait_for(focused, 10):
            raise RuntimeError("the window did not come to the front")
        window.action("sh-field", "focus")
        time.sleep(0.3)

        def rows():
            menu = find(tree(), MENU)
            return labels(menu) if menu else None

        def opens():
            chord()
            return wait_for(rows, 5) or []

        shown = opens()
        check("menu-key.opens", "Sleep" in shown and not focused(), {"rows": shown, "window has the keyboard": focused(), "log": open(log_path, errors="replace").read()[-600:] if not shown else ""})
        key(ESC)
        gone = wait_for(lambda: rows() is None and focused(), 5)
        key(KEY_A)
        time.sleep(0.5)
        check("menu-key.escape-gives-back", bool(gone) and typed().endswith("a"), {"menu": rows(), "focused": focused(), "field": typed()})
        opens()
        chord()
        gone = wait_for(lambda: rows() is None and focused(), 5)
        key(KEY_B)
        time.sleep(0.5)
        check("menu-key.same-key-closes", bool(gone) and typed().endswith("b"), {"menu": rows(), "focused": focused(), "field": typed()})
    except Exception as e:
        check("menu-key.run", False, {"error": str(e)[:600], "log": open(log_path, errors="replace").read()[-1500:]})
    finally:
        if window:
            window.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "system-menu-key")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED menu-key: no compositor at {COMPOSITOR}")
        sys.exit(0)
    work = tempfile.mkdtemp(prefix="menu-key-")
    try:
        run(work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
