#!/usr/bin/env python3
"""T1927's trial, never on main: an app driven by its accessibility tree alone, with its window in
sight and on a desktop that nobody sees. Real GTK 4, GTK 3, Qt 6 Widgets, Firefox and Chromium.

Each case runs in four ways:

    sight    the window is on the desktop shown, and the keyboard is in another window
    told     it is on the other desktop, told `suspended`, a callback a second (as today)
    untold   the same, but not told `suspended`
    lifted   told, but for the time of each act: then not suspended, a callback each 16 ms

The cases: `count` (a button by name), `text` (a field's text set), `menu` and `menu-kept` (a menu
opened by name, its grab answered as today or left without an answer; then a row chosen by name) and
`another` (a button that opens a second window). `picture`, told only: from the lift to a new buffer.

One JSON line a case. `did`: ms until the app's own code ran. `tree`: the tree says so. `drew`: ms until
a new buffer, null for none in the time watched.

    dbus-run-session -- python3 away.py --root build/toolkits/root --target target/checked
"""
import argparse
import http.server
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time

from gi.repository import Gio, GLib

import toolkits
from activation import Probe

HERE = os.path.dirname(os.path.abspath(__file__))
WAYS = ("sight", "told", "untold", "lifted")
ATTACH = re.compile(r"wl_surface[#@]\d+\.attach\(wl_buffer")
WORDS = {"popups": "get_popup(", "grabs": re.compile(r"xdg_popup[#@]\d+\.grab\("), "dismissed": re.compile(r"xdg_popup[#@]\d+\.popup_done\("),
         "tokens": "get_activation_token(", "activates": re.compile(r"xdg_activation_v1[#@]\d+\.activate\(")}
A = "org.a11y.atspi."
WATCHED = 2.5
SECOND = b'''<!DOCTYPE html><title>away-second</title><input id="f" aria-label="Second field" autofocus>
<script>f.oninput = () => fetch("/did", { method: "POST", body: "did second " + f.value }); f.focus();</script>'''


# The accessibility tree, over the bus itself: nothing kept between two questions.

class Tree:
    def __init__(self):
        session = Gio.bus_get_sync(Gio.BusType.SESSION)
        for name in ("IsEnabled", "ScreenReaderEnabled"):
            session.call_sync("org.a11y.Bus", "/org/a11y/bus", "org.freedesktop.DBus.Properties", "Set",
                              GLib.Variant("(ssv)", ("org.a11y.Status", name, GLib.Variant("b", True))), None, 0, 10000)
        address = session.call_sync("org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress", None, None, 0, 10000).unpack()[0]
        flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        self.bus = Gio.DBusConnection.new_for_address_sync(address, flags, None, None)

    def ask(self, at, interface, method, args=None):
        try:
            return self.bus.call_sync(at[0], at[1], interface, method, args, None, 0, 3000).unpack()
        except GLib.Error:
            return None

    def get(self, at, interface, name):
        got = self.ask(at, "org.freedesktop.DBus.Properties", "Get", GLib.Variant("(ss)", (interface, name)))
        return got[0] if got else None

    def children(self, at):
        got = self.ask(at, A + "Accessible", "GetChildren")
        return got[0] if got else []

    def walk(self):
        """Every object, with its name; the registry's root first."""
        todo, seen = [("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root")], set()
        while todo and len(seen) < 4000:
            at = tuple(todo.pop(0))
            if at in seen or at[1].endswith("/null"):
                continue
            seen.add(at)
            yield at, self.get(at, A + "Accessible", "Name") or ""
            todo += self.children(at)

    def interfaces(self, at):
        got = self.ask(at, A + "Accessible", "GetInterfaces")
        return got[0] if got else []

    def find(self, name, interface=None):
        """The object of that name; with `Action`, one that has an action, if any does."""
        first = None
        for at, n in self.walk():
            if n == name and (interface is None or A + interface in self.interfaces(at)):
                if interface != "Action" or self.get(at, A + "Action", "NActions"):
                    return at
                first = first or at
        return first

    def about(self, name):
        """What is under the objects of that name, for reading."""
        out = []
        for at, n in list(self.walk()):
            if n == name:
                todo = [(at, 0)]
                while todo and len(out) < 24:
                    o, deep = todo.pop()
                    role = self.ask(o, A + "Accessible", "GetRoleName")
                    out.append([deep, role[0] if role else None, self.get(o, A + "Accessible", "Name"), self.get(o, A + "Action", "NActions")])
                    todo += [(tuple(c), deep + 1) for c in reversed(self.children(o))]
        return out

    def text(self, at):
        got = self.ask(at, A + "Text", "GetText", GLib.Variant("(ii)", (0, -1)))
        return got[0] if got else None

    def says(self, words):
        """Some object says it, by its name or its text."""
        return any(n == words or A + "Text" in self.interfaces(at) and self.text(at) == words for at, n in self.walk())

    def act(self, at, wanted=()):
        """The control's own action: one of the wanted names if it has it, else its first."""
        names = []
        for i in range(self.get(at, A + "Action", "NActions") or 0):
            got = self.ask(at, A + "Action", "GetName", GLib.Variant("(i)", (i,)))
            names.append(got[0] if got else "")
        if not names:
            return names, None
        i = next((names.index(w) for w in wanted if w in names), 0)
        got = self.ask(at, A + "Action", "DoAction", GLib.Variant("(i)", (i,)))
        return names, bool(got and got[0])


