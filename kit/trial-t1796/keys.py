"""T1796, the trial 5c: what each program does with each way to copy, cut and paste (never lands).

    python3 -I keys.py --root build/toolkits --compositor BIN --probe BIN [--electron BIN] [--only a,b] [--layout ru]

Each program runs under our compositor without a screen; keys come through its test input. What is
copied is read, and set, by the probe client; what a field holds is said by the program."""
import argparse
import http.server
import json
import os
import queue
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "desktop", "compositor", "test", "toolkits"))
import toolkits as tk  # noqa: E402

CTRL, SHIFT, INSERT, DELETE, HOME, F4, META = 29, 42, 110, 111, 102, 62, 125
A, S, C, V, X, B, Z = 30, 31, 46, 47, 45, 48, 44
PAIRS = {
    "ctrl": {"copy": (CTRL, C), "cut": (CTRL, X), "paste": (CTRL, V)},
    "insert": {"copy": (CTRL, INSERT), "cut": (SHIFT, DELETE), "paste": (SHIFT, INSERT)},
    "ctrl-shift": {"copy": (CTRL, SHIFT, C), "cut": (CTRL, SHIFT, X), "paste": (CTRL, SHIFT, V)},
}

PAGE = """<!doctype html><title>trial-field</title>
<style>html,body{margin:0;height:100%%}textarea,div{width:100%%;height:100%%;border:0;font:20px monospace}</style>
%s<script>
const f = document.getElementById("f");
const say = (o) => fetch("/say", {method: "POST", body: JSON.stringify(o)});
const text = () => ("value" in f ? f.value : f.textContent);
f.addEventListener("input", () => say({text: text()}));
f.focus();
%s
say({ready: navigator.platform});
</script>"""
OWN = """const mac = navigator.platform.includes("Mac");
addEventListener("keydown", (e) => {
  if (["Control", "Shift", "Meta", "Alt"].includes(e.key)) return;
  const mod = mac ? e.metaKey : e.ctrlKey;
  const ours = mod && ["c", "x", "v"].includes(e.key.toLowerCase());
  say({key: (e.ctrlKey ? "Ctrl+" : "") + (e.metaKey ? "Meta+" : "") + (e.shiftKey ? "Shift+" : "") + e.key, handled: ours});
  if (ours) e.preventDefault();
}, true);
for (const n of ["copy", "cut", "paste"]) addEventListener(n, () => say({event: n}));"""
PAGES = {
    "textarea": PAGE % ('<textarea id="f"></textarea>', ""),
    "editable": PAGE % ('<div id="f" contenteditable></div>', ""),
    "own-keys": PAGE % ('<textarea id="f"></textarea>', OWN),
}


class Said:
    """What the program said: its field's text, and the rest."""

    def __init__(self):
        self.text, self.ready, self.other = "", None, []

    def take(self, o):
        if "text" in o:
            self.text = o["text"]
        elif "ready" in o:
            self.ready = o["ready"]
        else:
            self.other.append(o)


