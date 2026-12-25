#!/usr/bin/env python3
"""T1550 trial, never landed: what a GTK 4 and a Qt 6 menu button do with a press held, a release
away from them and a click, under one compositor binary.
    t1550_menus.py --root build/toolkits BINARY"""
import os, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import toolkits as tk  # noqa: E402

GTK = '''
import gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, Gio
def say(*a): print(*a, flush=True)
def up(app):
    w = Gtk.ApplicationWindow(application=app)
    w.set_default_size(400, 300)
    menu = Gio.Menu()
    for n in ("one", "two", "three"):
        a = Gio.SimpleAction.new(n, None)
        a.connect("activate", lambda *_, n=n: say("picked", n))
        app.add_action(a)
        menu.append(n.title(), "app." + n)
    b = Gtk.MenuButton(menu_model=menu, label="Menu", halign=Gtk.Align.START, valign=Gtk.Align.START)
    b.set_size_request(120, 40)
    w.set_child(b)
    w.present()
    say("ready")
app = Gtk.Application(application_id="org.example.Menus")
app.connect("activate", up)
app.run([])
'''
QT = '''
from PyQt6.QtWidgets import QApplication, QWidget, QPushButton, QMenu
def say(*a): print(*a, flush=True)
app = QApplication([])
w = QWidget()
w.resize(400, 300)
b = QPushButton("Menu", w)
b.setGeometry(0, 0, 120, 40)
m = QMenu(w)
for n in ("one", "two", "three"):
    m.addAction(n.title()).triggered.connect(lambda _=False, n=n: say("picked", n))
b.setMenu(m)
w.show()
say("ready")
app.exec()
'''


def bbox(a, b, below):
    """The box of the pixels that differ between two pictures."""
    w, h, p = tk.png_rows(a)
    _, _, q = tk.png_rows(b)
    ys = [y for y in range(int(below), h) if p[y] != q[y]]
    if not ys:
        return None
    xs = [x for y in ys for x in range(w) if max(abs(p[y][4 * x + k] - q[y][4 * x + k]) for k in range(3)) > 24]
    return (min(xs), min(ys), max(xs) + 1, max(ys) + 1) if xs else None


def run(binary, root, name, code):
    work = tempfile.mkdtemp(prefix="t1550-tk-")
    comp, rt, control = tk.start_compositor(binary, work, 1)
    ctl = control.ask
    env = tk.client_env(root, rt, [])
    py = sys.executable
    script = os.path.join(work, "app.py")
    open(script, "w").write(code)
    log = open(os.path.join(work, "app.log"), "w")
    said = []
    proc = subprocess.Popen([py, script], env=env, stdout=subprocess.PIPE, stderr=log, start_new_session=True, cwd=work)
    threading.Thread(target=lambda: [said.append(l.decode().strip()) for l in proc.stdout], daemon=True).start()
    try:
        for _ in range(200):
            wins = [w for w in ctl({"cmd": "windows"}).get("windows", []) if w.get("mapped")]
            if wins and "ready" in said:
                break
            time.sleep(0.1)
        else:
            raise RuntimeError("no window: " + open(log.name).read()[-800:])
        time.sleep(1.0)
        w = wins[0]
        sock = os.path.join(rt, "toolkits.control")
        def shot():
            # With the pointer out of the way: its picture is not the menu's.
            ctl({"cmd": "test_motion", "x": tk.SIZE[0] - 30, "y": tk.SIZE[1] - 30})
            time.sleep(0.5)
            return tk.picture(sock, (0, 0, tk.SIZE[0], tk.SIZE[1]))
        def send(**c):
            r = ctl(c)
            if not r.get("ok", True):
                raise RuntimeError(f"{c}: {r}")
        move = lambda p: send(cmd="test_motion", x=p[0], y=p[1])
        button = lambda p, s: send(cmd="test_button", x=p[0], y=p[1], state=s)
        # Qt's button may sit under a title bar of its own: pressed by where it is drawn.
        at = (w["x"] + 60, w["y"] + 20)
        desk = (tk.SIZE[0] - 30, tk.SIZE[1] - 30)
        def glide(a, b):
            for i in range(1, 21):
                move((a[0] + (b[0] - a[0]) * i / 20, a[1] + (b[1] - a[1]) * i / 20))
                time.sleep(0.01)
        move(desk)
        time.sleep(0.5)
        closed = shot()
        def click(p):
            move(p); time.sleep(0.2); button(p, "press"); time.sleep(0.1); button(p, "release"); time.sleep(0.6)
        def box():
            return bbox(closed, shot(), w["y"] + 44)
        click(at)
        b = box()
        if not b:
            raise RuntimeError("a click opened no menu")
        print(f"{name} click: opens, changed box {b}", flush=True)
        # The menu is what lies below the button.
        top = max(b[1], w["y"] + 44)
        item = lambda k: ((b[0] + b[2]) / 2, top + (b[3] - top) * (k + 0.5) / 3)
        n = len(said)
        click(item(2))
        print(f"{name} click then click item 3: {said[n:]}", flush=True)
        if "picked three" not in said[n:]:
            raise RuntimeError(f"a click on the third item chose {said[n:]}: the script's points are wrong")
        for label, way in (("held to item 3", [item(2)]), ("held, let go outside at once", [desk]), ("held into the menu, released on the desktop", [item(1), desk])):
            n = len(said)
            move(at); time.sleep(0.3); button(at, "press"); time.sleep(0.5)
            p = at
            for q in way:
                glide(p, q); p = q; time.sleep(0.3)
            button(p, "release")
            time.sleep(0.8)
            move(desk); time.sleep(0.5)
            left = box()
            print(f"{name} {label}: {said[n:]}, still drawn {left}", flush=True)
            button(desk, "press"); button(desk, "release"); time.sleep(0.8)
            print(f"{name} {label}: after a press on the desktop, still drawn {box()}", flush=True)
    finally:
        proc.kill()
        comp.terminate()
        comp.wait(10)


root = os.path.abspath(sys.argv[sys.argv.index("--root") + 1])
binary = os.path.abspath(sys.argv[-1])
bad = 0
for name, code in (("gtk4", GTK), ("qt", QT)):
    try:
        run(binary, os.path.join(root, "root"), name, code)
    except Exception as e:
        bad += 1
        print(f"{name} ERROR {type(e).__name__}: {str(e)[:900]}", flush=True)
print(f"DONE, {bad} with no result", flush=True)
sys.exit(1 if bad else 0)
