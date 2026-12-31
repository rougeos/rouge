"""A window holds the pointer (T1672, D487, pointer_hold.rs): who may, when it becomes active, that a locked
pointer stays while the mouse's own movement goes on without end, that a confined one stays in its region,
where it is left, and that every way out gives it back. docs/pointer-lock.md has the rules.

The client is examples/hold-client.rs. Every wait is for an event, but where nothing may happen: there a
round trip of the client's, after which whatever the compositor did is in."""
import json
import os
import queue
import socket
import subprocess
import threading
import time

SECONDS = (8, 8)  # pixman and gles on a hosted runner, as the check prints them

# The kernel's numbers.
ESC, F2, F3, F4, N, Q, H, M, A, TAB, GRAVE, CTRL, SHIFT, ALT, META, LEFT, RIGHT, SPACE, VOLUME_UP, F5, S, SLASH = (
    1, 60, 61, 62, 49, 16, 35, 50, 30, 15, 41, 29, 42, 56, 125, 105, 106, 57, 115, 63, 31, 53)
LEFT_BUTTON = 0x110
MENU, LAUNCHER, DOCK, BANNERS, COLUMN = (f"org.rouge.Shell.{n}" for n in ("menu-bar", "launcher", "dock", "banners", "column"))
STARTS = {"locked": True, "unlocked": False, "confined": True, "unconfined": False}


