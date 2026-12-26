#!/usr/bin/env python3
"""Real toolkits behind the portal (README.md, "Checks"): a GTK 4, a libadwaita, a GTK 3 and a Qt 6
app, each started on check.py's private bus and reading its settings through the real front end as
in a sandbox, while the person's file changes under them.

    python3 test/toolkits.py --program target/checked/rouge-portal [--qt FOLDER]

Needs what check.py needs, sway (its headless backend is the display), GTK 4, libadwaita and GTK 3
with their Python modules, and PyQt 6, which may be unpacked in FOLDER. Run by hand, not by the
workflow: its machines have no GTK 4.20 or later.
"""
import argparse, os, signal, subprocess, sys, tempfile, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import check as portal  # noqa: E402

GTK = '''
import gi
gi.require_version("Gtk", "{version}")
from gi.repository import Gio, GLib, Gtk
def start(app):
    window = Gtk.ApplicationWindow(application=app)
    window.{show}()
    settings = Gtk.Settings.get_default()
    def say(*_):
        for key in {keys}:
            value = settings.get_property(key)
            print(key, int(value) if isinstance(value, int) else value, flush=True)
    for key in {keys}:
        settings.connect("notify::" + key, say)
    say()
app = Gtk.Application(application_id="org.example.Follows", flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", start)
app.run([])
'''
FIXED = ["gtk-font-name", "gtk-xft-dpi", "gtk-xft-antialias", "gtk-xft-hintstyle", "gtk-decoration-layout", "gtk-icon-theme-name"]
LIBADWAITA = '''
import gi
gi.require_version("Adw", "1")
from gi.repository import Adw, Gio
def start(app):
    Adw.ApplicationWindow(application=app).present()
    manager = app.get_style_manager()
    def say(*_):
        print("dark", int(manager.get_dark()), flush=True)
        print("contrast", int(manager.get_high_contrast()), flush=True)
        print("accent", manager.get_accent_color().value_nick, flush=True)
    for key in ("dark", "high-contrast", "accent-color"):
        manager.connect("notify::" + key, say)
    say()
app = Adw.Application(application_id="org.example.Follows", flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", start)
app.run([])
'''
QT = '''
from PyQt6.QtCore import QTimer
from PyQt6.QtWidgets import QApplication, QWidget
app = QApplication([])
window = QWidget()
window.show()
hints = app.styleHints()
def say():
    print("scheme", hints.colorScheme().name, flush=True)
    print("contrast", hints.accessibility().contrastPreference().name, flush=True)
# Asked again and again: the binding does not give the contrast's signal.
timer = QTimer()
timer.timeout.connect(say)
timer.start(20)
app.exec()
'''
# What each says at the start, with no file; and once the person chose dark, blue, high contrast and
# no motion. GTK 4 counts its own way: 1 is the default, 2 dark, and for contrast 2 is more; 1 is
# also "manual" for how it draws letters.
SAME = {"gtk-font-name": "Inter Variable 9.75", "gtk-xft-dpi": "98304", "gtk-xft-antialias": "1", "gtk-xft-hintstyle": "hintnone",
        "gtk-decoration-layout": "close,minimize,maximize:", "gtk-icon-theme-name": "Adwaita"}
