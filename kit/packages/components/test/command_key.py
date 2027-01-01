#!/usr/bin/env python3
"""Which key is Command (T1796; docs/commands.md, "The platforms"), in test/app/commandKey.tsx under
our compositor, which alone says that the logo key was pressed. The same app twice:

- on our desktop: the logo key copies, cuts, pastes, selects all and undoes in a field, runs the
  app's command and adds a row to a list's selection; the shortcut is written with its sign;
  Control-C copies nothing, and a letter with Command that is no command types nothing; Option with
  a letter types nothing either, and Option-Left and Option-Backspace go by a word;
- on another desktop: Control does all of that, and the logo key types nothing;
- on our desktop with a German layout: AltGr still types its letters;
- on our desktop, in a piece of the shell (test/app/controlChords.tsx), whose keyboard path a popup
  shares and a window does not: Control-A goes to the line's start and Control-J, a chord of the
  app's own, reaches it. (A popup of its own is not opened: the renderer ends the program when one
  with a text field is: T2043.)
- on our desktop, with a settings portal of the check's own (tests/lib/fake_portal.py) on a bus of
  its own: Control chosen holds for keys, the written shortcut and the published list; a change
  while the app runs holds; a word it does not know changes nothing; and a portal that is late
  holds up no first frame.

Linux, in the shard's session:

    python3 packages/components/test/command_key.py
"""
import json
import os
import signal
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402
from reading import node, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "commandKey.mjs")
PORTAL = os.path.join(KIT, "tests", "lib", "fake_portal.py")
# Long enough that a first frame which waited for the portal could not be mistaken for one that did not,
# and under the 10 s that the renderer's read waits: an answer later than that is heard at the next
# change only.
LATE_S = 6
CHORDS = os.path.join(HERE, "app", "dist", "controlChords.mjs")
# The kernel's numbers of the keys.
CTRL, LOGO, A, C, V, X, Z, N, Q, B, RIGHT, J = 29, 125, 30, 46, 47, 45, 44, 49, 16, 48, 106, 36
ALT, ALTGR, LEFT, SPACE, BACKSPACE = 56, 100, 105, 57, 14
ESCAPE = 1


