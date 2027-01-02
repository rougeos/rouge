#!/usr/bin/env python3
"""Terminal's keys for closing, for its panes and tabs and for the clipboard, pressed for real (T3156,
T3158, T3165): the real Terminal over a stand-in for the
environments' service (test/window/app.tsx), on our desktop under our compositor, which alone says
that the logo key, Command, was pressed.

- `.control-w`: plain Control-W is the shell's, and closes nothing.
- `.arrows.*`: over two tabs, one with a pane beside two that stand above each other: Command with an
  arrow goes from pane to pane and on to the tab beside at an edge, with Shift from tab to tab, round
  from the ends, and the keyboard with it. With one pane in one tab they do nothing and reach no
  program. Arrows alone, with Shift, Control or Option are the shell's.
- `.menu`: the File menu says what Command-W will do: Close Pane, Close Tab or only Close Window.
- `.paste-question`: behind it neither Command-W nor Shift-Command-W closes anything. An open menu is
  not judged here: the library's menus do not hold a window's shortcuts back.
- `.held`: Command-W held down closes one pane.
- `.ended`, `.tab`, `.tab-row`: a pane whose shell ended closes; with one pane the tab does, also
  from the row of tabs. The keyboard goes on in the shell that is shown.
- `.clipboard.*`, `.control.*`: Copy and Paste by the keys the Edit menu shows, under either choice of
  shortcut key: once a press, several lines still ask first, and with nothing selected nothing is
  copied. With Control the keys that split and show tabs are the shell's.
- `.split`, `.tabs`: Command-D splits to the right, with Shift below, a held key once; Command with a
  digit shows that tab, and the Window menu has a row for each tab.
- `.last`: with one pane in the last tab Command-W closes the window, though a session is left in the
  menu; `.at-once`: Shift-Command-W closes it with everything in it.
- `.unanswered`: sessions that did not answer the first list are waited for and then shown, with no
  shell started beside them (T3246).

UNJUDGED without the compositor's binary (KIT_COMPOSITOR). Linux:

    python3 apps/terminal/test/window.py
"""
import json
import os
import re
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import traceback

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, InspectError, find  # noqa: E402

BUNDLE = str(APP / "dist" / "windowCheck.mjs")
PEER = str(KIT / "packages/components/test/clipboard_peer.py")
# The kernel's numbers of the keys.
ESCAPE, W, T, CTRL, A, D, SHIFT, C, V, ALT, UP, LEFT, RIGHT, DOWN, LOGO = 1, 17, 20, 29, 30, 32, 42, 46, 47, 56, 103, 105, 106, 108, 125
# The digit row: 1 is 2, and so on to 9, which is 10.
DIGITS = range(2, 11)


