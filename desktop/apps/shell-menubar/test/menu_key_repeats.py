"""A trial for T3191, not a check: the menu's key pressed right after an app opened, many times, on a
loaded machine, with a login service that answers at once. Removed before the branch lands.

    python3 menu_key_repeats.py ROUNDS LOAD"""
import multiprocessing, os, re, shutil, signal, subprocess, sys, tempfile, time

import menu_key as m
from kitapp import CLI, NODE, App, Inspect, InspectError, find, inspect_path, RUN
from compositor import COMPOSITOR, ask, wait_for
from launchers import Installed
from launches import Manager, owner_pid


def spin():
    while True:
        pass


def churn():
    while True:
        subprocess.run([NODE, "-e", "0"])


def main(rounds, load):
    work = tempfile.mkdtemp(prefix="menu-repeats-")
    rt, home, folder = (os.path.join(work, d) for d in ("run", "home", "shell.d"))
    for d in (rt, home, folder):
        os.mkdir(d, 0o700)
    share, units = os.path.join(work, "image", "share"), os.path.join(work, "units")
    for d in (os.path.join(share, "applications"), units):
        os.makedirs(d)
    inspect = inspect_path(os.path.join(RUN, "inspect-menu-repeats.sock"))
    login = m.NoWork(work, "system")
    given = {"KIT_INSPECT": inspect, "KIT_ADDON": os.environ.get("KIT_ADDON") or os.path.join(m.KIT, "target", "addon", "kit_node_host.node"),
             "KIT_SYSTEM_HELPER": os.environ.get("KIT_SYSTEM_HELPER") or os.path.join(m.KIT, "target", "addon", "kit-system"),
             "KIT_SYSTEM_IMAGE": os.path.dirname(share), "KIT_TEST_IMAGE_SHARE": share, "KIT_TEST_IMAGE_UNITS": units,
             "KIT_TEST_OWNER_UNCHECKED": "1", "DBUS_SYSTEM_BUS_ADDRESS": login.address, "KIT_OVERLAY_TRACE": "1"}
    with open(os.path.join(folder, "shell.shell"), "w") as f:
        f.write(f"command = /usr/bin/env {' '.join(f'{k}={v}' for k, v in given.items())} {NODE} {CLI} start --app {m.PROGRAM} --bundle {m.PROGRAM}/dist/app.mjs\n"
                "order = 20\nreserves = yes\nfeed = yes\napps = yes\napp_menus = yes\nmay_lock = yes\nmenu = com.rougeos.Shell.menu-bar\nlauncher = com.rougeos.Shell.launcher\n")
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, HOME=home, ROUGE_COMPOSITOR_TEST_INPUT="1",
               ROUGE_COMPOSITOR_LOG="rouge_compositor=info,rouge_compositor::menu_key=debug,rouge_compositor::popup_grab=debug")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman",
                             "--socket", "repeats", "--control", "--shell-folders", folder, "--wallpaper", "none"],
                            cwd=m.KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, "repeats.control")
    window = settings = manager = None
    loaded = []
    results = {"before": [], "after": []}
    try:
        assert wait_for(lambda: os.path.exists(ctl), 15), "compositor did not start"
        bar = Inspect(inspect)

        def tree():
            try:
                return bar.tree()
            except (InspectError, OSError):
                return {}

        assert wait_for(lambda: find(tree(), "menu-bar-system"), 60), "the menu bar did not come"

        def key(code, state=None):
            ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

        def chord():
            key(m.CTRL, "press")
            key(m.ESC)
            key(m.CTRL, "release")

        def rows():
            menu = find(tree(), m.MENU)
            return list(m.items(menu)) if menu else None

        token = ask(ctl, {"cmd": "test_token"})["token"]
        window = App(bundle=m.WINDOW, size="1000x700", painter="cpu", cwd=m.KIT,
                     env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "repeats", "XDG_ACTIVATION_TOKEN": token})
        window.wait_first_frame(60)
        manager = Manager()
        from unittest.mock import patch
        with patch.dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="repeats", HOME=home):
            settings = Installed(work, m.SETTINGS, share, units, manager)
        settings.serve()

        def windows():
            return [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

        loaded = [multiprocessing.Process(target=spin, daemon=True) for _ in range(load)]
        if load:
            loaded.append(multiprocessing.Process(target=churn))
        for p in loaded:
            p.start()

        def trial(which, n):
            """The key, up to three times 8 s apart: at which one the menu came, and how long it took."""
            for attempt in (1, 2, 3):
                mark = os.path.getsize(log_path)
                began = time.monotonic()
                chord()
                if wait_for(rows, 8, 0.02):
                    took = time.monotonic() - began
                    # A menu whose grab was refused is in the tree for a moment: it has to stay.
                    time.sleep(0.6)
                    if rows() and not any(w.get("focused") for w in windows()):
                        results[which].append((attempt, took))
                        return True
                with open(log_path, errors="replace") as f:
                    f.seek(mark)
                    said = [l for l in f.read().splitlines() if re.search("menu_key|popup_grab|overlay-|no menu", l)]
                print(f"MISS round {n} {which} attempt {attempt}: " + " || ".join(l[:260] for l in said[:12]), flush=True)
            results[which].append((9, 24.0))
            return False

        def close():
            key(m.ESC)
            wait_for(lambda: rows() is None, 8, 0.02)

        for n in range(rounds):
            if not wait_for(lambda: any(w.get("focused") for w in windows()), 15):
                ask(ctl, {"cmd": "test_click", "x": 600, "y": 400})
            if not trial("before", n) or not wait_for(lambda: m.SETTINGS_ROW in (rows() or []), 15):
                print(f"round {n}: no Settings row", flush=True)
                close()
                continue
            key(m.HOME)
            key(m.ENTER)
            came = wait_for(lambda: any(w["app_id"] == m.SETTINGS["id"] and w["focused"] for w in windows()), 40, 0.02)
            if not came:
                print(f"round {n}: Settings did not come: {[w['app_id'] for w in windows()]}", flush=True)
            else:
                trial("after", n)
                close()
            settings.quit()
            wait_for(lambda: owner_pid(m.SETTINGS["id"]) is None and len(windows()) == 1, 20)
            if n % 10 == 9:
                print(f"round {n + 1} done", flush=True)
    finally:
        for p in loaded:
            p.kill()
        for which, got in results.items():
            times = sorted(t for a, t in got if a == 1)
            at = lambda q: round(times[min(len(times) - 1, int(q * len(times)))] * 1000) if times else None
            print(f"RESULT {which}: {len(got)} presses, first missed {sum(a > 1 for a, _ in got)}, two missed {sum(a > 2 for a, _ in got)}, "
                  f"never {sum(a == 9 for a, _ in got)}; ms to the menu's rows: median {at(.5)}, 90th {at(.9)}, most {at(1)}", flush=True)
        shutil.copy(log_path, os.environ.get("KIT_JOB_FILES", work) + "/compositor.log") if os.environ.get("KIT_JOB_FILES") else None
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
        login.bus.kill()
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main(int(sys.argv[1]), int(sys.argv[2]))
