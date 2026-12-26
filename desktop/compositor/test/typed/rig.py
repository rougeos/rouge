"""TRIAL ONLY (T1594): a compositor, the programs typed into, and how each is read back."""
import argparse, html, json, os, re, shutil, signal, subprocess, sys, tempfile, threading, time
HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "toolkits"); sys.path.insert(0, HERE)
import toolkits  # noqa: E402

ap = argparse.ArgumentParser(); ap.add_argument("--root", required=True); ap.add_argument("--compositor", required=True); ap.add_argument("--only", default=""); ap.add_argument("--electron", default=""); ap.add_argument("--cases", default="")
A = ap.parse_args(); A.chromium_flags = []; ROOT = os.path.abspath(A.root); LIB = os.path.join(ROOT, "usr/lib64"); BIN = os.path.join(ROOT, "usr/bin")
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


PAGE = b'''<!DOCTYPE html><meta charset="utf-8"><title>typed-trial</title><input id=f autofocus><script>
let q = Promise.resolve();
const say = (path, v) => { q = q.then(() => fetch(path, {method: "POST", body: JSON.stringify(v)})); };
const f = document.getElementById("f");
f.addEventListener("input", () => say("/text", f.value));
addEventListener("keydown", e => say("/key", [e.key, e.code, e.keyCode]));
setTimeout(() => f.focus(), 300);
</script>'''


class Web(toolkits.PageHandler):
    def do_POST(self):
        v = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        if self.path == "/text": self.server.app.value = v
        else: self.server.app.keys.append(v)
        self.send_response(204); self.end_headers()


# SDL2 and SDL3 by hand: what a game is told of each key, and the text.
PROBE = '''import ctypes as c, sys, time
V = int(sys.argv[1])
s = c.CDLL("libSDL%s.so.0" % ("2-2.0" if V == 2 else "3"))
s.SDL_CreateWindow.restype = c.c_void_p; s.SDL_CreateRenderer.restype = c.c_void_p
s.SDL_Init(0x20)
if V == 2:
    w = s.SDL_CreateWindow(b"typed-trial", 0, 0, 400, 300, 4)
    r = s.SDL_CreateRenderer(c.c_void_p(w), -1, 0); s.SDL_StartTextInput()
else:
    w = s.SDL_CreateWindow(b"typed-trial", 400, 300, c.c_uint64(0))
    r = s.SDL_CreateRenderer(c.c_void_p(w), None); s.SDL_StartTextInput(c.c_void_p(w))
e = c.create_string_buffer(256)
u32 = lambda o: int.from_bytes(e.raw[o:o + 4], "little")
while True:
    while s.SDL_PollEvent(e):
        t = u32(0)
        if t == 0x300:
            print("key", u32(16) if V == 2 else u32(24), u32(20) if V == 2 else u32(28), flush=True)
        elif t == 0x303:
            raw = e.raw[12:44].split(b"\\0")[0] if V == 2 else c.string_at(int.from_bytes(e.raw[24:32], "little"))
            print("add", raw.hex(), flush=True)
    s.SDL_RenderClear(c.c_void_p(r)); s.SDL_RenderPresent(c.c_void_p(r)); time.sleep(0.01)
'''

TERMINALS = {
    "foot": lambda sink: [os.path.join(BIN, "foot"), "sh", "-c", sink],
    "alacritty": lambda sink: [os.path.join(BIN, "alacritty"), "-e", "sh", "-c", sink],
    "kitty": lambda sink: [os.path.join(BIN, "kitty"), "--config", "NONE", "sh", "-c", sink],
    "konsole": lambda sink: [os.path.join(BIN, "konsole"), "--separate", "-e", "sh", "-c", sink],
    "ptyxis": lambda sink: [os.path.join(BIN, "ptyxis"), "--standalone", "--", "sh", "-c", sink],
    "xfce4-terminal": lambda sink: [os.path.join(BIN, "xfce4-terminal"), "--disable-server", "-x", "sh", "-c", sink],
}
ENTRIES = ("gtk4", "gtk3", "qt")
BROWSERS = ("firefox", "chromium", "electron")
FODT = '''<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
<office:body><office:text><text:p/></office:text></office:body></office:document>
'''


