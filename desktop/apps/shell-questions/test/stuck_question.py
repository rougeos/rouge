#!/usr/bin/env python3
"""A click in the window of an app that does not answer (T2857), in the desktop's one program under our
compositor. The compositor's test client stands for Notes, named as an installed app by its unit, and for a
program that is no app; each is made to stop answering for real, by stopping its process; a stand-in for the
service manager says what Force Quit asked of it.

- The first click that finds it out brings nothing; a further one brings the message, over the window, with
  the keyboard, the app's name, "Wait" and "Force Quit". One at once on its button does nothing.
- Return and Escape are "Wait": nothing is ended, a click at once brings nothing, one some seconds on does.
- It goes by itself when the app answers, behind the lock, and with the app. None of the clicks reaches the app.
- "Force Quit" by the keyboard ends that app and no other; of a program that is no app, that process; of two
  copies of an app, the stuck one alone.

    python3 ../desktop/apps/shell-questions/test/stuck_question.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures. With KIT_JOB_FILES
set, the message's pictures, light and dark, are left there. UNJUDGED without the compositor's binary."""
import json, os, signal, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test"), ("..", "desktop", "apps", "shell-dock", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from launcher import ENTER, ask_ok  # noqa: E402
from switcher import Window  # noqa: E402
from dock import FAKE_UNITS, NOTES, STARTED, Dock, Manager  # noqa: E402

ESC, TAB, SPACE = 1, 15, 57
ID = "stuck-question"
SENTENCE = "{} is not answering. You can wait for it, or force it to quit. What it has not saved is then lost."
TOOL = "org.example.Tool"
FILM = "org.example.Film"
COPIES = ("a" * 32, "b" * 32)


