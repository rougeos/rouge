"""A trial, never lands (T1922, piece 1): real apps in our compositor, with text put into their fields as a typing
method would: unfinished, finished, both at once, and with real keys between, at three speeds.
apps.py --root ROOT --compositor BIN --electron BIN [--only a,b]"""
import argparse, json, os, re, signal, subprocess, sys, tempfile, threading, time
T = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip()
sys.path.insert(0, os.path.join(T, "desktop/compositor/test/toolkits"))
import toolkits  # noqa: E402

ap = argparse.ArgumentParser()
for a in ("--root", "--compositor", "--electron"): ap.add_argument(a, required=True)
ap.add_argument("--only", default="gtk3,gtk4,qt6,firefox,chromium,electron,ours,sdl")
ap.add_argument("--none-only", action="store_true")
ap.add_argument("--sequences", action="store_true")
ap.add_argument("--maps", action="store_true")
ap.add_argument("--marks", action="store_true")
ap.add_argument("--newer")
ap.add_argument("--korean")
ap.add_argument("--after", action="store_true")
A = ap.parse_args()
ROOT = os.path.abspath(A.root); LIB = os.path.join(ROOT, "usr/lib64")
WORK = tempfile.mkdtemp(prefix="t1922-"); FILES = os.environ.get("KIT_JOB_FILES", WORK)
os.environ.update(LC_ALL="C.UTF-8", LANG="C.UTF-8", XKB_DEFAULT_LAYOUT="us,ru", XKB_DEFAULT_VARIANT="intl,", XKB_DEFAULT_OPTIONS="compose:menu,grp:sclk_toggle")
RETURN, TAB, KEY_A, BACK, CTRL = 28, 15, 30, 14, 29
BROWSERS = ("firefox", "chromium", "electron")

GTK = '''import sys, gi
V = sys.argv[1]
gi.require_version("Gtk", V); gi.require_version("Gdk", V)
from gi.repository import Gdk, Gtk
say = lambda what, t: print(what, (t or "").encode().hex(), flush=True)
def on(app):
    w = Gtk.ApplicationWindow(application=app, title="trial"); w.set_default_size(500, 300)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
    f = Gtk.TextView(); f.set_accepts_tab(False); f.set_vexpand(True); b = f.get_buffer()
    b.connect("changed", lambda b: say("text", b.get_text(b.get_start_iter(), b.get_end_iter(), True)))
    f.connect("preedit-changed", lambda f, t: say("shown", t))
    p = Gtk.Entry(); p.set_visibility(False); p.set_input_purpose(Gtk.InputPurpose.PASSWORD)
    p.connect("changed", lambda e: say("password", e.get_text()))
    for x in (f, p): box.append(x) if V == "4.0" else box.add(x)
    w.set_child(box) if V == "4.0" else w.add(box)
    w.present() if V == "4.0" else w.show_all()
    if V == "4.0":
        c = Gtk.EventControllerKey(); c.connect("key-pressed", lambda c, v, k, m: (say("key", Gdk.keyval_name(v)), False)[1]); w.add_controller(c)
    else: w.connect_after("key-press-event", lambda w, e: (say("key", Gdk.keyval_name(e.keyval)), False)[1])
    f.grab_focus()
a = Gtk.Application(application_id="org.rouge.Trial" + V[0]); a.connect("activate", on); a.run([])
'''
QT = '''import sys
from PyQt6.QtWidgets import QApplication, QPlainTextEdit, QLineEdit, QWidget, QVBoxLayout
say = lambda what, t: print(what, t.encode().hex(), flush=True)
class Field(QPlainTextEdit):
    def inputMethodEvent(self, e):
        say("shown", e.preeditString()); super().inputMethodEvent(e)
    def keyPressEvent(self, e):
        say("key", e.text() if e.text().isprintable() and e.text() else hex(e.key())); super().keyPressEvent(e)
a = QApplication(sys.argv); w = QWidget(); w.setWindowTitle("trial"); w.resize(500, 300); l = QVBoxLayout(w)
f = Field(); f.setTabChangesFocus(True); p = QLineEdit(); p.setEchoMode(QLineEdit.EchoMode.Password)
f.textChanged.connect(lambda: say("text", f.toPlainText())); p.textChanged.connect(lambda t: say("password", t))
l.addWidget(f); l.addWidget(p); w.show(); f.setFocus(); sys.exit(a.exec())
'''
SDL = '''import ctypes, time
s = ctypes.CDLL("libSDL2-2.0.so.0"); s.SDL_CreateWindow.restype = ctypes.c_void_p
print("sdl", s.SDL_Init(0x20), flush=True)
w = s.SDL_CreateWindow(b"trial", 0, 0, 500, 300, 0); s.SDL_GetWindowSurface.argtypes = s.SDL_UpdateWindowSurface.argtypes = [ctypes.c_void_p]
s.SDL_GetWindowSurface(w); s.SDL_UpdateWindowSurface(w); e = ctypes.create_string_buffer(128); said = ""
while True:
    while s.SDL_PollEvent(e):
        if int.from_bytes(e.raw[:4], "little") == 0x303: said += e.raw[12:44].split(b"\\0")[0].decode(); print("text", said.encode().hex(), flush=True)
    time.sleep(0.01)
'''
PAGE = b'''<!DOCTYPE html><meta charset="utf-8"><title>trial</title><textarea id=f rows=8 cols=40 autofocus></textarea><br><input id=p type=password><script>
let q = Promise.resolve();
const say = (what, v) => { q = q.then(() => fetch("/" + what, {method: "POST", body: JSON.stringify(v)})); };
const f = document.getElementById("f"), p = document.getElementById("p");
f.addEventListener("input", () => say("text", f.value));
f.addEventListener("keydown", e => say("key", e.key));
for (const k of ["compositionstart", "compositionupdate"]) f.addEventListener(k, e => say("shown", e.data));
f.addEventListener("compositionend", e => say("shown", ""));
p.addEventListener("input", () => say("password", p.value));
setTimeout(() => f.focus(), 300);
</script>'''


