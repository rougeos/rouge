#!/usr/bin/env python3
"""What Orca says at each key, place by place in the desktop (T2602): a list for a person to read, not a
check. Each place is the desktop's own check's session (our compositor, headless, with that check's
stand-ins), Orca started against it, keys sent to the compositor, and for each key the speech Orca logged
and the object that says it has the focus. Run by orca-walk.sh, which builds and fetches what it needs:

    python3 tests/tools/orca-walk.py PLACE [PLACE...]     # or: all

Orca gets no keys of its own here, as under our compositor on a computer: what is heard is what focus,
states and announcements bring. Linux, on a test machine: it starts and ends a screen reader."""
import json, os, re, shutil, subprocess, sys, tempfile, time, traceback
from datetime import datetime

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
for folder in ("tests/lib", "packages/components/test", "apps/shell-launcher/test", "apps/shell-switcher/test",
               "apps/shell-questions/test", "apps/shell-controls/test", "apps/shell-notices/test", "apps/lock/test", "apps/installer/test"):
    sys.path.insert(0, os.path.join(KIT, folder))
from gi.repository import Gio, GLib  # noqa: E402
from compositor import ask, start, wait_for  # noqa: E402

OUT = os.environ.get("KIT_JOB_FILES") or tempfile.mkdtemp(prefix="orca-walk-")
ESC, TAB, ENTER, SPACE, UP, DOWN, LEFT, RIGHT, CTRL, SHIFT, LOGO, N, BACK, HOME, SLASH = 1, 15, 28, 57, 103, 108, 105, 106, 29, 42, 125, 49, 14, 102, 53
NAMES = {ESC: "Escape", TAB: "Tab", ENTER: "Return", SPACE: "Space", UP: "Up", DOWN: "Down", LEFT: "Left", RIGHT: "Right", BACK: "Backspace", HOME: "Home"}
FOCUSED, SHOWING = 12, 25


class Tree:
    """The accessibility bus of the session bus at `session`, read in this process."""

    def __init__(self, session):
        bus = Gio.DBusConnection.new_for_address_sync(session, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)
        address = bus.call_sync("org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress", None, None, 0, 5000, None).unpack()[0]
        self.bus = Gio.DBusConnection.new_for_address_sync(address, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)

    def call(self, dest, path, iface, method, args=None):
        try:
            return self.bus.call_sync(dest, path, iface, method, args, None, 0, 2000, None).unpack()
        except GLib.Error:
            return None

    def get(self, dest, path, iface, name):
        r = self.call(dest, path, "org.freedesktop.DBus.Properties", "Get", GLib.Variant("(ss)", (f"org.a11y.atspi.{iface}", name)))
        return None if r is None else r[0]

    def nodes(self):
        """Every object of every app but the reader's own: depth, role, name, description, states, value."""
        out, seen = [], set()
        acc = "org.a11y.atspi.Accessible"

        def go(dest, path, depth):
            if (dest, path) in seen or len(out) > 1500:
                return
            seen.add((dest, path))
            words = (self.call(dest, path, acc, "GetState") or ([0, 0],))[0]
            states = {i + 32 * w for w, s in enumerate(words) for i in range(32) if s >> i & 1}
            name = self.get(dest, path, "Accessible", "Name") or ""
            if depth == 1 and "orca" in name.lower():
                return
            node = {"depth": depth, "role": (self.call(dest, path, acc, "GetRoleName") or ("?",))[0], "name": name,
                    "desc": self.get(dest, path, "Accessible", "Description") or "", "states": states}
            value = self.get(dest, path, "Value", "CurrentValue")
            if value is not None:
                node["value"] = round(value, 2)
            count = self.get(dest, path, "Text", "CharacterCount")
            if count:
                node["text"] = (self.call(dest, path, "org.a11y.atspi.Text", "GetText", GLib.Variant("(ii)", (0, count))) or ("",))[0]
            out.append(node)
            for child in (self.call(dest, path, acc, "GetChildren") or ([],))[0]:
                go(child[0], child[1], depth + 1)

        go("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", 0)
        return out