def server(page, said):
    class H(http.server.BaseHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def do_GET(self):
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.end_headers()
            self.wfile.write(page.encode())

        def do_POST(self):
            said.take(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
            self.send_response(204)
            self.end_headers()

    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
    threading.Thread(target=s.serve_forever, daemon=True).start()
    return s, f"http://127.0.0.1:{s.server_address[1]}/"


# With Command chosen (T2376), each program is an app of Flatpak's as far as the compositor can see.
IS_COMMAND = "--command" in sys.argv
HELD = META if IS_COMMAND else CTRL
if IS_COMMAND:
    PAIRS = {"command": {"copy": (META, C), "cut": (META, X), "paste": (META, V)}}
TERMINALS = ("xfce4-terminal", "konsole", "foot")


def command_chosen(folder):
    """The choice of Command, and an app of each kind that is installed."""
    config, flatpak = os.path.join(folder, "config"), os.path.join(folder, "flatpak")
    os.makedirs(config)
    with open(os.path.join(config, "keyboard.json"), "w") as f:
        json.dump({"shortcutKey": "command"}, f)
    for app, categories in (("org.test.Plain", "Utility;"), ("org.test.Terminal", "System;TerminalEmulator;")):
        active = os.path.join(flatpak, "app", app, "current", "active")
        entries = os.path.join(active, "export", "share", "applications")
        os.makedirs(entries)
        with open(os.path.join(active, "metadata"), "w") as f:
            f.write(f"[Application]\nname={app}\n")
        with open(os.path.join(entries, f"{app}.desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nCategories={categories}\n")
    os.environ.update(ROUGE_SHORTCUT_KEY_FOLDER=config, FLATPAK_USER_DIR=flatpak, FLATPAK_SYSTEM_DIR=os.path.join(folder, "none"))


def headless_check():
    import importlib.util
    spec = importlib.util.spec_from_file_location("headless_check", os.path.join(ROOT, "desktop", "compositor", "test", "headless-check.py"))
    hc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(hc)
    return hc


def x_server(env, work):
    """An X server under our compositor, as the image starts one for an app; and what a program needs of it."""
    for left in ("/tmp/.X11-unix/X77", "/tmp/.X77-lock"):
        if os.path.exists(left):
            os.remove(left)
    log = open(os.path.join(work, "x.log"), "w")
    server = subprocess.Popen(["xwayland-satellite", ":77"], env=env, stdout=log, stderr=log, start_new_session=True)
    end = time.time() + 20
    while time.time() < end and not os.path.exists("/tmp/.X11-unix/X77"):
        time.sleep(0.1)
    time.sleep(1)
    if server.poll() is not None or not os.path.exists("/tmp/.X11-unix/X77"):
        raise RuntimeError("no X server: " + open(log.name, errors="replace").read()[-1500:])
    return server


ROWS = {}
"""The running program's rows, so that a run that stops still says what it saw."""


class Probe:
    def __init__(self, binary, env):
        self.p = subprocess.Popen([binary], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.lines = queue.Queue()
        threading.Thread(target=lambda: [self.lines.put(l.strip()) for l in self.p.stdout], daemon=True).start()

    def __call__(self, line):
        self.p.stdin.write(line + "\n")
        self.p.stdin.flush()
        try:
            return self.lines.get(timeout=15)
        except queue.Empty:
            # A later answer would be read as the next command's: the run ends here.
            raise RuntimeError(f"the probe has not answered `{line}`; rows so far {json.dumps(ROWS)}") from None

    def end(self):
        self.p.kill()
        self.p.wait()


class Desk:
    def __init__(self, ctl, probe, env):
        self.ctl, self.probe_bin, self.env, self.owner = ctl, probe, env, None
        self.is_pane = False

    def key(self, code, state=None):
        req = {"cmd": "test_key", "code": code}
        if state:
            req["state"] = state
        answer = self.ctl.ask(req)
        assert answer.get("ok"), (req, answer)

    def chord(self, *codes):
        for c in codes[:-1]:
            self.key(c, "press")
            time.sleep(0.05)
        self.key(codes[-1], "press")
        time.sleep(0.05)
        for c in reversed(codes):
            self.key(c, "release")
        time.sleep(0.4)

    def windows(self):
        return self.ctl.ask({"cmd": "windows"})["windows"]

    def click(self, x, y, times=1):
        for _ in range(times):
            for state in ("press", "release"):
                self.ctl.ask({"cmd": "test_button", "x": x, "y": y, "state": state})
                time.sleep(0.04)
        time.sleep(0.3)

    def probe_window(self):
        return next((w for w in self.windows() if w.get("mapped") and w["app_id"] == "org.rouge.TrialProbe"), None)

    def drag(self, w, to_x, to_y):
        """A window moved: a drag with the compositor's own keys held."""
        self.key(CTRL, "press")
        self.key(META, "press")
        self.ctl.ask({"cmd": "test_drag", "x": w["x"] + w["width"] // 2, "y": w["y"] + w["height"] // 2, "to_x": to_x, "to_y": to_y})
        self.key(META, "release")
        self.key(CTRL, "release")
        time.sleep(0.5)

    def open_probe(self):
        """The one probe, before the program: a small window that is then put in a corner, where
        no program's window is. It sets and reads what is copied."""
        self.owner = Probe(self.probe_bin, self.env)
        self.owner("toplevel 80 60 3355aa app=org.rouge.TrialProbe")
        end = time.time() + 10
        while time.time() < end and not self.probe_window():
            self.owner("mods")  # the probe reads its events in a command only
        self.owner("clipboard")  # its data device: without one it is told of no copy
        self.drag(self.probe_window(), 60, 80)
        self.owner("mods")

    def clear_of_the_probe(self):
        w = self.program()
        p = self.probe_window()
        if w["x"] < p["x"] + p["width"] + 20 and w["y"] < p["y"] + p["height"] + 20:
            self.drag(w, p["x"] + p["width"] + 40 + w["width"] // 2, max(w["y"], 120) + w["height"] // 2)

    def to_probe(self):
        p = self.probe_window()
        self.click(p["x"] + p["width"] // 2, p["y"] + p["height"] // 2)
        self.owner("mods")
        now = self.probe_window()
        assert now["focused"], f"the probe is not given the keyboard: {self.windows()}"

    def program(self):
        return next(w for w in self.windows() if w.get("mapped") and w["app_id"] != "org.rouge.TrialProbe")

    def back(self):
        """The keyboard to the program's window, by a click near its lower right."""
        w = self.program()
        if not w["focused"]:
            self.click(w["x"] + w["width"] - 40, w["y"] + w["height"] - 40)

    def set_clipboard(self, text):
        self.to_probe()
        self.owner(f"copy {text}")
        got = self.clipboard(back=False)
        assert got == f"text {text}", f"the check's own copy does not arrive: {got}"
        self.back()

    def pump(self):
        self.owner("mods")

    def clipboard(self, back=True):
        if back:
            self.to_probe()
        got = self.owner("paste")
        if got == "asked":
            for _ in range(3):
                time.sleep(0.2)
                self.pump()
            got = self.owner("pasted")
        if back:
            self.back()
        return got


def field(desk, said, read):
    out = ROWS

    def letters(*codes):
        for c in codes:
            desk.chord(c)

    def reset():
        desk.back()
        desk.chord(HELD, A)
        letters(A, B, C)
        said.other.clear()

    for name, pair in PAIRS.items():
        got = out[name] = {}
        for op in ("copy", "cut", "paste"):
            reset()
            start = read()
            desk.set_clipboard("CLIP")
            if op != "paste":
                desk.chord(HELD, A)
            desk.chord(*pair[op])
            for _ in range(3):
                desk.pump()
                time.sleep(0.1)
            after = read()
            extra = list(said.other)
            clip = desk.clipboard()
            # Did it leave the field in another mode (overwrite)?
            desk.chord(CTRL, HOME)
            letters(Z)
            then = read()
            got[op] = {"start": start, "after": after, "clipboard": clip, "then-z-at-home": then}
            if extra:
                got[op]["said"] = extra
    return out


def terminal(desk, lines):
    def new():
        got = lines()[len(seen):]
        seen.extend(got)
        return got

    seen, out = [], ROWS
    new()
    w = desk.program()
    mid = (w["x"] + w["width"] // 2, w["y"] + w["height"] // 2)
    for name, pair in PAIRS.items():
        got = out[name] = {}
        desk.back()
        desk.click(mid[0] + 40, mid[1] + 60)
        time.sleep(0.6)
        desk.set_clipboard("CLIP")
        # A pane's: at the spot the clicks before it reach the program.
        desk.click(*((mid[0] + 40, mid[1] + 60) if desk.is_pane else mid), times=2)
        new()
        desk.chord(*pair["copy"])
        got["copy"] = {"clipboard": desk.clipboard(), "program-got": new()}
        time.sleep(0.6)
        desk.click(mid[0] + 40, mid[1] + 60)
        time.sleep(0.6)
        desk.set_clipboard("CLIP")
        new()
        desk.chord(*pair["paste"])
        for _ in range(4):
            desk.pump()
            time.sleep(0.15)
        got["paste"] = {"program-got": new()}
    desk.back()
    desk.click(mid[0] + 40, mid[1] + 60)
    new()
    desk.chord(CTRL, C)
    out["ctrl-c-without-selection"] = new()
    return out


def run(name, args, work):
    ROWS.clear()
    said = Said()
    env = tk.client_env(args.root, os.path.join(work, "rt"), [])
    log = open(os.path.join(work, f"{name}.log"), "w")
    srv = None
    py = sys.executable
    lib = os.path.join(args.root, "usr/lib64")
    profile = os.path.join(work, f"{name}-profile")
    os.makedirs(profile, exist_ok=True)
    text_of = lambda: said.text
    kind = "field"
    reader_out = os.path.join(work, f"{name}.reader")
    reader = [py, os.path.join(HERE, "reader.py"), reader_out]
    is_x = name.startswith("x11-")
    toolkit, _, page = name.removeprefix("x11-").partition(":")
    if toolkit in ("gtk3", "gtk4"):
        argv = [py, os.path.join(HERE, "gtk_field.py"), toolkit[-1]]
    elif toolkit == "qt6":
        argv = [py, os.path.join(HERE, "qt_field.py")]
    elif toolkit in ("firefox", "chromium", "electron"):
        srv, url = server(PAGES[page], said)
        if toolkit == "firefox":
            prefs = dict(tk.FIREFOX_PREFS)
            with open(os.path.join(profile, "user.js"), "w") as f:
                for k, v in prefs.items():
                    f.write(f'user_pref("{k}", {tk.pref_value(v)});\n')
            argv = [os.path.join(lib, "firefox/firefox"), "--no-remote", "--new-instance", "--profile", profile, "--width", "600", "--height", "500", url]
        elif toolkit == "chromium":
            argv = [os.path.join(lib, "chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox", "--no-first-run",
                    "--no-default-browser-check", "--disable-background-networking", "--disable-component-update", "--password-store=basic",
                    f"--user-data-dir={profile}", "--window-size=600,500", f"--app={url}"]
        else:
            app = os.path.join(work, f"electron-{page}")
            os.makedirs(app, exist_ok=True)
            with open(os.path.join(app, "package.json"), "w") as f:
                json.dump({"name": "trial", "version": "1.0.0", "main": "main.js"}, f)
            with open(os.path.join(app, "main.js"), "w") as f:
                f.write('const { app, BrowserWindow } = require("electron");\n'
                        'app.whenReady().then(() => new BrowserWindow({ width: 600, height: 500 })'
                        f'.loadURL({json.dumps(url)}));\n')
            argv = [args.electron, "--ozone-platform=wayland", "--no-sandbox", f"--user-data-dir={profile}", app]
    elif toolkit == "kate":
        kind = page
        doc = os.path.join(work, "kate.txt")
        open(doc, "w").close()
        cfg = os.path.join(env["HOME"], ".config")
        os.makedirs(cfg, exist_ok=True)
        with open(os.path.join(cfg, "katerc"), "w") as f:
            f.write("[Kate Plugins]\nkonsoleplugin=true\nkatekonsoleplugin=true\n\n[General]\nStartup Session=manual\n")
        argv = [os.path.join(args.root, "usr/bin/kate"), "-n", doc]
        if page == "terminal":
            env["SHELL"] = os.path.join(work, "kate-shell")
            with open(env["SHELL"], "w") as f:
                f.write(f"#!/bin/sh\nexec {' '.join(reader)}\n")
            os.chmod(env["SHELL"], 0o700)
    elif toolkit == "xfce4-terminal":
        kind = "terminal"
        argv = [os.path.join(args.root, "usr/bin/xfce4-terminal"), "--disable-server", "-x", *reader]
    elif toolkit == "konsole":
        kind = "terminal"
        argv = [os.path.join(args.root, "usr/bin/konsole"), "-e", *reader]
    elif toolkit == "foot":
        kind = "terminal"
        argv = [os.path.join(args.root, "usr/bin/foot"), *reader]
    env["PATH"] = os.path.join(args.root, "usr/bin") + ":" + env["PATH"]
    desk_env = dict(env)
    box = x = None
    if IS_COMMAND:
        hc = headless_check()
        app = "org.test.Terminal" if toolkit in TERMINALS else "org.test.Plain"
        box = hc.Sandbox(os.path.join(work, "rt"), "box", os.path.join(work, "rt", "toolkits"), engine="org.flatpak", app=app, instance="1")
        env["WAYLAND_DISPLAY"] = box.path
    if is_x:
        x = x_server(dict(env), work)
        env.pop("WAYLAND_DISPLAY")
        env.update(DISPLAY=":77", GDK_BACKEND="x11", QT_QPA_PLATFORM="xcb", MOZ_ENABLE_WAYLAND="0")
    if toolkit in ("xfce4-terminal", "konsole", "kate"):
        argv = ["dbus-run-session", "--", *argv]
    read_stream = toolkit in ("gtk3", "gtk4", "qt6")
    desk = Desk(args.ctl, args.probe, desk_env)
    desk.open_probe()
    proc = subprocess.Popen(argv, env=env, stdout=subprocess.PIPE if read_stream else log, stderr=log, start_new_session=True)
    if read_stream:
        def follow():
            for raw in proc.stdout:
                line = raw.decode(errors="replace")
                if line.startswith("text "):
                    said.text = json.loads(line[5:])
        threading.Thread(target=follow, daemon=True).start()

    def lines():
        try:
            with open(reader_out) as f:
                return [l.strip()[1:-1] for l in f]
        except OSError:
            return []

    try:
        end = time.time() + 60
        while time.time() < end and not any(w.get("mapped") and w["app_id"] != "org.rouge.TrialProbe" for w in desk.windows()):
            time.sleep(0.3)
        time.sleep(4)
        desk.clear_of_the_probe()
        w = desk.program()
        desk.click(w["x"] + w["width"] // 2, w["y"] + w["height"] // 2)
        if toolkit == "kate":
            if kind == "terminal":
                desk.chord(F4)
                time.sleep(4)
                if "ready" not in lines():
                    return {"not-run": "Kate's terminal pane did not start the reader"}
                return terminal_in_pane(desk, lines)

            def text_of():
                desk.chord(HELD, S)
                time.sleep(0.3)
                with open(doc) as f:
                    return f.read().rstrip("\n")
        if kind == "terminal":
            end = time.time() + 20
            while time.time() < end and "ready" not in lines():
                time.sleep(0.3)
            if "ready" not in lines():
                return {"not-run": "the reader did not start in the terminal"}
            time.sleep(1)
            return terminal(desk, lines)
        for c in (A, B, C):
            desk.chord(c)
        if not text_of():
            return {"not-run": "what is typed does not arrive in the field"}
        return field(desk, said, text_of)
    finally:
        if desk.owner:
            desk.owner.end()
        tk.stop_window(proc)
        if x:
            tk.stop_window(x)
        if box:
            box.close()
        if srv:
            srv.shutdown()
        time.sleep(1)


def terminal_in_pane(desk, lines):
    """Kate's: the pane is the window's lower part."""
    w = desk.program()
    real = desk.program

    def pane():
        now = real()
        return dict(now, y=now["y"] + now["height"] * 3 // 4, height=now["height"] // 4)
    desk.program = pane
    desk.is_pane = True
    assert w
    return terminal(desk, lines)


ALL = ["gtk3", "gtk4", "qt6", *(f"{b}:{p}" for b in ("firefox", "chromium", "electron") for p in PAGES),
       "kate:field", "kate:terminal", "xfce4-terminal", "konsole", "foot"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--compositor", required=True)
    ap.add_argument("--probe", required=True)
    ap.add_argument("--electron")
    ap.add_argument("--only")
    ap.add_argument("--layout")
    ap.add_argument("--command", action="store_true")
    args = ap.parse_args()
    args.root, args.compositor, args.probe = (os.path.abspath(p) for p in (args.root, args.compositor, args.probe))
    args.electron = args.electron and os.path.abspath(args.electron)
    if args.layout:
        os.environ["XKB_DEFAULT_LAYOUT"] = args.layout
    if args.command:
        command_chosen(tempfile.mkdtemp(prefix="trial-chosen-"))
    done = failed = 0
    for name in args.only.split(",") if args.only else ALL:
        work = tempfile.mkdtemp(prefix="trial-keys-")
        comp = None
        try:
            comp, rt, args.ctl = tk.start_compositor(args.compositor, work, 1)
            got = run(name, args, work)
        except Exception as e:  # noqa: BLE001
            import traceback
            got = {"not-run": f"{type(e).__name__}: {e}"[:200], "rows": dict(ROWS), "where": traceback.format_exc()[-900:], "windows": args.ctl.ask({"cmd": "windows"})["windows"] if comp else []}
        finally:
            if comp:
                comp.send_signal(signal.SIGTERM)
                comp.wait(10)
        if "not-run" in got:
            failed += 1
            try:
                with open(os.path.join(work, f"{name}.log"), errors="replace") as f:
                    got["log"] = f.read()[-1200:]
            except OSError:
                pass
        done += 1
        print("RESULT " + json.dumps({"program": name, "layout": args.layout or "us", "alone": "TRIAL_ALONE" in os.environ, "command": IS_COMMAND, "got": got}, ensure_ascii=False), flush=True)
        shutil.rmtree(work, ignore_errors=True)
    print(f"JOB-END run={done} not-run={failed}")


if __name__ == "__main__":
    main()