class Web(toolkits.PageHandler):
    def do_POST(self):
        self.server.app.hears(self.path[1:], json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        self.send_response(204); self.end_headers()


class App:
    def __init__(self, name, added=True, electron=None, desktop=None, args=()):
        self.name, self.now, self.log_of, self.keys = name, {"text": "", "shown": "", "password": ""}, [], []
        self.dir = os.path.join(WORK, name + ("" if added else "-none") + SUFFIX); os.makedirs(self.dir)
        if A.korean:
            self.beside = os.path.join(self.dir, "engine"); os.mkdir(self.beside)
            for file, text in (("bwrap", open(os.path.join(T, "kit/trial-t1922/open.py")).read()), ("root", os.path.abspath(A.korean))): open(os.path.join(self.beside, file), "w").write(text)
            os.chmod(os.path.join(self.beside, "bwrap"), 0o755)
            os.environ.update(ROUGE_COMPOSITOR_TEST_ENGINE=os.path.join(self.beside, "bwrap"), XDG_DATA_HOME=os.path.join(self.dir, "data"))
        self.comp, self.rt, self.ctl = toolkits.start_compositor(os.path.abspath(A.compositor), self.dir, 1)
        self.ask(cmd="test_typing", added=added); self.text(ask=added)
        env = toolkits.client_env(ROOT, self.rt, ["WAYLAND_DEBUG=client"])
        for k in ("GTK_IM_MODULE", "QT_IM_MODULE", "XMODIFIERS"): env.pop(k, None)
        if desktop: env["XDG_CURRENT_DESKTOP"] = desktop
        self.log = os.path.join(FILES, name + "-client.log"); err = open(self.log, "w")
        cwd, pipe, self.server = self.dir, name not in BROWSERS, None
        src = os.path.join(self.dir, "app.py")
        if name in ("gtk3", "gtk4", "qt6", "sdl"):
            open(src, "w").write({"qt6": QT, "sdl": SDL}.get(name, GTK))
            if name == "sdl": env["SDL_VIDEODRIVER"] = "wayland"
            argv = [sys.executable, src, "4.0" if name == "gtk4" else "3.0"]
        elif name == "ours":
            env.pop("WAYLAND_DEBUG")
            cwd = os.path.join(T, "kit/apps/template")
            argv = ["node", os.path.join(T, "kit/packages/cli/node/cli.mjs"), "start", "--bundle", "dist/trial.mjs"]
        else:
            self.server = s = toolkits.PageServer(("127.0.0.1", 0), Web); s.page, s.app = PAGE, self
            threading.Thread(target=s.serve_forever, daemon=True).start()
            url, prof = f"http://127.0.0.1:{s.server_address[1]}/", os.path.join(self.dir, "profile"); os.makedirs(prof)
            if name == "firefox":
                open(os.path.join(prof, "user.js"), "w").write("".join(f'user_pref("{k}", {toolkits.pref_value(v)});\n' for k, v in toolkits.FIREFOX_PREFS.items()))
                argv = [os.path.join(LIB, "firefox/firefox"), "--no-remote", "--new-instance", "--profile", prof, url]
            elif name == "chromium":
                argv = [os.path.join(LIB, "chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox", "--no-first-run", "--no-default-browser-check",
                        "--disable-background-networking", "--disable-component-update", "--password-store=basic", f"--user-data-dir={prof}", f"--app={url}"]
            else:
                d = os.path.join(self.dir, "app"); os.mkdir(d)
                open(os.path.join(d, "package.json"), "w").write('{"name":"trial","main":"main.js"}')
                open(os.path.join(d, "main.js"), "w").write('const {app,BrowserWindow}=require("electron");app.setPath("userData",%s);app.whenReady().then(()=>{new BrowserWindow({width:500,height:400}).loadURL(%s)});' % (json.dumps(prof), json.dumps(url)))
                argv = [os.path.abspath(electron or A.electron), "--ozone-platform=wayland", "--no-sandbox", "--password-store=basic", d]
        self.p = subprocess.Popen([*argv, *args], env=env, cwd=cwd, stdout=subprocess.PIPE if pipe else err, stderr=subprocess.STDOUT if name == "ours" else err, start_new_session=True)
        if pipe: threading.Thread(target=self.read, daemon=True).start()
        wins = self.until(lambda: [w for w in self.ask(cmd="windows")["windows"] if w.get("mapped")], 60)
        if not wins: raise RuntimeError("no window: " + open(self.log, errors="replace").read()[-600:] + " ".join(self.log_of[-5:]))
        time.sleep(3)
        w = wins[-1]; self.ask(cmd="test_focus", id=w["id"])
        self.win = w; time.sleep(0.5)

    def read(self):
        for raw in self.p.stdout:
            what, _, rest = raw.decode(errors="replace").strip().partition(" ")
            if (what in self.now or what == "key") and re.fullmatch("[0-9a-f]*", rest): self.hears(what, bytes.fromhex(rest).decode(errors="replace"))
            else: self.log_of.append(raw.decode(errors="replace").strip()[:200])

    def hears(self, what, v):
        if what == "key": self.keys.append(v)
        else: self.now[what] = v or ""
    def ask(self, **q):
        r = self.ctl.ask(q)
        if not r.get("ok"): raise RuntimeError(f"{q}: {r}")
        return r
    def text(self, **q): return self.ask(cmd="test_text", **q)
    def field(self): return self.text()["field"]
    def key(self, code, state=None): self.ask(cmd="test_key", code=code, **({"state": state} if state else {}))
    def put(self, finished="", unfinished=""):
        f = self.field()
        n = len(unfinished.encode())
        return bool(f and self.text(field=f["number"], finished=finished, unfinished=unfinished, marked=[n, n] if n else None)["put"])

    def until(self, pred, most=5.0):
        end = time.monotonic() + most
        while time.monotonic() < end:
            v = pred()
            if v: return v
            time.sleep(0.01)

    def settle(self, quiet=0.4, most=8.0):
        end, last, since = time.monotonic() + most, None, time.monotonic()
        while time.monotonic() < end:
            now = dict(self.now)
            if now != last: last, since = now, time.monotonic()
            elif time.monotonic() - since >= quiet: break
            time.sleep(0.02)
        return last

    def clear(self):
        self.key(CTRL, "press"); self.key(KEY_A); self.key(CTRL, "release"); self.key(BACK); self.settle(0.2)

    def stop(self):
        toolkits.stop_window(self.p)
        if self.server: self.server.shutdown()
        self.comp.terminate()
        try: self.comp.wait(10)
        except subprocess.TimeoutExpired: self.comp.kill()
        for line in open(os.path.join(self.dir, "compositor.log"), errors="replace"):
            if "panic" in line: print("COMPOSITOR", line.strip()[:300], flush=True)


def typed(app, gap, words, ret):
    """As a Korean engine gives it: each syllable stands unfinished until the next letter, space or Return."""
    open_ = ""
    for c in words:
        if c == " ": app.put(open_ + " "); open_ = ""
        elif c == "\n": app.put(open_); open_ = ""; app.key(ret)
        else: app.put(open_, c); open_ = c
        time.sleep(gap)
    app.put(open_)


ACUTE, COMPOSE = 40, 127
ACCENTS = (ACUTE, 18, 20, ACUTE, 18, 31, 30, COMPOSE, 24, 46, 48, 57)


def accents(app, row, when, want):
    for gap in (0.04, 0.005, 0):
        wrong = []
        for _ in range(8):
            app.clear()
            for k in ACCENTS: app.key(k); time.sleep(gap)
            got = app.settle()["text"]
            if got != want: wrong.append(got)
        row(f"8 times accents among letters, {when}, {gap * 1000:.0f} ms apart", not wrong, wrong=len(wrong), first=wrong[:2])


def none_added(name):
    """What a person without a typing method has: nothing is offered, and accents are the app's own."""
    rows = {}
    def row(what, ok, **more):
        rows["none: " + what] = ok
        print(f"{'OK ' if ok else 'NO '} {name}, no method added: {what}: " + json.dumps(more, ensure_ascii=False), flush=True)
    app = App(name, added=False)
    try:
        inputs = app.text()["inputs"]
        row("is offered nothing", inputs == 0 and app.field() is None, inputs=inputs)
        accents(app, row, "its own", "\u00e9t\u00e9sa\u00a9b ")
        app.key(TAB); [app.key(k) for k in (ACUTE, 18, 48)]; a = app.settle()
        row("its password field takes an accent", a["password"] == "\u00e9b", seen=a["password"])
    finally: app.stop()
    return rows


def trial(name):
    rows = {}
    def row(what, ok, **more):
        rows[what] = ok
        print(f"{'OK ' if ok else 'NO '} {name}: {what}: " + json.dumps(more, ensure_ascii=False), flush=True)
    app = App(name)
    try:
        if name == "sdl":
            inputs = app.text()["inputs"]; app.key(KEY_A); a = app.settle()
            row("is offered nothing, and types as ever", inputs == 0 and app.field() is None and a["text"] == "a", inputs=inputs, seen=a, says=app.log_of[-3:])
            return rows
        f = app.until(app.field)
        row("says that a field is active", bool(f), field=f)
        if not f:
            lines = [l.strip()[:160] for l in open(app.log, errors="replace") if "text_input" in l]
            print("   its lines on text input:", lines[:12], app.log_of[-5:], flush=True)
            return rows
        web = name in BROWSERS
        app.put(unfinished="하"); a = app.settle(); first = app.field()
        row("says where its caret is, by the first unfinished letter", bool(first and first["caret"]), field=first)
        app.put(unfinished="한"); b = app.settle()
        app.put(finished="한"); c = app.settle()
        if name == "ours": row("unfinished text is no part of the value; finished is", (a["text"], b["text"], c["text"]) == ("", "", "한"), seen=[a, b, c])
        else: row("unfinished text is shown, changed and finished", (a["shown"], b["shown"], c["shown"], c["text"]) == ("하", "한", "", "한"), seen=[a, b, c])
        app.put(finished="글", unfinished="하"); a = app.settle()
        app.put(finished="하"); b = app.settle()
        row("one syllable finished and the next begun, in one", a["text"] in ("한글", "한글하") and (name == "ours" or a["shown"] == "하") and b["text"] == "한글하" and not b["shown"], seen=[a, b])
        app.put(unfinished="가"); app.settle(0.2); app.put(); a = app.settle()
        row("unfinished text is taken back", a["text"] == "한글하" and not a["shown"], seen=a)
        moved = app.field()
        row("the caret moves along, and the field is still the same", bool(moved and moved["number"] == f["number"] and moved["caret"] and first["caret"] and moved["caret"][0] > first["caret"][0]), was=first["caret"], now=moved)
        words = "한글을 빨리 쳐\n본다 그리고\n"
        for gap in (0.04, 0.005, 0):
            wrong = []
            for _ in range(8):
                app.clear(); typed(app, gap, words, RETURN); got = app.settle()["text"]
                if got != words: wrong.append(got)
            row(f"8 times two lines of Korean with real Returns, {gap * 1000:.0f} ms apart", not wrong, wrong=len(wrong), first=wrong[:2])
        row("and the field is still the same", (app.field() or {}).get("number") == f["number"], now=app.field())
        # The small method of the check, with keys: letters are gathered as capitals, two at most.
        app.ask(cmd="test_typing", on=True); app.until(app.field)
        keys, want = "abc de\nf ghi\nk ", "ABC DE\nF GHI\nK "
        codes = dict(zip("abcdefghik \n", (30, 48, 46, 32, 18, 33, 34, 35, 23, 37, 57, RETURN)))
        for gap in (0.04, 0.005, 0):
            wrong = []
            for _ in range(8):
                app.clear()
                for k in keys: app.key(codes[k]); time.sleep(gap)
                got = app.settle()["text"]
                if got != want: wrong.append(got)
            row(f"8 times two lines typed with a method, {gap * 1000:.0f} ms apart", not wrong, wrong=len(wrong), first=wrong[:2])
        for gap in (0.04, 0.005, 0):
            wrong = []
            for _ in range(8):
                app.clear()
                for q in (("a",), (CTRL, "press"), (KEY_A,), (CTRL, "release"), ("b",), (" ",)): app.key(codes.get(q[0], q[0]), *q[1:]); time.sleep(gap)
                got = app.settle()["text"]
                if got != "B ": wrong.append(got)
            row(f"8 times a shortcut in the middle of a word (select all, then typed over), {gap * 1000:.0f} ms apart", not wrong, wrong=len(wrong), first=wrong[:2])
        app.clear(); app.key(codes["a"], "press"); time.sleep(0.9); app.key(codes["a"], "release"); app.key(codes[" "]); a = app.settle()
        row("a letter held for 0.9 s", 5 <= len(a["text"]) <= 12 and set(a["text"].strip()) == {"A"}, seen=a)
        accents(app, row, "with a method on", "\u00e9T\u00e9SA\u00a9B ")
        app.ask(cmd="test_typing", on=False); time.sleep(0.3)
        accents(app, row, "with one added and off", "\u00e9t\u00e9sa\u00a9b ")
        app.text(ask=True); app.until(app.field)
        app.clear()
        app.text(ask=False); time.sleep(0.2); app.text(ask=True); t = time.monotonic(); back = app.until(app.field)
        row("asked no more and asked again, it answers", bool(back), ms=round((time.monotonic() - t) * 1000, 1))
        app.key(KEY_A); a = app.settle(); app.put(finished="한"); app.key(KEY_A); a = app.settle()
        row("a letter by the keyboard before and after", a["text"] == "a한a", seen=a)
        # (Ours says that it has no field at all: nothing is asked there either.)
        app.key(TAB); p = app.until(lambda: (lambda f: f or "no field" if not f or f["secret"] else None)(app.field()))
        is_put = app.put(finished="한"); app.key(KEY_A); a = app.settle()
        row("its password field says so, gets nothing, and takes the keyboard", bool(p) and not is_put and a["password"] == "a", field=p, seen=a["password"])
        app.text(ask=False); time.sleep(0.3); [app.key(k) for k in (ACUTE, 18, 48)]; a = app.settle()
        app.ask(cmd="test_typing", on=True); time.sleep(0.3); asked = app.ask(cmd="test_typing")["asked"]
        [app.key(k) for k in (ACUTE, 18, 48)]; b = app.settle(); now = app.ask(cmd="test_typing")["asked"]
        row("its password field takes an accent, with a method off and on, and nothing is asked", (a["password"], b["password"]) == ("a\u00e9b", "a\u00e9b\u00e9b") and now == asked, seen=[a["password"], b["password"]], asked=now - asked)
    finally:
        app.stop()
    return rows


KEYS = dict(zip("qwertyuiopasdfghjklzxcvbnm \n1.", (*range(16, 26), *range(30, 39), *range(44, 51), 57, 28, 2, 52)))


def korean(name):
    """The real fcitx5 with its Korean method, by keys alone."""
    rows = {}
    def row(what, ok, **more):
        rows[what] = ok
        print(f"{'OK ' if ok else 'NO '} {name}: {what}: " + json.dumps(more, ensure_ascii=False), flush=True)
    app = App(name)
    engine = lambda: app.ask(cmd="test_typing")
    trace = lambda: open(os.path.join(app.beside, "fcitx5.log"), errors="replace").read()
    def types(keys, gap):
        for k in keys:
            if k.isupper(): app.key(42, "press"); app.key(KEYS[k.lower()]); app.key(42, "release")
            elif k == "<": app.key(BACK)
            else: app.key(KEYS[k])
            if gap: time.sleep(gap)
        app.until(lambda: not engine()["is_busy"])
    try:
        t = time.monotonic(); app.ask(cmd="test_typing", on=True, method="korean")
        ready = app.until(lambda: engine()["is_ready"], 6)
        row("fcitx5 is ready", bool(ready), ms=round((time.monotonic() - t) * 1000), now=engine())
        if not ready: print(trace()[-1500:]); return rows
        row("says that a field is active", bool(app.until(app.field)), field=app.field())
        types("g", 0.1); a = app.settle(); types("k", 0.1); b = app.settle(); types("s", 0.1); c = app.settle(); types("<", 0.1); d = app.settle(); types(" ", 0.1); e = app.settle()
        if name == "ours": row("a syllable grows, loses its last letter, and is finished", e["text"] == "\ud558 ", seen=[a, b, c, d, e])
        else: row("a syllable grows, loses its last letter, and is finished", [x["shown"] for x in (a, b, c, d, e)] == ["\u314e", "\ud558", "\ud55c", "\ud558", ""] and e["text"] == "\ud558 ", seen=[a, b, c, d, e])
        for what, keys, want in (("two lines of Korean with Returns", "gksrmfdmf Qkffl cu\nqhsek rmflrh\n", "\ud55c\uae00\uc744 \ube68\ub9ac \uccd0\n\ubcf8\ub2e4 \uadf8\ub9ac\uace0\n"),
                                 ("two sentences on a line", "gksrmf 1. dkssud. qhsek ", "\ud55c\uae00 1. \uc548\ub155. \ubcf8\ub2e4 "),
                                 ("Backspaces in and after syllables", "gks<<<gksrmf<<<<rmf ", "\uae00 ")):
            for gap in (0.04, 0.005, 0):
                wrong = []
                for _ in range(8):
                    app.clear(); types(keys, gap); got = app.settle()["text"]
                    if got != want: wrong.append(got)
                row(f"8 times {what}, {gap * 1000:.0f} ms apart", not wrong, wrong=len(wrong), first=wrong[:2])
        for gap in (0.04, 0.005):
            wrong = []
            for _ in range(8):
                app.clear(); types("gks", gap); app.key(CTRL, "press"); time.sleep(gap); app.key(KEY_A); time.sleep(gap); app.key(CTRL, "release"); time.sleep(gap); types("rmf ", gap); got = app.settle()["text"]
                if got != "\uae00 ": wrong.append(got)
            row(f"8 times a shortcut in the middle of a syllable (select all, then typed over), {gap * 1000:.0f} ms apart", not wrong, wrong=len(wrong), first=wrong[:2])
        # An app that is busy for half a second, and a person who types on.
        wrong, its = [], os.getpgid(app.p.pid)
        for _ in range(8):
            app.clear(); types("gksrmfdmf ", 0.04); app.settle(); os.killpg(its, signal.SIGSTOP)
            try: types("cu\nqhsek\nr", 0.04)
            finally: os.killpg(its, signal.SIGCONT)
            types("mflrh\n", 0.04); got = app.settle(0.8)["text"]
            if got != "\ud55c\uae00\uc744 \uccd0\n\ubcf8\ub2e4\n\uadf8\ub9ac\uace0\n": wrong.append(got)
        row("8 times typed 40 ms apart while the app is busy for 0.4 s", not wrong, wrong=len(wrong), first=wrong[:3])
        # Its end, in the middle of a syllable.
        app.clear(); types("gksrm", 0.04); app.settle(); was = engine()["starts"]
        os.kill(int(open(os.path.join(app.beside, "pids")).read().split()[-1]), signal.SIGKILL)
        app.until(lambda: engine()["starts"] == was + 1 and engine()["is_ready"], 6); types("rmf ", 0.04); a = app.settle()
        row("killed in the middle of a syllable, nothing is lost and it types again", a["text"] == "\ud55c\uadf8\uae00 ", seen=a, now=engine())
        # Passwords.
        app.key(TAB); time.sleep(0.5); before, asked = len(trace()), engine()["asked"]; types("gks1", 0.04); a = app.settle(); more = trace()[before:]
        row("its password field takes the keyboard, and fcitx5 hears of no key in it", a["password"] == "gks1" and engine()["asked"] == asked and "KeyEvent" not in more, seen=a["password"], asked=engine()["asked"] - asked, heard=more.count("KeyEvent"))
        app.key(SHIFT, "press"); app.key(TAB); app.key(SHIFT, "release"); time.sleep(0.5); before = len(trace()); types("g ", 0.04)
        row("(and its trace does say so of the next field's)", "KeyEvent" in trace()[before:], heard=trace()[before:][:300])
        pid = open(os.path.join(app.beside, "pids")).read().split()[-1]
        print("   memory:", {l.split(":")[0]: l.split(":")[1].strip() for l in open(f"/proc/{pid}/status") if l.startswith(("VmPeak", "VmHWM", "Threads"))}, flush=True)
    finally: app.stop()
    return rows


SUFFIX = ""
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "after.py")).read())
T_, E_, B_, ONE, SPACE, GRAVE, ESCAPE, RIGHT, SEMICOLON, OTHER, SHIFT = 20, 18, 48, 2, 57, 41, 1, 106, 39, 70, 42
SEQUENCES = (
    ("dead acute, e, b", (ACUTE, E_, B_)), ("dead acute, t, b", (ACUTE, T_, B_)), ("dead acute, 1, b", (ACUTE, ONE, B_)),
    ("dead acute, space, b", (ACUTE, SPACE, B_)), ("dead acute, dead acute, b", (ACUTE, ACUTE, B_)), ("dead acute, dead grave, e, b", (ACUTE, GRAVE, E_, B_)),
    ("dead acute, Escape, e", (ACUTE, ESCAPE, E_)), ("dead acute, Return, e", (ACUTE, RETURN, E_)), ("dead acute, Backspace, e", (ACUTE, BACK, E_)),
    ("dead acute, Right, e", (ACUTE, RIGHT, E_)), ("Compose, o, t, b", (COMPOSE, 24, T_, B_)), ("Compose, Escape, e", (COMPOSE, ESCAPE, E_)),
    ("Compose, o, Backspace, b", (COMPOSE, 24, BACK, B_)), ("Escape alone, e", (ESCAPE, E_)),
    ("dead acute, 1", (ACUTE, ONE)), ("dead acute, semicolon, b", (ACUTE, SEMICOLON, B_)), ("dead acute, T, b", (ACUTE, -SHIFT, T_, SHIFT, B_)),
    ("dead diaeresis, t, b", (-SHIFT, ACUTE, SHIFT, T_, B_)), ("dead acute, Russian a, b", (ACUTE, OTHER, 33, OTHER, B_)),
    ("dead acute, dead grave, dead acute, e, b", (ACUTE, GRAVE, ACUTE, E_, B_)), ("dead acute, dead grave, t, b", (ACUTE, GRAVE, T_, B_)))