def line(n):
    flags = [w for bit, w in ((FOCUSED, "focused"), (23, "selected"), (4, "checked"), (20, "pressed"), (10, "expanded"), (8, "enabled")) if bit in n["states"]]
    if 8 in n["states"]:
        flags.remove("enabled")
    else:
        flags.append("disabled")
    more = "".join(f" {k}={json.dumps(n[k], ensure_ascii=False)}" for k in ("desc", "value", "text") if n.get(k) not in (None, ""))
    return f"{n['role']} {json.dumps(n['name'], ensure_ascii=False)} [{','.join(flags)}]{more}"


class Walk:
    """One place with Orca on: `key` and `do` note a step, `end` prints what was said at each."""

    def __init__(self, place, env, session=None, secrets=()):
        self.place, self.steps, self.secrets = place, [], secrets
        session = session or os.environ["DBUS_SESSION_BUS_ADDRESS"]
        self.tree = Tree(session)
        self.debug = os.path.join(tempfile.mkdtemp(prefix="orca-"), "debug.log")
        orca_env = dict(os.environ, **env, DBUS_SESSION_BUS_ADDRESS=session, GSETTINGS_BACKEND="memory", HOME=os.environ["ORCA_HOME"])
        self.note("(the reader starts)")
        self.p = subprocess.Popen([sys.executable, os.environ["ORCA"], "--replace", "--enable", "speech", "--debug-file", self.debug],
                                  env=orca_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, cwd="/tmp")
        time.sleep(12)
        if self.p.poll() is not None:
            raise RuntimeError("Orca did not stay up")
        self.show("as the reader starts")

    def note(self, what, seen=""):
        self.steps.append([datetime.now().strftime("%H:%M:%S.%f"), what, seen])

    def focus(self):
        nodes = self.tree.nodes()
        return nodes, [line(n) for n in nodes if FOCUSED in n["states"]]

    def do(self, what, act, wait=1.8):
        self.note(what)
        act()
        time.sleep(wait)
        self.steps[-1][2] = " | ".join(self.focus()[1][-2:])

    def show(self, what):
        """All that is showing now, into the job's files."""
        nodes = self.tree.nodes()
        with open(os.path.join(OUT, f"{self.place}.tree.txt"), "a") as f:
            f.write(f"=== {what} (after step {len(self.steps)}: {self.steps[-1][1]})\n")
            for n in nodes:
                if SHOWING in n["states"] or n["depth"] < 3:
                    f.write(self.clean("  " * n["depth"] + line(n)) + "\n")

    def clean(self, text):
        for secret in self.secrets:
            text = text.replace(secret, "•" * len(secret))
        return text

    def end(self):
        self.p.terminate()
        try:
            self.p.wait(10)
        except subprocess.TimeoutExpired:
            self.p.kill()
        text = open(self.debug, errors="replace").read()
        said = re.findall(r"^(\d\d:\d\d:\d\d\.\d+) - SPEECH OUTPUT: '(.*?)'(?: \S.*)?$", text, re.M)
        for i, (at, what, seen) in enumerate(self.steps):
            until = self.steps[i + 1][0] if i + 1 < len(self.steps) else "99"
            words = [w for t, w in said if at <= t < until]
            print(self.clean(f"HEARD {self.place} {i:02} | {what} | {json.dumps(words, ensure_ascii=False)} | focus: {seen or '-'}"), flush=True)
        print(f"PLACE {self.place}: {len(self.steps)} steps, {len(said)} utterances", flush=True)


def keys(walk, d, *codes, wait=1.8):
    for code in codes:
        walk.do(NAMES.get(code, str(code)), lambda: d.key(code), wait)


def hold(d, held, code):
    for h in held:
        d.key(h, "press")
    d.key(code)
    for h in reversed(held):
        d.key(h, "release")


def need(what, is_so):
    if not is_so:
        raise RuntimeError(f"it did not come: {what}")


# ---- the places ----

def bar():
    from column import Column
    from shell import window
    c = Column(services=True)
    d = c.d
    try:
        need("the bar", wait_for(lambda: d.node("menu-bar-clock"), 30))
        c.opened.append(window(d.ours))
        need("a window with the keyboard", wait_for(d.focused, 10))
        w = Walk("bar", d.ours)
        w.do("Control-Escape", lambda: hold(d, [CTRL], ESC))
        w.show("the system menu")
        keys(w, d, DOWN, DOWN, DOWN, UP)
        for i in range(10):
            keys(w, d, RIGHT, DOWN)
            w.show(f"menu {i} to the right")
        keys(w, d, ESC, ESC)
        w.do("Control-Escape again", lambda: hold(d, [CTRL], ESC))
        keys(w, d, LEFT, DOWN, DOWN, ENTER, TAB, TAB, ESC, ESC)
        for name, held, code in (("Control-F2", [CTRL], 60), ("Control-F3", [CTRL], 61), ("Command-Option-D", [LOGO, 56], 32), ("Control-F8", [CTRL], 66)):
            w.do(f"{name} (a key for the dock or the bar's items elsewhere)", lambda: hold(d, held, code))
        w.end()
    finally:
        c.stop("orca-bar")


