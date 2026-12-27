"""Trial (T2124): who hears of a change made while the portal's program, or its front end, is away.

    python3 retell.py PROGRAM

A private bus, the real front end and our program (test/check.py's Bus). Listeners: a plain one, one
behind xdg-dbus-proxy with a sandbox's rules, and a libadwaita program (a GTK 4 one of another maker's
kind). Each case ends one or both, changes the two files, starts them again and waits 2 s."""
import os, signal, subprocess, sys, tempfile, threading, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "desktop/portal/test"))
import check as c  # noqa: E402
from gi.repository import Gio, GLib  # noqa: E402

ADW = '''
import gi
gi.require_version("Adw", "1")
from gi.repository import Adw, GLib
Adw.init()
manager = Adw.StyleManager.get_default()
def say(*_):
    print("dark" if manager.get_dark() else "light", flush=True)
manager.connect("notify::dark", say)
say()
GLib.MainLoop().run()
'''
BUS = ("org.freedesktop.DBus", "org.freedesktop.DBus")


def pump(seconds, done=lambda: False):
    return c.until(done, seconds)


program = Path(sys.argv[1]).resolve()
front_end = next(p for p in c.FRONT_ENDS if os.access(p, os.X_OK))
with tempfile.TemporaryDirectory(prefix="t2124-") as work:
    work = Path(work)
    bus = c.Bus(work, program, front_end)
    bus.folder.mkdir()
    keys_file = bus.folder / "keyboard.json"
    dark, control = False, False

    def change():
        global dark, control
        dark, control = not dark, not control
        bus.put({"colorScheme": "dark" if dark else "light"})
        new = bus.folder / ".keys"
        new.write_text('{"shortcutKey": "%s"}' % ("control" if control else "command"))
        new.rename(keys_file)

    def start(name):
        bus.call(*BUS, "StartServiceByName", GLib.Variant("(su)", (name, 0)), path="/org/freedesktop/DBus", timeout=30000)

    def owned(name):
        return bus.call(*BUS, "NameHasOwner", GLib.Variant("(s)", (name,)), path="/org/freedesktop/DBus")[0]

    def end(name):
        if owned(name):
            os.kill(bus.pid(name), signal.SIGKILL)
            pump(5, lambda: not owned(name))

    change()  # dark, control
    bus.call(c.FRONT, c.FRONT_SETTINGS, "ReadOne", GLib.Variant("(ss)", (c.APPEARANCE, "color-scheme")), timeout=30000)

    # Behind the proxy, with the rules that Flatpak gives an app for the portals.
    proxy_path = str(work / "proxy")
    proxy = subprocess.Popen(["xdg-dbus-proxy", bus.address, proxy_path, "--filter", "--call=org.freedesktop.portal.*=*",
                              "--broadcast=org.freedesktop.portal.*=@/org/freedesktop/portal/*"])
    pump(5, lambda: os.path.exists(proxy_path))
    flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
    boxed = Gio.DBusConnection.new_for_address_sync("unix:path=" + proxy_path, flags, None, None)

    heard = {"plain": {}, "sandboxed": {}}
    for who, connection in (("plain", bus.connection), ("sandboxed", boxed)):
        connection.signal_subscribe(c.FRONT, c.FRONT_SETTINGS, "SettingChanged", c.PATH, None, 0,
                                    lambda *s, who=who: heard[who].__setitem__(s[-1].unpack()[:2], s[-1].unpack()[2]))
    adw_says = []
    adw = subprocess.Popen(["xvfb-run", "-a", sys.executable, "-c", ADW], stdout=subprocess.PIPE, text=True, start_new_session=True,
                           env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=bus.address, GDK_BACKEND="x11", XDG_CURRENT_DESKTOP="Rouge",
                                    GSETTINGS_BACKEND="memory", NO_AT_BRIDGE="1"))
    threading.Thread(target=lambda: [adw_says.append(line.strip()) for line in adw.stdout], daemon=True).start()
    pump(30, lambda: adw_says[-1:] == ["dark"])
    print(f"libadwaita at its start, the file saying dark: {adw_says}", flush=True)

    def judge(case):
        want = {(c.APPEARANCE, "color-scheme"): 1 if dark else 2, (c.KEYBOARD, "shortcut-key"): "control" if control else "command"}
        look = "dark" if dark else "light"
        got = lambda who: all(heard[who].get(k) == v for k, v in want.items())
        pump(2, lambda: got("plain") and got("sandboxed") and adw_says[-1:] == [look])
        row = f"plain {got('plain')}, sandboxed {got('sandboxed')}, libadwaita {adw_says[-1:] == [look]}"
        print(f"CASE {case}: heard: {row}", flush=True)
        return got("plain") and got("sandboxed") and adw_says[-1:] == [look]

    def away(case, ends, starts):
        for name in ends:
            end(name)
        change()
        pump(0.5)
        for name in starts:
            start(name)
        ok = judge(case)
        # Both there again, and everyone in step, for the next case.
        for name in (c.NAME, c.FRONT):
            start(name)
        pump(0.5)
        change()
        judge(case + " (then an ordinary change)")
        return ok

    try:
        change()
        judge("an ordinary change")
        away("A program ended and started", [c.NAME], [c.NAME])
        away("B front end ended and started", [c.FRONT], [c.FRONT])
        away("C both ended, program first", [c.FRONT, c.NAME], [c.NAME, c.FRONT])
        away("D both ended, front end first", [c.FRONT, c.NAME], [c.FRONT, c.NAME])
        times = sum(away(f"B again {i}", [c.FRONT], [c.FRONT]) for i in range(20))
        print(f"COUNT front end ended and started: all three heard {times} of 20", flush=True)
    finally:
        os.killpg(adw.pid, signal.SIGKILL)
        proxy.kill()
        os.system(f"grep -iE 'error|warn|panic' {bus.log} | head -20")
        bus.close()