def sequences(name):
    """What each writes for a dead key or Compose that comes to nothing, and which keys its app hears of."""
    def press(app, keys):
        held = set()
        for k in keys:
            if k < 0: held.add(-k); app.key(-k, "press")
            elif k in held: held.remove(k); app.key(k, "release")
            else: app.key(k)
            time.sleep(0.04)
    def all_of(app, when):
        for what, keys in SEQUENCES:
            # Two Escapes first: some leave a sequence open, and the next would begin in it.
            app.key(ESCAPE); app.key(ESCAPE); app.clear(); app.keys.clear()
            before = open(app.log, errors="replace").read().count("\n")
            press(app, keys)
            got = app.settle()
            wire = sum(bool(re.search(r"wl_keyboard[#@]\d+\.key\(.*, 1\)", l)) for l in open(app.log, errors="replace").read().split("\n")[before:])
            print(f"SEQ {name} | {when} | {what} | {json.dumps(got['text'], ensure_ascii=False)} | shown {json.dumps(got['shown'], ensure_ascii=False)} | keys {json.dumps(app.keys, ensure_ascii=False)} | sent {wire}", flush=True)
        app.key(ESCAPE); app.key(ESCAPE); app.clear(); app.key(TAB); time.sleep(0.3)
        for what, keys in SEQUENCES[:3]:
            app.key(CTRL, "press"); app.key(KEY_A); app.key(CTRL, "release"); app.key(BACK); app.settle(0.2)
            press(app, keys); print(f"SEQ {name} | {when} | in its password field: {what} | {json.dumps(app.settle()['password'], ensure_ascii=False)}", flush=True)
        app.key(SHIFT, "press"); app.key(TAB); app.key(SHIFT, "release"); time.sleep(0.3)
    app = App(name, added=False)
    try: all_of(app, "today")
    finally: app.stop()
    app = App(name)
    try:
        app.text(ask=False); time.sleep(0.3); all_of(app, "added, off")
        app.ask(cmd="test_typing", on=True); time.sleep(0.3); all_of(app, "added, on")
    finally: app.stop()


