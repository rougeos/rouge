"""The keys that switch between apps and between one app's windows (T2208, D264)."""
import json
import os
import socket
import time

SECONDS = (15, 15)  # pixman and gles on a hosted runner, as the check prints them

# The kernel's numbers.
ESC, TAB, SHIFT, GRAVE, DOT, ALT, SPACE, LEFT, RIGHT, META = 1, 15, 42, 41, 52, 56, 57, 105, 106, 125


def step(hc, renderer, target, work):
    for chosen in ("command", "control"):
        rt = os.path.join(work, f"{renderer}-switcher-{chosen}")
        folder = os.path.join(rt, "config")
        os.makedirs(folder, 0o700)
        with open(os.path.join(folder, "keyboard.json"), "w") as f:
            json.dump({"shortcutKey": chosen}, f)
        # (With Control the layout is Russian, which types a letter in the period's place.)
        comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-switcher-{chosen}", {
            "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": folder,
            "XKB_DEFAULT_LAYOUT": "us" if chosen == "command" else "ru"})
        probes = []
        try:
            hc.wait_for(lambda: hc.ask(ctl, {"cmd": "info"}).get("shortcut_key") == chosen)
            (command if chosen == "command" else control)(hc, renderer, target, ctl, cenv, log, probes)
        finally:
            for p in probes:
                p.close()
            hc.stop(comp, log)
    kept(hc, renderer, target, work)


