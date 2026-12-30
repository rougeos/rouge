"""A trial, never lands (T2693): text input offered to everybody, and a held letter's accent put in place of it.
trial.py --app NAME --root ROOT --compositor BIN [--electron BIN] [--parts type,order,cost,told,hold]
Every word typed here is the trial's own: its output is public."""
import argparse, json, os, re, signal, statistics, subprocess, sys, tempfile, threading, time
T = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip()
sys.path.insert(0, os.path.join(T, "desktop/compositor/test/toolkits"))
import toolkits  # noqa: E402

ap = argparse.ArgumentParser()
for a in ("--app", "--root", "--compositor"): ap.add_argument(a, required=True)
ap.add_argument("--electron"); ap.add_argument("--modes"); ap.add_argument("--stall-only", action="store_true"); ap.add_argument("--hows", default="delete,backspace,backspace later,preedit"); ap.add_argument("--parts", default="type,order,cost,told,hold"); ap.add_argument("--tries", type=int, default=50)
A = ap.parse_args()
ROOT = os.path.abspath(A.root); LIB = os.path.join(ROOT, "usr/lib64"); PARTS = A.parts.split(",")
WORK = tempfile.mkdtemp(prefix="t2693-"); FILES = os.environ.get("KIT_JOB_FILES", WORK)
os.environ.update(LC_ALL="C.UTF-8", LANG="C.UTF-8", XKB_DEFAULT_LAYOUT="us", XKB_DEFAULT_VARIANT="intl", XKB_DEFAULT_OPTIONS="compose:menu")

TERMINALS = ("xfce4-terminal", "konsole", "kgx", "foot", "alacritty", "kitty")
UNKNOWN = ("foot", "alacritty", "kitty", "sdl")
BROWSERS = ("firefox", "chromium", "electron")
APP = A.app
K = dict(zip("qwertyuiop", range(16, 26)))
K.update(zip("asdfghjkl", range(30, 39))); K.update(zip("zxcvbnm", range(44, 51)))
K.update({" ": 57, "1": 2, "\n": 28})
ACUTE, COMPOSE, BACK, TAB, CTRL, SHIFT, ALTGR, LEFT, RETURN = 40, 127, 14, 15, 29, 42, 100, 105, 28
ACCENTS = (ACUTE, 18, 20, ACUTE, 18, 31, 30, COMPOSE, 24, 46, 48, 57)
ACCENTED = "\u00e9t\u00e9sa\u00a9b "