def maps():
    """Which toolkits' files a browser has as it connects (the compositor's line), and later."""
    n = 0
    for name, electron in (("electron", A.electron), ("electron", A.newer), ("chromium", None), ("firefox", None), ("qt6", None), ("gtk4", None)):
        for desktop in ("Rouge", "GNOME"):
            for args in ((), ("--gtk-version=4",)) if name in ("electron", "chromium") else ((),):
                n += 1
                where = f"{name} {'newer ' if electron and electron == A.newer else ''}| {desktop} | {' '.join(args) or '-'}"
                try:
                    app = App(name, electron=electron, desktop=desktop, args=args)
                    inputs = app.text()["inputs"]; its = os.getpgid(app.p.pid); found = {}
                    for pid in (p for p in os.listdir("/proc") if p.isdigit()):
                        try:
                            if os.getpgid(int(pid)) != its: continue
                            files = {l.rsplit("/", 1)[-1].strip() for l in open(f"/proc/{pid}/maps") if "/" in l}
                        except OSError: continue
                        marks = sorted(f for f in files if re.match(r"libgtk-|libgdk-|libQt6WaylandClient|chrome_100|libxul|libSDL|libdecor|libffmpeg", f))
                        if marks: found[pid] = marks
                    app.stop()
                    log = open(os.path.join(app.dir, "compositor.log"), errors="replace").read()
                    print(f"MAPS {where} | inputs {inputs} | later {list(found.values())[:3]}", flush=True)
                    for l in log.splitlines():
                        if "CONNECTS" in l: print("     as it connects:", ", ".join(re.findall(r"(\w+): true", l)) or "no mark", "|", l[l.index("CONNECTS"):][-60:], flush=True)
                except Exception as e: print(f"MAPS {where} | broke: {type(e).__name__}: {str(e)[:300]}", flush=True)
                finally: os.rename(os.path.join(WORK, name), os.path.join(WORK, f"{name}-{n}"))