APPS = {
    "GTK 4": (GTK.format(version="4.0", show="present", keys=["gtk-interface-color-scheme", "gtk-interface-contrast", "gtk-interface-reduced-motion", "gtk-enable-animations", "gtk-font-rendering", *FIXED]),
              {"gtk-interface-color-scheme": "1", "gtk-interface-contrast": "1", "gtk-interface-reduced-motion": "0", "gtk-enable-animations": "1", "gtk-font-rendering": "1", **SAME},
              {"gtk-interface-color-scheme": "2", "gtk-interface-contrast": "2", "gtk-interface-reduced-motion": "1", "gtk-enable-animations": "0", "gtk-font-rendering": "1", **SAME}),
    "libadwaita": (LIBADWAITA, {"dark": "0", "contrast": "0", "accent": "yellow"}, {"dark": "1", "contrast": "1", "accent": "blue"}),
    "GTK 3": (GTK.format(version="3.0", show="show_all", keys=["gtk-enable-animations", *FIXED]), {"gtk-enable-animations": "1", **SAME}, {"gtk-enable-animations": "0", **SAME}),
    "Qt 6": (QT, {"scheme": "Unknown", "contrast": "NoPreference"}, {"scheme": "Dark", "contrast": "HighContrast"}),
}
CHOSEN = {"colorScheme": "dark", "accentColor": "#0000ff", "contrast": "high", "isMotionReduced": True}


class App:
    def __init__(self, code, environment, work):
        self.out, self.errors = work / "app.out", work / "app.err"
        self.process = subprocess.Popen([sys.executable, "-c", code], env=environment, stdout=open(self.out, "w"), stderr=open(self.errors, "w"))

    def says(self):
        """The last value of each thing it printed."""
        return dict(line.split(" ", 1) for line in self.out.read_text().splitlines())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    parser.add_argument("--qt", default="", help="a folder PyQt 6 is unpacked in (its site-packages)")
    options = parser.parse_args()
    front_end = next(path for path in portal.FRONT_ENDS if os.access(path, os.X_OK))
    with tempfile.TemporaryDirectory(prefix="rouge-portal-toolkits-") as work:
        work = Path(work)
        bus = portal.Bus(work, options.program.resolve(), front_end)
        bus.folder.mkdir()
        (work / "sway").write_text("output HEADLESS-1 resolution 800x600\n")
        environment = {"PATH": "/usr/bin:/bin", "HOME": str(work / "home"), "XDG_RUNTIME_DIR": str(work / "run"), "XDG_CURRENT_DESKTOP": "Rouge",
                       "LANG": "C.UTF-8", "GSETTINGS_BACKEND": "memory", "GTK_A11Y": "none"}
        display = subprocess.Popen(["sway", "-c", str(work / "sway")], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True,
                                   env={**environment, "WLR_BACKENDS": "headless", "WLR_RENDERER": "pixman", "WLR_LIBINPUT_NO_DEVICES": "1"})
        socket = lambda: next((path.name for path in (work / "run").glob("wayland-?")), None)
        portal.until(socket, 10)
        # Read through the portal, as each toolkit does by itself in a sandbox.
        environment |= {"DBUS_SESSION_BUS_ADDRESS": bus.address, "WAYLAND_DISPLAY": socket(), "GDK_BACKEND": "wayland", "GDK_DEBUG": "portals", "GTK_USE_PORTAL": "1",
                        "QT_QPA_PLATFORM": "wayland", "QT_QPA_PLATFORMTHEME": "xdgdesktopportal", "PYTHONPATH": options.qt}
        try:
            for name, (code, first, then) in APPS.items():
                bus.clear()
                app = App(code, environment, work)
                portal.until(lambda: app.says() == first, 20)
                portal.check(f"{name}: at its start, the defaults", app.says() == first, app.says())
                bus.put(CHOSEN)
                start = time.monotonic()
                portal.until(lambda: app.says() == then, 3)
                portal.check(f"{name}: follows the change while it runs", app.says() == then, f"{app.says()}, {(time.monotonic() - start) * 1000:.0f} ms")
                bus.file.unlink()
                portal.until(lambda: app.says() == first, 3)
                portal.check(f"{name}: and back", app.says() == first and app.process.poll() is None, app.says() if app.says() != first else "")
                app.process.kill()
                app.process.wait()
                if portal.failures:
                    print(app.errors.read_text()[-3000:])
        finally:
            os.killpg(display.pid, signal.SIGKILL)
            display.wait()
            bus.close()
    sys.exit(bool(portal.failures))


main()
