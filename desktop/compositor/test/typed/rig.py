"""TRIAL ONLY (T1594): a compositor, the programs typed into, and how each is read back."""
import argparse, json, os, re, subprocess, sys, tempfile, threading, time
HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "toolkits"); sys.path.insert(0, HERE)
import toolkits  # noqa: E402

ap = argparse.ArgumentParser(); ap.add_argument("--root", required=True); ap.add_argument("--compositor", required=True); ap.add_argument("--only", default="")
A = ap.parse_args(); ROOT = os.path.abspath(A.root); LIB = os.path.join(ROOT, "usr/lib64"); BIN = os.path.join(ROOT, "usr/bin")
os.environ.update(LC_ALL="C.UTF-8", LANG="C.UTF-8")
os.environ.setdefault("XKB_DEFAULT_LAYOUT", "us"); os.environ.setdefault("XKB_DEFAULT_VARIANT", "intl"); os.environ.setdefault("XKB_DEFAULT_OPTIONS", "compose:caps")
WORK = tempfile.mkdtemp(prefix="t1594-")
SHIFT, CTRL, ALTGR, COMPOSE, BACK, TAB, DEAD, SPACE, LEFT, ENTER, ESC, CAPS = 42, 29, 100, 58, 14, 15, 40, 57, 105, 28, 1, 58
K = dict(zip("abcdefghijklmnopqrstuvwxyz", (30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44)))

GTK = '''import sys, gi
V = sys.argv[1]
gi.require_version("Gtk", V)
from gi.repository import Gtk
def on(app):
    w = Gtk.ApplicationWindow(application=app, title=sys.argv[2]); w.set_default_size(400, 300)
    f = Gtk.Entry(); f.connect("changed", lambda e: print("text", e.get_text().encode().hex(), flush=True))
    w.set_child(f) if V == "4.0" else w.add(f)
    w.present() if V == "4.0" else w.show_all()
    f.grab_focus()
a = Gtk.Application(application_id="org.rouge.TypedTrial" + V[0]); a.connect("activate", on); a.run([])
'''
QT = '''import sys
from PyQt6.QtWidgets import QApplication, QLineEdit
a = QApplication(sys.argv); w = QLineEdit(); w.setWindowTitle(sys.argv[1]); w.resize(400, 300)
w.textChanged.connect(lambda t: print("text", t.encode().hex(), flush=True)); w.show(); sys.exit(a.exec())
'''


class Compositor:
    def __init__(self, name, env=None):
        self.dir = os.path.join(WORK, name); os.makedirs(self.dir)
        os.environ.update(env or {})
        self.proc, self.rt, self.ctl = toolkits.start_compositor(os.path.abspath(A.compositor), self.dir, 1)

    def ask(self, **req):
        r = self.ctl.ask(req)
        if not r.get("ok"):
            raise RuntimeError(f"{req}: {r}")
        return r

    def key(self, code, state=None, gap=0.03):
        self.ask(cmd="test_key", code=code, **({"state": state} if state else {}))
        time.sleep(gap)

    def chord(self, mod, code):
        self.key(mod, "press"); self.key(code); self.key(mod, "release")

    def stop(self):
        self.proc.terminate()
        try: self.proc.wait(10)
        except subprocess.TimeoutExpired: self.proc.kill()
        for line in open(os.path.join(self.dir, "compositor.log"), errors="replace"):
            if "panic" in line: print("COMPOSITOR", line.strip()[:300], flush=True)


class App:
    """One program's window; `text()` is what arrived in it since `clear()`."""
    def __init__(self, comp, name, title="typed-trial"):
        # (A bystander gets a title of its own.)
        self.comp, self.name, self.value, self.start = comp, name, "", 0
        self.dir = os.path.join(comp.dir, name); os.makedirs(self.dir)
        env = toolkits.client_env(ROOT, comp.rt, ["WAYLAND_DEBUG=client"])
        env["PATH"] = BIN + ":" + env["PATH"]
        for k in ("GTK_IM_MODULE", "QT_IM_MODULE", "XMODIFIERS"): env.pop(k, None)
        self.log = os.path.join(self.dir, "client.log"); err = open(self.log, "w")
        self.out = os.path.join(self.dir, "typed")
        sink = f"stty raw -echo; exec cat > {self.out}"
        if name in ("gtk4", "gtk3", "qt"):
            src = os.path.join(self.dir, "app.py"); open(src, "w").write(QT if name == "qt" else GTK)
            argv = [sys.executable, src] + ([title] if name == "qt" else ["4.0" if name == "gtk4" else "3.0", title])
        elif name == "foot":
            argv = [os.path.join(BIN, "foot"), f"--title={title}", "sh", "-c", sink]
        else:
            raise ValueError(name)
        self.terminal = name == "foot"
        self.p = subprocess.Popen(argv, env=env, stdout=subprocess.PIPE if not self.terminal else err, stderr=err, start_new_session=True)
        if not self.terminal:
            threading.Thread(target=self.read, daemon=True).start()
        if not toolkits.find_window(comp.ctl, title, 60):
            raise RuntimeError("no window: " + open(self.log, errors="replace").read()[-600:])
        time.sleep(2.0)

    def read(self):
        for raw in self.p.stdout:
            m = re.match(r"text ([0-9a-f]*)$", raw.decode(errors="replace").strip())
            if m: self.value = bytes.fromhex(m.group(1)).decode(errors="replace")

    def clear(self):
        if self.terminal:
            self.start = os.path.getsize(self.out)
        else:
            self.comp.chord(CTRL, K["a"]); self.comp.key(BACK); time.sleep(0.3)

    def text(self):
        if self.terminal:
            return open(self.out, "rb").read()[self.start:].decode(errors="replace")
        return self.value

    def events(self, what):
        """How many wl_keyboard events of a kind the program's own log holds."""
        return len(re.findall(r"wl_keyboard[#@]\d+\." + what + r"\(", open(self.log, errors="replace").read()))

    def stop(self):
        toolkits.stop_window(self.p)


def show(s):
    return " ".join(f"{ord(c):X}" if ord(c) > 126 or ord(c) < 33 else c for c in s)


def report(**row):
    print("ROW " + json.dumps(row, ensure_ascii=False), flush=True)