def windows(comp):
    return {w["id"] for w in comp.ctl.ask({"cmd": "windows"}).get("windows", []) if w.get("mapped")}


class App:
    """One program's window; `text()` is what arrived in it since `clear()`."""
    def __init__(self, comp, name, title="typed-trial"):
        self.comp, self.name, self.value, self.start, self.keys, self.server = comp, name, "", 0, [], None
        self.dir = os.path.join(comp.dir, name + "-" + title); os.makedirs(self.dir)
        env = toolkits.client_env(ROOT, comp.rt, ["WAYLAND_DEBUG=client"])
        env["PATH"] = BIN + ":" + env["PATH"]
        for k in ("GTK_IM_MODULE", "QT_IM_MODULE", "XMODIFIERS"): env.pop(k, None)
        self.log = os.path.join(self.dir, "client.log"); err = open(self.log, "w")
        self.out = os.path.join(self.dir, "typed")
        cwd, pipe = self.dir, True
        self.terminal = name in TERMINALS
        before = windows(comp)
        if name in ENTRIES:
            src = os.path.join(self.dir, "app.py"); open(src, "w").write(QT if name == "qt" else GTK)
            argv = [sys.executable, src] + ([title] if name == "qt" else ["4.0" if name == "gtk4" else "3.0", title])
        elif name in ("sdl2", "sdl3"):
            src = os.path.join(self.dir, "probe.py"); open(src, "w").write(PROBE)
            env["SDL_VIDEODRIVER"] = env["SDL_VIDEO_DRIVER"] = "wayland"
            argv = [sys.executable, src, name[-1]]
        elif name == "libreoffice":
            pipe, self.doc = False, os.path.join(self.dir, "a.fodt")
            open(self.doc, "w").write(FODT)
            argv = [os.path.join(LIB, "libreoffice/program/soffice.bin"), "--writer", "--norestore", "--nologo", f"-env:UserInstallation=file://{self.dir}/lo", self.doc]
        elif name == "kit":
            env.pop("WAYLAND_DEBUG")
            cwd = os.path.abspath("kit/apps/template")
            argv = ["node", os.path.abspath("kit/packages/cli/node/cli.mjs"), "start", "--bundle", "dist/typed.mjs"]
        elif self.terminal:
            argv, pipe = TERMINALS[name](f"stty raw -echo; exec cat > {self.out}"), False
        elif name in BROWSERS:
            pipe = False
            self.server = s = toolkits.PageServer(("127.0.0.1", 0), Web); s.page, s.app = PAGE, self
            threading.Thread(target=s.serve_forever, daemon=True).start()
            url, prof = f"http://127.0.0.1:{s.server_address[1]}/", os.path.join(self.dir, "profile"); os.makedirs(prof)
            if name == "firefox":
                open(os.path.join(prof, "user.js"), "w").write("".join(f'user_pref("{k}", {toolkits.pref_value(v)});\n' for k, v in toolkits.FIREFOX_PREFS.items()))
                argv = [os.path.join(LIB, "firefox/firefox"), "--no-remote", "--new-instance", "--profile", prof, url]
            elif name == "chromium":
                argv = [os.path.join(LIB, "chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox", "--no-first-run", "--no-default-browser-check",
                        "--disable-background-networking", "--disable-component-update", "--password-store=basic", f"--user-data-dir={prof}", f"--app={url}"] + A.chromium_flags
            else:
                d = os.path.join(self.dir, "app"); os.mkdir(d)
                open(os.path.join(d, "package.json"), "w").write('{"name":"typed-trial","main":"main.js"}')
                open(os.path.join(d, "main.js"), "w").write('const {app,BrowserWindow}=require("electron");app.setPath("userData",%s);app.whenReady().then(()=>{new BrowserWindow({width:400,height:300}).loadURL(%s)});' % (json.dumps(prof), json.dumps(url)))
                argv = [os.path.abspath(A.electron), "--ozone-platform=wayland", "--no-sandbox", "--password-store=basic"] + A.chromium_flags + [d]
        else:
            raise ValueError(name)
        if name == "libreoffice":
            argv = ["sh", "-c", '"$@" || "$@"', "sh"] + argv
        elif name == "ptyxis" and shutil.which("dbus-run-session"):
            argv = ["dbus-run-session", "--"] + argv
        self.said = []
        self.p = subprocess.Popen(argv, env=env, cwd=cwd, stdout=subprocess.PIPE if pipe else err,
                                  stderr=subprocess.STDOUT if name == "kit" else err, start_new_session=True)
        if pipe:
            threading.Thread(target=self.read, daemon=True).start()
        end = time.monotonic() + 60
        while not windows(comp) - before:
            if time.monotonic() > end or self.p.poll() is not None:
                self.stop()
                raise RuntimeError("no window: " + open(self.log, errors="replace").read()[-600:])
            time.sleep(0.2)
        new = max(windows(comp) - before)
        time.sleep(3.0 if name in BROWSERS or name == "kit" else 2.0)
        # A window that opens beside another is not given the keyboard: here it is.
        comp.ask(cmd="test_focus", id=new); time.sleep(0.5)

    def read(self):
        for raw in self.p.stdout:
            if self.name == "kit": self.said.append(raw.decode(errors="replace").rstrip()[:200])
            word, _, rest = raw.decode(errors="replace").strip().partition(" ")
            if word == "key":
                self.keys.append(rest.split())
            elif word in ("text", "add") and re.fullmatch("[0-9a-f]*", rest):
                t = bytes.fromhex(rest).decode(errors="replace")
                self.value = t if word == "text" else self.value + t

    def clear(self):
        self.keys.clear()
        if self.terminal:
            self.start = os.path.getsize(self.out)
        elif self.name in ("sdl2", "sdl3"):
            self.value = ""
        else:
            self.comp.chord(CTRL, K["a"]); self.comp.key(BACK); time.sleep(0.3); self.keys.clear()

    def text(self):
        if self.name == "libreoffice":
            # Read by saving: the file is the only way back.
            self.comp.chord(CTRL, K["s"]); time.sleep(0.8)
            body = open(self.doc, errors="replace").read().split("<office:text", 1)[-1]
            return html.unescape("".join(re.sub("<[^>]*>", "", m) for m in re.findall(r"<text:p[^>/]*>(.*?)</text:p>", body, re.S)))
        if self.terminal:
            try: return open(self.out, "rb").read()[self.start:].decode(errors="replace")
            except OSError: return ""
        return self.value

    def settle(self, quiet=0.4, most=8.0):
        """The text once it has stood still for `quiet` seconds."""
        end, last, since = time.monotonic() + most, None, time.monotonic()
        while time.monotonic() < end:
            now = self.text()
            if now != last: last, since = now, time.monotonic()
            elif time.monotonic() - since >= quiet: break
            time.sleep(0.05)
        return last

    def events(self, what):
        """How many wl_keyboard events of a kind the program's own log holds."""
        return len(re.findall(r"wl_keyboard[#@]\d+\." + what + r"\(", open(self.log, errors="replace").read()))

    def stop(self):
        toolkits.stop_window(self.p)
        if self.server: self.server.shutdown()


def show(s):
    return " ".join(f"{ord(c):X}" if ord(c) > 126 or ord(c) < 33 else c for c in s)


def report(**row):
    print("ROW " + json.dumps(row, ensure_ascii=False), flush=True)