class Client:
    """One examples/hold-client, and every event it was sent, in order."""

    def __init__(self, target, env):
        self.p = subprocess.Popen([os.path.join(target, "examples", "hold-client")], env=env,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.events, self.answers, self.came = [], queue.Queue(), threading.Condition()
        threading.Thread(target=self.reads, daemon=True).start()

    def reads(self):
        for line in self.p.stdout:
            kind, _, rest = line.strip().partition(" ")
            if kind == "!":
                with self.came:
                    self.events.append(rest.split())
                    self.came.notify_all()
            elif kind == "=":
                self.answers.put(rest)

    def start(self, command):
        self.p.stdin.write(command + "\n")
        self.p.stdin.flush()

    def finish(self):
        answer = self.answers.get(timeout=20)
        assert answer == "ok", answer

    def __call__(self, command):
        self.start(command)
        self.finish()

    def mark(self):
        self("sync")
        return len(self.events)

    def since(self, mark, name=None):
        self("sync")
        return [e for e in self.events[mark:] if name is None or e[0] == name]

    def wait(self, name, mark, timeout=5):
        """The first event of this name since `mark`, waited for; None if it does not come."""
        end = time.monotonic() + timeout
        with self.came:
            while True:
                found = next((e for e in self.events[mark:] if e[0] == name), None)
                if found or not self.came.wait(max(end - time.monotonic(), 0)):
                    return found

    def is_held(self):
        self("sync")
        return next((STARTS[e[0]] for e in reversed(self.events) if e[0] in STARTS), False)

    def close(self):
        self.p.kill()
        self.p.wait()


class Desk:
    """One compositor with test input, its clients, and what a person does at it."""

    def __init__(self, hc, renderer, target, work, name, pieces=None, env=None, shortcut="command", files=None):
        rt = self.rt = os.path.join(work, f"{renderer}-{name}")
        config, folder = os.path.join(rt, "config"), os.path.join(rt, "shell.d")
        os.makedirs(config, 0o700)
        os.mkdir(folder, 0o700)
        for file, text in (files or {}).items():
            with open(os.path.join(rt, file), "w") as f:
                f.write(text)
        with open(os.path.join(config, "keyboard.json"), "w") as f:
            json.dump({"shortcutKey": shortcut}, f)
        extra, self.piece = (), None
        if pieces:
            path = os.path.join(rt, "piece.sock")
            listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            listener.bind(path)
            listener.listen(4)
            probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
            with open(os.path.join(folder, "desk.shell"), "w") as f:
                f.write(f"command = {probe} --connect {path}\nfeed = yes\n{pieces}")
            extra = ("--shell-folders", folder)
        self.hc, self.target, self.clients = hc, target, []
        self.comp, self.ctl, self.cenv, self.log = hc.start(renderer, target, rt, f"wayland-{name}", {
            "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": config, **(env or {})}, extra or ("--no-shell-folders",))
        if pieces:
            self.piece = hc.ShellProbe(listener)

    def ask(self, cmd, **words):
        r = self.hc.ask(self.ctl, {"cmd": cmd, **words})
        assert r["ok"], (cmd, words, r)
        return r

    def windows(self):
        return self.ask("windows")["windows"]

    def focused(self):
        return next((w for w in self.windows() if w["focused"]), None)

    def client(self, width=300, height=200, env=None):
        """A client with a window, which has the keyboard; `.w`: where the window is."""
        c = Client(self.target, {**self.cenv, **(env or {})})
        self.clients.append(c)
        before = {w["id"] for w in self.windows()}
        c(f"window {width} {height}")
        assert self.hc.wait_for(lambda: {w["id"] for w in self.windows() if w["focused"]} - before, 5), "its window has no keyboard"
        c.w = self.focused()
        return c

    def at(self, c, x=None, y=None):
        """A place on the screen, from one in the window."""
        c.w = next(w for w in self.windows() if w["id"] == c.w["id"])
        return {"x": c.w["x"] + (c.w["width"] / 2 if x is None else x), "y": c.w["y"] + (c.w["height"] / 2 if y is None else y)}

    def click(self, c, x=None, y=None):
        self.ask("test_click", **self.at(c, x, y))

    def button(self, state, **at):
        self.ask("test_button", state=state, **(at or {"x": 0, "y": 0, "still": True}))

    def move(self, dx, dy=0, raise_=None, **more):
        return self.ask("test_motion", dx=dx, dy=dy, **({} if raise_ is None else {"raise": raise_}), **more)

    def key(self, code, state=None):
        self.ask("test_key", code=code, **({"state": state} if state else {}))

    def chord(self, *codes):
        *mods, last = codes
        for m in mods:
            self.key(m, "press")
        self.key(last)
        for m in reversed(mods):
            self.key(m, "release")

    def front(self, c):
        self.ask("test_focus", id=c.w["id"])

    def drag(self, c, x, y, grab=20):
        """Its window moved by a press to (x, y): beside the others. `grab`: where in it the press is,
        which no window over it may cover."""
        self.front(c)
        at = self.at(c, grab, grab)
        self.ask("test_take_out", on=True)
        self.button("press", **at)
        self.ask("test_motion", x=x + grab, y=y + grab)
        self.button("release", x=x + grab, y=y + grab)
        self.ask("test_take_out", on=False)

    def lock(self, c, what="lock keep"):
        """A window in front, clicked, with what it asked active."""
        self.front(c)
        mark = c.mark()
        c(what)
        self.click(c)
        assert c.wait(what.split()[0].replace("-sub", "") + ("ed" if what.startswith("lock") else "d"), mark), f"{what} did not become active: {c.events[mark:]}"

    def close(self):
        for c in self.clients:
            c.close()
        if self.piece:
            self.piece.close()
        self.hc.stop(self.comp, self.log)


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: pointer_hold: {what} (T1672)")
    for part in (who_may, presses, more, framed, scaled, locked, confined, hint, places, keys, other_ends, hangs, desktops_pieces, menu_visit, control_chosen):
        part(hc, say, renderer, target, work)


def who_may(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-who")
    try:
        a = d.client()
        mark = a.mark()
        a("lock keep")
        say(not a.since(mark, "locked"), f"not before the person has pressed in the window: {a.since(mark)}")
        d.ask("test_motion", **d.at(a))
        moved = a.mark()
        d.move(5)
        say(not a.since(moved, "relative"), f"nor is the mouse's own movement told before that: {a.since(moved)}")
        d.click(a)
        say(a.wait("locked", mark) is not None, f"and it becomes active at the press, not asked for again: {a.since(mark)}")

        d.drag(a, 40, 60)
        d.click(a)
        b = d.client()
        d.drag(b, 440, 320)
        mark = b.mark()
        b("lock keep")
        say(not a.is_held() and not b.since(mark, "locked"), f"another window with the keyboard ends it, and is itself not held before a press: {a.since(0)[-4:]}, {b.since(mark)}")
        mark = a.mark()
        d.front(a)
        d.ask("test_motion", **d.at(a))
        say(not a.since(mark, "locked"), f"back in front, it takes a new press: {a.since(mark)}")
        d.click(a)
        say(a.wait("locked", mark) is not None, f"which gives it again: {a.since(mark)}")

        # A press is forgotten as its window leaves the front, with nothing held by it.
        a("free")
        d.front(b)
        b("free")
        d.front(a)
        d.ask("test_motion", **d.at(a))
        mark = a.mark()
        a("lock keep")
        say(not a.since(mark, "locked"), f"a press from before the window left the front counts no more: {a.since(mark)}")
        d.click(a)
        say(a.wait("locked", mark) is not None, f"a new one does: {a.since(mark)}")
        d.front(b)
        b("lock keep")

        # A window behind: its lock waits, and a press that brings it forward counts.
        d.front(b)
        a_mark = a.mark()
        d.ask("test_motion", **d.at(a, 5, 5))
        say(not a.since(a_mark, "locked"), f"a window behind is not given it, with the pointer over it: {a.since(a_mark)}")
        d.front(a)
        a("free")
        d.front(b)
        b_mark = b.mark()
        d.click(b)
        say(b.wait("locked", b_mark) is not None, f"the press that brings a window forward counts: {b.since(b_mark)}")

        # What the app does itself leaves the press standing; persistent and oneshot.
        mark = b.mark()
        b("free")
        b("lock keep")
        say(b.wait("locked", mark) is not None, f"an app that lets go may ask again without a press: {b.since(mark)}")
        b("free")
        mark = b.mark()
        b("lock once")
        say(b.wait("locked", mark) is not None, f"a oneshot lock: {b.since(mark)}")
        d.chord(META, TAB)
        d.front(b)
        say(b.wait("unlocked", mark) is not None, f"ends like any: {b.since(mark)}")
        mark = b.mark()
        d.click(b)
        say(not b.since(mark, "locked"), f"and is not given again: {b.since(mark)}")

        # A region: it waits until the pointer is in it.
        b("free")
        mark = b.mark()
        b("lock keep 0 0 50 50")
        d.click(b, 200, 150)
        say(not b.since(mark, "locked"), f"a lock with a region waits while the pointer is outside it: {b.since(mark)}")
        d.ask("test_motion", **d.at(b, 20, 20))
        say(b.wait("locked", mark) is not None, f"and is active as the pointer comes into it: {b.since(mark)}")
        b("free")

        # A surface of the window's own.
        b("sub 10 10 80 60")
        d.ask("test_motion", **d.at(b, 200, 150))
        mark = b.mark()
        b("lock-sub keep")
        d.click(b, 200, 150)
        outside = b.since(mark, "locked")
        d.click(b, 40, 40)
        say(not outside and b.wait("locked", mark) is not None, f"a surface inside the window is held while the pointer is over it only: {outside}, {b.since(mark)}")
    finally:
        d.close()


def presses(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-presses")
    try:
        a = d.client()
        mark = a.mark()
        d.click(a)
        # (The menu is asked for with that press's serial: it must have arrived.)
        assert a.wait("button", mark), a.events[mark:]
        a("popup")
        say(not a.since(mark, "dismissed"), f"a menu is given the input with its press: {a.since(mark)}")
        a("unpop")
        d.front(a)
        d.ask("test_motion", **d.at(a))
        mark = a.mark()
        a("lock keep")
        say(not a.since(mark, "locked"), f"a menu forgets the press, with nothing held: {a.since(mark)}")
        a("free")

        # A press behind, dragged away: its window comes forward by itself later.
        b = d.client()
        d.drag(a, 40, 60)
        d.drag(b, 440, 320, grab=180)
        d.front(b)
        at = d.at(a, 30, 30)
        mark = a.mark()
        d.button("press", **at)
        # (The drag is asked for with that press's serial: it must have arrived.)
        assert a.wait("button", mark), a.events[mark:]
        a("drag")
        d.ask("test_motion", x=20, y=560)
        d.button("release", x=20, y=560)
        assert d.focused()["id"] == b.w["id"], "it came forward with the press"
        b.close()
        d.clients.remove(b)
        assert hc.wait_for(lambda: d.focused() and d.focused()["id"] == a.w["id"], 5), d.windows()
        d.ask("test_motion", **d.at(a))
        mark = a.mark()
        a("lock keep")
        say(not a.since(mark, "locked"), f"a press behind that brought nothing forward counts no more: {a.since(mark)}")
        a("free")

        # The movement goes where the press was, also before the pointer's focus has followed.
        b = d.client()
        d.drag(b, 200, 60)
        d.front(a)
        d.click(a, 20, 20)
        d.ask("test_motion", **d.at(a, 250, 100))
        mark, other = a.mark(), b.mark()
        d.move(5, raise_=b.w["id"])
        say(not a.since(mark, "relative") and not b.since(other, "relative"),
            f"with another window come under the pointer, no movement is told: {a.since(mark, 'relative')}, {b.since(other, 'relative')}")
    finally:
        d.close()


def more(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-more")
    try:
        a = d.client()
        d.lock(a)
        a("nocursor")
        d.chord(META, TAB)
        d.ask("test_motion", x=20, y=560)
        d.ask("test_motion", **d.at(a))
        a("nocursor")
        cursor = d.move(0)["cursor"]
        say(cursor == "default", f"taken back, it stays the arrow also after the pointer has been elsewhere: {cursor}")
        first = a.w
        a("second 200 150")
        assert hc.wait_for(lambda: d.focused() and d.focused()["id"] != first["id"], 5)
        a.w = d.focused()
        d.drag(a, 440, 320)
        d.click(a)
        d.ask("test_motion", x=first["x"] + 20, y=first["y"] + 20)
        a("nocursor")
        cursor = d.move(0)["cursor"]
        say(cursor == "default", f"the arrow is kept by window: a press in another window of its app lifts nothing: {cursor}")
    finally:
        d.close()

    d = Desk(hc, renderer, target, work, "hold-more-2")
    try:
        a = d.client()
        d.lock(a)
        a("hint 30 40")
        d.chord(META, TAB)
        d.click(a, 200, 150)
        mark = a.mark()
        a("free")
        got = a.since(mark, "motion")
        say(all(m == ["motion", "200", "150"] for m in got), f"a hint of a lock that has ended counts not for the next: {got}")

        d.ask("test_motion", **d.at(a, 250, 150))
        d.lock(a)
        a("free")
        d.ask("test_motion", **d.at(a, 250, 150))
        mark = a.mark()
        a("lock keep")
        assert a.wait("locked", mark), a.events[mark:]
        a("hint 30 40")
        mark = a.mark()
        a("size 100 80")
        a.wait("motion", mark)
        d.ask("info")
        got = a.since(mark, "motion")
        say(got == [["motion", "30", "40"]], f"a window that shrinks from under it: to the hint, and not back: {got}")
        a("free")
        a("size 300 200")

        d.lock(a)
        a("free")
        a("sub 10 10 80 80")
        d.ask("test_motion", **d.at(a, 40, 40))
        mark = a.mark()
        a("lock-sub keep")
        assert a.wait("locked", mark), a.events[mark:]
        mark = a.mark()
        a("sub-unmap")
        say(a.wait("unlocked", mark, 3) is not None, f"a surface off the screen, its window there, ends it: {a.since(mark)}")
        a("free")

        d.lock(a)
        d.button("press")
        mark = a.mark()
        d.ask("test_swipe", phase="begin", fingers=3)
        gone = a.wait("unlocked", mark, 3)
        d.ask("test_swipe", phase="end", cancelled=True)
        d.button("release")
        say(gone is not None, f"three fingers let go also with a button down: {a.since(mark)}")
        a("free")

        d.drag(a, 650, 100)
        d.click(a, 20, 100)
        mark = a.mark()
        a("confine keep")
        assert a.wait("confined", mark), a.events[mark:]
        mark = a.mark()
        d.move(5000)
        last = [float(v) for v in a.since(mark, "motion")[-1][1:]]
        say(148 < last[0] <= 150, f"a confined pointer stays on the screens: {last}")
        a("free")

        for name, chord in (("Command-F5", (META, F5)), ("Command-Option-S", (META, ALT, S))):
            d.lock(a)
            mark = a.mark()
            d.chord(*chord)
            say(a.wait("unlocked", mark, 3) is not None, f"{name}, the screen reader's, gives the pointer back: {a.since(mark)[-4:]}")
            a("free")

        d.lock(a, "lock once")
        a("hint 30 40")
        mark = a.mark()
        a("free")
        a.wait("motion", mark)
        say(a.since(mark, "motion") == [["motion", "30", "40"]], f"a oneshot lock let go with a hint: {a.since(mark)}")
    finally:
        d.close()


def framed(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-framed")
    try:
        a = Client(d.target, d.cenv)
        d.clients.append(a)
        a("framed")
        a("window 300 200")
        assert hc.wait_for(lambda: d.focused() and d.focused()["framed"], 5), d.windows()
        a.w = d.focused()
        d.lock(a, "confine keep")
        report = d.ask("test_motion", **d.at(a, a.w["width"] + 2, 100))
        say(report["edges"] == 0, f"a motion's report is of where the held pointer is: edges {report['edges']}")
    finally:
        d.close()


def scaled(hc, say, renderer, target, work):
    """An app drawn smaller (app_scale.rs) is told the movement in its own points, and the device's as it is."""
    d = Desk(hc, renderer, target, work, "hold-scaled", files={"rouge-gtk-style": "gtk-4.0\n"})
    try:
        library = os.path.join(d.rt, "libgtk-4.so.1")
        with open(library, "wb") as f:
            f.write(b"x" * 4096)
        a = d.client(env={"HOLD_MAPS": library})
        d.lock(a)
        mark = a.mark()
        d.move(30, 0, raw=[40, 40])
        got = a.since(mark, "relative")
        say(got == [["relative", "40", "0", "40", "40"]], f"a scaled app's movement: {got}")
    finally:
        d.close()


def locked(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-locked")
    try:
        a = d.client()
        d.ask("test_motion", **d.at(a, 40, 30))
        d.button("press")
        d.button("release")
        mark = a.mark()
        a("lock keep")
        assert a.wait("locked", mark), a.events

        # A view turned without end: many screen widths, the pointer standing still.
        mark = a.mark()
        turns = [d.move(800, 0) for _ in range(60)] + [d.move(-800, 600) for _ in range(20)]
        told = a.since(mark)
        relative = [list(map(float, e[1:])) for e in told if e[0] == "relative"]
        say(len(relative) == 80 and sum(r[0] for r in relative) == 60 * 800 - 20 * 800 and sum(r[1] for r in relative) == 20 * 600,
            f"the mouse's own movement goes on past every edge: {len(turns)} moves, {len(relative)} told")
        say(not [e for e in told if e[0] in ("motion", "leave", "unlocked")], f"no motion is sent, and the pointer does not leave: {[e for e in told if e[0] != 'relative'][:6]}")
        mark = a.mark()
        d.move(10, 0, raw=[3, 4])
        say(a.since(mark, "relative") == [["relative", "10", "0", "3", "4"]], f"with and without the pointer's acceleration: {a.since(mark)}")
        mark = a.mark()
        d.ask("test_motion", x=700, y=500)
        say(not a.since(mark, "motion") and a.is_held(), f"nor does a device that names a place move it: {a.since(mark)}")
        mark = a.mark()
        d.button("press", x=750, y=550)
        d.button("release", x=750, y=550)
        d.ask("test_scroll", source="wheel", dy=15, v120_y=120)
        got = [e[:2] for e in a.since(mark) if e[0] in ("button", "axis", "unlocked")]
        say(got == [["button", "1"], ["button", "0"], ["axis", "15"]], f"buttons and scrolling go to the window: {got}")
        mark = a.mark()
        a("free")
        back = a.wait("motion", mark)
        say(back == ["motion", "40", "30"], f"let go, the pointer is where it was: {back}")

        # Asked for with a button down (a drag that turns the view), and let go after.
        d.button("press")
        mark = a.mark()
        a("lock keep")
        d.move(500)
        d.button("release")
        d.move(500)
        say(a.wait("locked", mark) and a.is_held() and not a.since(mark, "motion"), f"held while a button is down, and past its release: {a.since(mark)}")
    finally:
        d.close()


def confined(hc, say, renderer, target, work):
    for scale in (1, 1.25):
        d = Desk(hc, renderer, target, work, f"hold-confined-{int(scale * 100)}")
        try:
            if scale != 1:
                d.ask("set_scale", scale=scale)
            d.ask("test_screen_add", width=800, height=600)
            a = d.client()
            d.lock(a, "confine keep")
            width, height = a.w["width"], a.w["height"]
            ends = {}
            for name, (dx, dy) in {"right": (5000, 0), "left": (-5000, 0), "down": (0, 5000), "up": (0, -5000), "corner": (5000, 3000)}.items():
                d.ask("test_motion", **d.at(a))
                mark = a.mark()
                d.move(dx, dy)
                last = a.since(mark, "motion")
                ends[name] = [float(v) for v in last[-1][1:]] if last else None
            near = lambda got, want: got is not None and all(abs(g - w) < 1 and 0 <= g < limit for g, w, limit in zip(got, want, (width, height)))
            want = {"right": (width, height / 2), "left": (0, height / 2), "down": (width / 2, height), "up": (width / 2, 0), "corner": (width, height)}
            say(all(near(ends[k], want[k]) for k in want), f"at scale {scale} and with a second screen a confined pointer stops at the window's edges: {ends}")
            say(a.is_held(), f"and stays confined: {a.since(0)[-3:]}")

            mark = a.mark()
            a("region 50 40 100 80")
            say(a.wait("unconfined", mark) is not None, f"a region that leaves the pointer outside ends it: {a.since(mark)}")
            mark = a.mark()
            d.ask("test_motion", **d.at(a, 90, 70))
            say(a.wait("confined", mark) is not None, f"and it is confined again in the new one, with no new press: {a.since(mark)}")
            mark = a.mark()
            d.move(400, 30)
            last = [float(v) for v in a.since(mark, "motion")[-1][1:]]
            say(149 <= last[0] < 150 and abs(last[1] - 100) < 1, f"it slides along the region's edge: {last}")
            d.ask("test_motion", x=799, y=599)
            say(a.is_held() and not a.since(mark, "leave"), f"a place far off leaves it in the region: {a.since(mark)[-3:]}")
        finally:
            d.close()


def hint(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-hint")
    try:
        a = d.client()
        d.lock(a)
        a("hint 30 40")
        mark = a.mark()
        a("free")
        a.wait("motion", mark)
        got = a.since(mark, "motion")
        say(got == [["motion", "30", "40"]], f"let go by its app, the pointer is where the lock's hint said, told once: {got}")
        d.lock(a)
        a("hint 9999 -50")
        mark = a.mark()
        a("free")
        got = a.wait("motion", mark)
        say(got is not None and 299 < float(got[1]) < 300 and float(got[2]) == 0 and not a.since(mark, "leave"), f"a hint outside the window is held within it: {got}")
        d.lock(a)
        a("hint 100 90")
        mark = a.mark()
        d.chord(META, TAB)
        a.wait("motion", mark)
        d.ask("info")
        got = a.since(mark, "motion")
        say(got == [["motion", "100", "90"]], f"and when the desktop ends it, told once: {got}")
        a("free")

        # The cursor: an app that hides it loses that at once when the pointer is taken back.
        d.lock(a)
        a("nocursor")
        hidden = d.move(0)["cursor"]
        d.chord(META, TAB)
        a("nocursor")
        shown = d.move(0)["cursor"]
        say(hidden is None and shown == "default", f"taken back, the pointer is seen at once, also if the app hides it again: {hidden}, {shown}")
        d.click(a)
        say(d.move(0)["cursor"] is None, f"and is the app's again at the next press in its window")

        d.chord(META, TAB)
        d.ask("test_motion", **d.at(a))
        a("shape")
        d.click(a)
        cursor = d.move(0)["cursor"]
        say(cursor == "default", f"the last cursor the app asked for is the one it gets, the default too: {cursor}")
        a("free")

        d.lock(a)
        a("hint 30 40")
        mark = a.mark()
        d.ask("set_scale", scale=1.25)
        got = a.since(mark, "motion")
        say(got == [["motion", "30", "40"]], f"a change of scale leaves the pointer at the lock's hint, told once: {got}")
        d.ask("set_scale", scale=1)
        a("free")
    finally:
        d.close()


def places(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-places", pieces=f"banners = {BANNERS}\n")
    try:
        a = d.client()
        d.lock(a)
        a("free")
        d.ask("test_motion", **d.at(a, 250, 150))
        mark = a.mark()
        a("lock keep")
        assert a.wait("locked", mark), a.events[mark:]
        mark = a.mark()
        a("size 100 80")
        gone = a.wait("unlocked", mark, 3)
        mark = a.mark()
        a("size 300 200")
        again = a.wait("locked", mark, 3)
        say(gone and again, f"a window that leaves a locked pointer's place keeps the press: gone {bool(gone)}, locked again {bool(again)}")

        mark = a.mark()
        d.piece("layer over overlay 700 500 00ff00 keyboard=none")
        gone = a.wait("unlocked", mark, 3)
        d.piece("layer-destroy over")
        d.ask("test_motion", **d.at(a))
        say(gone and not a.is_held(), f"a piece of the desktop's over a locked pointer takes the press with it: {a.since(mark)[-4:]}")
        a("free")

        over = f"layer {BANNERS} overlay 700 500 ff0000 keyboard=none"

        def banner_over():
            d.piece(over)
            d.piece(f"layer-draw {BANNERS} 700 500 0000ff")
            d.ask("test_motion", **d.at(a))

        def pointers():
            return d.piece("pointer").split(" at ")[0]

        d.lock(a)
        was, mark = pointers(), a.mark()
        banner_over()
        d.move(30, 20)
        d.button("press")
        d.button("release")
        d.ask("test_axis", source="wheel", dy=15)
        moved, pressed, scrolled = a.wait("relative", mark, 3), len(a.since(mark, "button")), a.since(mark, "axis")
        d.piece(f"layer-destroy {BANNERS}")
        d.ask("test_motion", **d.at(a))
        got = bool(moved) and pressed == 2 and bool(scrolled)
        say(a.is_held() and not a.since(mark, "unlocked") and got and pointers() == was,
            f"a banner that comes over a locked pointer leaves it locked, and gets nothing: movement {bool(moved)}, buttons {pressed}, scrolled {bool(scrolled)}, its own {pointers()} after {was}")
        a("free")

        d.lock(a, "confine keep")
        was, mark = pointers(), a.mark()
        banner_over()
        d.move(30, 20)
        d.button("press")
        d.button("release")
        got = a.since(mark, "motion")[-1:], len(a.since(mark, "button"))
        say(a.is_held() and not a.since(mark, "unconfined") and got[0] and got[1] == 2 and pointers() == was,
            f"a confined pointer goes under a banner: motion and buttons {got}, the banner's own {pointers()} after {was}")
        d.piece(f"layer-destroy {BANNERS}")
        a("free")

        d.lock(a)
        a("free")
        a("sub 10 10 80 80")
        d.ask("test_motion", **d.at(a, 40, 40))
        mark = a.mark()
        a("lock-sub keep")
        assert a.wait("locked", mark), a.events[mark:]
        a("submove 30 30")
        a("hint 40 20")
        mark = a.mark()
        a("free")
        a.wait("motion", mark)
        got = a.since(mark, "motion")
        say(got == [["motion", "40", "20"]], f"a hint is from where its surface is now: {got}")

        d.ask("test_motion", **d.at(a, 250, 150))
        a("submove 300 300")
        d.ask("test_motion", **d.at(a, 50, 100))
        mark = a.mark()
        a("confine keep")
        assert a.wait("confined", mark), (a.events[-14:], d.windows(), d.move(0))
        a("region 0 0 100 200 200 0 100 200")
        mark = a.mark()
        d.move(200, 0)
        last = [float(v) for v in a.since(mark, "motion")[-1][1:]]
        say(99 <= last[0] < 100, f"a confined pointer stops at the first edge of its region, and jumps no gap: {last}")

        # The two halves joined along the top: a slanting motion meets the gap below that, and slides down its
        # edge. It does not go round by the top.
        a("region 0 0 100 200 200 0 100 200 100 0 100 50")
        d.ask("test_motion", **d.at(a, 50, 20))
        mark = a.mark()
        d.move(200, 160)
        last = [float(v) for v in a.since(mark, "motion")[-1][1:]]
        say(99 <= last[0] < 100 and abs(last[1] - 180) < 1, f"and slides from where it met the edge, not round the gap: {last}")

    finally:
        d.close()


def keys(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-keys")
    try:
        a = d.client()
        held = lambda what: (a.is_held(), what)

        def leads_out(name, do, again=None):
            d.lock(a)
            mark = a.mark()
            do()
            gone = a.wait("unlocked", mark, 3) is not None
            if again:
                again()
            d.front(a)
            d.ask("test_motion", **d.at(a))
            stays_free = not a.is_held()
            moved = a.mark()
            # (Until the desktop it is on is back in its place.)
            free = bool(hc.wait_for(lambda: d.move(20) and d.move(-20) and a.since(moved, "motion"), 3))
            say(gone and stays_free and free, f"{name} gives the pointer back, and it takes a new press: gone {gone}, free after {stays_free}, moves {free}")
            a("free")

        def stays(name, do):
            d.lock(a)
            mark = a.mark()
            do()
            say(a.is_held() and not a.since(mark, "unlocked"), f"{name} leaves it held: {a.since(mark)}")
            a("free")

        stays("a letter", lambda: d.chord(A))
        stays("Escape, which is the app's", lambda: d.chord(ESC))
        stays("Command alone", lambda: d.chord(META))
        stays("the volume key", lambda: d.chord(VOLUME_UP))
        leads_out("Command-Tab, with no other app", lambda: d.chord(META, TAB))
        leads_out("Command and the key above Tab", lambda: d.chord(META, GRAVE))
        leads_out("Control-Command-Left", lambda: d.chord(CTRL, META, LEFT))
        leads_out("Control-Command-Right", lambda: d.chord(CTRL, META, RIGHT), lambda: d.chord(CTRL, META, LEFT))
        leads_out("the key that locks", lambda: d.chord(CTRL, META, Q))
        leads_out("a key of another terminal", lambda: d.chord(CTRL, ALT, F2))
        leads_out("three fingers that swipe", lambda: d.ask("test_swipe", phase="begin", fingers=3), lambda: d.ask("test_swipe", phase="end", cancelled=True))

        def take_out():
            d.ask("test_take_out", on=True)
            d.button("press")
            d.button("release")
            d.ask("test_take_out", on=False)

        leads_out("a press that takes the window out (the checks' own)", take_out)

        # These take the window off the screen: each has a window of its own.
        for name, chord in (("Command-M", (META, M)), ("Command-H", (META, H)), ("Command-Option-H", (META, ALT, H))):
            b = d.client()
            d.lock(b)
            mark = b.mark()
            d.chord(*chord)
            say(b.wait("unlocked", mark, 3) is not None, f"{name} gives the pointer back: {b.since(mark)[-4:]}")
            b.close()
            d.clients.remove(b)
    finally:
        d.close()


def other_ends(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-ends", pieces=f"banners = {BANNERS}\n")
    try:
        def ends(name, do, client=None):
            a = client or d.client()
            d.lock(a)
            mark = a.mark()
            do(a)
            gone = a.wait("unlocked", mark) is not None
            say(gone and not a.is_held(), f"{name} ends it: {a.since(mark)[-4:]}")
            # (Its menu or its dialog would keep the next window from the keyboard.)
            while d.clients:
                d.clients.pop().close()
            hc.wait_for(lambda: not d.windows(), 5)

        ends("another window that opens with the keyboard", lambda a: d.client())
        ends("a dialog over it", lambda a: a("dialog 200 100"))
        ends("a menu of its own", lambda a: a("popup"))
        ends("the window that goes", lambda a: a("unmap"))
        ends("a layer of the desktop that takes the keyboard", lambda a: d.piece("layer question overlay 100 100 00ff00 keyboard=exclusive"))
        d.piece("layer-destroy question")
        a = d.client()
        d.lock(a)
        number = d.ask("test_desktop_add")["desktop"]
        mark = a.mark()
        d.ask("test_desktop_go", desktop=number)
        say(a.wait("unlocked", mark) is not None, f"another desktop ends it: {a.since(mark)[-4:]}")

        # An app that ends while it holds the pointer leaves it free.
        b = d.client()
        d.lock(b)
        place = d.at(b)
        b.close()
        d.clients.remove(b)
        c = d.client()
        mark = c.mark()
        d.ask("test_motion", **d.at(c, 10, 10))
        d.move(30)
        say(len(c.since(mark, "motion")) >= 1, f"an app that ends leaves the pointer free: {c.since(mark)}")

        # An app that asks again and again keeps nobody in.
        d.lock(c)
        mark = c.mark()
        d.chord(META, TAB)
        for _ in range(100):
            c("free")
            c("lock keep")
        say(not c.is_held() and not c.since(mark, "locked"), f"an app that asks a hundred times after the key is not given it: {c.since(mark)[-4:]}")
    finally:
        d.close()


def hangs(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-hangs", env={"ROUGE_COMPOSITOR_TEST_PING_MS": "400"})
    try:
        a = d.client()
        d.lock(a)
        mark = a.mark()
        a.start("nap 4000")
        # (Asked until a ping is out that it does not read: a press sends one too, and none follows it at once.)
        is_quiet = hc.wait_for(lambda: d.ask("test_ping", id=a.w["id"]) and not next(w for w in d.windows() if w["id"] == a.w["id"])["answering"], 3.5)
        a.finish()
        say(is_quiet and a.wait("unlocked", mark) is not None, f"an app that stops answering loses it: marked {bool(is_quiet)}, {a.since(mark)}")

        a("free")
        d.click(a)
        a.start("nap 4000")
        hc.wait_for(lambda: d.ask("test_ping", id=a.w["id"]) and not next(w for w in d.windows() if w["id"] == a.w["id"])["answering"], 3.5)
        a.finish()
        assert hc.wait_for(lambda: next(w for w in d.windows() if w["id"] == a.w["id"])["answering"], 5), "it does not answer again"
        mark = a.mark()
        a("lock keep")
        say(not a.since(mark, "locked"), f"a hang forgets the press, with nothing held: {a.since(mark)}")
    finally:
        d.close()


def desktops_pieces(hc, say, renderer, target, work):
    """With the desktop's pieces: the keys that open one of them, the column's swipe, and the dock."""
    pieces = f"launcher = {LAUNCHER}\nmenu = {MENU}\ndock = {DOCK}\nbanners = {BANNERS}\narea = {COLUMN}\n"
    d = Desk(hc, renderer, target, work, "hold-pieces", pieces=pieces)
    try:
        d.piece(f"layer {MENU} top 0 28 444444 anchor=tlr exclusive=28 keyboard=none")
        d.piece(f"layer {DOCK} top 400 56 222222 anchor=b margin=0,0,8,0 exclusive=0 keyboard=none")
        d.piece(f"layer {COLUMN} top 300 400 555555 anchor=tbr keyboard=exclusive")
        b = d.client()
        d.lock(b)
        mark = b.mark()
        b("minimize")
        say(b.wait("unlocked", mark) is not None and not b.is_held(), f"minimizing ends it: {b.since(mark)[-4:]}")
        b.close()
        d.clients.remove(b)

        a = d.client()
        for name, chord in (("the launcher's key", (META, SPACE)), ("the key of the launcher's other view", (META, SHIFT, SLASH)), ("the key to what waits", (CTRL, META, N)),
                            ("the menu's key", (CTRL, ESC)), ("the dock's key", (CTRL, F3))):
            d.lock(a)
            mark = a.mark()
            d.chord(*chord)
            say(a.wait("unlocked", mark, 3) is not None, f"{name} gives the pointer back: {a.since(mark)[-4:]}")
            a("free")
            d.chord(ESC)
            d.front(a)

        # Two fingers from the touchpad's right edge are the app's while it holds the pointer.
        def two_fingers():
            mark = a.mark()
            for n in range(6):
                d.ask("test_scroll", source="finger", dx=-30 if n < 5 else 0, dy=0, edge_mm=2, device=0)
            return a.since(mark, "axis")

        d.lock(a)
        got = two_fingers()
        say(got and a.is_held(), f"a swipe from the touchpad's edge does nothing to a held pointer, and is the app's scroll: {len(got)}")
        a("free")
        d.chord(META, A)
        d.ask("test_motion", **d.at(a))
        d.chord(META, TAB)
        d.front(a)
        d.ask("test_motion", **d.at(a))
        got = two_fingers()
        say(not got, f"with the pointer free the same swipe is the desktop's: {len(got)}")
        d.chord(CTRL, META, N)
    finally:
        d.close()

    d = Desk(hc, renderer, target, work, "hold-dock", pieces=f"dock = {DOCK}\n")
    try:
        W, H = hc.SIZE
        d.piece(f"layer {DOCK} top 400 56 222222 anchor=b margin=0,0,8,0 exclusive=0 keyboard=none")
        a = d.client(W, H)

        def is_out():
            picture = hc.png_rgba(d.ask("picture")["png"])[2]
            return hc.close(hc.pixel(picture, W // 2, H - 30), (0x22, 0x22, 0x22))

        d.lock(a, "confine keep")
        d.ask("test_motion", **d.at(a))
        d.move(0, 5000)
        came = hc.wait_for(is_out, 1.5)
        say(not came and a.is_held(), f"a confined pointer at the screen's edge does not bring the dock: {came}, {a.is_held()}")
        a("free")
        d.ask("test_motion", **d.at(a))
        d.move(0, 5000)
        say(bool(hc.wait_for(is_out, 3)), "the same motion, free, brings it")
    finally:
        d.close()


def menu_visit(hc, say, renderer, target, work):
    """The menu bar's key and back (menu_key.rs): the press counts again, and only then."""
    d = Desk(hc, renderer, target, work, "hold-visit", pieces=f"menu = {MENU}\n", env={"ROUGE_COMPOSITOR_TEST_MENU_KEY_MS": "4000"})
    try:
        d.piece(f"layer {MENU} top 0 28 444444 anchor=tlr exclusive=28 keyboard=none")

        def open_menu(twice=False):
            d.chord(CTRL, ESC)
            if twice:
                d.chord(CTRL, ESC)
            got = d.piece(f"popup-of {MENU} 4 100 100 cc2222 grab last")
            assert got == "ok done 0", got

        def close_menu():
            d.chord(ESC)
            d.piece("popup-destroy")

        def visit(what, between=lambda b: None, twice=False, other=False, is_menu=True):
            a = d.client()
            if other:
                d.drag(a, 40, 60)
                b = d.client()
                d.drag(b, 440, 320)
            else:
                b = None
            d.lock(a, what)
            a("nocursor")
            mark = a.mark()
            if is_menu:
                open_menu(twice)
            else:
                d.chord(CTRL, ESC)
            word = "unlocked" if what.startswith("lock") else "unconfined"
            gone = a.wait(word, mark, 3) is not None
            free = d.move(0)["cursor"]
            between(b)
            mark = a.mark()
            close_menu()
            again = a.wait("locked" if what.startswith("lock") else "confined", mark, 3) is not None
            return a, b, gone, free, again, mark

        def end():
            while d.clients:
                d.clients.pop().close()
            hc.wait_for(lambda: not d.windows(), 5)

        for what, twice in (("lock keep", False), ("confine keep", False), ("lock keep", True)):
            a, _, gone, free, again, _ = visit(what, twice=twice)
            d.ask("test_motion", **d.at(a))
            # (As an app does at the pointer's entry: it is heard again.)
            a("nocursor")
            cursor = hc.wait_for(lambda: d.move(0)["cursor"] is None, 3)
            name = what.split()[0] + (", the key pressed twice" if twice else "")
            say(gone and free == "default" and again and bool(cursor),
                f"the menu's key and Escape ({name}): gone {gone}, seen meanwhile {free}, held again with no press {again}, the app's cursor back {bool(cursor)}")
            end()

        def press_bar(b):
            d.ask("test_click", x=600, y=10)

        def press_desktop(b):
            d.ask("test_click", x=hc.SIZE[0] - 10, y=hc.SIZE[1] - 10)

        # (With no menu up yet: a menu's grab would keep the keyboard from the other window.)
        def other_window(b):
            d.front(b)
            assert d.focused()["id"] == b.w["id"], d.windows()

        for name, between, other in (("a press on the bar", press_bar, False), ("a press on the desktop", press_desktop, False),
                                     ("another window in front", other_window, True)):
            a, b, gone, _, again, mark = visit("lock keep", between, other=other, is_menu=not other)
            d.piece("popup-destroy")
            d.front(a)
            d.ask("test_motion", **d.at(a))
            say(gone and not a.is_held() and not a.since(mark, "locked"), f"{name} meanwhile: not held till a press: gone {gone}, {a.since(mark)[-4:]}")
            d.click(a)
            assert a.wait("locked", mark, 3), a.events[mark:]
            end()
    finally:
        d.close()


def control_chosen(hc, say, renderer, target, work):
    d = Desk(hc, renderer, target, work, "hold-control", shortcut="control")
    try:
        hc.wait_for(lambda: d.ask("info")["shortcut_key"] == "control")
        a = d.client()
        for name, chord in (("Alt-Tab", (ALT, TAB)), ("Alt-F4", (ALT, F4))):
            d.lock(a)
            mark = a.mark()
            d.chord(*chord)
            say(a.wait("unlocked", mark, 3) is not None, f"{name} gives the pointer back: {a.since(mark)[-4:]}")
            a("free")
    finally:
        d.close()
