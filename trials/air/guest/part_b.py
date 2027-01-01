"""B. Developer Mode, an environment that downloads from the moment it is made (T2986), a shell
(T2872, T2988), the window's size (T2916), tabs and the keyboard (T507), the context menu and the
menus in the bar (T2981). The environment stays for the later parts; `clean` takes it away."""
import random
import time

import environments as envs
import measure
from report import check, fact, say, skip
from session import App, Stop, until
from shell import Shell, said as shell_names

APP = "com.rougeos.Terminal"


class Terminal(App):
    def __init__(self, desk):
        super().__init__(desk, APP, "terminal")
        self.folder = self.person.user / "Projects"

    def chord(self, action):
        """Terminal's own shortcuts (apps/terminal/src/terminal.tsx): with Control they take Shift."""
        if self.desk.shortcut == "meta":
            return f"meta+{action}"
        return f"ctrl+shift+{action}"

    def screens(self):
        return [k.removeprefix("terminal-screen-") for k in self.ids() if k.startswith("terminal-screen-")]

    def line(self, text):
        self.desk.type(text, enter=True)
        time.sleep(0.6)

    def said_by_shell(self, code):
        """What CODE writes in the shell that has the keyboard, with no press first; None if typing
        does not reach one."""
        name = f"air-{random.getrandbits(24):06x}"
        self.desk.key("ctrl+u")
        self.line(f"{code} >{name}")
        got = until(lambda: self.person.read(f"Projects/{name}"), 6)
        self.person.run("rm", "-f", "--", str(self.folder / name))
        return got.strip() if got is not None else None

    def listen(self):
        """Typed text before a window is attached is lost: type until a file shows it."""
        return bool(until(lambda: self.said_by_shell("echo ready") == "ready", 45, 1))


def download(box):
    person = box.person
    used = envs.disk_used(person)
    began = time.monotonic()
    said = envs.developer_mode(person, True)
    ids = until(lambda: envs.records(person), 30, 1)
    if not check("B.developer mode: on, and one environment is made", said in ("done", "already") and ids and len(ids) == 1,
                 {"said": said, "environments": len(ids or [])}):
        return None
    ident = ids[0]
    starts = until(lambda: envs.fetching(person, ident) or envs.is_ready(person, ident), 30, 1)
    check("B.download: T2986, the download starts with no app open", starts, envs.fetching(person, ident) or "ready")
    ready = until(lambda: envs.is_ready(person, ident), 420, 3)
    check("B.download: the image arrives", ready,
          {"seconds": round(time.monotonic() - began), "account grew by GiB": round(envs.disk_used(person) - used, 2),
           "said": envs.fetching(person, ident)})
    return ident


def shell_opens(box, app, ident):
    since = measure.now()
    took = app.start()
    if not check("B.terminal: opens from Command-Space", took is not None, took):
        box.desk.shot("B-no-terminal")
        return False
    press = f"terminal-new-{ident}"
    began = time.monotonic()
    if app.wait(press, 60):
        app.press(press)
    came = until(app.screens, 420, 1)
    if not check("B.shell: one press opens a shell", came, {"seconds": round(time.monotonic() - began, 1), "nodes": sorted(app.ids())[:12]}):
        box.desk.shot("B-no-shell")
        say("terminal's journal", measure.app_lines(app, since)[0][-6:])
        return False
    time.sleep(3)
    got = app.said_by_shell("echo typed")
    if not check("B.shell: typed text reaches it with no press first", got == "typed", {"got": got, "focused": app.focused()}):
        box.desk.shot("B-no-keyboard")
        app.press(f"terminal-screen-{app.screens()[0]}")
        if not app.listen():
            return False
    app.desk.key("ctrl+u")
    app.line("IGNOREEOF=20; set +m")
    return True


def account_shell(box, app):
    got = app.said_by_shell('{ s=$(getent passwd "$(id -un)" | cut -d: -f7); [ -n "$s" ] && [ -x "$s" ] && echo true || echo false; }')
    check("B.T2988: the account's name has a shell that is there in the environment", got == "true", got)


def resize(box, app):
    desk = box.desk
    before = app.said_by_shell("stty size")
    w = desk.window(APP)
    x, y = w["x"] + w["width"] - 2, w["y"] + w["height"] - 2
    # Smaller where the screen leaves no room to grow.
    dx = 140 if x + 150 < desk.width else -160
    dy = 90 if y + 100 < desk.usable[1] + desk.usable[3] else -120
    desk.drag((x, y), (x + dx, y + dy))
    time.sleep(1.5)
    now = desk.window(APP)
    after = app.said_by_shell("stty size")
    changed = (now["width"], now["height"]) != (w["width"], w["height"])
    if not check("B.resize: a drag of the corner changes the window and the shell's size", changed and before and after and before != after,
                 {"window": [[w["width"], w["height"]], [now["width"], now["height"]]], "shell": [before, after]}):
        desk.shot("B-resize")