GTK = '''import sys, gi
V = sys.argv[1]
gi.require_version("Gtk", V)
from gi.repository import Gtk
say = lambda what, t: print(what, (t or "").encode().hex(), flush=True)
def on(app):
    w = Gtk.ApplicationWindow(application=app, title="trial"); w.set_default_size(500, 300)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
    f = Gtk.TextView(); f.set_accepts_tab(False); f.set_vexpand(True); b = f.get_buffer()
    if V == "4.0": b.set_enable_undo(True)
    b.connect("changed", lambda b: say("text", b.get_text(b.get_start_iter(), b.get_end_iter(), True)))
    p = Gtk.Entry(); p.set_visibility(False); p.set_input_purpose(Gtk.InputPurpose.PASSWORD)
    p.connect("changed", lambda e: say("password", e.get_text()))
    e = Gtk.Entry(); e.connect("changed", lambda e: say("line", e.get_text()))
    for x in (f, p, e): box.append(x) if V == "4.0" else box.add(x)
    w.set_child(box) if V == "4.0" else w.add(box)
    w.present() if V == "4.0" else w.show_all()
    f.grab_focus()
a = Gtk.Application(application_id="org.rouge.Trial" + V[0]); a.connect("activate", on); a.run([])
'''
QT = '''import sys
from PyQt6.QtWidgets import QApplication, QPlainTextEdit, QLineEdit, QWidget, QVBoxLayout
say = lambda what, t: print(what, t.encode().hex(), flush=True)
a = QApplication(sys.argv); w = QWidget(); w.setWindowTitle("trial"); w.resize(500, 300); l = QVBoxLayout(w)
f = QPlainTextEdit(); f.setTabChangesFocus(True); p = QLineEdit(); p.setEchoMode(QLineEdit.EchoMode.Password); e = QLineEdit()
f.textChanged.connect(lambda: say("text", f.toPlainText())); p.textChanged.connect(lambda t: say("password", t)); e.textChanged.connect(lambda t: say("line", t))
l.addWidget(f); l.addWidget(p); l.addWidget(e); w.show(); f.setFocus(); sys.exit(a.exec())
'''
SDL = '''import ctypes, time
s = ctypes.CDLL("libSDL2-2.0.so.0"); s.SDL_CreateWindow.restype = ctypes.c_void_p
s.SDL_Init(0x20)
w = s.SDL_CreateWindow(b"trial", 0, 0, 500, 300, 0); s.SDL_GetWindowSurface.argtypes = s.SDL_UpdateWindowSurface.argtypes = [ctypes.c_void_p]
s.SDL_GetWindowSurface(w); s.SDL_UpdateWindowSurface(w); e = ctypes.create_string_buffer(128); said = ""
while True:
    while s.SDL_PollEvent(e):
        kind = int.from_bytes(e.raw[:4], "little")
        if kind == 0x303: said += e.raw[12:44].split(b"\\0")[0].decode(); print("text", said.encode().hex(), flush=True)
        if kind == 0x300: print("keydown", "00", flush=True)
    time.sleep(0.01)
'''
# f: a plain box; p: a password; ac: a box that completes a word and selects what it added; own: an editor that
# makes its own text from keydown; bi: one that makes it from beforeinput.
PAGE = b'''<!DOCTYPE html><meta charset="utf-8"><title>trial</title>
<textarea id=f rows=4 cols=40 autofocus></textarea><br><input id=p type=password><br><input id=ac><br>
<textarea id=own rows=3 cols=40></textarea><br><textarea id=bi rows=3 cols=40></textarea><script>
let q = Promise.resolve();
const say = (what, v) => { q = q.then(() => fetch("/" + what, {method: "POST", body: JSON.stringify(v)})); };
const $ = id => document.getElementById(id), f = $("f"), p = $("p"), ac = $("ac"), own = $("own"), bi = $("bi");
f.addEventListener("input", () => say("text", f.value));
for (const x of [f, own]) x.addEventListener("keydown", e => say("keydown", e.key + (e.isComposing ? " composing" : "")));
p.addEventListener("input", () => say("password", p.value));
const WORD = "cafeteria";
ac.addEventListener("input", e => { const v = ac.value; if (e.inputType === "insertText" && v.length > 1 && WORD.startsWith(v)) { ac.value = WORD; ac.setSelectionRange(v.length, WORD.length); } say("ac", ac.value); });
const tell = (el, what, m) => { el.value = m.v; el.setSelectionRange(m.a, m.b); say(what, m.v); };
const put = (m, t) => { m.v = m.v.slice(0, m.a) + t + m.v.slice(m.b); m.a = m.b = m.a + t.length; };
const om = {v: "", a: 0, b: 0};
own.addEventListener("keydown", e => {
  om.a = own.selectionStart; om.b = own.selectionEnd;
  if ((e.ctrlKey && e.key === "a")) { e.preventDefault(); om.a = 0; om.b = om.v.length; }
  else if (e.ctrlKey || e.metaKey) return;
  else if (e.key === "Backspace") { e.preventDefault(); if (om.a === om.b && om.a > 0) om.a--; put(om, ""); }
  else if (e.key.length === 1) { e.preventDefault(); put(om, e.key); }
  else return;
  tell(own, "own", om);
});
own.addEventListener("input", () => { say("ownraw", own.value); });
const bm = {v: "", a: 0, b: 0};
bi.addEventListener("beforeinput", e => {
  bm.a = bi.selectionStart; bm.b = bi.selectionEnd;
  if (e.inputType === "insertText") { e.preventDefault(); put(bm, e.data); }
  else if (e.inputType === "deleteContentBackward") { e.preventDefault(); if (bm.a === bm.b && bm.a > 0) bm.a--; put(bm, ""); }
  else return;
  tell(bi, "bi", bm);
});
setTimeout(() => f.focus(), 300);
</script>'''
UNO = '''import sys, time, uno
from com.sun.star.beans import PropertyValue
local = uno.getComponentContext()
resolver = local.ServiceManager.createInstanceWithContext("com.sun.star.bridge.UnoUrlResolver", local)
for _ in range(100):
    try: ctx = resolver.resolve("uno:pipe,name=t2693;urp;StarOffice.ComponentContext"); break
    except Exception: time.sleep(0.2)
smgr = ctx.ServiceManager
def config(path, **values):
    provider = smgr.createInstanceWithContext("com.sun.star.configuration.ConfigurationProvider", ctx)
    node = PropertyValue(); node.Name = "nodepath"; node.Value = path
    access = provider.createInstanceWithArguments("com.sun.star.configuration.ConfigurationUpdateAccess", (node,))
    for k, v in values.items():
        try: access.setPropertyValue(k, v)
        except Exception as e: sys.stderr.write("trial: setting not made: %s %s\n" % (k, type(e).__name__))
    access.commitChanges()
config("/org.openoffice.Office.Writer/AutoFunction/Format/Option", UseReplacementTable=False, TwoCapitalsAtStart=False, CapitalAtStartSentence=False, ChangeUnderlineWeight=False, SetInetAttribute=False, ChangeOrdinalNumber=False, ChangeDash=False, AddNonBreakingSpace=False)
config("/org.openoffice.Office.Writer/AutoFunction/Format/ByInput", Enable=False)
config("/org.openoffice.Office.Common/AutoCorrect", ReplaceSingleQuote=False, ReplaceDoubleQuote=False)
desktop = smgr.createInstanceWithContext("com.sun.star.frame.Desktop", ctx)
last = None
while True:
    try:
        now = desktop.getCurrentComponent().Text.String
    except Exception: now = None
    if now is not None and now != last: print("text", now.encode().hex(), flush=True); last = now
    time.sleep(0.01)
'''