def column():
    from column import Column
    from shell import window
    c = Column(services=True)
    d = c.d
    try:
        need("the bar", wait_for(lambda: d.node("menu-bar-clock"), 30))
        c.opened.append(window(d.ours))
        need("a window with the keyboard", wait_for(d.focused, 10))
        w = Walk("column", d.ours)
        w.do("Control-Command-N (nothing waits)", lambda: hold(d, [CTRL, LOGO], N), 3)
        need("the column", d.node("control-center"))
        w.show("the column")
        keys(w, d, RIGHT, SPACE, SPACE, RIGHT, SPACE, SPACE, DOWN, RIGHT, SPACE, SPACE)
        keys(w, d, TAB, RIGHT, LEFT, TAB, RIGHT, LEFT, TAB, ENTER, DOWN, ESC, TAB, ENTER, DOWN, ESC, TAB, ENTER, ESC, TAB, TAB, TAB)
        w.show("the column, later")
        keys(w, d, ESC, ESC)
        w.end()
    finally:
        c.stop("orca-column")


def wifi():
    import wifi_question_stays as stays
    import column as col
    from shell import window
    c = col.Column(services=True)
    d = c.d
    try:
        need("the bar", wait_for(lambda: d.node("menu-bar-clock"), 30))
        c.opened.append(window(d.ours))
        need("a window with the keyboard", wait_for(d.focused, 10))
        w = Walk("wifi", d.ours, secrets=("zqxv",))
        w.do("Control-Escape", lambda: hold(d, [CTRL], ESC))
        for _ in range(9):
            if d.node("menu-bar-wifi-menu"):
                break
            keys(w, d, RIGHT)
        need("the Wi-Fi menu", d.node("menu-bar-wifi-menu"))
        w.show("the Wi-Fi menu")
        for _ in range(8):
            keys(w, d, DOWN)
            if stays.find_words(d.node("menu-bar-wifi-menu") or {}, "Studio") and "selected" in (stays.find_words(d.node("menu-bar-wifi-menu") or {}, "Studio").get("states") or []):
                break
        w.do("Return on the network Studio", lambda: d.key(ENTER), 3)
        w.show("the password question")
        w.do("z q x v typed", lambda: [d.key(k) for k in (44, 16, 45, 47)])
        w.show("the password typed")
        keys(w, d, TAB, SPACE, TAB, TAB, TAB, ENTER, ESC, ESC)
        w.end()
    finally:
        c.stop("orca-wifi")


def launcher():
    import launcher as L
    from shell import window
    d = L.Desktop(L.BUNDLE, prepare=lambda desk: desk.install("org.example.Songs", "Songs"))
    a = None
    try:
        need("the program", wait_for(lambda: d.now()["ready"], 40))
        a = window(d.ours)
        need("a window with the keyboard", wait_for(d.focused, 10))
        w = Walk("launcher", d.ours)
        w.do("Command-Space", d.chord, 3)
        w.show("the panel")
        keys(w, d, RIGHT, RIGHT, DOWN, TAB, TAB)
        w.do("s", lambda: d.type("s"))
        w.show("results for s")
        keys(w, d, DOWN, DOWN, UP, BACK)
        w.do("qqq (nothing has that name)", lambda: d.type("qqq"), 3)
        w.show("nothing found")
        keys(w, d, ESC, ESC)
        w.do("Command-Space", d.chord, 3)
        w.do("1 2 + 3 typed", lambda: [d.key(2), d.key(3), hold(d, [SHIFT], 13), d.key(4)], 3)
        w.show("a sum")
        keys(w, d, ESC, ESC)
        w.do("Command-? (the list of shortcuts)", lambda: hold(d, [LOGO, SHIFT], SLASH), 3)
        w.show("the shortcuts")
        keys(w, d, DOWN, DOWN, DOWN, DOWN, TAB, TAB, ESC, ESC)
        w.show("the shortcuts, at the end")
        w.end()
    finally:
        if a:
            a.stop()
        d.stop("orca-launcher")


