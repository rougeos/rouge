#!/usr/bin/env python3
"""Which keys are the window's while a web page has the keyboard, and which key a page is told of
(docs/web-view.md, "Input"; test/app/webKeys.tsx), under our compositor, which presses keys by the
kernel's numbers. With the command key at Control and at the logo key:

- `plain`: a letter typed is the page's, press and release;
- `quit`: the Quit chord runs the app's Quit once, and the page hears neither the press nor the release of
  the letter, whichever key is let go first, and held until it repeats; from a field as well;
- `held`: a letter that the page has, and that Control joins while it is held, stays the page's;
- `disabled`: the chord is the page's;
- `ends`, `undeclared`: with no handler of the app's own, and with no Quit in its table at all (T3030), the chord
  ends the app;
- `place`: every key of the keyboard is told by its place, and `french` that the letter is the layout's;
- `uses`, `leaves`, `field`, `stalls` (T2859): a browser's commands over a page that uses every key, over one
  that uses none, over one with a field that has the keyboard, and over one that stops answering. No command
  runs twice, and a page's late word changes nothing.

The engine is the stand-in (crates/web/src/bin/kit-web-stand-in.rs), which says what reached it. With
`--real` it is the engine that KIT_WEB_ENGINE names (crates/web-cef), and what is judged is what a page's
own script hears, `event.code` for each key; no run of the workflow has that engine. Where the
system lets it make no namespaces (a job's container) it shows pages only with `KIT_WEB_FLAGS=--no-sandbox`.

    python3 packages/web/test/web_keys.py [--real]   # Linux, after building test/app/webKeys.tsx

Exit status: the number of failures."""
import http.server, json, os, signal, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from checks import check, failures  # noqa: E402
from command_key import CTRL, LOGO, Person, Portal  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from reading import focused, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "webKeys.mjs")
IS_REAL = "--real" in sys.argv
ENGINE = os.environ.get("KIT_WEB_ENGINE") if IS_REAL else os.path.join(KIT, "target", "release", "kit-web-stand-in")
# The kernel's numbers, and what a page calls the place. Tab is last: the stand-in hands the keyboard on at it.
PLACES = dict(zip(
    [1, *range(2, 12), 12, 13, 14, *range(16, 28), 28, 29, *range(30, 42), 42, 43, *range(44, 54), 54, 55, 56, 57, 58,
     *range(59, 69), 69, 70, *range(71, 84), 86, 87, 88, 96, 97, 98, 100, *range(102, 112), 125, 126, 127, 15],
    ["Escape", *(f"Digit{n}" for n in "1234567890"), "Minus", "Equal", "Backspace",
     *(f"Key{c}" for c in "QWERTYUIOP"), "BracketLeft", "BracketRight", "Enter", "ControlLeft",
     *(f"Key{c}" for c in "ASDFGHJKL"), "Semicolon", "Quote", "Backquote", "ShiftLeft", "Backslash",
     *(f"Key{c}" for c in "ZXCVBNM"), "Comma", "Period", "Slash", "ShiftRight", "NumpadMultiply", "AltLeft", "Space",
     "CapsLock", *(f"F{n}" for n in range(1, 11)), "NumLock", "ScrollLock",
     "Numpad7", "Numpad8", "Numpad9", "NumpadSubtract", "Numpad4", "Numpad5", "Numpad6", "NumpadAdd",
     "Numpad1", "Numpad2", "Numpad3", "Numpad0", "NumpadDecimal", "IntlBackslash", "F11", "F12", "NumpadEnter",
     "ControlRight", "NumpadDivide", "AltRight", "Home", "ArrowUp", "PageUp", "ArrowLeft", "ArrowRight", "End",
     "ArrowDown", "PageDown", "Insert", "Delete", "MetaLeft", "MetaRight", "ContextMenu", "Tab"]))
Q = 16
H, J, R, T, W, F, Z, BRACKET, PERIOD = 35, 36, 19, 20, 17, 33, 44, 26, 52
# A page that keeps every key, and says each one before it goes on.
HTML = b"""<!doctype html><meta charset="utf-8"><title>keys</title><body style="margin:0;height:100vh;background:#246">
<script>
for (const type of ["keydown", "keyup", "focus"]) addEventListener(type, e => {
  e.preventDefault();
  const x = new XMLHttpRequest();
  x.open("POST", "/", false);
  x.send(JSON.stringify({ type, code: e.code, key: e.key, keyCode: e.keyCode, repeat: e.repeat, location: e.location,
                          ctrl: e.ctrlKey, shift: e.shiftKey, meta: e.metaKey }));
}, true);
</script>"""


