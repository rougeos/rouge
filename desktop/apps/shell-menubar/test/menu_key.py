"""The key into the menu bar (T2200, T1790), with the desktop's program as it ships under our
compositor, started from a piece file that names its bar (`menu = …`; desktop/compositor/src/
menu_key.rs), and an ordinary window with a field in front (the shell part's test window):

- Control-Escape in the window opens the system menu, with Sleep in it, and the window no longer has
  the keyboard;
- Escape closes it, the window has the keyboard again and what is typed goes to its field;
- the same key closes it too;
- the list of work under way is read at the start, before any key (T3192);
- the first opening shows what that reading said, "Restart…" for work under way, without waiting for
  the login service, which says nothing meanwhile; a later reading takes its place;
- the same key opens it while the login service is slow to say what work is under way (T3191);
- the helper that reads that list runs while the menu is closed, so that no opening waits for a
  program to start (T3191);
- over an app in full screen (the compositor's probe client) the key opens the menu under the app's name
  and not the system menu, and before that name stands the button that leaves full screen: a press on it
  leaves, and it is gone too once the app leaves by itself (T1639).

And the menu's Settings row, with an app installed as the image has one (launchers.py) and a stand-in
for the user manager that runs its unit:

- it is there once the system has the app, first in the menu, and not for an app that the person
  installed under its id, which is never the one that is run;
- it opens the app, and brings its window in front of another, with the keyboard, chosen with the
  pointer and with the keys: one process and one window throughout. The keyboard stays there: the
  menu's key gives it back to who had it, and must not here;
- where it cannot be started, the dock says that it could not open, until it is chosen again and opens;
- the menu's key opens the menu as the app has just opened its first window, and a second later.

KIT_COMPOSITOR, or target/compositor/rouge-compositor; without one the part prints UNJUDGED.

    python3 ../desktop/apps/shell-menubar/test/menu_key.py   # after building the bar, test/app/shell.tsx and launches.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, signal, struct, subprocess, sys, tempfile, time
from unittest.mock import patch

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
COMPONENTS_TEST = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, COMPONENTS_TEST)
from kitapp import CLI, NODE, RUN, App, Inspect, InspectError, find, inspect_path  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from launchers import Installed  # noqa: E402
from launches import Manager, owner_pid  # noqa: E402
from login_stand_in import CALL, DESTINATION, ERROR, ERROR_NAME, MEMBER, REPLY_SERIAL, RETURN, SENDER, SIGNATURE, Login, padded, text  # noqa: E402

PROGRAM = os.path.join(KIT, "..", "desktop", "apps", "shell")
WINDOW = os.path.join(COMPONENTS_TEST, "app", "dist", "shell.mjs")
SCREEN = (1200, 800)
ESC, ENTER, CTRL, KEY_A, KEY_B, HOME = 1, 28, 29, 30, 48, 102
MENU = "menu-bar-system-menu"
SETTINGS = {"id": "com.rougeos.Settings", "name": "Settings"}
SETTINGS_ROW = "Settings…"
# How long nothing must have moved: past the time the key waits for a menu (menu_key.rs).
STILL_S = 0.6


class NoWork(Login):
    """The login service, on a system bus of its own: nobody has work under way, or, while `is_busy`,
    a program that is no app has. While `answers` is clear it says nothing."""

    is_busy = False

    def serve(self):
        while (m := self.read()) is not None:
            kind, fields, serial, _ = m
            if kind != CALL:
                continue
            to = [(REPLY_SERIAL, "u", serial), (DESTINATION, "s", fields[SENDER])]
            if fields.get(MEMBER) != "ListInhibitors":
                self.send(ERROR, to + [(ERROR_NAME, "s", "org.freedesktop.DBus.Error.UnknownMethod"), (SIGNATURE, "g", "s")], text("no"))
                continue
            self.came += 1
            self.answers.wait()
            line = b""
            if self.is_busy:
                for word in (b"shutdown", b"Copier", b"Copying", b"block"):
                    line = padded(line, 4) + struct.pack("<I", len(word)) + word + b"\0"
                line = padded(line, 4) + struct.pack("<II", os.getuid(), os.getpid())
            # The list: its length, and the padding before where its first line would be.
            self.send(RETURN, to + [(SIGNATURE, "g", "a(ssssuu)")], padded(struct.pack("<I", len(line)), 8) + line)


def items(node, out=None):
    """The menu's rows, by their labels, in their order."""
    out = {} if out is None else out
    if node.get("role") == "menuitem":
        out[node.get("label")] = node
    for child in node.get("children", []):
        items(child, out)
    return out