def switcher():
    import launcher as L
    from switcher import Window
    d = L.Desktop(L.BUNDLE, prepare=lambda desk: [desk.install(i, n) for i, n in (("one", "Draw"), ("two", "Mail"), ("three", "Songs"))])
    opened = []
    try:
        need("the program", wait_for(lambda: d.node("menu-bar-clock"), 30))
        for name in ("one", "two", "three"):
            opened.append(Window(d, name))
            time.sleep(1)
        w = Walk("switcher", d.ours)
        w.do("Command down, Tab", lambda: (d.key(LOGO, "press"), d.key(TAB)), 3)
        w.show("the row")
        keys(w, d, TAB, TAB)
        w.do("Shift-Tab", lambda: hold(d, [SHIFT], TAB))
        w.do("Command released", lambda: d.key(LOGO, "release"), 3)
        w.do("Command-Tab, tapped", lambda: hold(d, [LOGO], TAB), 3)
        w.do("Command-H (hides the app)", lambda: hold(d, [LOGO], 35), 3)
        w.do("Command-M (window to the dock)", lambda: hold(d, [LOGO], 50), 3)
        w.end()
    finally:
        for o in opened:
            o.close()
        d.stop("orca-switcher")


def notices():
    import notices as No
    from shell import window
    n = No.Notices(is_read=True)
    d = n.d
    try:
        need("the program", wait_for(lambda: d.node("menu-bar-clock"), 30))
        time.sleep(5)
        n.opened.append(window(d.ours))
        need("a window with the keyboard", wait_for(d.focused, 10))
        w = Walk("notices", d.ours, session=n.session)
        w.do("a notification from Chat arrives", lambda: n.receiver.send(No.CHAT, "a", "Lunch?", "Ann: are you free at noon?"), 4)
        w.show("the banner")
        w.do("Control-Command-N", lambda: hold(d, [CTRL, LOGO], N), 3)
        keys(w, d, TAB, TAB, TAB)
        w.do("Shift-Tab", lambda: hold(d, [SHIFT], TAB))
        keys(w, d, ESC)
        w.do("an app (Files) ends by a fault", lambda: n.quits(No.FILES, No.START), 4)
        w.show("the fault's banner")
        w.do("Control-Command-N", lambda: hold(d, [CTRL, LOGO], N), 3)
        keys(w, d, TAB, ESC)
        w.do("a second notification from Chat", lambda: n.receiver.send(No.CHAT, "b", "Meeting moved", "It is at three now."), 12)
        w.do("Control-Command-N once the banner is gone", lambda: hold(d, [CTRL, LOGO], N), 3)
        w.show("the column with notifications")
        keys(w, d, TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, DOWN, DOWN, SPACE, TAB, ENTER, ESC)
        w.end()
    finally:
        n.stop()


def question():
    import questions as Q
    from shell import window
    q = Q.Questions("rouge-flatpak-ceiling 1\nask files\nask notifications\nask microphone\n")
    d = q.d
    try:
        need("the program", wait_for(lambda: d.node("menu-bar-clock"), 30) and wait_for(lambda: q.service.watcher, 10))
        q.opened.append(window(d.ours))
        need("a window with the keyboard", wait_for(q.focused, 10))
        w = Walk("question", d.ours)
        token = q.token()
        w.do("an app's first start asks", lambda: (q.service.ask(Q.question("1", token)), q.comes(), q.shown("1")), 4)
        w.show("the card")
        keys(w, d, TAB, SPACE, SPACE, TAB, SPACE, TAB, TAB, TAB, DOWN, ESC)
        w.do("a question with warnings comes by itself", lambda: q.service.ask(Q.question("2", maker="not_confirmed", publisher=None, risks=["maker-not-confirmed", "unknown-source"], source="")), 4)
        w.do("Control-Command-N", lambda: hold(d, [CTRL, LOGO], N), 3)
        keys(w, d, TAB, TAB, TAB, TAB, ESC)
        q.service.ask(None)
        q.goes()
        w.do("one thing asked alone (microphone)", lambda: q.service.ask(Q.question("3", kind="alone", permissions=[{"word": "microphone", "on": False, "reason": "For calls"}])), 4)
        w.show("the notice")
        w.do("Control-Command-N", lambda: hold(d, [CTRL, LOGO], N), 3)
        keys(w, d, TAB, TAB, SPACE)
        w.end()
    finally:
        q.stop("orca-question")


