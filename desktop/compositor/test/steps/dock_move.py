"""A window is moved from the dock with no button held, its app alive or not (T2456, D202; dock_move.rs)."""
import json
import os
import signal
import socket
import time

SECONDS = (28, 28)  # pixman and gles on a hosted runner, as the check prints them

DOCK = "org.rouge.Shell.dock"
# The kernel's numbers.
ESCAPE, TAB, ENTER, CTRL, LETTER, SHIFT = 1, 15, 28, 29, 30, 42
UP, LEFT, RIGHT, DOWN, META = 103, 105, 106, 108, 125
SECONDARY = 0x111
# A server frame's bar, and how far an arrow key goes.
BAR, STEP = 32, 10


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: a window moved from the dock: {what} (T2456)")
    rt = os.path.join(work, f"{renderer}-dock-move")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe, sock = os.path.abspath(os.path.join(target, "examples", "probe-client")), os.path.join(rt, "dock.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(1)
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe} --connect {sock}\nfeed = yes\ndock = {DOCK}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-dock-move-{renderer}", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "500"}, ("--shell-folders", folder))
    d, probes = None, []
    try:
        d = Moved(hc, ctl, hc.ShellProbe(listener))

        def app(name, x, y, color, is_framed=True):
            """Its window, brought to that place."""
            p = hc.Probe(target, cenv)
            probes.append(p)
            before = {w["id"] for w in d.windows()}
            p(f"toplevel 260 160 {color} app={name}")
            if is_framed:
                p("decoration server")
            p("frame 500")
            i = next(w["id"] for w in d.windows() if w["id"] not in before)
            w = d.win(i)
            for c in (CTRL, META):
                d.key(c, "press")
            d.ask("test_drag", x=w["x"] + 130, y=w["y"] + 80, to_x=x + 130, to_y=y + 80)
            for c in (META, CTRL):
                d.key(c, "release")
            assert d.at(i) == (x, y), d.win(i)
            return p, i

        a, A = app("a", 60, 100, "3355aa")
        b, B = app("b", 460, 100, "aa5533")

        # How it begins.
        d.say_move(A)
        d.by(40, 30)
        say(d.at(A) == (60, 100) and not d.held(), f"with no press on the dock nothing is moved: {d.at(A)}, held {d.held()}")
        d.move(A)
        w = d.win(A)
        got = w["focused"], d.windows()[-1]["id"] == A, d.at(A), d.pointer(), d.held(), d.told("moving")
        say(got == (True, True, (60, 100), [60 + 130, 100 - BAR / 2], True, [A]),
            f"the window comes forward where it is, the pointer is in the middle of its top edge, and the dock is told which it is: {got}")

        # By the pointer, and by the keys.
        was = seen(a)
        d.by(40, 30)
        say(d.at(A) == (100, 130), f"it follows the pointer with no button held: {d.at(A)}")
        # (At a person's pace: a faster pointer is held at no line, whoever moves it.)
        for _ in range(14):
            d.key(RIGHT)
            time.sleep(0.06)
        d.key(SHIFT, "press")
        for _ in range(3):
            d.key(DOWN)
        d.key(SHIFT, "release")
        got = d.at(A), d.pointer()
        say(got == ((240, 133), [240 + 130, 133 - BAR / 2]), f"an arrow key moves it by 10 points, with Shift by 1, past the edge of a window too, and the pointer with it: {got}")
        d.key(LEFT, "press")
        time.sleep(1.2)
        d.key(LEFT, "release")
        there = d.at(A)
        time.sleep(0.3)
        far = (240 - there[0]) // STEP
        say(far > 5 and there == (240 - far * STEP, 133) and d.at(A) == there, f"held, it goes on until it is let go: {far} steps, {there}, then {d.at(A)}")
        d.key(LETTER)
        d.by(-20, 10)
        last = d.at(A)
        say(last == (there[0] - 20, 143), f"the pointer goes on from where the keys left it, and a letter does nothing: {last}")
        d.key(ENTER)
        had = seen(a)
        d.by(30, 30)
        got = d.at(A), d.held(), d.told("moving"), had
        say(got == (last, False, [], was), f"Return puts it down, the dock is told, and its app had no key, no press and no motion of all this: {got}, {last} and {was} are meant")
        d.key(LETTER)
        say(seen(a)[0] == was[0] + 1, f"the next key is the app's again: {seen(a)}")

        # A press. Of an app that draws its own frame, so that the pointer is over what is the app's.
        c, C = app("c", 60, 330, "33aa55", is_framed=False)
        d.move(C, is_let_go=False)
        d.ask("test_button", x=0, y=0, state="release", still=True)
        d.by(30, -20)
        was = seen(c)
        say(d.at(C) == (90, 310) and d.held(), f"one chosen with the button still down goes on as it is let go: {d.at(C)}")
        for button in (None, SECONDARY):
            more = {} if button is None else {"button": button}
            before = d.at(C)
            d.ask("test_button", x=0, y=0, state="press", still=True, **more)
            d.by(7, 7)
            d.ask("test_button", x=0, y=0, state="release", still=True, **more)
            d.by(-7, -7)
            say(d.at(C) == before and not d.held() and seen(c)[1] == was[1], f"a press puts it down, and neither it nor its release is the app's: button {button}, {d.at(C)}, {seen(c)}, {was} before")
            if button is None:
                d.move(C)

        # Escape, with a dialog that goes along.
        a("d open ask 100 60 cccc33 over=main modal")
        time.sleep(0.3)
        ask = next(w["id"] for w in d.windows() if w["dialog"]["parent"] == A)
        home, its = d.at(A), d.at(ask)
        d.move(A)
        # (Past no edge of another window, which would hold it: align.rs.)
        d.by(60, -20)
        away = d.at(A), d.at(ask)
        d.key(ESCAPE)
        got = d.at(A), d.at(ask), d.held()
        say(away == ((home[0] + 60, home[1] - 20), (its[0] + 60, its[1] - 20)) and got == (home, its, False), f"Escape puts it back, with its dialog: {got}, from {away}, {home} and {its} are meant")
        a("d close ask")

        # Maximized.
        a("maximize")
        a("frame 500")
        full = d.at(A)
        d.move(A)
        d.by(1, 1)
        d.key(ESCAPE)
        say(d.win(A)["maximized"] and d.at(A) == full and not d.held(), f"a maximized one is as it was if nothing moved it: {d.at(A)}, {full} is meant")
        d.move(A)
        d.key(DOWN)
        out = d.win(A)["maximized"], d.held()
        d.by(50, 60)
        d.key(ESCAPE)
        a("frame 500")
        again = d.win(A)["maximized"], d.at(A)
        a("unmaximize")
        a("frame 500")
        got = d.at(A), (d.win(A)["width"], d.win(A)["height"])
        say(out == (False, True) and again == (True, full) and got == (home, (260, 160)),
            f"a key takes it out of it, Escape maximizes it again, and it goes back to the place that it had before: {out}, {again}, {got}, {home} is meant")

        # Another desktop: its own, which goes as it leaves.
        one = d.win(A)["desktop"]
        d.chord(CTRL, META, RIGHT)
        time.sleep(0.8)
        e, E = app("e", 260, 220, "aa33aa")
        two = d.win(E)["desktop"]
        d.move(E)
        d.chord(CTRL, META, LEFT)
        time.sleep(0.8)
        d.key(RIGHT)
        w, row = d.win(E), d.ask("desktops")["rows"][0]
        say(two != one and w["desktop"] == one and w["in_sight"] and w["focused"] and d.held() and row["desktops"] == [one],
            f"the key of the desktops takes it along: {w['desktop']}, {one} is meant, {row}")
        d.key(ESCAPE)
        time.sleep(0.8)
        w, row = d.win(E), d.ask("desktops")["rows"][0]
        say(d.at(E) == (260, 220) and w["focused"] and len(row["desktops"]) == 2 and row["in_sight"] == w["desktop"] == row["desktops"][1] and not d.win(A)["in_sight"],
            f"and Escape back to one past the others, which it has for itself: {d.at(E)}, {w['desktop']}, {row}")
        d.move(A)
        w = d.win(A)
        d.by(20, 20)
        say(w["in_sight"] and d.at(A) == (home[0] + 20, home[1] + 20), f"one on another desktop comes into sight, and is moved there: {d.at(A)}")
        d.key(ESCAPE)

        # An app that has stopped.
        os.kill(b.p.pid, signal.SIGSTOP)
        home = d.at(B)
        d.move(B)
        d.by(-90, 60)
        time.sleep(1.2)
        d.key(DOWN)
        w = d.win(B)
        got = w["answering"], d.at(B), d.held()
        d.key(ENTER)
        say(got == (False, (home[0] - 90, home[1] + 70), True), f"one whose app has stopped answering is moved, and goes on as that is found: {got}")
        d.move(B)
        d.by(30, -40)
        d.key(ESCAPE)
        say(d.at(B) == (home[0] - 90, home[1] + 70) and not d.held(), f"and once that is known: {d.at(B)}")
        os.kill(b.p.pid, signal.SIGCONT)
        hc.wait_for(lambda: d.win(B)["answering"], 5)

        # Which are not.
        d.press_window(B)
        b("fullscreen on")
        b("frame 500")
        mode, told = d.win(B)["mode"]["mode"], d.told("fullscreen")
        # (Behind another: in front it covers the dock.)
        d.chord(META, TAB)
        time.sleep(0.3)
        d.move(B)
        say((mode, told, d.held(), d.win(B)["mode"]["mode"]) == ("fullscreen", [B], False, "fullscreen"), f"not one that is full screen, which the dock is told of: {mode}, {told}, held {d.held()}")
        b("fullscreen off")
        b("frame 500")
        b("minimize")
        d.move(B)
        say(d.win(B)["minimized"] and not d.held(), f"nor a minimized one: held {d.held()}")

        # What ends it.
        d.move(A)
        d.by(25, 25)
        before = d.at(A)
        a("maximize")
        a("frame 500")
        got = d.held(), d.win(A)["maximized"], d.told("moving")
        a("unmaximize")
        a("frame 500")
        say(got == (False, True, []) and d.at(A) == before, f"its app changes its mode: {got}, and then {d.at(A)}")
        beside = d.ask("test_screen_add", width=640, height=480)["output"]
        d.move(A)
        d.by(hc.SIZE[0] + 100 - d.pointer()[0], 0)
        far = d.at(A)
        d.ask("test_screen_remove", output=beside)
        time.sleep(0.3)
        x, y = d.at(A)
        before = x, y
        d.by(-40, 0)
        say(far[0] >= hc.SIZE[0] - 130 and 40 - 260 <= x <= hc.SIZE[0] - 40 and 0 <= y - BAR < hc.SIZE[1] and not d.held() and d.at(A) == before,
            f"its screen goes: from {far} to {before}, in reach on the other, held {d.held()}")
        d.move(A)
        a.close()
        gone = hc.wait_for(lambda: not d.held(), 3)
        d.key(LETTER)
        say(gone and A not in [w["id"] for w in d.windows()] and d.told("moving") == [], f"it closes: held {d.held()}, {d.told('moving')}")
    finally:
        for x in probes:
            x.close()
        if d:
            d.dock.close()
        hc.stop(comp, log)
        listener.close()
    locked(hc, renderer, target, work, say)