# The app, what it prints, and its own Wayland log.

class App:
    def __init__(self, name, root, rt, work):
        self.name, self.log_path = name, os.path.join(work, f"{name}.log")
        self.did, self.lock, self.version = [], threading.Lock(), None
        env = toolkits.client_env(root, rt, ["WAYLAND_DEBUG=client", "ACCESSIBILITY_ENABLED=1", "GNOME_ACCESSIBILITY=1",
                                             "QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1", "QT_ACCESSIBILITY=1"])
        for k in ("GTK_A11Y", "NO_AT_BRIDGE"):
            env.pop(k, None)
        self.server = None
        script = {"gtk4": "away_gtk4.py", "gtk3": "away_gtk3.py", "qt-widgets": "away_qt.py"}.get(name)
        if script:
            argv = [sys.executable, os.path.join(HERE, script)]
        else:
            url = self.serve()
            profile = os.path.join(work, f"{name}-profile")
            os.makedirs(profile)
            if name == "firefox":
                with open(os.path.join(profile, "user.js"), "w") as f:
                    for k, v in toolkits.FIREFOX_PREFS.items():
                        f.write(f'user_pref("{k}", {toolkits.pref_value(v)});\n')
                argv = [os.path.join(root, "usr/lib64/firefox/firefox"), "--no-remote", "--profile", profile, "--new-window", url]
            else:
                argv = [os.path.join(root, "usr/lib64/chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox",
                        "--no-first-run", "--no-default-browser-check", "--disable-background-networking", "--disable-component-update",
                        "--password-store=basic", "--force-renderer-accessibility", f"--user-data-dir={profile}", url]
        log = open(self.log_path, "w")
        self.p = subprocess.Popen(argv, env=env, stdout=subprocess.PIPE if script else log, stderr=log, start_new_session=True)
        if script:
            threading.Thread(target=self.read, daemon=True).start()

    def heard(self, line):
        with self.lock:
            if line.startswith("ready"):
                self.version = line[6:]
            elif line.startswith("did "):
                self.did.append((time.monotonic(), line[4:]))

    def read(self):
        for raw in self.p.stdout:
            self.heard(raw.decode(errors="replace").strip())

    def serve(self):
        app = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def answer(self, body):
                self.send_response(200)
                self.send_header("Content-Type", "text/html")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                self.answer(open(os.path.join(HERE, "away.html"), "rb").read() if self.path == "/" else SECOND)

            def do_POST(self):
                app.heard(self.rfile.read(int(self.headers.get("Content-Length", 0))).decode())
                self.answer(b"")

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return f"http://127.0.0.1:{self.server.server_address[1]}/"

    def since(self, t0, word):
        with self.lock:
            return next(((round((t - t0) * 1000), line) for t, line in self.did if t >= t0 and line.startswith(word)), (None, None))

    def last(self, word):
        with self.lock:
            return next((line[len(word) + 1:] for _, line in reversed(self.did) if line.startswith(word)), None)

    def size(self):
        return os.path.getsize(self.log_path)

    def logged(self, start):
        with open(self.log_path, errors="replace") as f:
            f.seek(start)
            lines = f.read().splitlines()
        return {k: sum(1 for x in lines if (w in x if isinstance(w, str) else w.search(x))) for k, w in WORDS.items()}

    def watch(self, start, t0, long):
        """ms from t0 to each new buffer in the log after `start`, for the whole time."""
        out = []
        with open(self.log_path, errors="replace") as f:
            f.seek(start)
            while time.monotonic() - t0 < long:
                n = sum(1 for x in f.read().splitlines() if ATTACH.search(x))
                out += [round((time.monotonic() - t0) * 1000)] * n
                time.sleep(0.004)
        return out

    def drew(self, start, t0, long):
        """ms from t0 to the first new buffer in the log after `start`."""
        with open(self.log_path, errors="replace") as f:
            f.seek(start)
            while time.monotonic() - t0 < long:
                if any(ATTACH.search(x) for x in f.read().splitlines()):
                    return round((time.monotonic() - t0) * 1000)
                time.sleep(0.004)
        return None


def more(name, tree, ctl, ask, windows, app, wid, mine, first, other, what):
    """One thing in an app that has just started: a menu, or typing on a desktop that is in no row."""
    is_front = what.endswith("-front")
    ask({"cmd": "trial_set", "untold": False, "menus": "kept" in what, "no_row": True})
    if not is_front:
        ask({"cmd": "test_desktop_go", "desktop": other})
    ask({"cmd": "test_focus", "id": wid if is_front else mine[other]})
    time.sleep(1.5)

    def tell(case, **got):
        print(json.dumps({"toolkit": name, "more": what, "case": case, **got}), flush=True)

    def menus():
        """Every object whose role says menu, or that is a row of one: role, name, actions."""
        out = []
        for at, n in tree.walk():
            role = (tree.ask(at, A + "Accessible", "GetRoleName") or [""])[0]
            if n.startswith("Choose") or "menu" in role and n != "" and name not in ("firefox", "chromium"):
                out.append([role, n, tree.get(at, A + "Action", "NActions")])
        return out

    if what.startswith("menu"):
        before = menus()
        start, t0 = app.size(), time.monotonic()
        names, taken = tree.act(tree.find("Options", "Action"), ("ShowMenu", "showMenu"))
        time.sleep(1.5)
        logged = app.logged(start)
        tell("open", actions=names, taken=taken, before=before, now=menus(), **{k: logged[k] for k in ("popups", "grabs", "dismissed")})
        row, t1 = tree.find("Choose second", "Action"), time.monotonic()
        chosen, chose = tree.act(row) if row else (None, None)
        time.sleep(1.5)
        did, logged = app.since(t1, "menu"), app.logged(start)
        tell("choose", row=bool(row), actions=chosen, taken=chose, did=did[0], chosen=did[1], dismissed=logged["dismissed"],
             keyboard="app" if next((w["id"] == wid for w in windows() if w["focused"]), False) else "person")
        return
    # Typing: the person types in another window of the same app, and the agent in this one, by turns.
    had = {w["id"] for w in windows()}
    tree.act(tree.find("Open another", "Action"))
    time.sleep(3)
    new = next((w for w in windows() if w["id"] not in had), None)
    if not new:
        return tell("typed", window=False)
    ask({"cmd": "test_focus", "id": new["id"]})
    time.sleep(0.5)
    if at := tree.find("Second field"):
        tree.ask(at, A + "Component", "GrabFocus")
    time.sleep(0.5)
    at, start = tree.find("Name field"), app.size()
    for turn, (mine_key, codes) in enumerate([(30, [48, 46]), (32, [18, 33]), (34, [35, 23])]):
        ask({"cmd": "test_key", "code": mine_key})
        if turn != 1:  # once without asking for the focus again
            tree.ask(at, A + "Component", "GrabFocus")
            time.sleep(0.2)
        ask({"cmd": "trial_type", "id": wid, "codes": codes})
        time.sleep(0.5)
    ask({"cmd": "test_key", "code": 36})
    time.sleep(1)
    now = {w["id"]: w for w in windows()}
    tell("typed", person_wants="adgj", person=app.last("second"), agent_wants="bcefhi", agent=app.last("text"),
         activates=app.logged(start)["activates"], keyboard="person" if now[new["id"]]["focused"] else "other", in_sight=now[wid]["in_sight"])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="build/toolkits/root")
    ap.add_argument("--target", default="target/checked")
    ap.add_argument("--more", help="menu-kept, menu-refused (with -front: in sight, with the keyboard) or typed: one of them, in a fresh app")
    ap.add_argument("--only", default="gtk4,gtk3,qt-widgets,firefox,chromium")
    args = ap.parse_args()
    root, target = os.path.abspath(args.root), os.path.abspath(args.target)
    tree, rows, bad = Tree(), 0, []

    for name in args.only.split(","):
        work = tempfile.mkdtemp(prefix="away-")
        comp, rt, ctl = toolkits.start_compositor(os.path.join(target, "rouge-compositor"), work, 1)

        def ask(req):
            got = ctl.ask(req)
            if not got.get("ok"):
                raise RuntimeError(f"{req}: {got.get('error')}")
            return got

        def windows():
            return [w for w in ctl.ask({"cmd": "windows"})["windows"] if w["mapped"]]

        app = None
        try:
            env = dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="toolkits")
            first = ctl.ask({"cmd": "desktops"})["rows"][0]["in_sight"]
            here = Probe(target, env)
            here("toplevel 300 200 3355aa")
            mine = {first: windows()[0]["id"]}
            app = App(name, root, rt, work)
            window = toolkits.find_window(ctl, "away-app", 60)
            if not window:
                raise RuntimeError("no window: " + open(app.log_path, errors="replace").read()[-1200:])
            wid = window["id"]
            other = ask({"cmd": "test_desktop_add", "output": None})["desktop"]
            ask({"cmd": "test_desktop_go", "desktop": other})
            there = Probe(target, env)
            there("toplevel 300 200 aa5533")
            mine[other] = next(w["id"] for w in windows() if w["id"] not in (wid, mine[first]))
            ask({"cmd": "test_desktop_go", "desktop": first})
            end = time.monotonic() + 40
            while not (button := tree.find("Count", "Action")) and time.monotonic() < end:
                time.sleep(0.5)
            print(json.dumps({"toolkit": name, "version": app.version, "tree": sum(1 for _ in tree.walk()), "has_button": bool(button)}), flush=True)
            print(json.dumps({"toolkit": name, "options": tree.about("Options")}), flush=True)
            if not button:
                raise RuntimeError("its tree has no such button")

            if args.more:
                more(name, tree, ctl, ask, windows, app, wid, mine, first, other, args.more)
                rows += 1
                continue
            n = 0
            for way in WAYS:
                ask({"cmd": "trial_set", "untold": way == "untold", "menus": False})
                ask({"cmd": "test_desktop_go", "desktop": first})
                time.sleep(0.5)
                if way != "sight":
                    ask({"cmd": "test_desktop_go", "desktop": other})
                person = mine[first if way == "sight" else other]
                ask({"cmd": "test_focus", "id": person})
                time.sleep(1.5)
                now = next(w for w in windows() if w["id"] == wid)
                if (now["in_sight"], now["suspended"]) != (way == "sight", way in ("told", "lifted")) or now["focused"]:
                    raise RuntimeError(f"{way}: the window is not as meant: {now['in_sight']}, {now['suspended']}, {now['focused']}")

                def lift(on):
                    if way == "lifted":
                        ask({"cmd": "trial_lift", "id": wid, "on": on})

                def act(at, wanted=()):
                    """An act: when it began, what the control can do, whether it was taken, ms to a new buffer."""
                    lift(True)
                    start, t0 = app.size(), time.monotonic()
                    names, taken = tree.act(at, wanted) if at else (None, None)
                    return start, t0, names, taken, app.watch(start, t0, WATCHED)

                def after(drew, did):
                    """The first new buffer, how many, and the first since the app's code ran."""
                    return {"drew": drew[0] if drew else None, "buffers": len(drew), "drew_after": next((t for t in drew if did is not None and t >= did), None)}

                def tell(case, **what):
                    nonlocal rows
                    rows += 1
                    print(json.dumps({"toolkit": name, "way": way, "case": case, **what}), flush=True)

                # A button.
                n += 1
                start, t0, names, taken, drew = act(tree.find("Count", "Action"))
                did = app.since(t0, "count")
                tell("count", actions=names, taken=taken, did=did[0], tree=tree.says(f"Count is {n}"), **after(drew, did[0]))
                if way == "sight" and did[0] is None:
                    bad.append(f"{name}: the button did nothing in sight, so nothing is said of the other ways")
                lift(False)
                # Three presses in a row: is the last one drawn?
                button = tree.find("Count", "Action")
                lift(True)
                start, t0 = app.size(), time.monotonic()
                for _ in range(3):
                    n += 1
                    tree.act(button)
                    time.sleep(0.05)
                drew = app.watch(start, t0, WATCHED)
                did = app.since(t0, f"count {n}")
                tell("count-3", did=did[0], tree=tree.says(f"Count is {n}"), **after(drew, did[0]))
                lift(False)
                if way == "told":
                    start, t0 = app.size(), time.monotonic()
                    ask({"cmd": "trial_lift", "id": wid, "on": True})
                    drew = app.drew(start, t0, WATCHED)
                    ask({"cmd": "trial_lift", "id": wid, "on": False})
                    tell("picture", drew=drew)
                    time.sleep(0.5)

                # A text.
                words, field = f"Text {way}", tree.find("Name field", "EditableText") or tree.find("Name field")
                lift(True)
                start, t0 = app.size(), time.monotonic()
                kinds = [i.removeprefix(A) for i in tree.interfaces(field)] if field else []
                got = tree.ask(field, A + "EditableText", "SetTextContents", GLib.Variant("(s)", (words,))) if "EditableText" in kinds else None
                drew = app.watch(start, t0, WATCHED)
                did = app.since(t0, f"text {words}")[0]
                tell("text", found=bool(field), can_set="EditableText" in kinds, taken=bool(got and got[0]), did=did,
                     tree=field is not None and tree.text(field) == words, **after(drew, did))
                lift(False)

                # A menu.
                for case, kept in (("menu", False), ("menu-kept", True)):
                    ask({"cmd": "trial_set", "untold": way == "untold", "menus": kept})
                    options = tree.find("Options", "Action")
                    start, t0, names, taken, drew = act(options, ("ShowMenu", "showMenu"))
                    row = tree.find("Choose second" if kept else "Choose first", "Action") or tree.find("Choose second" if kept else "Choose first")
                    of_menu = app.logged(start)
                    t1 = time.monotonic()
                    chosen, chose = tree.act(row) if row else (None, None)
                    time.sleep(1)
                    did = app.since(t1, "menu")
                    ended = app.logged(start)
                    tell(case, actions=names, taken=taken, drew=drew[0] if drew else None, buffers=len(drew), **{k: of_menu[k] for k in ("popups", "grabs", "dismissed")},
                         row=bool(row), row_actions=chosen, chose=chose, did=did[0], chosen=did[1], dismissed_after=ended["dismissed"])
                    # Closed again, if it is still open.
                    if ended["popups"] > ended["dismissed"] and did[0] is None and options:
                        tree.act(options, ("ShowMenu", "showMenu"))
                        time.sleep(0.5)
                    lift(False)
                ask({"cmd": "trial_set", "untold": way == "untold", "menus": False})

                # Another window.
                before = {w["id"] for w in windows()}
                start, t0, names, taken, drew = act(tree.find("Open another", "Action"))
                time.sleep(1.5)
                new = next((w for w in windows() if w["id"] not in before), None)
                logged = app.logged(start)
                tell("another", taken=taken, did=app.since(t0, "another"), window=bool(new), tokens=logged["tokens"], activates=logged["activates"],
                     where=new and {"desktop": "first" if new["desktop"] == first else "other", "in_sight": new["in_sight"], "keyboard": new["focused"]})
                lift(False)

                # Keys to the window's client alone: the person is in another app, then in the same one.
                def typed(case, codes, words):
                    at = tree.find("Name field")
                    lift(True)
                    start, t0 = app.size(), time.monotonic()
                    focus = tree.ask(at, A + "Component", "GrabFocus") if at else None
                    time.sleep(0.3)
                    sent = ask({"cmd": "trial_type", "id": wid, "codes": codes})
                    drew = app.watch(start, t0, 2)
                    did = app.since(t0, "text")
                    logged = app.logged(start)
                    tell(case, focus=bool(focus and focus[0]), same=sent["same"], keyboards=sent["keyboards"], did=did[0], has=words in (app.last("text") or ""),
                         drew=drew[0] if drew else None, activates=logged["activates"], keyboard=next((w["id"] == wid for w in windows() if w["focused"]), None), **(extra() if case == "typed-same" else {}))
                    lift(False)

                def extra():
                    ask({"cmd": "test_key", "code": 32})
                    time.sleep(0.5)
                    return {"person_before": before_text, "person_after": app.last("second")}

                ask({"cmd": "test_focus", "id": person})
                typed("typed", [48, 46], "bc")
                if new:
                    ask({"cmd": "test_focus", "id": new["id"]})
                    time.sleep(0.5)
                    if at := tree.find("Second field"):
                        tree.ask(at, A + "Component", "GrabFocus")
                    time.sleep(0.3)
                    ask({"cmd": "test_key", "code": 30})
                    time.sleep(0.5)
                    before_text = app.last("second")
                    typed("typed-same", [18, 33], "ef")
                    # Which of the app's windows is which, by the size its tree says.
                    frames = [(n, tree.ask(at, A + "Component", "GetExtents", GLib.Variant("(u)", (1,)))) for at, n in tree.walk() if n.startswith("away-")]
                    tell("sizes", tree=[(n, e[0][2:] if e else None) for n, e in frames],
                         windows=[(w["title"], w["width"], w["height"]) for w in windows() if (w["title"] or "").startswith("away-")])
                    ask({"cmd": "close", "id": new["id"]})
                    time.sleep(1)
            print(json.dumps({"toolkit": name, "alive": app.p.poll() is None}), flush=True)
            here.p.kill()
            there.p.kill()
        except Exception as e:  # one toolkit's trouble leaves the others theirs
            bad.append(f"{name}: {type(e).__name__}: {str(e).replace(work, 'WORK')}")
        finally:
            if app:
                if app.server:
                    app.p.server = app.server
                toolkits.stop_window(app.p)
            comp.terminate()
            try:
                comp.wait(10)
            except subprocess.TimeoutExpired:
                comp.kill()
            shutil.rmtree(work, ignore_errors=True)

    for b in bad:
        print("TROUBLE", b)
    print(f"{'FAIL' if bad or not rows else 'PASS'}: {rows} rows, {len(bad)} troubles")
    sys.exit(1 if bad or not rows else 0)


if __name__ == "__main__":
    main()