def run(work):
    rt, home, folder = (os.path.join(work, d) for d in ("run", "home", "shell.d"))
    for d in (rt, home, folder):
        os.mkdir(d, 0o700)
    share, units, persons = (os.path.join(work, *d) for d in (("image", "share"), ("units",), ("home", ".local", "share", "applications")))
    for d in (os.path.join(share, "applications"), units, persons):
        os.makedirs(d)
    inspect = inspect_path(os.path.join(RUN, "inspect-menu-key-bar.sock"))
    addon = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
    helper = os.environ.get("KIT_SYSTEM_HELPER") or os.path.join(KIT, "target", "addon", "kit-system")
    given = {"KIT_INSPECT": inspect, "KIT_ADDON": addon, "KIT_SYSTEM_HELPER": helper, "KIT_SYSTEM_IMAGE": os.path.dirname(share),
             "KIT_TEST_IMAGE_SHARE": share, "KIT_TEST_IMAGE_UNITS": units, "KIT_TEST_OWNER_UNCHECKED": "1"}
    login = NoWork(work, "system")
    login.is_busy = True
    given["DBUS_SYSTEM_BUS_ADDRESS"] = login.address
    with open(os.path.join(folder, "shell.shell"), "w") as f:
        # A piece's program gets few variables of the compositor's (src/shell.rs, PASSED), so those
        # this check needs are given in its command.
        f.write(f"command = /usr/bin/env {' '.join(f'{k}={v}' for k, v in given.items())} {NODE} {CLI} start --app {PROGRAM} --bundle {PROGRAM}/dist/app.mjs\n"
                "order = 20\nreserves = yes\nfeed = yes\napps = yes\napp_menus = yes\nmay_lock = yes\nmenu = com.rougeos.Shell.menu-bar\nends = yes\nlauncher = com.rougeos.Shell.launcher\n")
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
    window = settings = manager = None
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
        window = App(bundle=WINDOW, size="1000x700", painter="cpu", cwd=KIT,
                     env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token})
        window.wait_first_frame(30)
        window.wait_sockets()

        def windows():
            return [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

        def focused():
            return any(w.get("focused") for w in windows())

        def typed():
            return find(window.tree(), "sh-field").get("value") or ""

        if not wait_for(focused, 10):
            raise RuntimeError("the window did not come to the front")
        window.action("sh-field", "focus")
        time.sleep(0.3)

        def rows():
            menu = find(tree(), MENU)
            return list(items(menu)) if menu else None

        def opens():
            chord()
            return wait_for(rows, 5) or []

        # Read twice for a list with a line in it.
        read = wait_for(lambda: login.came >= 2, 10)
        check("menu-key.the-work-is-read-at-the-start", bool(read), {"times the list was asked for": login.came})
        time.sleep(STILL_S)
        asked = login.came
        login.answers.clear()
        shown = opens()
        time.sleep(STILL_S)
        first = rows() or []
        check("menu-key.the-first-opening-has-the-last-reading", "Restart…" in first and login.came > asked,
              {"rows": first, "asked again": login.came > asked})
        login.is_busy = False
        login.answers.set()
        fresh = wait_for(lambda: "Restart" in (rows() or []), 5)
        check("menu-key.a-later-reading-takes-its-place", bool(fresh), {"rows": rows()})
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

        def session_helpers():
            """This program's helpers of the session family, by process number."""
            found = []
            for pid in filter(str.isdigit, os.listdir("/proc")):
                try:
                    with open(f"/proc/{pid}/cmdline", "rb") as f:
                        words = f.read().split(b"\0")
                    with open(f"/proc/{pid}/environ", "rb") as f:
                        if words[1:2] == [b"session"] and words[0].endswith(b"kit-system") and login.address.encode() in f.read():
                            found.append(int(pid))
                except OSError:  # it has just gone, or is not ours
                    pass
            return found

        time.sleep(STILL_S)
        before = session_helpers()
        opens()
        key(ESC)
        wait_for(lambda: rows() is None and focused(), 5)
        time.sleep(STILL_S)
        after = session_helpers()
        check("menu-key.the-session-helper-stays", len(before) == 1 and after == before, {"closed": before, "closed again": after})

        asked = login.came
        login.answers.clear()
        opens()
        # A menu whose grab was refused is in the program's tree for a moment: it has to stay.
        time.sleep(STILL_S)
        slow = rows() or []
        check("menu-key.opens-while-the-login-service-is-slow", "Sleep" in slow and login.came > asked and not focused(),
              {"rows": slow, "the list was asked for": login.came > asked, "window has the keyboard": focused()})
        login.answers.set()
        key(ESC)
        wait_for(lambda: rows() is None and focused(), 5)

        # A person's own app of that id. The launcher lists it, so the program has heard of it.
        ran = os.path.join(work, "persons-own-ran")
        with open(os.path.join(persons, SETTINGS["id"] + ".desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nName=Settings\nExec=touch {ran}\n")
        listed = wait_for(lambda: find(tree(), f"launcher-{SETTINGS['id']}"), 15)
        with_persons = opens()
        check("menu-key.no-settings-without-the-systems", bool(listed and with_persons) and SETTINGS_ROW not in shown + with_persons,
              {"with none": shown, "the launcher lists the person's": bool(listed), "with the person's": with_persons})
        manager = Manager()
        with patch.dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=name, HOME=home):
            settings = Installed(work, SETTINGS, share, units, manager)
        settings.serve()
        # The menu is open still, and gets the row.
        wait_for(lambda: SETTINGS_ROW in (rows() or []), 15)
        with_systems = rows() or []
        check("menu-key.settings-row", with_systems == [SETTINGS_ROW, *with_persons], {"rows": with_systems, "before": with_persons})
        key(ESC)
        wait_for(lambda: rows() is None and focused(), 5)

        def click(node):
            """A press in the middle of a node of the bar's, which is at the screen's corner."""
            x, y, w, h = node["bounds"]
            ask(ctl, {"cmd": "test_click", "x": x + w / 2, "y": y + h / 2})

        def by_pointer():
            click(find(tree(), "menu-bar-system"))
            wait_for(lambda: SETTINGS_ROW in (rows() or []), 5)
            click(items(find(tree(), MENU))[SETTINGS_ROW])

        def by_keys():
            opens()
            key(HOME)
            key(ENTER)

        def over_full_screen():
            """The probe client over the whole screen: the key, and the button that leaves."""
            app = "org.example.Film"
            film = subprocess.Popen([os.path.join(os.path.dirname(COMPOSITOR), "probe-client")], env=dict(env, WAYLAND_DISPLAY=name),
                                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

            def say(line):
                film.stdin.write(line + "\n")
                film.stdin.flush()
                film.stdout.readline()

            def mode():
                return next((w["mode"]["mode"] for w in windows() if w["app_id"] == app), None)

            def full():
                say("fullscreen on")
                say(f"buffer {SCREEN[0]} {SCREEN[1]}")
                return wait_for(lambda: mode() == "fullscreen" and find(tree(), "menu-bar-leave"), 10)

            def down():
                return ask(ctl, {"cmd": "full_screen_bar"})["full_screen_bar"]["down"]

            try:
                say(f"toplevel 300 200 33aa55 app={app}")
                say("fullscreen on")
                say(f"buffer {SCREEN[0]} {SCREEN[1]}")
                wait_for(lambda: mode() == "fullscreen", 10)
                wait_for(lambda: find(tree(), "menu-bar-leave"), 10)
                chord()
                named = wait_for(lambda: find(tree(), "menu-bar-app-menu-name-menu"), 5)
                check("menu-key.full-screen-opens-the-apps-menu", bool(named) and rows() is None, {"the app's menu": bool(named), "the system menu": rows(), "mode": mode()})
                key(ESC)
                wait_for(lambda: down() == 0, 5)
                ask(ctl, {"cmd": "test_motion", "x": SCREEN[0] / 2, "y": 0})
                wait_for(lambda: down() > 0 and down() == ask(ctl, {"cmd": "full_screen_bar"})["full_screen_bar"]["height"], 5)
                button = find(tree(), "menu-bar-leave")
                said = button and button.get("label")
                if button:
                    click(button)
                left = wait_for(lambda: mode() == "normal" and find(tree(), "menu-bar-leave") is None, 5)
                has = next((w["focused"] for w in windows() if w["app_id"] == app), False)
                check("menu-key.the-button-leaves-full-screen", said == "Leave Full Screen" and bool(left) and has,
                      {"label": said, "mode": mode(), "button": bool(find(tree(), "menu-bar-leave")), "keyboard": has})
                # (Refused until pressed in since the button: a press in the window lifts it.)
                say("buffer 300 200")
                w = next(w for w in windows() if w["app_id"] == app)
                time.sleep(STILL_S)
                ask(ctl, {"cmd": "test_click", "x": w["x"] + w["width"] / 2, "y": w["y"] + w["height"] / 2})
                again = full()
                say("fullscreen off")
                gone = wait_for(lambda: find(tree(), "menu-bar-leave") is None, 5)
                check("menu-key.the-button-goes-as-the-app-leaves", bool(again and gone), {"full again": bool(again), "mode": mode(), "gone": bool(gone)})
            finally:
                film.kill()
                film.wait()

        def state():
            """The apps of the windows that have the keyboard, and of the one in front (the last)."""
            ws = windows()
            return [w["app_id"] for w in ws if w["focused"]], ws[-1]["app_id"]

        def other_in_front():
            """The person presses the other window, in a corner that Settings leaves free."""
            of = {w["app_id"] == SETTINGS["id"]: w for w in windows()}
            mine, other = of.get(True), of[False]
            corners = [(other["x"] + dx, other["y"] + dy) for dx in (20, other["width"] - 20) for dy in (other["height"] - 20, 60)]
            x, y = next((x, y) for x, y in corners if not mine or not (mine["x"] <= x < mine["x"] + mine["width"] and mine["y"] <= y < mine["y"] + mine["height"]))
            ask(ctl, {"cmd": "test_click", "x": x, "y": y})
            return bool(wait_for(lambda: state() == ([other["app_id"]], other["app_id"]), 5, 0.02))

        def comes(check_name, choose, starts):
            """Settings chosen with the other window in front: it comes in front, with the keyboard, and keeps it."""
            ready, launches = other_in_front(), len(settings.events("launch"))
            choose()
            came = wait_for(lambda: state() == ([SETTINGS["id"]], SETTINGS["id"]), 30, 0.02)
            time.sleep(STILL_S)
            seen = {"ready": ready, "came": bool(came), "keyboard and front": state(), "windows": [w["app_id"] for w in windows()], "menu": rows(),
                    "launches": len(settings.events("launch")) - launches, "starts": len(settings.units_run), "the person's ran": os.path.exists(ran)}
            check(check_name, seen == {"ready": True, "came": True, "keyboard and front": ([SETTINGS["id"]], SETTINGS["id"]), "windows": [seen["windows"][0], SETTINGS["id"]],
                                       "menu": None, "launches": 1, "starts": starts, "the person's ran": False}, {**seen, "said": settings.said()})

        comes("menu-key.settings-opens", by_pointer, 1)
        comes("menu-key.settings-comes-forward", by_pointer, 1)
        comes("menu-key.settings-comes-forward-by-the-keys", by_keys, 1)
        settings.quit()
        wait_for(lambda: owner_pid(SETTINGS["id"]) is None and len(windows()) == 1, 10)
        comes("menu-key.settings-opens-by-the-keys", by_keys, 2)

        def in_dock():
            """What the dock says of Settings after its name."""
            return (find(tree(), f"dock-{SETTINGS['id']}") or {}).get("description")

        def ends():
            settings.quit()
            wait_for(lambda: owner_pid(SETTINGS["id"]) is None and len(windows()) == 1, 10)

        # Nobody to start its unit.
        ends()
        manager.close()
        before = in_dock()
        by_pointer()
        said = wait_for(lambda: in_dock() == "Settings could not open", 10, 0.02)
        time.sleep(STILL_S)
        check("menu-key.settings-that-does-not-start-is-said", before is None and bool(said) and in_dock() == "Settings could not open" and len(windows()) == 1,
              {"before": before, "the dock says": in_dock(), "windows": [w["app_id"] for w in windows()], "log": open(log_path, errors="replace").read()[-600:]})
        settings.manager = manager = Manager()
        settings.serve()
        comes("menu-key.settings-opens-after-that", by_pointer, 3)
        # Its window is a program's to this compositor, which finds no unit here: the dock has no place for it.
        shown = find(tree(), "dock") is not None
        check("menu-key.and-the-dock-no-longer-says-it", shown and in_dock() is None, {"the dock is there": shown, "it says": in_dock()})
        def right_after():
            """The key as an app has just opened its first window (T3192): at once, and a second later."""
            ends()
            by_keys()
            came = wait_for(lambda: state() == ([SETTINGS["id"]], SETTINGS["id"]), 30, 0.01)
            for check_name, pause in (("menu-key.opens-as-an-app-has-just-opened", 0), ("menu-key.and-a-second-later", 1)):
                time.sleep(pause)
                began = time.monotonic()
                chord()
                got = wait_for(rows, 3, 0.01)
                took = round((time.monotonic() - began) * 1000)
                # A menu whose grab was refused is in the program's tree for a moment: it has to stay.
                time.sleep(STILL_S)
                check(check_name, bool(came and got and rows()) and not any(w["focused"] for w in windows()), {"rows": rows(), "ms": took})
                if rows():
                    key(ESC)
                wait_for(lambda: rows() is None and focused(), 5)

        right_after()
        # A window opened with no token opens behind the others, so they go first.
        window.stop()
        settings.quit()
        window = settings = None
        wait_for(lambda: not windows(), 10)
        over_full_screen()
    except Exception as e:
        check("menu-key.run", False, {"error": str(e)[:600], "log": open(log_path, errors="replace").read()[-1500:]})
    finally:
        if settings:
            settings.quit()
        if manager:
            manager.close()
        if window:
            window.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        login.answers.set()
        login.bus.kill()
        login.bus.wait()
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