def disk():
    import disk_question as D
    import launcher as L
    env, made = {}, {}

    def prepare(desk):
        os.mkdir(desk.at("disks-service"), 0o700)
        desk.install(D.PHOTOS, "Photos")
        made["disks"] = D.Disks(desk.at("disks-service"))
        made["disks"].ends("busy")
        env.update(ROUGE_DISKS_FILE=made["disks"].file, ROUGE_DISKS_SOCKET=made["disks"].path, ROUGE_DISK_HOLDERS=made["disks"].helper)

    d = L.Desktop(L.BUNDLE, env, prepare=prepare)
    try:
        need("the program", wait_for(lambda: d.node("menu-bar-clock"), 30))
        time.sleep(3)
        w = Walk("disk", d.ours)
        w.do("an eject ends: the disk is in use", lambda: made["disks"].ends("busy"), 4)
        w.show("the dialog")
        w.do("Control-Command-N", lambda: hold(d, [CTRL, LOGO], N), 3)
        keys(w, d, TAB, TAB, TAB, ESC)
        w.end()
    finally:
        d.stop("orca-disk")


def memory():
    import memory as M
    m, mine = M.started()
    d = m.d
    try:
        need("the program", mine)
        w = Walk("memory", d.ours)
        w.do("memory runs out", lambda: (m.tell([M.unit("1", M.DRAW, 900), M.unit("2", M.MAIL, 400, windows=2)]), m.comes()), 4)
        w.show("the dialog")
        keys(w, d, TAB, TAB, TAB, TAB, DOWN)
        w.do("memory is enough again", lambda: m.tell(), 4)
        w.end()
    finally:
        m.stop("orca-memory")


def lock_start(name, greeter):
    """The lock's program as the sign-in or as the locked screen, with that check's stand-ins."""
    import signIn as S
    work = tempfile.mkdtemp(prefix=f"walk-{name}-", dir="/tmp")
    folder, home = (os.path.join(work, x) for x in ("shell.d", "home"))
    for made in (folder, home):
        os.mkdir(made, 0o700)
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /usr/bin/env DBUS_SYSTEM_BUS_ADDRESS=unix:path={work}/no-bus DBUS_SESSION_BUS_ADDRESS={os.environ['DBUS_SESSION_BUS_ADDRESS']} "
                f"{shutil.which('node')} {S.CLI} start --app {S.APP} --bundle {S.BUNDLE}\nlock = yes\n")
    env = {"HOME": home, "USER": "greeter" if greeter else S.ANN, "KIT_LANG": "en", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(work, "accounts"),
           "ROUGE_COMPOSITOR_TEST_LEAVE": os.path.join(work, "leave"), **({"XDG_SESSION_CLASS": "greeter"} if greeter else {})}
    return S, work, folder, env


def sign_in(name, greeter):
    S, work, folder, env = lock_start(name, greeter)
    accounts = S.Accounts(os.path.join(work, "accounts"))
    accounts.people, accounts.last = S.EVERYONE, S.ANN
    accounts.says = {"answer": "wrong", "seconds": 0}
    leaves = S.Leaving(os.path.join(work, "leave"))
    comp, log, log_path, ctl = start(1, work, name, "/bin/true", env, (1200, 800), more=("--shell-folders", folder, "--start", "locked"))

    class D:
        def key(self, code, state=None):
            ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

    d = D()
    try:
        need(f"the screen: {open(log_path, errors='replace').read()[-600:]}", wait_for(lambda: os.path.exists(ctl), 15) and wait_for(lambda: ask(ctl, {"cmd": "lock_state"})["program"]["shown"] == 1, 40))
        time.sleep(3)
        w = Walk(name, {"WAYLAND_DISPLAY": name, "XDG_RUNTIME_DIR": os.path.join(work, name)}, secrets=("zqxv",))
        w.show("the screen")
        w.do("z q typed", lambda: [d.key(44), d.key(16)])
        w.do("x v typed", lambda: [d.key(45), d.key(47)])
        keys(w, d, BACK)
        w.do("Return (wrong password)", lambda: d.key(ENTER), 4)
        keys(w, d, ESC, TAB, TAB, TAB, TAB, TAB, TAB)
        w.do("Shift-Tab", lambda: hold(d, [SHIFT], TAB))
        keys(w, d, RIGHT, LEFT, ENTER)
        w.show("after Return on an item")
        keys(w, d, DOWN, TAB, TAB, ESC, ESC, RIGHT, RIGHT, LEFT)
        w.end()
    finally:
        comp.kill()
        log.close()