class Terminal:
    """One start of the app under a compositor of its own, with several lines on the clipboard."""

    def __init__(self, desktop="Rouge", **more):
        self.app = self.peer = None
        try:
            self.start(desktop, more)
        except Exception:
            # Left running, they hold the job's output open until its limit.
            self.stop()
            raise

    def start(self, desktop, more):
        place = tempfile.mkdtemp(prefix="tk-")
        env = dict(os.environ, XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1")
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("NOTIFY_SOCKET", None)
        env.pop("XKB_DEFAULT_LAYOUT", None)
        self.log = open(os.path.join(place, "compositor.log"), "w")
        self.compositor = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "900x700", "--renderer", "pixman", "--socket", "terminal-keys", "--control",
             "--no-shell-folders", "--wallpaper", "none"], env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self.control = os.path.join(place, "terminal-keys.control")
        wait_for(lambda: os.path.exists(self.control))
        screen = {"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "terminal-keys"}
        # Another program's copy, before the app has its window.
        lines = os.path.join(place, "lines")
        with open(lines, "w") as f:
            f.write("first\nsecond\n")
        self.peer = subprocess.Popen([sys.executable, PEER, "offer", json.dumps({"text/plain;charset=utf-8": lines})],
                                     env=dict(os.environ, **screen), stdout=subprocess.PIPE, text=True)
        said = [self.peer.stdout.readline().strip() for _ in range(2)]
        if "copied" not in said:
            raise RuntimeError(f"nothing was copied: {said}")
        self.app = App(bundle=BUNDLE, size="800x520", n=0, painter="cpu", cwd=str(APP),
                       env={**screen, "XDG_CURRENT_DESKTOP": desktop, **more})
        self.app.wait_first_frame(30)
        self.app.wait_sockets()
        if not self.wait(lambda: self.has("terminal-screen-one")):
            raise RuntimeError(f"no shell is shown: {self.screens()}, {open(self.app.err_path, errors='replace').read()[-2500:]}")
        self.settle()
        # The program that copied had the keyboard: a click into the shell brings it here.
        x, y, wide, high = self.where("terminal-screen-one")
        self.send(cmd="test_click", x=int(x + wide / 2), y=int(y + high / 2))
        self.settle()

    def where(self, id):
        """An element's rectangle on the screen."""
        window = next(w for w in ask(self.control, {"cmd": "windows"})["windows"] if w["mapped"] and w["title"] != "clipboard-peer")
        x, y, wide, high = find(self.app.tree(), id)["bounds"]
        return window["x"] + x, window["y"] + y, wide, high

    def stop(self):
        if self.app:
            self.app.stop()
        if self.peer:
            self.peer.kill()
            self.peer.wait()
        self.compositor.send_signal(signal.SIGTERM)
        self.compositor.wait(10)
        self.log.close()

    def settle(self, closes=False):
        """Waits for the app to be done. `closes`: what was just pressed is to close it."""
        if self.app.p.poll() is None:
            try:
                self.app.inspect.idle(5)
            except (OSError, ValueError):
                # It is closing: what was pressed closed the window.
                time.sleep(1)
                if self.app.p.poll() is None:
                    raise
            except InspectError:
                # An app on its way out says so to whoever asks. Only where closing is expected, and
                # it has to be gone then.
                if not closes or not self.gone():
                    raise
        time.sleep(0.3)

    def send(self, **request):
        reply = ask(self.control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")

    def key(self, code, *held, closes=False):
        """One press, with the keys held around it."""
        for modifier in held:
            self.send(cmd="test_key", code=modifier, state="press")
        self.send(cmd="test_key", code=code)
        for modifier in reversed(held):
            self.send(cmd="test_key", code=modifier, state="release")
        self.settle(closes)

    def hold(self, code, modifier, seconds=1.5):
        """A key held down long enough to come again by itself."""
        self.send(cmd="test_key", code=modifier, state="press")
        self.send(cmd="test_key", code=code, state="press")
        time.sleep(seconds)
        self.send(cmd="test_key", code=code, state="release")
        self.send(cmd="test_key", code=modifier, state="release")
        self.settle()

    def wait(self, what):
        return wait_for(what, 10)

    def has(self, id):
        return self.app.p.poll() is None and bool(find(self.app.tree(), id))

    def screens(self):
        """The sessions whose shells are drawn."""
        found = []

        def walk(node):
            shell = re.fullmatch(r"terminal-screen-(one|other|new\d+)", str(node.get("id") or ""))
            if shell:
                found.append(shell[1])
            for child in node.get("children", []):
                walk(child)
        walk(self.app.tree())
        return sorted(found)

    def says(self):
        with open(self.app.err_path) as f:
            return [json.loads(line.split("tk: ", 1)[1]) for line in f if "tk: " in line]

    def inputs(self, since=0):
        return [(line["session"], line["input"]) for line in self.says()[since:] if "input" in line]

    def mark(self):
        return len(self.says())

    def typed_at(self):
        """The session that the keyboard is in: where Control-W arrives."""
        mark = self.mark()
        self.key(W, CTRL)
        self.wait(lambda: self.inputs(mark))
        got = self.inputs(mark)
        return got[0][0] if len(got) == 1 and got[0][1] in ("key ctrl+w\n", "\x17") else got

    def rows(self, title="File", ids=("file.close", "window.close")):
        """A menu's rows of these commands, as published: title, shortcut."""
        menus = self.app.inspect.call("commands")["menus"]
        menu = next(menu for menu in menus if menu["title"] == title)
        return [f"{row['title']} {row.get('shortcut') or '-'}{'' if row['isEnabled'] else ' (off)'}"
                for row in menu["items"] if row.get("id") in ids]

    def window_rows(self):
        """The Window menu's rows of the arrows: the four for panes, then the two for tabs."""
        menus = self.app.inspect.call("commands")["menus"]
        panes, _, *tabs = next(menu for menu in menus if menu["title"] == "Window")["items"]
        tabs = tabs[:2]
        return [f"{row['title']} {row.get('shortcut') or '-'}{'' if row['isEnabled'] else ' (off)'}" for row in [*panes["items"], *tabs]]

    def walk(self, steps, *held):
        """Presses each arrow with `held`, and says after each where the keyboard is."""
        seen = []
        for code in steps:
            mark = self.mark()
            self.key(code, *held)
            strays = self.inputs(mark)
            seen.append(strays or self.typed_at())
        return seen

    def shows(self, session):
        self.wait(lambda: self.screens() == [session])
        return self.screens()

    def gone(self):
        return bool(self.wait(lambda: self.app.p.poll() is not None))

    def open(self):
        """Whether the window is there after what was pressed has had time to close it."""
        time.sleep(0.5)
        return self.app.p.poll() is None


def steps(t):
    got = t.typed_at()
    check("terminal-keys.control-w.shell", got == "one" and t.open(), got)
    check("terminal-keys.menu.one-shell", t.rows() == ["Close Window Mod+W"], t.rows())

    t.key(T, LOGO)
    t.wait(lambda: t.screens() == ["new1"])
    t.settle()
    check("terminal-keys.menu.two-tabs", t.rows() == ["Close Tab Mod+W", "Close Window Shift+Mod+W"], t.rows())
    for _ in range(3):
        t.app.action("terminal-split-right")
        t.settle()
    four = ["new1", "new2", "new3", "new4"]
    t.wait(lambda: t.screens() == four)
    check("terminal-keys.menu.split", t.rows() == ["Close Pane Mod+W", "Close Window Shift+Mod+W"], (t.screens(), t.rows()))

    got = t.typed_at()
    check("terminal-keys.control-w.split", got == "new4" and t.screens() == four, got)

    t.key(V, CTRL)
    asked = t.wait(lambda: t.has("terminal-paste"))
    t.key(W, LOGO)
    t.key(W, LOGO, SHIFT)
    # While the question is up, the shells behind it are not in the tree: they are counted after it.
    still = t.open() and t.has("terminal-paste")
    t.key(ESCAPE)
    t.wait(lambda: not t.has("terminal-paste"))
    t.settle()
    check("terminal-keys.paste-question", bool(asked) and still and t.screens() == four, [bool(asked), still, t.screens()])

    mark = t.mark()
    t.hold(W, LOGO)
    left = t.screens()
    check("terminal-keys.held", len(left) == 3 and t.open(), left)
    # Nothing was typed into the shell that got the keyboard.
    check("terminal-keys.held.no-strays", not t.inputs(mark), t.inputs(mark))
    here = t.typed_at()
    check("terminal-keys.held.keyboard", here in left, [here, left])

    # The shell in use ends: its pane closes as any other.
    t.key(D, CTRL)
    t.wait(lambda: t.has(f"terminal-screen-{here}-refresh"))
    t.key(W, LOGO)
    t.wait(lambda: len(t.screens()) == 2)
    after = t.screens()
    check("terminal-keys.ended", len(after) == 2 and here not in after, [here, after])
    here = t.typed_at()
    check("terminal-keys.ended.keyboard", here in after, [here, after])

    t.key(W, LOGO)
    t.wait(lambda: len(t.screens()) == 1)
    one = t.screens()
    got = t.typed_at()
    check("terminal-keys.pane.keyboard", [got] == one, [got, one])

    # The last pane of a tab beside another: the tab goes.
    t.key(W, LOGO)
    t.wait(lambda: t.screens() == ["one"])
    got = t.typed_at()
    check("terminal-keys.tab", t.screens() == ["one"] and got == "one" and t.open(), [t.screens(), got])

    # From the row of tabs.
    t.key(T, LOGO)
    t.wait(lambda: len(t.screens()) == 1 and t.screens() != ["one"])
    t.settle()
    tab = t.screens()[0]
    t.app.action(f"terminal-tabs-{tab}", "focus")
    t.settle()
    t.key(W, LOGO)
    t.wait(lambda: t.screens() == ["one"])
    got = t.typed_at()
    check("terminal-keys.tab-row", t.screens() == ["one"] and got == "one", [t.screens(), got])

    check("terminal-keys.menu.last", t.rows() == ["Close Window Mod+W"], t.rows())
    t.key(W, LOGO, closes=True)
    check("terminal-keys.last", t.gone(), t.app.p.poll())


def arrows(t):
    off = ["Select Pane Above Mod+Up (off)", "Select Pane Below Mod+Down (off)", "Select Pane to the Left Mod+Left (off)",
           "Select Pane to the Right Mod+Right (off)", "Show Previous Tab Shift+Mod+Left (off)", "Show Next Tab Shift+Mod+Right (off)"]
    mark = t.mark()
    for code in (UP, DOWN, LEFT, RIGHT):
        t.key(code, LOGO)
        t.key(code, LOGO, SHIFT)
    check("terminal-keys.arrows.nowhere", t.window_rows() == off and t.screens() == ["one"] and not t.inputs(mark),
          [t.window_rows(), t.inputs(mark)])
    check("terminal-keys.arrows.nowhere.keyboard", t.typed_at() == "one", t.screens())

    # "one" at the left, "new1" above "new2" at the right; then a second tab with "new3".
    t.app.action("terminal-split-right")
    t.wait(lambda: t.screens() == ["new1", "one"])
    t.settle()
    t.app.action("terminal-split-below")
    t.wait(lambda: t.screens() == ["new1", "new2", "one"])
    t.settle()
    t.key(T, LOGO)
    t.shows("new3")
    t.settle()

    # Right off the last tab, round to the first at its left column.
    got = t.walk((RIGHT, RIGHT, DOWN, DOWN, UP, UP), LOGO)
    check("terminal-keys.arrows.right-and-down", got == ["one", "new1", "new2", "new2", "new1", "new1"], got)
    got = t.walk((DOWN, LEFT, RIGHT, RIGHT), LOGO)
    check("terminal-keys.arrows.beside", got == ["new2", "one", "new1", "new3"], got)
    got = t.walk((LEFT, LEFT, LEFT), LOGO)
    check("terminal-keys.arrows.left", got == ["new1", "one", "new3"], got)
    # With Shift, from tab to tab: the pane that was in use there.
    got = t.walk((RIGHT, RIGHT, LEFT, LEFT), LOGO, SHIFT)
    check("terminal-keys.arrows.tabs", got == ["one", "new3", "one", "new3"], got)

    # The shell's own: each reaches it, and nothing moves.
    for name, held in (("plain", ()), ("shift", (SHIFT,)), ("control", (CTRL,)), ("option", (ALT,))):
        mark = t.mark()
        for code in (LEFT, RIGHT, UP, DOWN):
            t.key(code, *held)
        t.wait(lambda: len(t.inputs(mark)) >= 4)
        got = t.inputs(mark)
        check(f"terminal-keys.arrows.{name}.shell",
              [session for session, _ in got] == ["new3"] * 4 and len({said for _, said in got}) == 4 and t.screens() == ["new3"], got)

    # Held, it goes on from tab to tab.
    mark = t.mark()
    for code, state in ((LOGO, "press"), (SHIFT, "press"), (RIGHT, "press")):
        t.send(cmd="test_key", code=code, state=state)
    visited = set()
    end = time.monotonic() + 2
    while time.monotonic() < end:
        visited.add(tuple(t.screens()))
        time.sleep(0.02)
    for code in (RIGHT, SHIFT, LOGO):
        t.send(cmd="test_key", code=code, state="release")
    t.settle()
    check("terminal-keys.arrows.held", {("new3",), ("new1", "new2", "one")} <= visited and not t.inputs(mark),
          [sorted(visited), t.inputs(mark)])

    # From the row of tabs: one tab on, not two, and into its shell.
    if t.screens() != ["new3"]:
        t.key(RIGHT, LOGO, SHIFT)
        t.shows("new3")
    for held in ((LOGO, SHIFT), (LOGO,)):
        t.app.action("terminal-tabs-new3", "focus")
        t.settle()
        got = t.walk((RIGHT,), *held)
        check(f"terminal-keys.arrows.tab-row.{'shift' if SHIFT in held else 'panes'}",
              got == ["one"] and len(t.screens()) == 3, [got, t.screens()])
        t.key(RIGHT, LOGO, SHIFT)
        t.shows("new3")


def confirm(t):
    """Says yes to the paste question, and what then reached the shell."""
    mark = t.mark()
    t.app.action("terminal-paste-confirm")
    t.wait(lambda: t.inputs(mark))
    t.settle()
    return [said for _, said in t.inputs(mark)]


def clipboard(t):
    edit = ("edit.copy", "edit.paste")
    rows = t.rows("Edit", edit)
    check("terminal-keys.clipboard.menu", rows == ["Copy Mod+C (off)", "Paste Mod+V"], rows)
    # Nothing is selected: the two lines of the other program stay on the clipboard, and are asked about.
    mark = t.mark()
    t.key(C, LOGO)
    t.key(V, LOGO)
    asked = t.wait(lambda: t.has("terminal-paste"))
    check("terminal-keys.clipboard.warning", bool(asked) and not t.inputs(mark), [bool(asked), t.inputs(mark)])
    got = confirm(t)
    check("terminal-keys.clipboard.paste-once", got == ["paste first\nsecond\n\n"], got)
    # Selected, copied and pasted: each once.
    mark = t.mark()
    t.key(A, LOGO)
    t.key(C, LOGO)
    time.sleep(0.5)
    t.key(V, LOGO)
    t.wait(lambda: t.inputs(mark))
    t.settle()
    got = [said for _, said in t.inputs(mark)]
    check("terminal-keys.clipboard.copy-and-paste", got == ["paste selected\n"], got)
    # Held, it pastes once.
    mark = t.mark()
    t.hold(V, LOGO)
    got = [said for _, said in t.inputs(mark)]
    check("terminal-keys.clipboard.held", got == ["paste selected\n"], got)


def control(t):
    edit = ("edit.copy", "edit.paste")
    rows = t.rows("Edit", edit)
    check("terminal-keys.control.menu", rows == ["Copy Shift+Mod+C (off)", "Paste Shift+Mod+V"], rows)
    t.key(V, CTRL, SHIFT)
    asked = t.wait(lambda: t.has("terminal-paste"))
    check("terminal-keys.control.warning", bool(asked), bool(asked))
    got = confirm(t)
    check("terminal-keys.control.paste-once", got == ["paste first\nsecond\n\n"], got)
    # Select All has no key here: a drag selects.
    x, y, wide, high = t.where("terminal-screen-one")
    t.send(cmd="test_drag", x=int(x + 20), y=int(y + 20), to_x=int(x + wide / 2), to_y=int(y + high / 2))
    t.settle()
    mark = t.mark()
    t.key(C, CTRL, SHIFT)
    time.sleep(0.5)
    t.key(V, CTRL, SHIFT)
    t.wait(lambda: t.inputs(mark))
    t.settle()
    got = [said for _, said in t.inputs(mark)]
    check("terminal-keys.control.copy-and-paste", got == ["paste selected\n"], got)
    # Splitting and the digits have no key: they are the shell's.
    mark = t.mark()
    t.key(D, CTRL, SHIFT)
    t.key(DIGITS[0], CTRL)
    t.settle()
    got = t.inputs(mark)
    check("terminal-keys.control.shell", len(got) == 2 and t.screens() == ["one"], [got, t.screens()])


def splits_and_tabs(t):
    t.key(D, LOGO)
    t.wait(lambda: len(t.screens()) == 2)
    t.settle()
    check("terminal-keys.split.right", t.screens() == ["new1", "one"] and t.typed_at() == "new1", t.screens())
    # Held, it splits once.
    t.hold(D, LOGO)
    three = t.screens()
    check("terminal-keys.split.held", len(three) == 3, three)
    mark = t.mark()
    t.key(D, LOGO, SHIFT)
    t.wait(lambda: len(t.screens()) == 4)
    t.settle()
    check("terminal-keys.split.below", len(t.screens()) == 4 and not t.inputs(mark), [t.screens(), t.inputs(mark)])

    def tab_rows():
        menus = t.app.inspect.call("commands")["menus"]
        items = next(menu for menu in menus if menu["title"] == "Window")["items"]
        return [f"{row['title']} {row.get('shortcut')}" for row in items if str(row.get("id")).startswith("window.showTab")]
    check("terminal-keys.tabs.menu.one", tab_rows() == ["Show Tab 1 Mod+1"], tab_rows())
    first = t.screens()
    t.key(T, LOGO)
    t.wait(lambda: len(t.screens()) == 1)
    t.settle()
    second = t.screens()
    t.key(T, LOGO)
    t.wait(lambda: len(t.screens()) == 1 and t.screens() != second)
    t.settle()
    third = t.screens()
    want = ["Show Tab 1 Mod+1", "Show Tab 2 Mod+2", "Show Tab 3 Mod+3"]
    check("terminal-keys.tabs.menu.three", tab_rows() == want, tab_rows())
    seen = []
    for number in (1, 2, 3, 9):
        mark = t.mark()
        t.key(DIGITS[number - 1], LOGO)
        seen.append(t.screens() if not t.inputs(mark) else t.inputs(mark))
    check("terminal-keys.tabs.digits", seen == [first, second, third, third], seen)


def at_once(t):
    t.app.action("terminal-split-right")
    t.wait(lambda: len(t.screens()) == 2)
    t.settle()
    t.key(W, LOGO, SHIFT, closes=True)
    check("terminal-keys.at-once", t.gone() and not [line for line in t.says() if line["session"] == "other"], t.app.p.poll())


def unanswered(t):
    # The first list named both sessions as unanswered: the next one, two seconds on, showed the shell.
    made = [line for line in t.says() if "created" in line]
    check("terminal-keys.unanswered.shown", t.screens() == ["one"] and not made, [t.screens(), made])


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED terminal-keys: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return 0
    if not os.path.exists(BUNDLE):
        check("terminal-keys.app", False, "no bundle (its part builds it)")
        return len(failures)
    for run, desktop in ((steps, "Rouge"), (arrows, "Rouge"), (clipboard, "Rouge"), (control, None), (splits_and_tabs, "Rouge"), (at_once, "Rouge"), (unanswered, "Rouge")):
        t = None
        try:
            t = Terminal(desktop, **({"TK_UNANSWERED": "1"} if run is unanswered else {}))
            run(t)
        except Exception as error:
            check(f"terminal-keys.{run.__name__.replace('_', '-')}.ran-to-its-end", False, f"{type(error).__name__}: {error}")
            traceback.print_exc()
            if t:
                print(open(t.app.err_path, errors="replace").read()[-2500:], flush=True)
        finally:
            if t:
                t.stop()
    print(f"{'PASS' if not failures else 'FAIL'}: {len(failures)} failed", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