class Desk(Dock):
    def __init__(self, manager):
        super().__init__(compositor_env={"DBUS_SESSION_BUS_ADDRESS": manager.address, "ROUGE_COMPOSITOR_TEST_PING_MS": "600"},
                         env={"DBUS_SESSION_BUS_ADDRESS": manager.address})

    def shown(self):
        return self.node(ID)

    def comes(self, timeout=6):
        return bool(wait_for(lambda: self.shown() is not None, timeout, 0.05))

    def goes(self, timeout=6):
        return bool(wait_for(lambda: self.shown() is None, timeout, 0.05))

    def quiet(self):
        time.sleep(1.5)
        return self.shown() is None

    def words(self):
        return json.dumps(self.tree(), ensure_ascii=False).replace("\u2068", "").replace("\u2069", "")

    def of(self, window):
        """The compositor's record of that window."""
        return next((w for w in ask(self.ctl, {"cmd": "windows"})["windows"] if w["id"] == window.id), None)

    def middle(self, window):
        w = self.of(window)
        return w["x"] + w["width"] // 2, w["y"] + w["height"] // 2

    def click_at(self, x, y):
        ask_ok(self.ctl, {"cmd": "test_click", "x": round(x), "y": round(y)})

    def click_in(self, window):
        self.click_at(*self.middle(window))

    def button(self, window, which):
        """A click on a button of the message. Its place in the tree is in the surface, which the compositor
        has moved so that the card's middle is the window's."""
        (cx, cy, cw, ch), (x, y, w, h) = self.shown()["bounds"], self.node(f"{ID}-{which}")["bounds"]
        mx, my = self.middle(window)
        self.click_at(mx - cx - cw / 2 + x + w / 2, my - cy - ch / 2 + y + h / 2)

    def has_keys(self):
        """The id of what has the keyboard in the desktop's program."""
        def find(node):
            if "focused" in (node.get("states") or []) and str(node.get("id", "")).startswith(ID):
                return node["id"]
            return next((f for c in node.get("children") or [] if (f := find(c))), None)
        return find(self.tree())

    def opened(self, name, unit=True, copy=None):
        """A window of an app, or of a program that is none; `copy`: of that start of the app, in a unit of
        its own."""
        if copy is not None:
            starts = self.at("starts")
            os.makedirs(starts, exist_ok=True)
            unit_name = f"app-{name}@{copy}.service"
            os.symlink(COPIES[copy - 1], os.path.join(starts, f"invocation:{unit_name}"))
            ask_ok(self.ctl, {"cmd": "test_units", "entries": self.at("image", "share", "applications"), "starts": starts,
                              "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/{unit_name}"})
        elif unit:
            self.names(name)
        else:
            ask_ok(self.ctl, {"cmd": "test_units", "entries": self.at("image", "share", "applications"), "group": "/user.slice/user-1000.slice/session-2.scope"})
        before = {w["id"] for w in ask(self.ctl, {"cmd": "windows"})["windows"]}
        window = Window(self, name)
        self.windows.append(window)

        def came():
            window.id = next((w["id"] for w in ask(self.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == name and w["id"] not in before), None)
            return window.id is not None
        assert wait_for(came, 10, 0.05), "no window"
        time.sleep(1)
        return window

    def move(self, window, dx, dy):
        """A drag in a window that does not answer moves it."""
        x, y = self.middle(window)
        ask_ok(self.ctl, {"cmd": "test_drag", "x": x, "y": y + 60, "to_x": x + dx, "to_y": y + 60 + dy})

    def freeze(self, window):
        """The window stops reading; a click finds it out. The presses its app had by then."""
        time.sleep(1.1)
        had = int(window.say("pointer").split()[3])
        os.kill(window.p.pid, signal.SIGSTOP)
        self.click_in(window)
        assert wait_for(lambda: self.of(window).get("answering") is False, 4, 0.05), "not found out"
        return had

    def thaw(self, window):
        os.kill(window.p.pid, signal.SIGCONT)
        window.say("pings")
        assert wait_for(lambda: self.of(window).get("answering") is True, 4, 0.05), "does not answer again"

    def keep(self, name):
        shots = os.environ.get("KIT_JOB_FILES")
        if shots:
            with open(os.path.join(shots, f"stuck-{name}.png"), "wb") as f:
                f.write(ask(self.ctl, {"cmd": "picture"})["png"])


def ended(manager):
    """Whether the service manager was asked to end Notes, in a second."""
    os.set_blocking(manager.p.stdout.fileno(), False)
    end = time.monotonic() + 1
    while time.monotonic() < end:
        manager.called.append((manager.p.stdout.readline() or "").strip())
        time.sleep(0.05)
    os.set_blocking(manager.p.stdout.fileno(), True)
    return any('"called"' in line and STARTED in line for line in manager.called)


def two_copies(d, manager):
    """Two copies of an app, one of them stuck: Force Quit ends that one. The stand-in only says what it
    was asked, so the check ends the copies of the starts that it was asked to stop."""
    for copy, start in enumerate(COPIES, 1):
        manager.step({"unit": f"app-{FILM}@{copy}.service", "active": "active", "sub": "running", "start": start, "job": 0, "result": "success", "code": 0, "status": 0})
    one = d.opened(FILM, copy=1)
    d.freeze(one)
    d.move(one, -230, -120)
    two = d.opened(FILM, copy=2)
    manager.called.clear()
    d.click_in(one)
    came = d.comes()
    time.sleep(1.2)
    named = SENTENCE.format("Film") in d.words()
    d.key(TAB)
    d.key(TAB)
    d.key(SPACE)
    heard = manager.hears(COPIES[0])
    # (Whatever else it is asked in the same breath.)
    end = time.monotonic() + 1
    os.set_blocking(manager.p.stdout.fileno(), False)
    while time.monotonic() < end:
        manager.called.append((manager.p.stdout.readline() or "").strip())
        time.sleep(0.05)
    os.set_blocking(manager.p.stdout.fileno(), True)
    stopped = [start for start in COPIES if any('"Stop"' in line and start in line for line in manager.called)]
    for copy, window in zip(COPIES, (one, two)):
        if copy in stopped:
            window.p.kill()
            window.p.wait()
    time.sleep(0.8)
    there = [one.p.poll() is None, two.p.poll() is None and d.of(two) is not None]
    check("stuck.force-quit-ends-the-stuck-copy-alone", came and named and heard and stopped == [COPIES[0]] and there == [False, True] and d.goes(),
          {"came": came, "named": named, "stopped": stopped, "one_and_two_run": there, "the_manager_was_told": [line for line in manager.called if line]})


def run(d, manager):
    manager.tells(NOTES, STARTED)
    notes = d.opened(NOTES)
    had = d.freeze(notes)
    d.move(notes, -220, -90)
    check("stuck.the-click-that-finds-it-out-brings-nothing", d.quiet(), {"shown": d.shown() is not None})
    d.click_in(notes)
    came = d.comes()
    time.sleep(1)
    words = d.words()
    check("stuck.a-click-brings-the-message", came and "Not Answering" in words and SENTENCE.format("Notes") in words
          and [(d.node(f"{ID}-{b}") or {}).get("label") for b in ("cancel", "confirm")] == ["Wait", "Force Quit"] and (d.shown() or {}).get("role") == "dialog",
          {"dialog": d.shown()})
    check("stuck.it-takes-the-keyboard-at-its-buttons", d.has_keys() == f"{ID}-actions" and d.focused() == [], {"keys": d.has_keys(), "windows": d.focused()})
    d.keep("light")
    d.app.call("appearance", dark=True)
    time.sleep(1.5)
    d.keep("dark")
    d.app.call("appearance", dark=False)
    time.sleep(1)
    d.key(ENTER)
    time.sleep(1)
    was = ended(manager)
    check("stuck.return-does-nothing", came and d.shown() is not None and not was, {"the_manager_was_told": manager.called})
    d.key(TAB)
    at = d.has_keys()
    d.key(SPACE)
    gone = d.goes()
    time.sleep(0.5)
    was = ended(manager)
    check("stuck.tab-and-space-is-wait", at == f"{ID}-cancel" and gone and not was, {"keys": at, "gone": gone, "the_manager_was_told": manager.called})
    d.click_in(notes)
    check("stuck.a-click-at-once-after-wait-brings-nothing", d.quiet(), {"shown": d.shown() is not None})
    time.sleep(3.5)
    d.click_in(notes)
    again = d.comes()
    # At once, on each button: neither counts yet. Wait first, which the compositor judges nothing of.
    if again:
        d.button(notes, "cancel")
    if again and d.shown() is not None:
        d.button(notes, "confirm")
    time.sleep(0.8)
    was = ended(manager)
    check("stuck.seconds-on-it-comes-again-and-takes-no-press-at-once", again and d.shown() is not None and not was,
          {"again": again, "shown": d.shown() is not None, "the_manager_was_told": manager.called})
    d.key(ESC)
    gone = d.goes()
    was = ended(manager)
    check("stuck.escape-is-wait", gone and not was, {"the_manager_was_told": manager.called})

    # By a press on its button, which also says that the card is over the window.
    time.sleep(5.2)
    d.click_in(notes)
    came = d.comes()
    time.sleep(1.2)
    if came:
        d.button(notes, "cancel")
    check("stuck.the-card-is-over-the-window", came and d.goes(), {"came": came, "shown": d.shown() is not None, "window": d.of(notes)})

    time.sleep(5.2)
    d.click_in(notes)
    came = d.comes()
    d.thaw(notes)
    check("stuck.it-goes-when-the-app-answers", came and d.goes(), {"came": came})
    buttons = int(notes.say("pointer").split()[3]) - had
    check("stuck.no-click-reaches-the-app-later", buttons == 2, {"buttons_since_it_stopped": buttons, "wanted": "2: the click that found it out"})

    d.freeze(notes)
    d.click_in(notes)
    came = d.comes()
    ask_ok(d.ctl, {"cmd": "lock"})
    time.sleep(0.5)
    ask_ok(d.ctl, {"cmd": "unlock"})
    check("stuck.the-lock-takes-it", came and d.quiet(), {"came": came, "shown": d.shown() is not None})

    # A program that is no app, stuck too: Force Quit ends it and leaves Notes.
    tool = d.opened(TOOL, unit=False)
    d.freeze(tool)
    d.move(tool, 240, 130)
    manager.called.clear()
    d.click_in(tool)
    came = d.comes()
    time.sleep(1.2)
    named = SENTENCE.format(TOOL) in d.words()
    d.key(TAB)
    d.key(TAB)
    at = d.has_keys()
    d.key(SPACE)
    over = bool(wait_for(lambda: tool.p.poll() is not None, 8, 0.1))
    check("stuck.force-quit-by-the-keys-ends-that-program", came and named and at == f"{ID}-confirm" and over and d.goes() and notes.p.poll() is None and not ended(manager),
          {"came": came, "named": named, "keys": at, "ended": over, "notes_runs": notes.p.poll() is None, "the_manager_was_told": manager.called})

    d.click_in(notes)
    came = d.comes()
    time.sleep(1.2)
    d.key(TAB)
    d.key(TAB)
    d.key(SPACE)
    heard = manager.hears(STARTED)
    check("stuck.force-quit-ends-that-app", came and heard and d.goes(), {"came": came, "the_manager_was_told": manager.called})

    # (Its message was answered: a click brings one again only some seconds on.)
    time.sleep(5.2)
    d.click_in(notes)
    came = d.comes()
    os.kill(notes.p.pid, signal.SIGKILL)
    notes.p.wait()
    check("stuck.it-goes-with-the-app", came and d.goes(), {"came": came, "shown": d.shown() is not None})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} stuck: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    if not FAKE_UNITS:
        check("stuck", False, "not built: the stand-in for the service manager")
        return len(failures)
    manager, d = Manager(FAKE_UNITS), None
    try:
        d = Desk(manager)
        d.install(NOTES, "Notes", image=True)
        d.install(FILM, "Film", image=True)
        d.is_there()
        run(d, manager)
        two_copies(d, manager)
    finally:
        if d is not None:
            for window in d.windows:
                if window.p.poll() is None:
                    window.p.send_signal(signal.SIGCONT)
            if failures:
                print(d.text()[-4000:], flush=True)
            d.stop("stuck")
        manager.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