class Person:
    def __init__(self, app, control):
        self.app, self.control = app, control

    def ask(self, **request):
        reply = ask(self.control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")
        return reply

    def key(self, code, held=None):
        if held:
            self.ask(cmd="test_key", code=held, state="press")
        self.ask(cmd="test_key", code=code)
        if held:
            self.ask(cmd="test_key", code=held, state="release")
        self.app.inspect.idle(5)

    def click(self, target, held=None):
        """A click in the middle of the node, or of the one with that testID."""
        found = target if isinstance(target, dict) else node(self.app, target)
        window = next(w for w in self.ask(cmd="windows")["windows"] if w["mapped"])
        x, y, wide, high = found["bounds"]
        if held:
            self.ask(cmd="test_key", code=held, state="press")
        self.ask(cmd="test_click", x=int(window["x"] + x + wide / 2), y=int(window["y"] + y + high / 2))
        if held:
            self.ask(cmd="test_key", code=held, state="release")
        self.app.inspect.idle(5)

    def says(self, look, want):
        wait_for(lambda: look() == want, 3)
        return look()

    def text(self, id):
        return node(self.app, id).get("value") or ""

    def row(self, title):
        list_ = node(self.app, "list")
        return next(n for n in walk(list_) if n.get("role") in ("option", "row") and title in str(n.get("label")))


class Portal:
    """A settings portal of the check's own on a bus of its own, saying `shortcut`."""

    def __init__(self, place, shortcut, delay=0):
        self.path = os.path.join(place, "portal.json")
        self.state = {"scheme": 2, "shortcut": shortcut, "shortcutDelay": delay}
        self.write()
        self.bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address"], stdout=subprocess.PIPE, text=True)
        self.env = {"DBUS_SESSION_BUS_ADDRESS": self.bus.stdout.readline().strip()}
        self.portal = subprocess.Popen([sys.executable, PORTAL, self.path], env=dict(os.environ, **self.env), stdout=subprocess.PIPE, text=True)
        line = self.portal.stdout.readline().strip()
        if line != "fake-portal: ready":
            raise RuntimeError(f"the stand-in portal did not start: {line}")

    def write(self):
        with open(self.path + ".new", "w") as f:
            json.dump(self.state, f)
        os.replace(self.path + ".new", self.path)

    def says(self, shortcut):
        """Says another word, and returns once it was sent."""
        self.state["shortcut"] = shortcut
        self.write()
        while True:
            line = self.portal.stdout.readline()
            if not line:
                raise RuntimeError("the stand-in portal is gone")
            if line.strip() == f"fake-portal: shortcut-key {shortcut}":
                return

    def stop(self):
        for p in (self.portal, self.bus):
            p.kill()
            p.wait()


def run(desktop, is_ours, layout=None, chosen=None, delay=0):
    """One start of the app under a compositor of its own, on the desktop named. With a layout, only
    what AltGr types is looked at; with a key `chosen`, what a settings portal saying it does."""
    name = "ours" if is_ours else "other"
    held = LOGO if is_ours else CTRL
    place = tempfile.mkdtemp(prefix="ck-")
    env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    env.pop("XKB_DEFAULT_LAYOUT", None)
    if layout:
        env["XKB_DEFAULT_LAYOUT"] = layout
    with open(os.path.join(place, "compositor.log"), "w") as log:
        compositor = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "900x800", "--renderer", "pixman", "--socket", "command-key", "--control",
             "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=log, stderr=subprocess.STDOUT)
        control = os.path.join(place, "command-key.control")
        app = portal = None
        try:
            wait_for(lambda: os.path.exists(control))
            if chosen:
                portal = Portal(place, chosen, delay)
            started = time.monotonic()
            app = App(bundle=BUNDLE, size="600x600", n=0, painter="cpu", cwd=KIT,
                      env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "command-key", "XDG_CURRENT_DESKTOP": desktop,
                           **(portal.env if portal else {})})
            app.wait_first_frame(30)
            first_frame = time.monotonic() - started
            app.wait_sockets()
            app.inspect.idle(5)
            person = Person(app, control)
            if delay:
                judge_late(person, first_frame)
            elif chosen:
                judge_change(person, portal)
            elif layout:
                judge_altgr(person)
            else:
                judge(person, name, is_ours, held)
        finally:
            if app:
                app.stop()
            if portal:
                portal.stop()
            compositor.send_signal(signal.SIGTERM)
            compositor.wait(10)


def judge(person, name, is_ours, held):
    first, second = lambda: person.text("first"), lambda: person.text("second")
    person.click("first")
    person.key(B)
    got = person.says(first, "b")
    check(f"command-key.{name}.input-arrives", got == "b", got)
    person.key(A, held)
    person.key(C, held)
    got = person.says(first, "b")
    check(f"command-key.{name}.select-and-copy-leave-the-text", got == "b", got)
    person.click("second")
    person.key(V, held)
    got = person.says(second, "b")
    check(f"command-key.{name}.paste", got == "b", got)
    person.key(A, held)
    person.key(X, held)
    got = person.says(second, "")
    check(f"command-key.{name}.cut", got == "", got)
    person.key(Z, held)
    got = person.says(second, "b")
    check(f"command-key.{name}.undo", got == "b", got)

    # (Not Q: on our desktop Command-Q quits the app, T3030.)
    person.key(J, LOGO)
    got = second()
    check(f"command-key.{name}.a-letter-with-the-logo-key-types-nothing", got == "b", got)
    if is_ours:
        # Another text on the clipboard would show: the field holds "bb" and Control-C asks for it.
        # Undo left the text selected: the caret goes to its end first.
        person.key(RIGHT)
        person.key(V, held)
        got = person.says(second, "bb")
        check("command-key.ours.what-was-cut-is-pasted-again", got == "bb", got)
        person.key(A, held)
        person.key(C, CTRL)
        person.click("first")
        person.key(A, held)
        person.key(V, held)
        got = person.says(first, "b")
        check("command-key.ours.control-c-copies-nothing", got == "b", got)

    if is_ours:
        judge_option(person)

    person.key(N, held)
    got = person.says(lambda: out(person.app, "new"), "1")
    check(f"command-key.{name}.the-app's-command", got == "1", got)
    want = "⌘N" if is_ours else "Ctrl+N"
    got = out(person.app, "at-load")
    check(f"command-key.{name}.the-shortcut-written-at-load", got == want, got)
    got = [str(n.get("label")) for n in walk(node(person.app, "hint"))]
    check(f"command-key.{name}.the-shortcut-written", want in got, got)

    person.click(person.row("One"))
    person.click(person.row("Three"), held)
    got = person.says(lambda: out(person.app, "picked"), "r1,r3")
    check(f"command-key.{name}.a-click-adds-a-row", got == "r1,r3", got)


