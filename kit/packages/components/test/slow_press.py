"""A press beside an open menu in an app that is slow to answer (T1553). Under our compositor,
headless with its test input, test/app/slowPress.tsx: a menu and a button beside it, and the app's
thread made to answer nothing for a moment just before the button is pressed. In three places:
the menu inside its window (`slow-press.window`), in a surface of its own (`.surface`), and out of a
bar of the shell (`.shell`). Each, TRIES times (tests/lib/rounds.py):

- `.kept`: the press closes the menu and never reaches the button;
- `.after`: a press made once the menu has gone does reach it.

`.window-escape` and `.surface-escape`, and the `-chosen` pair, press the button right after Escape
or Return, sent while the app is busy: that press is after the menu's and reaches the button once.
`.surface-clicked` does the same with an item of the menu pressed by the pointer.
`.window-submenu` and `.surface-submenu` press it with a submenu open: both close, and the button
is not pressed.

`.window-key`, `.surface-key` and `.shell-key` are the same with a key sent to the menu while the
app is busy, so that the press has an answer to wait for.

    python3 packages/components/test/slow_press.py   # after building test/app/slowPress.tsx"""
import os, re, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402
import overlay_surfaces as o  # noqa: E402
from rounds import Rounds  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "slow_press.mjs")
TRIES = Rounds(5, 2)
ENTER, UP, DOWN, RIGHT = 28, 103, 108, 106


def open_menus(said):
    open_ = set()
    for line in said("kit: overlay-"):
        m = re.search(r"overlay-(?:step id=(\d+) opened|closed id=(\d+)|dismissed id=(\d+))", line)
        if m and m.group(1):
            open_.add(m.group(1))
        elif m:
            open_.discard(m.group(2) or m.group(3))
    return open_


def tries(name, ctl, said, busy_file, trigger, behind, is_open, key=None, closer=None, submenu=False, item=None):
    """`trigger`, `behind`: where they are on the screen. `closer`: a key that closes the menu, so
    that the press after it is an ordinary one. `item`: where an item of the open menu is, pressed
    instead of a key, with the same result."""
    got, after = [], []
    presses = lambda: len(said("slow-press: pressed"))
    for _ in range(TRIES.n):
        o.click(ctl, *trigger)
        if not wait_for(is_open, 5):
            check(f"slow-press.{name}.opens", False, "the menu did not open")
            return
        time.sleep(0.5)
        if submenu:
            # To the last row, which has the submenu, and into it.
            for code in (UP, RIGHT):
                o.key(ctl, code)
                time.sleep(0.3)
        if closer == ENTER:
            o.key(ctl, DOWN)
            time.sleep(0.3)
        n, busy = presses(), len(said("slow-press: busy"))
        open(busy_file, "w").close()
        if not wait_for(lambda: len(said("slow-press: busy")) > busy, 3, 0.005):
            check(f"slow-press.{name}.busy", False, "the app was not made busy")
            return
        if key or closer:
            o.key(ctl, key or closer)
        if item:
            o.click(ctl, *item())
        o.click(ctl, *behind)
        time.sleep(1.2)
        got.append((not is_open(), presses() - n))
        if is_open():
            o.key(ctl, o.ESC)
            wait_for(lambda: not is_open(), 3)
        time.sleep(0.5)
        n = presses()
        o.click(ctl, *behind)
        wait_for(lambda: presses() > n, 3, 0.02)
        time.sleep(0.3)
        after.append(presses() - n)
    passes = bool(closer or item)
    want = (True, 1 if passes else 0)
    verdict, said_got = f"slow-press.{name}.{'passed' if passes else 'kept'}", f"{TRIES.said} tries, (menu closed, button pressed) for each: {got}"
    check(verdict, all(g == want for g in got), said_got)
    check(f"slow-press.{name}.after", all(a == 1 for a in after), f"{TRIES.said} tries, presses for each: {after}")


