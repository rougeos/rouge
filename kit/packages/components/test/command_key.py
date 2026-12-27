#!/usr/bin/env python3
"""Which key is Command (T1796; docs/commands.md, "The platforms"), in test/app/commandKey.tsx under
our compositor, which alone says that the logo key was pressed. The same app twice:

- on our desktop: the logo key copies, cuts, pastes, selects all and undoes in a field, runs the
  app's command and adds a row to a list's selection; the shortcut is written with its sign;
  Control-C copies nothing, and a letter with Command that is no command types nothing; Option with
  a letter types nothing either, and Option-Left and Option-Backspace go by a word;
- on another desktop: Control does all of that, and the logo key types nothing;
- on our desktop with a German layout: AltGr still types its letters;
- on our desktop, in a popup and in a piece of the shell (test/app/controlChords.tsx), which have
  keyboard paths of their own: Control-A goes to the line's start and Control-J, a chord of the
  app's own, reaches it.

Linux, in the shard's session:

    python3 packages/components/test/command_key.py
"""
import os
import signal
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402
from reading import node, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "commandKey.mjs")
CHORDS = os.path.join(HERE, "app", "dist", "controlChords.mjs")
# The kernel's numbers of the keys.
CTRL, LOGO, A, C, V, X, Z, N, Q, B, RIGHT, J = 29, 125, 30, 46, 47, 45, 44, 49, 16, 48, 106, 36
ALT, ALTGR, LEFT, SPACE, BACKSPACE = 56, 100, 105, 57, 14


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


def run(desktop, is_ours, layout=None):
    """One start of the app under a compositor of its own, on the desktop named. With a layout, only
    what AltGr types is looked at."""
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
        app = None
        try:
            wait_for(lambda: os.path.exists(control))
            app = App(bundle=BUNDLE, size="600x600", n=0, painter="cpu", cwd=KIT,
                      env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "command-key", "XDG_CURRENT_DESKTOP": desktop})
            app.wait_first_frame(30)
            app.wait_sockets()
            app.inspect.idle(5)
            person = Person(app, control)
            if layout:
                judge_altgr(person)
            else:
                judge(person, name, is_ours, held)
        finally:
            if app:
                app.stop()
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

    person.key(Q, LOGO)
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
    """A popup's field and a shell piece's: Control with a letter arrives there too."""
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
    app = None
    try:
        def in_bar(id):
            try:
                return find(bar.tree(), id)
            except OSError:
                return None

        wait_for(lambda: os.path.exists(control) and in_bar("layer"), 40)
        app = App(bundle=CHORDS, size="600x400", n=0, painter="cpu", cwd=KIT,
                  env={"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "command-key", "XDG_CURRENT_DESKTOP": "Rouge",
                       "CHORDS_MODE": "window", "KIT_OVERLAY_SURFACES": "1", "KIT_OVERLAY_TRACE": "1"})
        app.wait_first_frame(30)
        app.wait_sockets()
        person = Person(app, control)

        def field(where, node_of):
            def key(code, held=None):
                person.key(code, held)
                bar.idle(5)

            look = lambda: (node_of(where) or {}).get("value") or ""
            key(B)
            key(C)
            got = person.says(look, "bc")
            check(f"command-key.{where}.input-arrives", got == "bc", got)
            key(A, CTRL)
            key(X)
            got = person.says(look, "xbc")
            check(f"command-key.{where}.control-a-goes-to-the-lines-start", got == "xbc", got)
            key(J, CTRL)
            said = lambda: str((node_of(f"{where}-own") or {}).get("label"))
            got = person.says(said, f"{where}-own=1")
            check(f"command-key.{where}.the-apps-own-control-chord", got == f"{where}-own=1", got)

        x, y, wide, high = in_bar("layer")["bounds"]
        person.ask(cmd="test_click", x=int(x + wide / 2), y=int(y + high / 2))
        bar.idle(5)
        field("layer", in_bar)
        person.click("open")
        wait_for(lambda: find(app.tree(), "popup"), 5)
        check("command-key.popup.in-a-surface-of-its-own", "kit: overlay-step" in open(app.err_path, errors="replace").read(), "the trace")
        field("popup", lambda id: find(app.tree(), id))
    except Exception as error:
        check("command-key.surfaces.ran-to-their-end", False, f"{type(error).__name__}: {error}")
        for path in [log_path] + ([app.err_path] if app else []):
            print("--- %s\n%s" % (path, open(path, errors="replace").read()[-2500:]), flush=True)
    finally:
        if app:
            app.stop()
        compositor.send_signal(signal.SIGTERM)
        compositor.wait(10)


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
    print(f"{'PASS' if not failures else 'FAIL'}: {len(failures)} failed", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