def judge_option(person):
    """Option, which is Alt, in a field on our desktop."""
    text = lambda: person.text("first")
    person.click("first")
    person.key(A, LOGO)
    for code in (B, B, SPACE, B, B):
        person.key(code)
    got = person.says(text, "bb bb")
    check("command-key.ours.option-input-arrives", got == "bb bb", got)
    person.key(A, LOGO)
    person.key(Q, ALT)
    got = text()
    check("command-key.ours.option-with-a-letter-types-nothing", got == "bb bb", got)
    person.key(RIGHT)
    person.key(LEFT, ALT)
    person.key(Q)
    got = person.says(text, "bb qbb")
    check("command-key.ours.option-left-goes-by-a-word", got == "bb qbb", got)
    person.key(RIGHT, LOGO)
    person.key(BACKSPACE, ALT)
    got = person.says(text, "bb ")
    check("command-key.ours.option-backspace-deletes-a-word", got == "bb ", got)


def judge_altgr(person):
    person.click("first")
    person.key(Q, ALTGR)
    got = person.says(lambda: person.text("first"), "@")
    check("command-key.ours.altgr-still-types", got == "@", got)


def judge_surfaces():
    """A field of a shell piece: Control with a letter arrives there too."""
    place = tempfile.mkdtemp(prefix="ck-")
    bar = Inspect(inspect_path(os.path.join(place, "bar.sock")))
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SHELL="1",
               KIT_INSPECT=bar.path, XDG_CURRENT_DESKTOP="Rouge", DO_NOT_TRACK="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "XKB_DEFAULT_LAYOUT", "KIT_OVERLAY_SURFACES"):
        env.pop(k, None)
    control = os.path.join(place, "command-key.control")
    log_path = os.path.join(place, "compositor.log")
    with open(log_path, "w") as log:
        compositor = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "900x800", "--scale", "1", "--renderer", "pixman", "--socket", "command-key", "--control",
             "--no-shell-folders", "--wallpaper", "none", "--shell", f"{NODE} {CLI} start --bundle {CHORDS}"],
            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        def in_bar(id):
            try:
                return find(bar.tree(), id)
            except OSError:
                return None

        wait_for(lambda: os.path.exists(control) and in_bar("layer"), 40)
        control_socket = Person(None, control)
        x, y, wide, high = in_bar("layer")["bounds"]
        control_socket.ask(cmd="test_click", x=int(x + wide / 2), y=int(y + high / 2))
        bar.idle(5)

        def key(code, held=None):
            if held:
                control_socket.ask(cmd="test_key", code=held, state="press")
            control_socket.ask(cmd="test_key", code=code)
            if held:
                control_socket.ask(cmd="test_key", code=held, state="release")
            bar.idle(5)

        value = lambda: (in_bar("layer") or {}).get("value") or ""
        key(B)
        key(C)
        got = control_socket.says(value, "bc")
        check("command-key.layer.input-arrives", got == "bc", got)
        key(A, CTRL)
        key(X)
        got = control_socket.says(value, "xbc")
        check("command-key.layer.control-a-goes-to-the-lines-start", got == "xbc", got)
        key(J, CTRL)
        said = lambda: str((in_bar("layer-own") or {}).get("label"))
        got = control_socket.says(said, "layer-own=1")
        check("command-key.layer.the-apps-own-control-chord", got == "layer-own=1", got)
    except Exception as error:
        check("command-key.surfaces.ran-to-their-end", False, f"{type(error).__name__}: {error}")
        print("--- %s\n%s" % (log_path, open(log_path, errors="replace").read()[-2500:]), flush=True)
    finally:
        compositor.send_signal(signal.SIGTERM)
        compositor.wait(10)