# The pages of the browser's cases: the one above uses every key; this one uses none, has a field that fills it
# when its address is /field, and at /stalls never comes back from the press of H.
LEAVES = b"""<!doctype html><meta charset="utf-8"><title>keys</title><body style="margin:0;height:100vh;background:#246">
<script>
function say(what) {
  const x = new XMLHttpRequest();
  x.open("POST", "/", false);
  x.send(JSON.stringify(what));
}
for (const type of ["keydown", "keyup", "focus"]) addEventListener(type, e => {
  say({ type, code: e.code, key: e.key, repeat: e.repeat });
  if (location.pathname == "/stalls" && type == "keydown" && e.code == "KeyH") for (;;) {}
}, true);
if (location.pathname == "/field") {
  const field = document.body.appendChild(document.createElement("textarea"));
  field.style = "width:100%;height:100%;border:0";
  field.addEventListener("input", () => say({ type: "value", value: field.value }));
  field.focus();
}
</script>"""


class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = HTML if self.path in ("/", "/uses") else LEAVES
        if self.path != "/favicon.ico":
            self.server.loads.append(self.path)
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        self.server.heard.append(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        self.send_response(204)
        self.end_headers()

    def log_message(self, *_):
        pass


class Run:
    """The app under a compositor of its own."""

    def __init__(self, quit, shortcut="control", layout=None, page="uses", words=""):
        self.place = tempfile.mkdtemp(prefix="wk-")
        env = dict(os.environ, XDG_RUNTIME_DIR=self.place, ROUGE_COMPOSITOR_TEST_INPUT="1")
        for name in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "XKB_DEFAULT_LAYOUT"):
            env.pop(name, None)
        if layout:
            env["XKB_DEFAULT_LAYOUT"] = layout
        self.server = None
        # What the stand-in has said so far: its title keeps only the newest, each with its number.
        self.said, self.newest = [], 0
        start = "stand-in:keys" + words
        if IS_REAL:
            self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
            self.server.heard, self.server.loads = [], []
            threading.Thread(target=self.server.serve_forever, daemon=True).start()
            start = f"http://127.0.0.1:{self.server.server_port}/{page}"
        with open(os.path.join(self.place, "compositor.log"), "w") as log:
            self.compositor = subprocess.Popen(
                [COMPOSITOR, "--headless", "--size", "900x800", "--renderer", "pixman", "--socket", "web-keys", "--control",
                 "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
        control = os.path.join(self.place, "web-keys.control")
        wait_for(lambda: os.path.exists(control))
        self.portal = Portal(self.place, shortcut)
        self.app = App(bundle=BUNDLE, size="600x640", n=0, painter="shipped",
                       env={"XDG_RUNTIME_DIR": self.place, "WAYLAND_DISPLAY": "web-keys", "XDG_CURRENT_DESKTOP": "Rouge",
                            "KIT_WEB_ENGINE": ENGINE, "KIT_WEB_DATA": None, "WEB_START": start, "WEB_QUIT": quit,
                            **self.portal.env})
        self.app.wait_first_frame(60)
        self.app.wait_sockets()
        self.person = Person(self.app, control)
        self.mod = LOGO if shortcut == "command" else CTRL
        self.app.inspect.idle(5)
        # Loaded: the page hears a press on it.
        wait_for(lambda: (out(self.app, "title") or "") != "", 60)
        self.person.click("page")
        if IS_REAL:
            wait_for(lambda: any(e["type"] == "focus" for e in self.server.heard), 30)
        else:
            wait_for(lambda: focused(self.app) == ["page"], 5)

    def heard(self):
        """What reached the page: (d, r or u, the place, the key's name)."""
        if IS_REAL:
            return [("u" if e["type"] == "keyup" else "r" if e["repeat"] else "d", e["code"], e["key"])
                    for e in list(self.server.heard) if e["type"] in ("keydown", "keyup")]
        for word in (out(self.app, "title") or "").partition(" |")[2].split(";"):
            number, _, said = word.partition(".")
            if ":" in said and int(number) > self.newest:
                self.newest = int(number)
                place, name = said[1:said.index(":")], said[said.index(":") + 1:]
                self.said.append((said[0], PLACES.get(int(place), place), name))
        return list(self.said)

    def quits(self):
        return int(out(self.app, "quits"))

    def ran(self):
        """The commands that have run, in their order."""
        return (out(self.app, "ran") or "").split()

    def chord(self, code):
        """The command key with `code`, or `code` alone."""
        self.person.key(code, self.mod) if code not in (J, H) else self.person.key(code)

    def does(self, code, want, seconds=8):
        """Presses, and says what ran because of it, and what the page heard of it."""
        before, heard = len(self.ran()), len(self.heard())
        self.chord(code)
        wait_for(lambda: len(self.ran()) >= before + len(want), seconds, 0.05)
        time.sleep(0.6)
        self.app.inspect.idle(5)
        return self.ran()[before:], self.heard()[heard:]

    def press(self, code):
        self.person.ask(cmd="test_key", code=code, state="press")

    def release(self, code):
        self.person.ask(cmd="test_key", code=code, state="release")

    def after(self, act, holds, seconds=8):
        """What the page heard of `act`, once `holds` of it; then a moment more, for what should not come."""
        before = len(self.heard())
        act()
        wait_for(lambda: holds(self.heard()[before:]), seconds, 0.05)
        time.sleep(0.4)
        self.app.inspect.idle(5)
        return self.heard()[before:]

    def stop(self):
        self.app.stop()
        self.portal.stop()
        self.compositor.send_signal(signal.SIGTERM)
        self.compositor.wait(10)
        if self.server:
            self.server.shutdown()


def of(events, place):
    return [kind for kind, code, _ in events if code == place]


def chord(run, order):
    """The Quit chord, its two keys let go in either order."""
    run.press(run.mod)
    run.press(Q)
    for code in order:
        run.release(code)


def counted(shortcut):
    run = Run("counted", shortcut)
    name = f"web-keys.{shortcut}"
    try:
        got = run.after(lambda: run.person.key(Q), lambda e: "u" in of(e, "KeyQ"))
        check(f"{name}.plain", of(got, "KeyQ") == ["d", "u"] and run.quits() == 0, (got, run.quits()))
        for label, order in (("letter-let-go-first", (Q, run.mod)), ("modifier-let-go-first", (run.mod, Q))):
            before = run.quits()
            got = run.after(lambda: chord(run, order), lambda e: run.quits() > before and len(of(e, "KeyQ")) > 1, 2)
            check(f"{name}.quit.{label}", run.quits() == before + 1 and not of(got, "KeyQ"), (run.quits() - before, got))

        def held():
            run.press(run.mod)
            run.press(Q)
            time.sleep(1.5)
            run.release(Q)
            run.release(run.mod)
        before = run.quits()
        got = run.after(held, lambda e: False, 1)
        check(f"{name}.quit.held", run.quits() == before + 1 and not of(got, "KeyQ"), (run.quits() - before, got))

        def joined():
            run.press(Q)
            time.sleep(0.2)
            run.press(run.mod)
            time.sleep(1.5)
            run.release(run.mod)
            run.release(Q)
        before = run.quits()
        got = run.after(joined, lambda e: "u" in of(e, "KeyQ"))
        kinds = of(got, "KeyQ")
        # (The engine's program does not say `event.repeat` yet: a real page hears a repeat as a press.)
        repeats = {"r", "d"} if IS_REAL else {"r"}
        check(f"{name}.held", run.quits() == before and kinds[:1] == ["d"] and kinds[-1:] == ["u"] and len(kinds) > 2
              and set(kinds[1:-1]) <= repeats, (run.quits() - before, kinds))

        got = run.after(lambda: run.person.key(Q), lambda e: "u" in of(e, "KeyQ"))
        check(f"{name}.plain-afterwards", of(got, "KeyQ") == ["d", "u"], got)

        run.person.click("field")
        before = run.quits()
        run.person.key(Q, run.mod)
        wait_for(lambda: run.quits() > before, 3)
        check(f"{name}.quit.from-a-field", run.quits() == before + 1, run.quits() - before)
    finally:
        run.stop()


def pages_own(shortcut, mode, label):
    run = Run(mode, shortcut)
    try:
        got = run.after(lambda: chord(run, (Q, run.mod)), lambda e: "u" in of(e, "KeyQ"))
        check(f"web-keys.{shortcut}.{label}", of(got, "KeyQ") == ["d", "u"] and run.quits() == 0 and run.app.p.poll() is None,
              (got, run.quits(), run.app.p.poll()))
    finally:
        run.stop()


def ends(shortcut, mode="standard", label="ends"):
    run = Run(mode, shortcut)
    try:
        before = len(run.heard())
        run.press(run.mod)
        run.press(Q)
        try:
            status = run.app.p.wait(8)
        except subprocess.TimeoutExpired:
            status = None
        run.release(Q)
        run.release(run.mod)
        # (The app is gone: what the stand-in heard went with its window.)
        got = run.heard()[before:] if IS_REAL else []
        check(f"web-keys.{shortcut}.{label}", status == 0 and not of(got, "KeyQ"), (status, got))
    finally:
        run.stop()


def browser(shortcut, kind):
    """A browser's commands over a page of one kind (T2859)."""
    words = {"uses": "", "leaves": ",leaves", "field": ",leaves,field", "stalls": ",stalls"}[kind]
    run = Run("browser", shortcut, page=kind, words=words)
    name = f"web-keys.{shortcut}.{kind}"

    def expect(label, code, want, place, is_pages=None):
        ran, heard = run.does(code, want)
        # A press and a release at most: the page is never given a key that was the window's from the start.
        kinds = of(heard, place)
        check(f"{name}.{label}", ran == want and (is_pages is None or (kinds == (["d", "u"] if is_pages else []))),
              (ran, kinds))

    try:
        expect("new-tab-is-the-windows", T, ["app.newTab"], "KeyT", False)
        expect("close-is-the-windows", W, ["window.close"], "KeyW", False)
        if kind == "uses":
            expect("reload-is-the-pages", R, [], "KeyR", True)
            expect("find-is-the-pages", F, [], "KeyF", True)
            expect("a-letter-is-the-pages", J, [], "KeyJ", True)
        elif kind == "leaves":
            expect("reload-comes-back-once", R, ["view.reload"], "KeyR", None if IS_REAL else True)
            if IS_REAL:
                wait_for(lambda: len(run.server.loads) > 1, 10)
                time.sleep(1)
            expect("find-comes-back-once", F, ["edit.find"], "KeyF", True)
            expect("a-letter-comes-back-once", J, ["app.jump"], "KeyJ", True)
        elif kind == "field":
            expect("a-letter-is-typed", J, [], "KeyJ", True)
            if IS_REAL:
                values = [e["value"] for e in run.server.heard if e["type"] == "value"]
                check(f"{name}.typed", values == ["j"], values)
                # Taken back, so that the field has nothing to undo: the chord is still the field's.
                run.does(Z, [], 1)
            # (With the command key at the logo key the app does the field's Undo itself, and the page hears no press.)
            expect("undo-is-the-fields", Z, [], "KeyZ", True if shortcut == "control" else None)
            expect("find-comes-back-once", F, ["edit.find"], "KeyF", True)
            expect("back-comes-back-once", BRACKET, ["go.back"], "BracketLeft", True)
        else:
            if IS_REAL:
                run.person.key(H)
                wait_for(lambda: "KeyH" in [code for _, code, _ in run.heard()], 8)
            loads = len(run.server.loads) if IS_REAL else 0
            # Pressed before the page is known not to answer: it runs once it is known, and the page's late word
            # (the stand-in's), or whatever a real page does with the key later, changes nothing.
            expect("reload-runs-once", R, ["view.reload"], "KeyR")
            if IS_REAL:
                wait_for(lambda: len(run.server.loads) > loads, 10)
                check(f"{name}.the-page-is-loaded-again", len(run.server.loads) == loads + 1, run.server.loads)
                time.sleep(2)
                expect("and-answers-again", F, ["edit.find"], "KeyF", True)
            else:
                expect("back-goes-at-once", BRACKET, ["go.back"], "BracketLeft", False)
                expect("stop-goes-at-once", PERIOD, ["view.stop"], "Period", False)
                expect("reload-goes-at-once", R, ["view.reload"], "KeyR", False)
                expect("find-stays-the-pages", F, [], "KeyF", True)
        check(f"{name}.quit-not", run.quits() == 0, run.quits())
    finally:
        run.stop()


def places():
    run = Run("counted")
    try:
        wrong = {}
        for code, place in PLACES.items():
            got = run.after(lambda: run.person.key(code), lambda e: "u" in [kind for kind, _, _ in e], 2)
            # (A release of a modifier that went before is nobody's here.)
            if [kind for kind, at, _ in got if at == place] != ["d", "u"] or any(at != place for _, at, _ in got):
                wrong[place] = [(kind, at) for kind, at, _ in got]
        check("web-keys.place", not wrong, wrong)
    finally:
        run.stop()


def french():
    run = Run("counted", layout="fr")
    try:
        got = run.after(lambda: run.person.key(Q), lambda e: "u" in of(e, "KeyQ"))
        check("web-keys.french", [(kind, at, key) for kind, at, key in got] == [("d", "KeyQ", "a"), ("u", "KeyQ", "a")], got)
    finally:
        run.stop()


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED web-keys: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return
    for shortcut in ("control", "command"):
        for case in (lambda: counted(shortcut), lambda: pages_own(shortcut, "disabled", "disabled"),
                     lambda: ends(shortcut, "none", "undeclared"), lambda: ends(shortcut)):
            judged(case)
        for kind in ("uses", "leaves", "field", "stalls"):
            judged(lambda: browser(shortcut, kind))
    judged(places)
    judged(french)


def judged(case):
    try:
        case()
    except Exception as e:  # noqa: BLE001 (one case that cannot run is a failure, and the others run)
        check("web-keys.runs", False, repr(e))


main()
print(f"web keys: {len(failures)} failed", flush=True)
sys.exit(len(failures))