def kept(hc, renderer, target, work):
    """Where the key is not the switcher's: under the lock and under a question of the system; and
    over the launcher, which goes."""
    say = lambda ok, what: hc.check(ok, f"{renderer}: switcher: {what}")
    rt = os.path.join(work, f"{renderer}-switcher-kept")
    os.mkdir(rt, 0o700)
    panel, sock = "org.rouge.Shell.launcher", os.path.join(rt, "prompt.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    piece = f"command = {probe} --connect {sock}\nfeed = yes\nlauncher = {panel}\n"
    with hc.lock_with(renderer, target, rt, "wayland-switcher-kept", "right", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, pieces={"prompt": piece}) as c:
        prompt = hc.ShellProbe(listener)
        d = Desk(hc, target, c.ctl, c.cenv, [])
        other = d.app("other")
        try:
            here = d.focused()["id"]
            prompt(f"layer {panel} overlay 200 120 cc2222 anchor=t margin=50 keyboard=exclusive")
            time.sleep(0.5)
            d.chord(META, SPACE)
            hc.wait_for(lambda: d.focused() is None, 5)
            open_ = d.focused() is None
            d.chord(META, TAB)
            got = open_, d.focused() and d.focused()["id"] != here
            say(got == (True, True), f"with the launcher open it goes and the switch is made: {got}")

            here = (d.focused() or {}).get("id")
            c.menu("layer question overlay 100 100 00ff00 keyboard=exclusive")
            time.sleep(0.3)
            before = counted(c.menu)
            d.chord(META, TAB)
            d.chord(META, GRAVE)
            seen = counted(c.menu)[0] - before[0]
            c.menu("layer-destroy question")
            time.sleep(0.3)
            got = seen, (d.focused() or {}).get("id") == here
            say(got == (2, True), f"under a question of the system it does nothing, and the question sees Command alone: {got}")

            c.click_menu()
            c.orders()
            is_locked = hc.stage_is(c.ctl, "locked")
            before = [w["id"] for w in d.windows()]
            d.chord(META, TAB)
            d.chord(META, GRAVE)
            got = is_locked, d.focused(), [w["id"] for w in d.windows()] == before
            say(got == (True, None, True), f"under the lock it does nothing: {got}")
        finally:
            other.close()
            prompt.close()


class Desk:
    def __init__(self, hc, target, ctl, cenv, probes):
        self.hc, self.target, self.ctl, self.cenv, self.probes = hc, target, ctl, cenv, probes

    def app(self, name, windows=1):
        """A program of its own, with a window called NAME and more called NAME too."""
        p = self.hc.Probe(self.target, self.cenv)
        self.probes.append(p)
        p(f"toplevel 300 200 3355aa app={name}")
        if windows > 1:
            p(f"extra {windows - 1} 200 150 aa5533")
        time.sleep(0.3)
        return p

    def windows(self):
        return self.hc.ask(self.ctl, {"cmd": "windows"})["windows"]

    def focused(self):
        return next((w for w in self.windows() if w["focused"]), None)

    def on(self):
        """The app id of the window that has the keyboard."""
        w = self.focused()
        return w and w["app_id"]

    def key(self, code, state=None):
        self.hc.ask(self.ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

    def chord(self, mod, *codes):
        """`mod` held, each of `codes` pressed and let go, `mod` let go."""
        self.key(mod, "press")
        for c in codes:
            self.key(c)
        self.key(mod, "release")
        time.sleep(0.05)


def counted(probe):
    """(key presses, enters, releases) that a client has seen."""
    words = probe("keys").split()
    return int(words[1]), int(words[3]), int(words[5])


def command(hc, renderer, target, ctl, cenv, log, probes):
    say = lambda ok, what: hc.check(ok, f"{renderer}: switcher: {what}")
    d = Desk(hc, target, ctl, cenv, probes)
    a, b, c = d.app("a"), d.app("b"), d.app("c")
    say(d.on() == "c", f"three apps, the last opened has the keyboard: {d.on()}")

    # A tap goes to the app before, and the next tap back.
    d.chord(META, TAB)
    first = d.on()
    d.chord(META, TAB)
    say((first, d.on()) == ("b", "c"), f"a tap goes to the app before, and back: {first}, {d.on()}")

    # Held: nobody has the keyboard, the choice is made as Command comes up, and no client sees more
    # than Command going down.
    for p in (a, b, c):
        p("kevents")
    before = [counted(p) for p in (a, b, c)]
    d.key(META, "press")
    d.key(TAB)
    d.key(TAB)
    held = d.on()
    d.key(META, "release")
    time.sleep(0.1)
    after = [counted(p) for p in (a, b, c)]
    seen = [(x[0] - y[0], x[2] - y[2]) for x, y in zip(after, before)]
    say(held is None and d.on() == "a", f"two steps: nobody has the keyboard while held, then the third app: {held}, {d.on()}")
    say(seen == [(0, 0), (0, 0), (1, 0)], f"the app that was left sees Command go down and nothing else, the others nothing: {seen}")
    events = c("kevents"), a("kevents")
    say(events == ("kevents leave:main", "kevents enter:main"), f"it gets a leave before Command comes up, the chosen one an enter: {events}")
    # (In use order now: a, c, b.)

    d.key(META, "press")
    d.key(SHIFT, "press")
    d.key(TAB)
    d.key(SHIFT, "release")
    d.key(META, "release")
    say(d.on() == "b", f"Shift first goes to the last: {d.on()}")
    # (b, a, c.)
    d.chord(META, TAB, ESC)
    say(d.on() == "b", f"Escape takes it back: {d.on()}")
    d.chord(META, TAB, DOT)
    say(d.on() == "b", f"and so does period: {d.on()}")
    d.chord(META, TAB, RIGHT)
    say(d.on() == "c", f"an arrow steps on: {d.on()}")
    # (c, b, a.)
    d.chord(META, TAB, TAB, LEFT)
    say(d.on() == "b", f"and back: {d.on()}")
    # (b, c, a.) Every other key is nobody's, and takes nothing back.
    k = [counted(p) for p in (a, b, c)]
    d.chord(META, TAB, 16)
    got = d.on(), [counted(p)[0] - n[0] for p, n in zip((a, b, c), k)]
    say(got == ("c", [0, 1, 0]), f"another key while choosing reaches nobody: {got}")
    # (c, b, a.) A Tab held repeats, and stops at the end.
    d.key(META, "press")
    d.key(TAB, "press")
    time.sleep(1.2)
    d.key(TAB, "release")
    d.key(META, "release")
    say(d.on() == "a", f"a Tab that is held steps to the end and stays there: {d.on()}")
    # (a, c, b.)

    # A press takes it back and goes on as any press.
    front = d.focused()  # on top, so a press in its middle is its own
    d.key(META, "press")
    d.key(TAB)
    hc.ask(ctl, {"cmd": "test_click", "x": front["x"] + front["width"] // 2, "y": front["y"] + front["height"] // 2})
    d.key(META, "release")
    say(d.on() == "a", f"a button pressed takes the choice back: {d.on()}")

    # An app that does not answer is chosen like any other, at once.
    c("freeze")
    d.chord(META, TAB)
    say(d.on() == "c", f"an app that has stopped answering is switched to: {d.on()}")
    d.chord(META, TAB)
    say(d.on() == "a", f"and left: {d.on()}")
    c("thaw")

    # The log says nothing of it.
    lines = lambda: open(log.name, errors="replace").read().count("\n")
    time.sleep(0.5)
    n = lines()
    d.chord(META, TAB)
    d.chord(META, TAB)
    d.chord(META, GRAVE)
    time.sleep(0.2)
    say(lines() == n, f"a switch writes no line to the log: {lines() - n}")

    windows(hc, say, d, a, b, c)
    more(hc, say, d, target, cenv, probes)


def windows(hc, say, d, a, b, c):
    many = d.app("many", windows=3)
    ids = [w["id"] for w in d.windows() if w["app_id"] not in ("a", "b", "c")]
    start = d.focused()["id"]
    many("kevents")
    keys = counted(many)
    got = []
    for _ in range(3):
        d.chord(META, GRAVE)
        got.append(d.focused()["id"])
    say(sorted(got) == sorted(ids) and got[-1] == start, f"the key above Tab goes round all of an app's windows: {start}, {got} of {ids}")
    say(counted(many)[0] - keys[0] == 3, f"and the app sees Command alone go down: {counted(many)[0] - keys[0]} presses")
    back = []
    d.key(META, "press")
    d.key(SHIFT, "press")
    for _ in range(3):
        d.key(GRAVE)
        back.append(d.focused()["id"])
    d.key(SHIFT, "release")
    d.key(META, "release")
    say(back == got[::-1][1:] + [got[-1]], f"with Shift the other way round: {back}, after {got}")

    # One window: its keyboard leaves and comes back, and it stays the active one.
    d.chord(META, TAB)
    was = d.focused()
    one = {"a": a, "b": b, "c": c}[was["app_id"]]
    one("kevents")
    d.chord(META, GRAVE)
    got = one("kevents"), d.on(), d.focused()["active"]
    say(got == ("kevents leave:main,enter:main", was["app_id"], True), f"an app with one window: a leave and an enter, and nothing else changes: {got}")

    # An app's windows come forward together: from another app, all of them are on top.
    d.chord(META, TAB)
    under = [w["id"] for w in d.windows()]
    d.chord(META, GRAVE)
    d.chord(META, TAB)
    d.chord(META, TAB)
    order = [w["id"] for w in d.windows()]
    say(sorted(order[-3:]) == sorted(ids), f"the chosen app's windows are on top together: {order}, the app's {ids} (before {under})")

    # Another desktop comes with its app.
    two = hc.ask(d.ctl, {"cmd": "test_desktop_add"})["desktop"]
    hc.ask(d.ctl, {"cmd": "test_desktop_go", "desktop": two})
    far = d.app("far")
    one_desktop = next(w["desktop"] for w in d.windows() if w["app_id"] == "a")
    hc.ask(d.ctl, {"cmd": "test_desktop_go", "desktop": one_desktop})
    time.sleep(0.5)
    d.chord(META, TAB)
    hc.wait_for(lambda: d.on() == "far", 5)
    say(d.on() == "far" and d.focused()["desktop"] == two and d.focused()["in_sight"], f"an app on another desktop: its desktop comes: {d.on()}")


def more(hc, say, d, target, cenv, probes):
    # A window that opens behind and was never used comes after all that were.
    here = d.on()
    unasked = hc.Probe(target, {k: v for k, v in cenv.items() if k != "PROBE_CONTROL"})
    probes.append(unasked)
    unasked("toplevel 200 150 333333 app=behind")
    time.sleep(0.3)
    got = [d.on()]
    d.chord(META, TAB)
    got.append(d.on())
    d.chord(META, TAB)
    d.key(META, "press")
    d.key(SHIFT, "press")
    d.key(TAB)
    d.key(SHIFT, "release")
    d.key(META, "release")
    got.append(d.on())
    say(got[0] == here and got[1] != "behind" and got[2] == "behind", f"one opened behind is the last, and no tap goes to it: {got}, from {here}")

    # A window that fills the screen keeps no key to itself.
    filling = next(p for p in probes if p is unasked)
    filling("fullscreen on")
    time.sleep(0.3)
    before = counted(filling)
    d.chord(META, TAB)
    got = d.on(), counted(filling)[0] - before[0]
    say(got[0] != "behind" and got[1] == 1, f"an app that fills the screen is left like any other: {got}")

    # A button that is held does not stop it: what it holds goes along.
    w = d.focused()
    at = {"x": w["x"] + w["width"] // 2, "y": w["y"] + w["height"] // 2}
    hc.ask(d.ctl, dict({"cmd": "test_button", "state": "press"}, **at))
    was = d.on()
    d.chord(META, TAB)
    got = was, d.on()
    hc.ask(d.ctl, dict({"cmd": "test_button", "state": "release"}, **at))
    say(got[0] != got[1], f"with a button held from before the switch is made: {got}")


def control(hc, renderer, target, ctl, cenv, log, probes):
    say = lambda ok, what: hc.check(ok, f"{renderer}: switcher, Control chosen: {what}")
    d = Desk(hc, target, ctl, cenv, probes)
    a, b = d.app("a"), d.app("b")
    d.chord(ALT, TAB)
    say(d.on() == "a", f"Alt-Tab switches: {d.on()}")
    d.chord(META, TAB)
    say(d.on() == "b", f"and Windows-Tab: {d.on()}")
    d.chord(ALT, TAB, DOT)
    say(d.on() == "b", f"the key in the period's place takes it back with a Russian layout: {d.on()}")
    many = d.app("many", windows=2)
    was = d.focused()["id"]
    d.chord(ALT, GRAVE)
    say(d.on() not in ("a", "b") and d.focused()["id"] != was, f"Alt with the key above Tab goes to the app's next window: {was}, {d.focused()['id']}")
