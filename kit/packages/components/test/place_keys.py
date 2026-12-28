#!/usr/bin/env python3
"""Shortcuts on a keyboard layout without Latin letters (T1797; docs/commands.md, "The platforms"),
under our compositor, in test/app/placeKeys.tsx: with Command or Control held, a key is the one the
American layout has in its place, as on macOS; everything else is typed as the layout has it.

- in a window, with Russian, Greek, Hebrew, Bulgarian and Bengali: each of eight shortcuts is run by the
  key in its place, and no other is (the Q key types ";" in Greek, "/" in Hebrew and "," in Bulgarian; the
  Bengali layout types one Latin letter, a stray z);
- letters, those with Shift and those with AltGr are typed as they are on the layout;
- Command-A, C and V in a field; Control-A goes to the start of its line, and in a password field it
  types nothing. With Control chosen it selects all of a password, and types nothing there either;
- the shortcuts and a field in a piece of the shell, and a field in a popover of its own surface: each
  has another way from the keyboard to the key;
- with a German layout, which has Latin letters, the keys go by what they type.

Linux, in the shard's session:

    python3 packages/components/test/place_keys.py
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
from kitapp import CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "placeKeys.mjs")
# The kernel's numbers of the keys, by the American layout.
CTRL, SHIFT, ALTGR, LOGO, BACKSPACE, RIGHT = 29, 42, 100, 125, 14, 106
KEYS = {"4": 5, "8": 9, "=": 13, "q": 16, "w": 17, "e": 18, "y": 21, "]": 27, "a": 30, "s": 31, "d": 32, "j": 36, ";": 39, "c": 46, "v": 47, "z": 44,
        ",": 51, "/": 53}
# Our desktop has Command (the logo key) for shortcuts, another has Control.
OURS, OTHER = "Rouge", "sway"
# Each shortcut of the app by its key: what is held beside the shortcut key.
SHORTCUTS = [("quit", "q", []), ("close", "w", []), ("settings", ",", []), ("semicolon", ";", []), ("slash", "/", []), ("next", "]", [SHIFT]),
             ("larger", "=", [SHIFT])]
# What the layout types for A, for A with Shift, and for a key with AltGr (which is a plain Alt in Russian).
TYPES = {"ru": ("ф", "Ф", "8", ""), "gr": ("α", "Α", "e", "€"), "il": ("ש", "A", "4", "₪")}


class Session:
    """The app under a compositor of its own, with one layout: in a window, or in a piece of the shell."""

    def __init__(self, layout, desktop=OURS, is_piece=False, variant=""):
        self.shortcut = LOGO if desktop == OURS else CTRL
        place = tempfile.mkdtemp(prefix="pk-")
        self.app = Inspect(inspect_path(os.path.join(place, "app.sock")))
        env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1",
                   XKB_DEFAULT_LAYOUT=layout, XKB_DEFAULT_VARIANT=variant,
                   KIT_INSPECT=self.app.path, XDG_CURRENT_DESKTOP=desktop, KIT_OVERLAY_SURFACES="1", DO_NOT_TRACK="1")
        for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
            env.pop(k, None)
        if is_piece:
            env.update(KIT_SHELL="1", PLACE_KEYS_IN="piece")
        self.control, self.log_path = os.path.join(place, "place-keys.control"), os.path.join(place, "log")
        self.seen, self.log = 0, open(self.log_path, "w")
        start = [NODE, CLI, "start", "--bundle", BUNDLE]
        shell = ["--shell", " ".join(start)] if is_piece else []
        compositor = [COMPOSITOR, "--headless", "--size", "900x800", "--scale", "1", "--renderer", "pixman", "--socket", "place-keys", "--control",
                      "--no-shell-folders", "--wallpaper", "none", *shell]
        self.programs = [self.run(compositor, env)]
        if not is_piece and wait_for(lambda: os.path.exists(self.control), 20):
            self.programs.insert(0, self.run(start, dict(env, WAYLAND_DISPLAY="place-keys")))

    def __enter__(self):
        if not wait_for(lambda: os.path.exists(self.control) and self.node("text"), 40):
            self.__exit__(None, None, None)
            raise RuntimeError("the app did not come up: " + open(self.log_path, errors="replace").read()[-2000:])
        self.app.idle(5)
        return self

    def __exit__(self, *_):
        for program in self.programs:
            program.send_signal(signal.SIGTERM)
            program.wait(10)
        self.log.close()

    def run(self, program, env):
        return subprocess.Popen(program, cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)

    def ask(self, **request):
        reply = ask(self.control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")
        return reply

    def node(self, id):
        try:
            return find(self.app.tree(), id)
        except OSError:
            return None

    def key(self, key, *held):
        """Presses `key`, by its American name or its number, while `held` are down."""
        for h in held:
            self.ask(cmd="test_key", code=h, state="press")
        self.ask(cmd="test_key", code=KEYS.get(key, key))
        for h in reversed(held):
            self.ask(cmd="test_key", code=h, state="release")
        self.app.idle(5)

    def click(self, id):
        x, y, wide, high = self.node(id)["bounds"]
        window = next((w for w in self.ask(cmd="windows")["windows"] if w["mapped"]), {"x": 0, "y": 0})
        self.ask(cmd="test_click", x=int(window["x"] + x + wide / 2), y=int(window["y"] + y + high / 2))
        self.app.idle(5)

    def says(self, look, want):
        wait_for(lambda: look() == want, 3)
        return look()

    def text(self, id):
        return (self.node(id) or {}).get("value") or ""

    def out(self, name):
        return str((self.node(f"out-{name}") or {}).get("label")).removeprefix(f"out-{name}=")

    def ran(self):
        """The shortcuts that ran since the last look, given a second for the first of them."""
        new = lambda: [id for id in self.out("ran").split() if id != "nothing"][self.seen:]
        wait_for(new, 1)
        got = new()
        self.seen += len(got)
        return got


def judge_shortcuts(s, name):
    """Each key runs its own shortcut and nothing else."""
    got = {}
    for id, key, held in SHORTCUTS:
        s.key(key, s.shortcut, *held)
        got[id] = s.ran()
    check(f"place-keys.{name}.each-key-runs-the-shortcut-of-its-place", all(got[id] == [id] for id, _, _ in SHORTCUTS), got)
    s.key("j", CTRL)
    got = s.ran()
    check(f"place-keys.{name}.control-with-a-letter-too", got == ["own"], got)


def judge_line_start(s, name, id, a):
    """In a field that has the keyboard and is empty: Control-A goes to the start of its line."""
    s.key("a")
    s.key("s")
    typed = s.text(id)
    s.key("a", CTRL)
    s.key("a")
    got = s.says(lambda: s.text(id), a + typed)
    check(f"place-keys.{name}.control-a-goes-to-the-start", len(typed) == 2 and typed[0] == a and got == a + typed, [typed, got])


def judge_layout(layout):
    """Our desktop, in a window: everything, with one layout that has no Latin letters."""
    a, shifted, third_key, third = TYPES[layout]
    with Session(layout) as s:
        judge_shortcuts(s, layout)
        s.click("text")
        s.key("a")
        s.key("a", SHIFT)
        s.key(third_key, ALTGR)
        want = a + shifted + third
        got = s.says(lambda: s.text("text"), want)
        check(f"place-keys.{layout}.what-is-typed-is-the-layouts", got == want and s.ran() == [], got)
        if third:
            s.key("j", CTRL, ALTGR)
            got = s.ran()
            check(f"place-keys.{layout}.control-with-altgr-is-no-such-shortcut", got == [], got)
        s.key("a", LOGO)
        s.key("c", LOGO)
        s.key(RIGHT)
        s.key("v", LOGO)
        got = s.says(lambda: s.text("text"), want * 2)
        check(f"place-keys.{layout}.all-is-selected-copied-and-pasted", got == want * 2, got)
        s.key("a", LOGO)
        s.key(BACKSPACE)
        s.says(lambda: s.text("text"), "")
        judge_line_start(s, layout, "text", a)
        s.click("secret")
        s.key("a", CTRL)
        got = s.out("secret")
        check(f"place-keys.{layout}.control-a-types-nothing-in-a-password", got == "empty", got)


def judge_control(layout):
    """Another desktop, where Control is the key for shortcuts."""
    with Session(layout, OTHER) as s:
        judge_shortcuts(s, f"{layout}.control-chosen")
        s.click("secret")
        s.key("a", CTRL)
        empty = s.out("secret")
        s.key("a")
        s.key("s")
        filled = s.says(lambda: s.out("secret"), "filled")
        s.key("a", CTRL)
        s.key(BACKSPACE)
        got = s.says(lambda: s.out("secret"), "empty")
        check(f"place-keys.{layout}.control-chosen.control-a-selects-the-whole-password", (empty, filled, got) == ("empty", "filled", "empty"),
              [empty, filled, got])


def judge_piece(layout):
    """A piece of the shell, and a popover that opens from it in a surface of its own."""
    a = TYPES[layout][0]
    with Session(layout, is_piece=True) as s:
        s.click("text")
        judge_line_start(s, f"{layout}.piece", "text", a)
        judge_shortcuts(s, f"{layout}.piece")
        s.click("more")
        wait_for(lambda: s.node("inside"), 5)
        s.app.idle(5)
        judge_line_start(s, f"{layout}.popover", "inside", a)


def judge_latin():
    """German: the Y key types z, and the key that has "-" there is no slash."""
    with Session("de") as s:
        s.click("text")
        s.key("y")
        s.key("q", ALTGR)
        typed = s.says(lambda: s.text("text"), "z@")
        s.key("/", LOGO)
        s.key("q", LOGO)
        ran = s.ran()
        s.key("y", LOGO)
        undone = s.says(lambda: s.text("text") != typed, True)
        check("place-keys.de.the-keys-go-by-what-they-type", typed == "z@" and ran == ["quit"] and undone, [typed, ran, s.text("text")])


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED place-keys: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return 0
    if not os.path.exists(BUNDLE):
        check("place-keys.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    for layout in TYPES:
        judge_layout(layout)
    with Session("bg") as s:
        judge_shortcuts(s, "bg")
    with Session("in", variant="ben") as s:
        judge_shortcuts(s, "ben")
    judge_control("ru")
    judge_control("gr")
    judge_piece("ru")
    judge_piece("gr")
    judge_latin()
    print(f"{'PASS' if not failures else 'FAIL'}: {len(failures)} failed", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