DEAD = """grave acute circumflex tilde macron breve abovedot diaeresis hook abovering doubleacute caron aboveverticalline doublegrave
invertedbreve abovecomma abovereversedcomma horn belowdot belowdiaeresis belowring belowcomma cedilla ogonek belowverticalline belowcircumflex
belowbreve belowtilde belowmacron lowline stroke longsolidusoverlay iota voiced_sound semivoiced_sound currency greek""".split()


def marks():
    """What GTK 4 writes by itself for every dead key before letters, alone and two at a time, and what we write for it."""
    rows = {"AE": (2, 13), "AD": (16, 27), "AC": (31, 40), "AB": (44, 50)}
    first = {"AE": 1, "AD": 1, "AC": 2, "AB": 1}
    places = [(code, f"<{r}{first[r] + code - a:02}>") for r, (a, b) in rows.items() for code in range(a, b + 1)]
    assert len(places) >= len(DEAD), (len(places), len(DEAD))
    codes = {name: code for name, (code, _) in zip(DEAD, places)}
    folder = os.path.join(WORK, "xkb"); os.makedirs(os.path.join(folder, "symbols"))
    keys = [f"key {place} {{ [ dead_{name} ] }};" for name, (_, place) in zip(DEAD, places)] + ["key <AB06> { [ o ] };", "key <AB07> { [ u ] };", "key <AB08> { [ e ] };", "key <AB09> { [ Cyrillic_hardsign ] };", "key <AB10> { [ q ] };"]
    with open(os.path.join(folder, "symbols", "trialdead"), "w") as f:
        f.write('default partial alphanumeric_keys\nxkb_symbols "basic" {\n include "us(basic)"\n name[Group1]="Trial";\n' + "\n".join(keys) + "\n};\n")
    os.environ.update(XKB_CONFIG_EXTRA_PATH=folder, XKB_DEFAULT_LAYOUT="trialdead", XKB_DEFAULT_VARIANT="", XKB_DEFAULT_OPTIONS="")
    e, hard, q = 51, 52, 53
    both = [(a, b) for a in ("circumflex", "breve", "horn") for b in ("acute", "grave", "hook", "tilde", "belowdot")] + [(a, b) for a in ("diaeresis", "macron", "tilde") for b in ("acute", "grave", "macron", "caron", "diaeresis") if a != b]
    rows = [((d,), l) for d in DEAD for l in ("e", "hard", "q")] + [((a, b), l) for a, b in zip(DEAD, DEAD[1:]) for l in ("e", "q")]
    rows += [(pair, l) for a, b in both for pair in ((a, b), (b, a)) for l in ("a", "e", "o", "u")]
    letters = {"e": e, "hard": hard, "q": q, "a": KEY_A, "o": 49, "u": 50}
    out = {}
    for when, added in (("itself", False), ("ours", True)):
        app = App("gtk4", added=added)
        try:
            if added: app.text(ask=False); time.sleep(0.3)
            for dead, letter in rows:
                app.key(ESCAPE); app.key(ESCAPE); app.clear()
                for k in [codes[d] for d in dead] + [letters[letter]]: app.key(k); time.sleep(0.02)
                out[when, dead, letter] = app.settle(0.25)["text"]
        finally: app.stop()
    same = 0
    for dead, letter in rows:
        a, b = out["itself", dead, letter], out["ours", dead, letter]
        same += a == b
        print(f"MARK {'same' if a == b else 'OTHER'} | {' '.join(dead)}, {letter} | itself {' '.join(f'{ord(c):04X}' for c in a) or '-'} | ours {' '.join(f'{ord(c):04X}' for c in b) or '-'}", flush=True)
    print(f"== marks: {same} of {len(rows)} the same", flush=True)