# A line that completes a word by itself and selects what it added.
COMPLETE = {"gtk3-complete": '''import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
say = lambda t: print("text", t.encode().hex(), flush=True)
w = Gtk.Window(); e = Gtk.Entry(); c = Gtk.EntryCompletion(); m = Gtk.ListStore(str); m.append(["cafeteria"])
c.set_model(m); c.set_text_column(0); c.set_inline_completion(True); c.set_popup_completion(False); e.set_completion(c)
e.connect("changed", lambda e: say(e.get_text())); w.add(e); w.show_all(); w.connect("destroy", Gtk.main_quit); Gtk.main()
''', "qt6-complete": '''import sys
from PyQt6.QtWidgets import QApplication, QLineEdit, QCompleter
a = QApplication(sys.argv); e = QLineEdit(); c = QCompleter(["cafeteria"]); c.setCompletionMode(QCompleter.CompletionMode.InlineCompletion); e.setCompleter(c)
e.textChanged.connect(lambda t: print("text", t.encode().hex(), flush=True)); e.resize(400, 40); e.show(); sys.exit(a.exec())
'''}
# Editors whose commands are letters.
EDITORS = ("gvim", "kate", "gnome-text-editor")


class Web(toolkits.PageHandler):
    def do_POST(self):
        self.server.app.hears(self.path[1:], json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        self.send_response(204); self.end_headers()


class App:
    def __init__(self, mode):
        self.mode, self.now, self.news = mode, {}, threading.Condition()
        self.keydowns = []
        self.dir = os.path.join(WORK, f"{APP}-{mode}"); os.makedirs(self.dir)
        offer = {"all": "all", "any": "any", "keys": "keys"}.get(mode)
        if offer: os.environ["ROUGE_COMPOSITOR_TEST_OFFER"] = offer
        else: os.environ.pop("ROUGE_COMPOSITOR_TEST_OFFER", None)
        self.comp, self.rt, self.ctl = toolkits.start_compositor(os.path.abspath(A.compositor), self.dir, 1)
        self.ask(cmd="test_typing", added=mode != "none")
        env = toolkits.client_env(ROOT, self.rt, ["WAYLAND_DEBUG=client"])
        for k in ("GTK_IM_MODULE", "QT_IM_MODULE", "XMODIFIERS"): env.pop(k, None)
        self.log = os.path.join(self.dir, "client.log"); err = open(self.log, "w")
        cwd, pipe, self.server, self.out = self.dir, APP not in BROWSERS, None, None
        src = os.path.join(self.dir, "app.py")
        if APP in ("gtk3", "gtk4", "qt6", "sdl"):
            open(src, "w").write({"qt6": QT, "sdl": SDL}.get(APP, GTK))
            if APP == "sdl": env["SDL_VIDEODRIVER"] = "wayland"
            argv = [sys.executable, src, "4.0" if APP == "gtk4" else "3.0"]
        elif APP in COMPLETE:
            open(src, "w").write(COMPLETE[APP]); argv = [sys.executable, src]
        elif APP in EDITORS:
            pipe = False
            self.file = os.path.join(self.dir, "words.txt"); open(self.file, "w").write("one\ntwo\nthree\n")
            bin_ = os.path.join(ROOT, "usr/bin", APP)
            conf = os.path.join(self.dir, "config"); os.makedirs(os.path.join(conf, "glib-2.0/settings"))
            env.update(XDG_CONFIG_HOME=conf, XDG_DATA_HOME=os.path.join(self.dir, "data"), GSETTINGS_BACKEND="keyfile")
            open(os.path.join(conf, "katerc"), "w").write("[KTextEditor View]\nInput Mode=1\n\n[General]\nShow welcome view for new window=false\n")
            open(os.path.join(conf, "glib-2.0/settings/keyfile"), "w").write("[org/gnome/TextEditor]\nkeybindings='vim'\nrestore-session=false\n")
            if APP == "gvim":
                env["VIMRUNTIME"] = next(os.path.join(ROOT, "usr/share/vim", d) for d in os.listdir(os.path.join(ROOT, "usr/share/vim")) if d.startswith("vim9"))
                argv = [bin_, "-f", "-u", "NONE", "-N", self.file]
            else:
                argv = [bin_, "--standalone", self.file] if APP == "gnome-text-editor" else [bin_, "-n", self.file]
        elif APP == "ours":
            cwd = os.path.join(T, "kit/apps/template")
            argv = ["node", os.path.join(T, "kit/packages/cli/node/cli.mjs"), "start", "--bundle", "dist/trial.mjs"]
        elif APP in TERMINALS:
            pipe = False
            self.out = os.path.join(self.dir, "typed")
            sh = os.path.join(self.dir, "cat.sh"); open(sh, "w").write(f"#!/bin/sh\nstty iutf8\nexec cat >> {self.out}\n"); os.chmod(sh, 0o755)
            bin_ = os.path.join(ROOT, "usr/bin", APP)
            argv = {"xfce4-terminal": [bin_, "--disable-server", "-x", sh], "konsole": [bin_, "-e", sh], "kgx": [bin_, "-e", sh],
                    "foot": [bin_, sh], "alacritty": [bin_, "-e", sh], "kitty": [bin_, sh]}[APP]
            env["SHELL"] = "/bin/sh"
            if APP in ("alacritty", "kitty"): env["LIBGL_ALWAYS_SOFTWARE"] = "1"
        elif APP == "office":
            pipe = False
            prog = os.path.join(LIB, "libreoffice/program")
            env.update(SAL_USE_VCLPLUGIN="gtk3", URE_BOOTSTRAP=f"vnd.sun.star.pathname:{prog}/fundamentalrc")
            env["LD_LIBRARY_PATH"] += ":" + prog
            env["PYTHONPATH"] += ":" + prog
            argv = [os.path.join(prog, "soffice"), "--writer", "--norestore", "--nologo", "--nofirststartwizard",
                    f"-env:UserInstallation=file://{self.dir}/profile", "--accept=pipe,name=t2693;urp;"]
        else:
            self.server = s = toolkits.PageServer(("127.0.0.1", 0), Web); s.page, s.app = PAGE, self
            threading.Thread(target=s.serve_forever, daemon=True).start()
            url, prof = f"http://127.0.0.1:{s.server_address[1]}/", os.path.join(self.dir, "profile"); os.makedirs(prof)
            if APP == "firefox":
                open(os.path.join(prof, "user.js"), "w").write("".join(f'user_pref("{k}", {toolkits.pref_value(v)});\n' for k, v in toolkits.FIREFOX_PREFS.items()))
                argv = [os.path.join(LIB, "firefox/firefox"), "--no-remote", "--new-instance", "--profile", prof, url]
            elif APP == "chromium":
                argv = [os.path.join(LIB, "chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox", "--no-first-run", "--no-default-browser-check",
                        "--disable-background-networking", "--disable-component-update", "--password-store=basic", f"--user-data-dir={prof}", f"--app={url}"]
            else:
                d = os.path.join(self.dir, "app"); os.mkdir(d)
                open(os.path.join(d, "package.json"), "w").write('{"name":"trial","main":"main.js"}')
                open(os.path.join(d, "main.js"), "w").write('const {app,BrowserWindow}=require("electron");app.setPath("userData",%s);app.whenReady().then(()=>{new BrowserWindow({width:500,height:500}).loadURL(%s)});' % (json.dumps(prof), json.dumps(url)))
                argv = [os.path.abspath(A.electron), "--ozone-platform=wayland", "--no-sandbox", "--password-store=basic", d]
        self.p = subprocess.Popen(argv, env=env, cwd=cwd, stdout=subprocess.PIPE if pipe else err, stderr=subprocess.STDOUT if APP == "ours" else err, start_new_session=True)
        self.helper = None
        if pipe: threading.Thread(target=self.read, args=(self.p, err if APP == "ours" else None), daemon=True).start()
        wins = self.until(lambda: [w for w in self.ask(cmd="windows")["windows"] if w.get("mapped")], 90)
        if not wins: raise RuntimeError(f"no window (exit {self.p.poll()}): " + " / ".join(l.strip()[:200] for l in open(self.log, errors="replace").read().split("\n") if l.strip() and not l.startswith("["))[-600:])
        time.sleep(4)
        if APP == "office":
            open(src, "w").write(UNO)
            self.helper = subprocess.Popen([sys.executable, src], env=env, stdout=subprocess.PIPE, stderr=err)
            threading.Thread(target=self.read, args=(self.helper, None), daemon=True).start()
            time.sleep(6)
        wins = [w for w in self.ask(cmd="windows")["windows"] if w.get("mapped")]
        self.ask(cmd="test_focus", id=wins[-1]["id"]); time.sleep(0.5)

    def tail(self):
        return " ".join(l.strip()[:200] for l in open(self.log, errors="replace").read().split("\n")[-8:] if "wl_" not in l)

    def read(self, p, log):
        for raw in p.stdout:
            what, _, rest = raw.decode(errors="replace").strip().partition(" ")
            if what in ("text", "password", "line", "keydown") and re.fullmatch("[0-9a-f]*", rest): self.hears(what, bytes.fromhex(rest).decode(errors="replace"))
            elif log: log.write(raw.decode(errors="replace")); log.flush()

    def hears(self, what, v):
        with self.news:
            if what == "keydown": self.keydowns.append(v)
            else: self.now[what] = v or ""
            self.news.notify_all()

    def ask(self, **q):
        r = self.ctl.ask(q)
        if not r.get("ok"): raise RuntimeError(f"{q}: {r}")
        return r
    def field(self): return self.ask(cmd="test_text")["field"]
    def key(self, code, state=None): self.ask(cmd="test_key", code=code, **({"state": state} if state else {}))
    def chord(self, mod, code): self.key(mod, "press"); self.key(code); self.key(mod, "release")
    def type(self, s, gap=0.03):
        for c in s: self.key(K[c]); time.sleep(gap)

    def put(self, finished="", unfinished="", delete=0):
        f = self.field()
        n = len(unfinished.encode())
        return bool(f and self.ask(cmd="test_text", field=f["number"], finished=finished, unfinished=unfinished, marked=[n, n] if n else None, delete=delete)["put"])

    def until(self, pred, most=5.0):
        end = time.monotonic() + most
        while time.monotonic() < end:
            v = pred()
            if v: return v
            time.sleep(0.02)

    def lines(self):
        try: return open(self.out, errors="replace").read().split("\n")[:-1]
        except OSError: return []

    def get(self, what="text"):
        return self.now.get(what, "")

    def settle(self, what="text", quiet=0.3, most=8.0):
        end, last, since = time.monotonic() + most, None, time.monotonic()
        while time.monotonic() < end:
            now = (self.get(what), len(self.keydowns), len(self.lines()) if self.out else 0)
            if now != last: last, since = now, time.monotonic()
            elif time.monotonic() - since >= quiet: break
            time.sleep(0.02)
        return self.get(what)

    def clear(self, what="text"):
        if self.out: return
        self.chord(CTRL, K["a"]); self.key(BACK); self.settle(what, 0.15)

    def attempt(self, keys, what="text", quiet=0.3):
        """Clear, do `keys()`, and what is then in the field (in a terminal: the line)."""
        if self.mode == "leaves": self.ask(cmd="test_text", ask=False)
        self.clear(what)
        if self.out:
            n = len(self.lines()); keys(); self.key(RETURN)
            self.until(lambda: len(self.lines()) > n, 6)
            time.sleep(0.05)
            return "\n".join(self.lines()[n:])
        keys()
        return self.settle(what, quiet)

    def procs(self):
        out = []
        for pid in (p for p in os.listdir("/proc") if p.isdigit()):
            try:
                if os.getsid(int(pid)) == self.p.pid: out.append(pid)
            except OSError: pass
        return out

    def pss(self, pids):
        n = 0
        for pid in pids:
            try: n += next(int(l.split()[1]) for l in open(f"/proc/{pid}/smaps_rollup") if l.startswith("Pss:"))
            except (OSError, StopIteration): pass
        return n

    def cpu(self, pids):
        n = 0
        for pid in pids:
            try:
                f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split(); n += int(f[11]) + int(f[12])
            except OSError: pass
        return n * 1000 / os.sysconf("SC_CLK_TCK")

    def stop(self):
        if self.helper: self.helper.kill()
        for pid in self.procs():
            try: os.kill(int(pid), signal.SIGCONT)
            except OSError: pass
        toolkits.stop_window(self.p)
        for pid in self.procs():
            try: os.kill(int(pid), signal.SIGKILL)
            except OSError: pass
        if self.server: self.server.shutdown()
        self.comp.terminate()
        try: self.comp.wait(10)
        except subprocess.TimeoutExpired: self.comp.kill()
        for line in open(os.path.join(self.dir, "compositor.log"), errors="replace"):
            if "panic" in line: print("COMPOSITOR", line.strip()[:300], flush=True)


def say(mode, what, **more):
    print(f"{APP} | {mode} | {what} | " + json.dumps(more, ensure_ascii=False), flush=True)


def tally(results):
    out = {}
    for r in results: out[r] = out.get(r, 0) + 1
    return sorted(out.items(), key=lambda kv: -kv[1])[:4]


def part_type(app, mode):
    """The cases of text-insert.md, section 10."""
    def acute_e(): app.key(ACUTE); time.sleep(0.03); app.key(K["e"])
    def shifted(): app.chord(SHIFT, K["h"]); app.type("i")
    def cases():
        yield "plain letters", lambda: app.type("hello"), "hello"
        yield "Shift", shifted, "Hi"
        yield "dead key and letter", acute_e, "\u00e9"
        yield "dead key and space", lambda: (app.key(ACUTE), app.type(" ")), "'"
        yield "Compose", lambda: (app.key(COMPOSE), app.type("oc")), "\u00a9"
        yield "AltGr", lambda: app.chord(ALTGR, K["e"]), "\u00e9"
        yield "Backspace", lambda: (app.type("ab"), app.key(BACK), app.type("c")), "ac"
        if not app.out:
            yield "Ctrl+A, typed over", lambda: (app.type("ab"), app.chord(CTRL, K["a"]), app.type("c")), "c"
            yield "caret moved", lambda: (app.type("ac"), app.key(LEFT), app.type("b")), "abc"
        yield "35 letters at once", lambda: app.type("abcdefghijklmnopqrstuvwxyzabcdefghi", 0), "abcdefghijklmnopqrstuvwxyzabcdefghi"
    for what, keys, want in cases():
        got = [app.attempt(keys) for _ in range(3)]
        say(mode, "case: " + what, ok=all(g == want for g in got), **({} if all(g == want for g in got) else {"got": tally(got)}))
    def held():
        app.key(K["a"], "press"); time.sleep(1.2); app.key(K["a"], "release")
    got = app.attempt(held, quiet=0.5)
    say(mode, "case: a key held 1.2 s", count=len(got), only_a=set(got) <= {"a"})
    if not app.out and APP != "office":
        app.key(TAB); time.sleep(0.4)
        app.chord(CTRL, K["a"]); app.key(BACK); app.key(ACUTE); app.key(K["e"]); app.type("b"); pw = app.settle("password", 0.5)
        f = app.field()
        say(mode, "password field: dead key", ok=pw == "\u00e9b", got=pw, field=f and {k: f[k] for k in ("secret", "sensitive")})
        app.chord(SHIFT, TAB); time.sleep(0.4)


def part_order(app, mode):
    its = lambda sig: [os.kill(int(p), sig) for p in app.procs() if os.path.exists(f"/proc/{p}")]
    def paced(gap):
        def keys():
            for k in ACCENTS: app.key(k); time.sleep(gap)
        return keys
    def stalled(gap, still):
        def keys():
            for n, k in enumerate(ACCENTS):
                if n == 3:
                    its(signal.SIGSTOP); wake = threading.Timer(still, its, (signal.SIGCONT,)); wake.start()
                app.key(k); time.sleep(gap)
            wake.join()
        return keys
    rows = [("40 ms apart", paced(0.04), A.tries), ("5 ms apart", paced(0.005), A.tries), ("all at once", paced(0), A.tries)]
    if not app.out: rows += [("40 ms apart, app stopped 0.4 s", stalled(0.04, 0.4), 20), ("40 ms apart, app stopped 1.5 s", stalled(0.04, 1.5), 20)]
    for what, keys, n in rows:
        got = [app.attempt(keys, quiet=0.25 if "stopped" not in what else 0.5) for _ in range(n)]
        wrong = [g for g in got if g != ACCENTED]
        say(mode, "order: " + what, tries=n, wrong=len(wrong), got=tally(wrong))


def part_cost(app, mode):
    app.clear()
    if not app.out:
        times = []
        for i in range(200):
            was = app.get()
            if len(was) > 60: app.clear(); was = app.get()
            t = time.perf_counter(); app.key(K["a"], "press")
            with app.news: app.news.wait_for(lambda: app.get() != was, 2)
            times.append((time.perf_counter() - t) * 1000); app.key(K["a"], "release"); time.sleep(0.02)
        times.sort()
        say(mode, "cost: key to the app's report, ms", median=round(statistics.median(times), 2), p95=round(times[189], 2))
    app.clear()
    pids, comp = app.procs(), [str(app.comp.pid)]
    before = app.cpu(pids), app.cpu(comp)
    for i in range(1500):
        app.key(K["asdf"[i % 4]] if i % 10 != 9 else K[" "]); time.sleep(0.02)
    time.sleep(1.5)
    say(mode, "cost: 1500 keys 20 ms apart, processor ms", app=round(app.cpu(app.procs()) - before[0]), compositor=round(app.cpu(comp) - before[1]))
    app.clear(); time.sleep(2)
    say(mode, "cost: memory after it, KB (PSS)", app=app.pss(app.procs()), compositor=app.pss(comp))


def part_vim(app, mode):
    """x, j, x in the editor's command mode, then :w. Commands give "ne", "wo", "three"."""
    def field():
        f = app.field()
        return f and {k: f[k] for k in ("secret", "sensitive", "caret")}
    app.key(1); time.sleep(0.5)
    say(mode, "vim: in command mode, a field that takes text", field=field(), inputs=app.ask(cmd="test_text")["inputs"])
    for c in "xjx": app.key(K[c]); time.sleep(0.3)
    app.chord(SHIFT, 39); time.sleep(0.3); app.type("w", 0.3); app.key(RETURN); time.sleep(2)
    say(mode, "vim: after x j x :w", file=open(app.file, errors="replace").read(), want="ne wo three")
    app.type("i", 0.3); time.sleep(0.5)
    say(mode, "vim: in insert mode, a field", field=field())
    app.key(1); time.sleep(0.5)
    say(mode, "vim: back in command mode, a field", field=field())
    log = open(app.log, errors="replace").read()
    say(mode, "vim: content types said", seen=sorted(set(re.findall(r"zwp_text_input_v3[#@]\d+\.set_content_type\((.*)\)", log))))


def part_complete(app, mode):
    app.settle()
    for how in ("delete", "backspace", "backspace later", "preedit"):
        def end():
            app.type("caf", 0.1); time.sleep(0.3)
            if how == "preedit": ask_field(app); app.put(unfinished="e")
            else: app.key(K["e"])
            time.sleep(0.35); ask_field(app)
            around = re.findall(r"zwp_text_input_v3[#@]\d+\.set_surrounding_text\((.*)\)", open(app.log, errors="replace").read())
            seen.append(around[-1] if around else None)
            replace(app, how)
        seen = []
        got = [app.attempt(end, quiet=0.5) for _ in range(5)]
        say(mode, f"completion: what it sent round the caret as the menu would open (the trial's own words), before {how}", last=seen[-1])
        say(mode, f"completion: replace by {how}, then what the line holds", got=tally(got))
    say(mode, "completion: typing alone", got=app.attempt(lambda: app.type("cafe", 0.1)))


def part_told(app, mode):
    log = open(app.log, errors="replace").read()
    requests = re.findall(r"-> (?:\{[^}]*\} *)?zwp_text_input_v3[#@]\d+\.(\w+)\((.*)\)", log)
    n = {}
    for name, _ in requests: n[name] = n.get(name, 0) + 1
    around = [a for name, a in requests if name == "set_surrounding_text"]
    say(mode, "told: requests", counts=n)
    say(mode, "told: content types (hint, purpose)", seen=sorted({a for name, a in requests if name == "set_content_type"}))
    say(mode, "told: surrounding text, longest and last (the trial's own words)", longest=max(map(len, around), default=0), last=[a[:80] for a in around[-2:]])
    say(mode, "told: wl_seat bound at", versions=sorted(set(re.findall(r'bind\(\d+, "wl_seat", (\d+)', log))))
    f = app.field()
    say(mode, "told: the field in use", field=f and {k: f[k] for k in ("secret", "sensitive", "refuses_emoji", "caret")}, inputs=app.ask(cmd="test_text")["inputs"])


E_ACUTE = "\u00e9"
ASKED = []  # ms from asking an app for its field to its answer


def ask_field(app):
    """As the desktop would when the menu opens: an app that is not being asked for its field is asked now."""
    if app.field(): return True
    t = time.monotonic(); app.ask(cmd="test_text", ask=True)
    found = app.until(app.field, 1.0)
    if found: ASKED.append((time.monotonic() - t) * 1000); time.sleep(0.05)
    return bool(found)


def replace(app, how):
    ask_field(app)
    if how == "delete": return app.put(finished=E_ACUTE, delete=1)
    if how.startswith("backspace"):
        app.key(BACK)
        if how.endswith("later"): time.sleep(0.15)
        return app.put(finished=E_ACUTE)
    return app.put(finished=E_ACUTE)  # preedit


def part_repeat(app, mode):
    def held():
        app.key(K["e"], "press"); time.sleep(1.5); app.key(K["e"], "release")
    say(mode, "hold: e held 1.5 s, as today", count=len(app.attempt(held, quiet=0.5)))
    app.ask(cmd="test_repeat", rate=0, delay=600); time.sleep(0.5)
    say(mode, "hold: the same, apps told a repeat rate of 0 meanwhile", count=len(app.attempt(held, quiet=0.5)))
    app.ask(cmd="test_repeat", rate=25, delay=600); time.sleep(0.5)
    say(mode, "hold: rate given back", count=len(app.attempt(held, quiet=0.5)))


def part_hold(app, mode):
    if not A.stall_only: part_repeat(app, mode)
    if mode == "none": return
    term, web = app.out is not None, APP in BROWSERS
    for how in A.hows.split(","):
        def letter(how=how):
            """The held letter arrives: as a key, or (preedit) as unfinished text."""
            if how == "preedit": ask_field(app); app.put(unfinished="e")
            else: app.key(K["e"])
            time.sleep(0.35)
        def end():
            app.type("caf"); time.sleep(0.2); letter(); replace(app, how)
        def middle():
            app.type("cafs"); app.key(LEFT); time.sleep(0.2); letter(); replace(app, how)
        def selection():
            app.type("xyz"); app.chord(CTRL, K["a"]); time.sleep(0.2); letter(); replace(app, how)
        def on():
            end(); time.sleep(0.05); app.type("x")
        if not app.procs():
            say(mode, f"THE APP HAS ENDED before: replace by {how}", tail=app.tail()); return
        scenes = [("end of a word", end, "caf\u00e9"), ("typing on after", on, "caf\u00e9x")]
        if term: say(mode, f"before: replace by {how}", processes=[open(f"/proc/{p}/comm").read().strip() for p in app.procs()], says=app.tail()[-300:])
        if not term: scenes += [("middle of a word", middle, "caf\u00e9s"), ("over a selection", selection, "\u00e9")]
        for what, keys, want in scenes:
            got = [app.attempt(keys) for _ in range(5)]
            say(mode, f"replace by {how}: {what}", alive=bool(app.procs()), ok=sum(g == want for g in got), of=5, **({"got": tally(g for g in got if g != want)} if any(g != want for g in got) else {}))
        if A.stall_only:
            # The menu is open (the field asked and answered) when the app stands still.
            def still():
                app.type("caf"); time.sleep(0.2); letter(); ask_field(app)
                for p in app.procs(): os.kill(int(p), signal.SIGSTOP)
                try: replace(app, how); app.type("x")
                finally:
                    time.sleep(0.3)
                    for p in app.procs(): os.kill(int(p), signal.SIGCONT)
            got = [app.attempt(still, quiet=0.6) for _ in range(10)]
            say(mode, f"replace by {how}: menu open, app stopped 0.3 s, a letter right behind", ok=sum(g == "caf\u00e9x" for g in got), of=10, got=tally(g for g in got if g != "caf\u00e9x"))
            continue
        if not term:
            # The app stands still as the choice is made, and the next letter comes before it is back.
            def stalled():
                app.type("caf"); time.sleep(0.2); letter()
                pids = app.procs()
                for p in pids: os.kill(int(p), signal.SIGSTOP)
                try: replace(app, how); app.type("x")
                finally:
                    time.sleep(0.3)
                    for p in app.procs(): os.kill(int(p), signal.SIGCONT)
            got = [app.attempt(stalled, quiet=0.6) for _ in range(5)]
            say(mode, f"replace by {how}: app stopped 0.3 s, a letter right behind", ok=sum(g == "caf\u00e9x" for g in got), of=5, got=tally(g for g in got if g != "caf\u00e9x"))
            after = app.attempt(end); seen = [after]
            for _ in range(2):
                app.chord(CTRL, K["z"]); seen.append(app.settle())
            say(mode, f"replace by {how}: then Ctrl+Z, twice", seen=seen)
        if how == "preedit" and not term:
            def kept():
                app.type("caf"); time.sleep(0.2); letter(); app.put(finished="e"); time.sleep(0.05); app.type("x")
            say(mode, "replace by preedit: e kept, typing on", got=app.attempt(kept))
    if ASKED: say(mode, "asked for the field as the menu opens: ms to the answer", median=round(statistics.median(ASKED), 1), most=round(max(ASKED), 1), n=len(ASKED))
    ASKED.clear()
    if not app.field(): ask_field(app)
    f = app.field()
    say(mode, "hold: the field, and what it sent round the caret", field=f and {k: f[k] for k in ("secret", "caret")}, surrounding=len(re.findall(r"zwp_text_input_v3[#@]\d+\.set_surrounding_text\(", open(app.log, errors="replace").read())))
    if A.stall_only: return
    if web:
        order = ["text", "password", "ac", "own", "bi"]
        for target in ("ac", "own", "bi"):
            for _ in range(order.index(target) - order.index("text")): app.key(TAB)
            time.sleep(0.4)
            for how in ("delete", "backspace", "backspace later", "preedit"):
                def end(how=how):
                    app.type("caf", 0.08); time.sleep(0.3)
                    if how == "preedit": ask_field(app); app.put(unfinished="e")
                    else: app.key(K["e"])
                    time.sleep(0.35); replace(app, how)
                got = [app.attempt(end, what=target, quiet=0.5) for _ in range(3)]
                say(mode, f"web {target}: replace by {how}, then what the page holds", got=tally(got))
                def on(end=end):
                    end(); time.sleep(0.2); app.type("x")
                say(mode, f"web {target}: and typing on", got=app.attempt(on, what=target, quiet=0.5), box=app.get("ownraw") if target == "own" else None)
            for _ in range(order.index(target)): app.chord(SHIFT, TAB)
            time.sleep(0.4)
        app.clear(); app.keydowns.clear(); app.type("ab", 0.1); app.settle()
        say(mode, "web: what keydown says for two letters", keys=app.keydowns[:6])


MODES = {"sdl": ["none", "any"], "foot": ["none", "any"], "alacritty": ["none", "any"], "kitty": ["none", "any"]}.get(APP, ["none", "leaves", "all"])
broke = 0
for mode in (A.modes.split(",") if A.modes else MODES):
    app = None
    try:
        app = App(mode)
        app.settle()
        if APP == "sdl":
            app.type("ab"); app.key(K["e"], "press"); time.sleep(1.2); app.key(K["e"], "release"); app.settle(quiet=0.8)
            say(mode, "a game: typed", text=app.get(), keydowns=len(app.keydowns), field=app.field(), inputs=app.ask(cmd="test_text")["inputs"])
            part_told(app, mode); continue
        if APP in EDITORS:
            part_vim(app, mode); continue
        if APP in COMPLETE:
            if mode != "none": part_complete(app, mode)
            continue
        probe = app.attempt(lambda: app.type("ok"))
        say(mode, "starts", typed=probe, inputs=app.ask(cmd="test_text")["inputs"], field=bool(app.field()))
        if probe != "ok": say(mode, "types nothing as it should; its lines", tail=app.tail())
        if probe != "ok" and APP == "office":
            lines = open(app.log, errors="replace").read().split("\n")
            at = [i for i, l in enumerate(lines) if "Traceback" in l or "Error" in l or "Exception" in l]
            say(mode, "the reader of the document", ended=app.helper.poll(), says=[l[:200] for i in at[:3] for l in lines[i:i + 6] if "wl_" not in l][:16], read=list(app.now))
        for name, part in (("told", part_told), ("type", part_type), ("order", part_order), ("hold", part_hold), ("cost", part_cost)):
            if name not in PARTS: continue
            try:
                if mode == "any" and name in ("cost",): continue
                part(app, mode)
                if name == "type": part_told(app, mode)
            except Exception as e:
                broke += 1; say(mode, f"BROKE in {name}", why=f"{type(e).__name__}: {e}"[:400])
    except Exception as e:
        broke += 1; say(mode, "BROKE", why=f"{type(e).__name__}: {e}"[:600], tail=app.tail() if app else None)
    finally:
        if app: app.stop()
print(f"== {APP}: {broke} broke", flush=True)