def new_tab(app, name):
    had = app.screens()
    app.desk.key(app.chord("t"))
    until(lambda: app.screens() and app.screens() != had, 60, 1)
    time.sleep(2)
    app.desk.key("ctrl+u")
    app.line(f"m={name}; IGNOREEOF=20; set +m")
    return (app.screens() or [None])[0]


def tabs(box, app):
    app.desk.key("ctrl+u")
    app.line("m=ONE")
    one = app.screens()[0]
    two = new_tab(app, "TWO")
    got = app.said_by_shell("echo $m")
    check("B.tabs: a new tab shows a new shell that has the keyboard", two != one and got == "TWO", got)
    for label, tab, want in (("the first tab", one, "ONE"), ("the second tab", two, "TWO"), ("the tab already in front", two, "TWO")):
        app.press(f"terminal-tabs-{tab}")
        time.sleep(1)
        got = app.said_by_shell("echo $m")
        if not check(f"B.tabs: after a press on {label}, typed text reaches its shell", got == want, {"got": got, "focused": app.focused()}):
            box.desk.shot("B-tabs")
    app.press(f"terminal-tabs-{two}-close")
    time.sleep(2)
    got = app.said_by_shell("echo $m")
    if not check("B.tabs: after the X of the tab in front, typed text reaches the shell then shown", got == "ONE", {"got": got, "focused": app.focused()}):
        box.desk.shot("B-tabs-closed")


def menu_items(app):
    return [n for n in app.nodes() if str(n.get("role", "")).startswith("menuitem")]


def context(box, app):
    at = app.place(f"terminal-screen-{app.screens()[0]}")
    box.desk.click(*at, right=True)
    rows = until(lambda: menu_items(app), 6)
    names = [n.get("label") or n.get("value") for n in rows or []]
    if not check("B.context menu: a right press in the shell shows its commands", len(names) >= 3, names):
        box.desk.shot("B-context")
    else:
        box.desk.shot("B-context-menu")
    box.desk.key("esc")
    time.sleep(1)
    got = app.said_by_shell("echo back")
    check("B.context menu: after Escape typed text reaches the shell", got == "back", {"got": got, "focused": app.focused()})


def bar(shell, desk):
    """name -> the place on the screen of each thing the menu bar says."""
    for surface, named in shell.surfaces():
        if any(n == "System menu" for n, _ in named):
            size = shell.extents(surface)
            unit = (size[2] / desk.width) if size and size[2] else 1
            out = {}
            for n, path in named:
                box = n and shell.extents(path)
                if box and box[3] < 60:
                    out[n] = ((box[0] + box[2] / 2) / unit, (box[1] + box[3] / 2) / unit)
            return out
    return {}


def bar_menus(box, app):
    try:
        shell = Shell(box.person)
    except LookupError as e:
        skip("B.menu bar: File, New Tab", str(e))
        return
    got = bar(shell, box.desk)
    if not check("B.menu bar: Terminal's menus are in the bar", "File" in got and "Edit" in got, shell_names(got)):
        box.desk.shot("B-bar")
        return
    had = app.screens()
    box.desk.click(*got["File"])
    time.sleep(1.2)
    box.desk.shot("B-file-menu")
    # File's second row is New Tab.
    box.desk.key("down")
    box.desk.key("down")
    box.desk.key("ret")
    new = until(lambda: app.screens() and app.screens() != had, 30, 1)
    time.sleep(2)
    said = app.said_by_shell("echo from-the-bar")
    if not check("B.menu bar: File, New Tab opens a tab that has the keyboard", new and said == "from-the-bar", {"new": bool(new), "got": said}):
        box.desk.shot("B-bar-new-tab")
        box.desk.key("esc")


def run(box):
    ident = download(box)
    if not ident:
        return
    app = Terminal(box.desk)
    since = measure.now()
    try:
        if not shell_opens(box, app, ident):
            return
        box.desk.shot("B-shell")
        for name, fn in (("B.T2988", account_shell), ("B.resize", resize), ("B.tabs", tabs), ("B.context menu", context),
                         ("B.menu bar", bar_menus)):
            box.step(name, lambda: fn(box, app))
        fact("B.terminal memory", measure.memory(app))
        warned, crash = measure.app_lines(app, since)
        check("B.terminal: no crash", not crash, crash[:4])
        fact("B.terminal journal at warning or above", {"count": len(warned), "first": [m[:200] for m in warned[:4]]})
    finally:
        app.quit_hard()