def written(person):
    return [str(n.get("label")) for n in walk(node(person.app, "hint"))]


def holds(person, name, sign, platform):
    """The written shortcut and the published list, once they say this."""
    got = bool(wait_for(lambda: sign in written(person), 10))
    check(f"command-key.change.{name}.the-shortcut-written", got, written(person))
    got = person.says(lambda: person.app.inspect.call("commands")["platform"], platform)
    check(f"command-key.change.{name}.the-published-list", got == platform, got)


def runs(person, name, held, other):
    """The app's command, with the key that holds and with the one that does not."""
    new = lambda: int(out(person.app, "new"))
    before = new()
    person.key(N, held)
    got = person.says(new, before + 1)
    check(f"command-key.change.{name}.the-app's-command", got == before + 1, got)
    person.key(N, other)
    got = new()
    check(f"command-key.change.{name}.the-other-key-runs-nothing", got == before + 1, got)


def judge_menu(person, portal):
    """A menu's row, open while the key changes: said Control at the start, and Command after."""
    rows = lambda: json.dumps(node(person.app, "more-menu"), ensure_ascii=False)
    person.click("more")
    got = bool(wait_for(lambda: "Ctrl+N" in rows(), 5))
    check("command-key.change.menu.the-row-says-the-key-chosen", got, rows())
    portal.says("command")
    got = bool(wait_for(lambda: "⌘N" in rows() and "Ctrl+N" not in rows(), 10))
    check("command-key.change.menu.the-open-row-follows", got, rows())
    person.key(ESCAPE)
    portal.says("control")


def judge_change(person, portal):
    holds(person, "control-at-start", "Ctrl+N", "other")
    runs(person, "control-at-start", CTRL, LOGO)
    person.click("first")
    person.key(B)
    person.key(A, CTRL)
    person.key(C, CTRL)
    person.click("second")
    person.key(V, CTRL)
    got = person.says(lambda: person.text("second"), "b")
    check("command-key.change.control-at-start.copy-and-paste-in-a-field", got == "b", got)
    judge_menu(person, portal)
    holds(person, "after-the-menu", "Ctrl+N", "other")

    portal.says("command")
    holds(person, "to-command", "⌘N", "mac")
    runs(person, "to-command", LOGO, CTRL)

    portal.says("banana")
    person.app.inspect.idle(5)
    runs(person, "an-unknown-word", LOGO, CTRL)

    portal.says("control")
    holds(person, "back-to-control", "Ctrl+N", "other")
    runs(person, "back-to-control", CTRL, LOGO)


def judge_late(person, first_frame):
    check("command-key.late.the-first-frame-does-not-wait", first_frame < LATE_S / 2, round(first_frame, 1))
    got = written(person)
    check("command-key.late.command-until-answered", "⌘N" in got, got)
    got = bool(wait_for(lambda: "Ctrl+N" in written(person), LATE_S + 10))
    check("command-key.late.the-answer-holds-when-it-comes", got, written(person))


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED command-key: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return 0
    for bundle in (BUNDLE, CHORDS):
        if not os.path.exists(bundle):
            check("command-key.app", False, f"no bundle at {os.path.relpath(bundle, KIT)} (its part builds it)")
            return len(failures)
    # The fault of the check's own: our desktop's run told it is elsewhere.
    ours = os.environ.get("COMMAND_KEY_OURS", "Rouge")
    run(ours, True)
    run("sway", False)
    judge_surfaces()
    # "us" is the check's own fault: there the same key is Alt, which types nothing.
    run(ours, True, os.environ.get("COMMAND_KEY_LAYOUT", "de"))
    run(ours, True, chosen="control")
    run(ours, True, chosen="control", delay=LATE_S)
    print(f"{'PASS' if not failures else 'FAIL'}: {len(failures)} failed", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