def window(work, surfaces):
    path = "surface" if surfaces else "window"
    busy_file = os.path.join(work, f"busy-{path}")
    os.environ["SLOW_PRESS_FILE"] = busy_file
    comp, log, log_path, ctl, a = o.session(work, surfaces, "-slow", bundle=BUNDLE)
    try:
        w = o.window(ctl)

        def at(node):
            b = find(a.tree(), node)["bounds"]
            return w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2

        said = lambda what: o.lines(a, what)
        # Read before the menu opens: an open modal menu leaves the rest out of the tree.
        trigger, behind = at("edge"), at("behind")
        is_open = lambda: bool(open_menus(said)) if surfaces else find(a.tree(), "edge-menu") is not None
        tries(path, ctl, said, busy_file, trigger, behind, is_open)
        tries(f"{path}-key", ctl, said, busy_file, trigger, behind, is_open, key=DOWN)
        tries(f"{path}-escape", ctl, said, busy_file, trigger, behind, is_open, closer=o.ESC)
        tries(f"{path}-chosen", ctl, said, busy_file, trigger, behind, is_open, closer=ENTER)
        tries(f"{path}-submenu", ctl, said, busy_file, trigger, behind, is_open, submenu=True)
        if surfaces:
            # The middle of the menu's surface is its second item's.
            def middle():
                placed = dict(re.findall(r" (rx|ry|w|h)=([-\d.]+)", said("kit: overlay-placed")[-1]))
                return w["x"] + float(placed["rx"]) + float(placed["w"]) / 2, w["y"] + float(placed["ry"]) + float(placed["h"]) / 2
            tries("surface-clicked", ctl, said, busy_file, trigger, behind, is_open, item=middle)
    finally:
        o.end(comp, log, log_path, a, f"slow-{path}")


def shell(work):
    rt = os.path.join(work, "shell")
    os.mkdir(rt, 0o700)
    busy_file = os.path.join(work, "busy-shell")
    inspect = Inspect(inspect_path(os.path.join(rt, "bar.sock")))
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SHELL="1", KIT_OVERLAY_TRACE="1",
               KIT_INSPECT=inspect.path, SLOW_PRESS_SHELL="1", SLOW_PRESS_FILE=busy_file, DO_NOT_TRACK="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "KIT_OVERLAY_SURFACES"):
        env.pop(k, None)
    log_path = os.path.join(rt, "compositor.log")
    ctl = os.path.join(rt, "slow-shell.control")
    with open(log_path, "w") as log:
        comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "slow-shell",
                                 "--control", "--no-shell-folders", "--shell", f"{NODE} {CLI} start --bundle {BUNDLE}"],
                                cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        # The bar's standard error is the compositor's.
        said = lambda what: [line for line in open(log_path, errors="replace") if what in line]

        def bounds():
            try:
                t = inspect.tree()
                return [find(t, node)["bounds"] for node in ("edge", "behind")]
            except Exception:
                return None

        got = wait_for(bounds, 40, 0.2)
        if not wait_for(lambda: os.path.exists(ctl), 15) or not got:
            check("slow-press.shell.start", False, open(log_path, errors="replace").read()[-2000:])
            return
        time.sleep(1)
        trigger, behind = [(b[0] + b[2] / 2, b[1] + b[3] / 2) for b in got]
        is_open = lambda: bool(open_menus(said))
        tries("shell", ctl, said, busy_file, trigger, behind, is_open)
        tries("shell-key", ctl, said, busy_file, trigger, behind, is_open, key=DOWN)
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        os.makedirs(o.OUT, exist_ok=True)
        with open(log_path, errors="replace") as f, open(os.path.join(o.OUT, "compositor-slow-shell.log"), "w") as kept:
            kept.write(f.read())


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED slow-press: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="kit-slow-press-", dir="/tmp") as work:
        for name, run in (("window", lambda: window(work, False)), ("surface", lambda: window(work, True)), ("shell", lambda: shell(work))):
            try:
                run()
            except Exception as e:  # one place failing still reports the others
                check(f"slow-press.{name}.run", False, str(e)[:600])
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