def admin():
    import question as AQ
    S, work, folder, env = lock_start("admin", False)
    accounts = AQ.Accounts(os.path.join(work, "accounts"))
    env["USER"] = "ada"
    comp, log, log_path, ctl = start(1, work, "admin", "/bin/true", env, (1200, 800), more=("--shell-folders", folder, "--start", "locked"))

    class D:
        def key(self, code, state=None):
            ask(ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

    d = D()
    program = lambda: ask(ctl, {"cmd": "lock_state"})
    try:
        need("the lock", wait_for(lambda: os.path.exists(ctl), 15) and wait_for(lambda: accounts.line, 40) and wait_for(lambda: program()["program"]["shown"] == 1, 40))
        time.sleep(3)
        for code in (47, 17, ENTER):
            d.key(code)
        need("the desktop open", wait_for(lambda: program()["lock"]["stage"] == "open", 20))
        w = Walk("admin", {"WAYLAND_DISPLAY": "admin", "XDG_RUNTIME_DIR": os.path.join(work, "admin")}, secrets=("zqxv",))
        w.do("a restart asks for an administrator", lambda: accounts.puts(what="restart", people=[AQ.MARIE], by=[AQ.ADA, AQ.TOM]), 5)
        w.show("the question")
        w.do("z q x v typed", lambda: [d.key(k) for k in (44, 16, 45, 47)])
        keys(w, d, TAB, TAB, TAB, TAB, DOWN, ESC)
        w.end()
    finally:
        comp.kill()
        log.close()


def installer():
    import check as I
    s = I.Stick(seconds=12)
    try:
        w = Walk("installer", {})

        class D:
            def key(self, code):
                subprocess.run(["wtype", "-k", {TAB: "Tab", ENTER: "Return", SPACE: "space", ESC: "Escape", DOWN: "Down"}[code]], check=True)

        d = D()
        w.show("the first page")
        keys(w, d, TAB, TAB, TAB, TAB, TAB, TAB)
        keys(w, d, TAB, SPACE, wait=2.5)
        w.show("after Space on the seventh stop")
        keys(w, d, ENTER, wait=2.5)
        w.show("after Return")
        keys(w, d, TAB, SPACE, wait=2.5)
        w.show("after Space on a disk")
        keys(w, d, TAB, TAB, SPACE, wait=2.5)
        w.do("waiting while it installs", lambda: None, 20)
        w.show("the end page")
        keys(w, d, TAB, TAB)
        w.end()
    finally:
        s.stop()


def bluetooth():
    import bluetooth_tile as B
    from driving import key
    a = B.started()
    try:
        w = Walk("bluetooth", {})

        class D:
            def key(self, code):
                key({TAB: "Tab", ENTER: "Return", SPACE: "space", ESC: "Escape", DOWN: "Down", RIGHT: "Right"}[code])

        d = D()
        w.show("the tile")
        keys(w, d, TAB, RIGHT, ENTER)
        keys(w, d, SPACE)
        w.show("after Space")
        keys(w, d, DOWN, DOWN, ESC, TAB, ENTER, DOWN, ESC)
        w.end()
    finally:
        a.stop()


PLACES = {"bluetooth": bluetooth, "bar": bar, "column": column, "wifi": wifi, "launcher": launcher, "switcher": switcher, "notices": notices, "question": question,
          "disk": disk, "memory": memory, "signin": lambda: sign_in("signin", True), "lock": lambda: sign_in("lock", False), "admin": admin, "installer": installer}

if __name__ == "__main__":
    wanted = list(PLACES) if sys.argv[1:] == ["all"] else sys.argv[1:]
    broke = []
    for place in wanted:
        try:
            PLACES[place]()
        except Exception:
            broke.append(place)
            print(f"BROKEN {place}: {traceback.format_exc()[-900:]}", flush=True)
    print(f"WALKED: {len(wanted) - len(broke)} of {len(wanted)}, broken: {broke}", flush=True)
    os._exit(0 if not broke else 1)