def seen(p):
    """What an app has had: its keys pressed and let go, its buttons, and where the pointer was last."""
    keys, pointer = p("keys").split(), p("pointer").split()
    return int(keys[1]), int(pointer[3]), int(keys[5]), pointer[5:]


class Moved:
    """The dock's surface in the place of the dock, and a person's hands."""

    def __init__(self, hc, ctl, dock):
        self.hc, self.ctl, self.dock = hc, ctl, dock
        dock(f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        time.sleep(0.3)

    def ask(self, cmd, **more):
        return self.hc.told_to(self.ctl, {"cmd": cmd, **more})

    def windows(self):
        return self.ask("windows")["windows"]

    def win(self, i):
        return next(w for w in self.windows() if w["id"] == i)

    def at(self, i):
        w = self.win(i)
        return w["x"], w["y"]

    def held(self):
        return self.ask("info")["grabs"]["pointer"]

    def pointer(self):
        return self.ask("scale")["outputs"][0]["pointer"]

    def key(self, code, state=None):
        self.ask("test_key", code=code, **({} if state is None else {"state": state}))

    def chord(self, *codes):
        for c in codes[:-1]:
            self.key(c, "press")
        self.key(codes[-1])
        for c in reversed(codes[:-1]):
            self.key(c, "release")

    def by(self, dx, dy):
        self.ask("test_motion", dx=dx, dy=dy)

    def press_window(self, i):
        x, y = self.at(i)
        for state in ("press", "release"):
            self.ask("test_button", x=x + 130, y=y + 80, state=state)
        time.sleep(0.3)

    def say_move(self, i):
        assert self.dock("feed-write " + (json.dumps({"move": i}) + "\n").encode().hex()) == "wrote"
        time.sleep(0.4)

    def move(self, i, is_let_go=True):
        """As by a line of a menu of the dock's: a press on it, then its word."""
        before = self.dock("pointer").split()[3]
        for state in ("press", "release")[:1 + is_let_go]:
            self.ask("test_button", x=self.hc.SIZE[0] // 2, y=self.hc.SIZE[1] - 25, state=state)
        assert self.dock("pointer").split()[3] != before, "the press did not reach the dock"
        self.say_move(i)

    def told(self, what):
        """The windows of which the dock was last told that."""
        time.sleep(0.4)  # (Four times a second at most: dock.rs, LIST_EVERY.)
        lines = [json.loads(l) for l in json.loads(self.dock("feed"))["lines"]]
        return [w["window"] for w in next((l["windows"] for l in reversed(lines) if "windows" in l), []) if w.get(what)]


def locked(hc, renderer, target, work, say):
    rt = os.path.join(work, f"{renderer}-dock-move-locked")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "dock.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    piece = f"command = {probe} --connect {sock}\nfeed = yes\ndock = {DOCK}\n"
    with hc.lock_with(renderer, target, rt, "wayland-dock-move-locked", "right", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, pieces={"dock": piece}) as c:
        dock = hc.ShellProbe(listener)
        try:
            d = Moved(hc, c.ctl, dock)
            i = d.windows()[0]["id"]
            d.move(i)
            d.by(35, 45)
            before, was_held = d.at(i), d.held()
            d.ask("lock")
            is_locked = hc.stage_is(c.ctl, "locked")
            d.key(RIGHT)
            d.by(50, 50)
            d.ask("unlock")
            is_open = hc.stage_is(c.ctl, "open")
            d.by(-20, -20)
            say(was_held and is_locked and is_open and not d.held() and d.at(i) == before and d.told("moving") == [],
                f"the lock ends it, and the window is where it was as the screen opens: {d.at(i)}, {before} is meant, held {d.held()}")
        finally:
            dock.close()
            listener.close()