if A.sequences or A.maps:
    broke = 0
    if A.marks: marks(); os.environ.update(XKB_DEFAULT_LAYOUT="us,ru", XKB_DEFAULT_VARIANT="intl,", XKB_DEFAULT_OPTIONS="compose:menu,grp:sclk_toggle"); [os.rename(os.path.join(WORK, d), os.path.join(WORK, d + "-marks")) for d in ("gtk4", "gtk4-none")]
    if A.maps: maps()
    for name in A.only.split(",") if A.sequences else ():
        try: sequences(name)
        except Exception as e: broke += 1; print(f"SEQ {name} | broke: {type(e).__name__}: {e}", flush=True)
    print(f"== measured, {broke} broke"); sys.exit(bool(broke))
ends = {}
for name in A.only.split(","):
    try:
        ends[name] = after(name) if A.after else korean(name) if A.korean else {} if A.none_only else trial(name)
        if not A.korean and name != "sdl": ends[name] = {**ends[name], **none_added(name)}
    except Exception as e: ends[name] = None; print(f"NO  {name}: broke: {type(e).__name__}: {e}", flush=True)
print("== " + "; ".join(f"{n}: " + ("broke" if r is None else f"{sum(r.values())} of {len(r)}") for n, r in ends.items()))
sys.exit(any(r is None or not all(r.values()) for r in ends.values()))
