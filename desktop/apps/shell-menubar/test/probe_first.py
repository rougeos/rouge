"""Probe (T3213, to be removed): Settings chosen by the keys in the system menu with no window open."""
import os, random, signal, subprocess, sys, tempfile, time, shutil, threading
from unittest.mock import patch
import menu_key as m

def run(work, index):
    rt, home, folder = (os.path.join(work, d) for d in ("run", "home", "shell.d"))
    for d in (rt, home, folder):
        os.mkdir(d, 0o700)
    share, units = os.path.join(work, "image", "share"), os.path.join(work, "units")
    os.makedirs(os.path.join(share, "applications")); os.makedirs(units)
    inspect = m.inspect_path(os.path.join(m.RUN, "inspect-probe-bar.sock"))
    addon = os.environ.get("KIT_ADDON") or os.path.join(m.KIT, "target", "addon", "kit_node_host.node")
    helper = os.environ.get("KIT_SYSTEM_HELPER") or os.path.join(m.KIT, "target", "addon", "kit-system")
    given = {"KIT_INSPECT": inspect, "KIT_ADDON": addon, "KIT_SYSTEM_HELPER": helper, "KIT_SYSTEM_IMAGE": os.path.dirname(share),
             "KIT_TEST_IMAGE_SHARE": share, "KIT_TEST_IMAGE_UNITS": units, "KIT_TEST_OWNER_UNCHECKED": "1"}
    login = m.NoWork(work, "system")
    given["DBUS_SYSTEM_BUS_ADDRESS"] = login.address
    with open(os.path.join(folder, "shell.shell"), "w") as f:
        f.write(f"command = /usr/bin/env {' '.join(f'{k}={v}' for k, v in given.items())} {m.NODE} {m.CLI} start --app {m.PROGRAM} --bundle {m.PROGRAM}/dist/app.mjs\n"
                "order = 20\nreserves = yes\nfeed = yes\napps = yes\napp_menus = yes\nmay_lock = yes\nmenu = com.rougeos.Shell.menu-bar\nlauncher = com.rougeos.Shell.launcher\n")
    name = "probe"
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, HOME=home, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_COMPOSITOR_LOG="rouge_compositor=debug")
    env.pop("WAYLAND_DISPLAY", None); env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    comp = subprocess.Popen([m.COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", name,
                             "--control", "--shell-folders", folder, "--wallpaper", "none"], cwd=m.KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    settings = manager = None
    bad = 0
    try:
        assert m.wait_for(lambda: os.path.exists(ctl), 15)
        bar = m.Inspect(inspect)
        def tree():
            try: return bar.tree()
            except (m.InspectError, OSError): return {}
        manager = m.Manager()
        with patch.dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=name, HOME=home):
            settings = m.Installed(work, m.SETTINGS, share, units, manager)
        delay = [random.choice([0, 0, 0, 0.2, 0.5, 1.0, 2.0])]
        def start(n):
            def go():
                time.sleep(delay[0])
                settings.units_run.append(subprocess.Popen([settings.unit], stdout=subprocess.DEVNULL))
            threading.Thread(target=go).start()
        manager.on_start = start
        assert m.wait_for(lambda: m.find(tree(), "menu-bar-system"), 40)
        def key(code, state=None):
            m.ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))
        def chord():
            key(29, "press"); key(1); key(29, "release")
        def windows():
            return [w for w in m.ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
        def focused():
            return any(w["focused"] for w in windows())
        def rows():
            menu = m.find(tree(), m.MENU)
            return list(m.items(menu)) if menu else None
        def row():
            return m.wait_for(lambda: m.SETTINGS_ROW in (rows() or []), 20)
        # As G43 does: the menu opened, gone along and closed by Escape, then Settings chosen in it.
        chord(); first = row()
        for code in [m.HOME] + [108] * 5:
            key(code); time.sleep(random.choice([0.02, 0.1, 0.3]))
        key(1)
        m.wait_for(lambda: rows() is None, 5)
        time.sleep(random.choice([0, 0.05, 0.5]))
        chord(); ok = row()
        key(m.HOME); key(m.ENTER)
        came = m.wait_for(focused, delay[0] + 15, 0.02)
        seen = [(w["app_id"], w["focused"]) for w in windows()]
        after = None
        if came:
            # Then the key again, at once, as the run with desktop 98 did.
            time.sleep(random.choice([0, 0.1, 0.5]))
            chord(); after = bool(m.wait_for(rows, 8))
            key(1)
            after = (after, bool(m.wait_for(lambda: rows() is None and focused(), 5)))
        good = bool(came) and after == (True, True)
        print(f"{'PASS' if good else 'FAIL'} probe session {index} delay {delay[0]} menus {bool(first)} {bool(ok)} settings {bool(came)} {seen} menu after {after}", flush=True)
        if not good:
            bad = 1
            print("menu tree:", rows(), "windows:", [(w["app_id"], w["focused"]) for w in windows()])
            with open(log_path, errors="replace") as f:
                print(f.read()[-9000:])
    finally:
        if settings: settings.quit()
        if manager: manager.close()
        comp.send_signal(signal.SIGTERM)
        try: comp.wait(10)
        except subprocess.TimeoutExpired: comp.kill()
        login.answers.set(); login.bus.kill(); login.bus.wait()
        m.wait_for(lambda: m.owner_pid(m.SETTINGS["id"]) is None, 10)
    return bad

if __name__ == "__main__":
    subprocess.run([os.path.join(m.KIT, "tests", "lib", "session.sh"), "assistive", "on"], check=True)
    bad, end = 0, time.monotonic() + float(os.environ.get("FOR_S", "600"))
    index = 0
    while time.monotonic() < end and bad < 4:
        work = tempfile.mkdtemp(prefix="probe-")
        try: bad += run(work, index)
        except Exception as e:
            print(f"ERROR probe session {index}: {e!r}", flush=True); bad += 1
        finally: shutil.rmtree(work, ignore_errors=True)
        index += 1
    print("bad", bad, "of", index)
    sys.exit(min(bad, 100))
