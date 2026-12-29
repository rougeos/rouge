"""The accent a person chooses (T1530; design/accent.md), under a stand-in for the desktop's settings
portal (tests/lib/fake_portal.py) on the session's bus. test/app/accent.tsx is a window and a top bar,
each with its left half in the class `bg-accent` and its right in the color that `useAccent` gives:

- `accent.ours`: the portal answers our own accent, as our desktop does until one is chosen: all
  halves have it;
- `accent.follows.blue`, `.red`: another is chosen while both are shown: every half has it, and
  `useAccent` gave each color once. Red without the renderer's proposed patch
  (patches/rune/README.md, "A followed desktop setting may be a color"): the bar keeps the last;
- `accent.follows.dark`: the appearance changes with it: the class has the accent as the rule makes it
  for dark, the drawn half the one of light;
- `accent.first-frame.*`: chosen before the start, it is there in the first frame of a window
  (`window`), a shell surface (`bar`), an app that has only the bus that Flatpak's proxy gives a
  sandboxed one (`sandboxed`), and the desktop's own program (`desktop`). The window's and the bar's
  `useAccent` never gave another;
- `accent.follows.sandboxed.*`: and the sandboxed one follows a change;
- `accent.late`: the portal answers after 4 s: the window is shown before that, in ours (for light or for
  dark, which is not known either), and then has the chosen one. Nothing waits for the answer;
- `accent.none`: a portal with no settings: ours;
- `accent.painter.*`: the desktop's painter under our compositor, with a window's close control shown:
  its set is named by the accent and the control is in it (`first`); another one chosen comes in
  (`follows`); of six chosen in a row the last one does, by the same painter, with no more names than the
  protocol lets it say (`many`), and one chosen after them waits for its own pause alone (`after`).
  UNJUDGED without the compositor's binary (painter.py).

Linux, in the headless session:

    python3 packages/components/test/accent.py   # after the builds of parts/585-accent.sh

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, CLI, NODE, RUN, find, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, start, stop, wait_for  # noqa: E402
from pixels import pixel, png_rows  # noqa: E402
from shell import colour_at, near, output_size, shown_surface  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "accent.mjs")
SHELL = os.path.join(KIT, "apps", "shell")
PORTAL = os.path.join(KIT, "tests", "lib", "fake_portal.py")
STATE = os.path.join(RUN, "fake-portal.json")
OURS, OURS_IN_DARK = "#f0b100", "#d08700"
BLUE, RED, GREEN = "#2b7fff", "#fb2c36", "#00c950"
# What the rule makes of the green for dark (crates/core/tests/accent.rs has the rule's own checks).
GREEN_IN_DARK = "#08b849"
LATE_S = 4


def rgb(color):
    return tuple(int(color[i:i + 2], 16) for i in (1, 3, 5))


def write_state(state):
    with open(STATE + ".tmp", "w") as f:
        json.dump(state, f)
    os.replace(STATE + ".tmp", STATE)


def portal(state):
    write_state(state)
    p = subprocess.Popen([sys.executable, PORTAL, STATE], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    line = p.stdout.readline().strip()
    if line != "fake-portal: ready":
        p.kill()
        raise RuntimeError("fake portal did not start: %s %s" % (line, p.stdout.read()[-800:]))
    return p


def window(n=0, env=None):
    w = App(bundle=BUNDLE, size="400x300", painter="cpu", n=n, cwd=os.path.dirname(BUNDLE),
            env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": "com.rougeos.AccentTest", **(env or {})})
    w.wait_first_frame(60)
    w.wait_sockets()
    return w


def bar(n=1):
    s = App(bundle=BUNDLE, painter="shipped", n=n, env={"SHELL_TEST_MODE": "bar", "KIT_SHELL": "1"})
    s.wait_sockets(30)
    shown_surface(s)
    return s


def in_window(w):
    """What the screen has in the window's two halves."""
    r = window_rect(w.p.pid)
    return [colour_at(r["x"] + r["width"] * part // 4, r["y"] + r["height"] // 2) for part in (1, 3)] if r else [None, None]


def in_bar():
    width, _ = output_size()
    return [colour_at(width * part // 4, 10) for part in (1, 3)]


def settled(read, want, timeout):
    """What `read` gives once it is `want`, or as it is after `timeout`; whether it is, and after how many ms."""
    want, began = [rgb(c) for c in want], time.time()
    is_it = lambda seen: all(s is not None and near(s, c, 3) for s, c in zip(seen, want))
    while not is_it(seen := read()) and time.time() - began < timeout:
        time.sleep(0.05)
    return is_it(seen), {"seen": seen, "want": want, "ms": round((time.time() - began) * 1000)}


def asked(a):
    """The colors that `useAccent` gave, in order."""
    return find(a.tree(), "code")["label"].split()


def both(name, w, s, want, gave, timeout=5):
    in_w, told_w = settled(lambda: in_window(w), want, timeout)
    in_s, told_s = settled(in_bar, want, timeout)
    given = {"window": asked(w), "bar": asked(s)}
    check(f"accent.{name}", in_w and in_s and all(g == gave for g in given.values()), {"window": told_w, "bar": told_s, "useAccent": given})


def follows(work):
    w, s = window(), bar()
    try:
        both("ours", w, s, [OURS, OURS], [OURS])
        write_state({"scheme": 2, "accent": BLUE})
        both("follows.blue", w, s, [BLUE, BLUE], [OURS, BLUE])
        write_state({"scheme": 2, "accent": RED})
        both("follows.red", w, s, [RED, RED], [OURS, BLUE, RED])
        write_state({"scheme": 1, "accent": GREEN})
        both("follows.dark", w, s, [GREEN_IN_DARK, GREEN], [OURS, BLUE, RED, GREEN])
    finally:
        w.stop()
        s.stop()


def first_frame(work):
    def drawn(name, a, gave=None):
        got = a.inspect.call("accent")
        said = asked(a) if gave else None
        check(f"accent.first-frame.{name}", got == {"now": BLUE, "first": BLUE} and said == gave, {"accent": got, "useAccent": said})

    w, s = window(), bar()
    try:
        drawn("window", w, [BLUE])
        drawn("bar", s, [BLUE])
    finally:
        w.stop()
        s.stop()

    desktop = App(bundle=os.path.join(SHELL, "dist", "app.mjs"), painter="shipped", n=2, cwd=SHELL, env={"KIT_SYSTEM_HELPER": "/nonexistent"})
    try:
        desktop.wait_sockets(30)
        shown_surface(desktop)
        drawn("desktop", desktop)
    finally:
        desktop.stop()

    if not (binary := shutil.which("xdg-dbus-proxy")):
        print("UNJUDGED accent.first-frame.sandboxed: SKIPPED, no xdg-dbus-proxy", flush=True)
        return
    path = os.path.join(work, "proxy.bus")
    # What Flatpak lets every app have of the portals.
    proxy = subprocess.Popen([binary, os.environ["DBUS_SESSION_BUS_ADDRESS"], path, "--filter", "--call=org.freedesktop.portal.*=*",
                              "--broadcast=org.freedesktop.portal.*=@/org/freedesktop/portal/*"])
    try:
        wait_for(lambda: os.path.exists(path), 5, 0.02)
        w = window(env={"DBUS_SESSION_BUS_ADDRESS": "unix:path=" + path})
        try:
            drawn("sandboxed", w, [BLUE])
            for color in (RED, GREEN):
                write_state({"scheme": 2, "accent": color})
                is_in, told = settled(lambda: in_window(w), [color, color], 5)
                check(f"accent.follows.sandboxed.{'red' if color == RED else 'green'}", is_in, told)
        finally:
            w.stop()
    finally:
        proxy.terminate()
        proxy.wait(10)


def late(work):
    began = time.time()
    w = window()
    try:
        shown_after = time.time() - began
        before = in_window(w)
        in_ours = before in ([rgb(OURS), rgb(OURS)], [rgb(OURS_IN_DARK), rgb(OURS)])
        in_blue, after = settled(lambda: in_window(w), [BLUE, BLUE], LATE_S + 5)
        check("accent.late", shown_after < LATE_S and in_ours and in_blue and w.inspect.call("accent") == {"now": BLUE, "first": OURS},
              {"shown after s": round(shown_after, 2), "before": before, "after": after})
    finally:
        w.stop()


def none(work):
    w = window()
    try:
        time.sleep(1)
        in_ours, told = settled(lambda: in_window(w), [OURS, OURS], 1)
        check("accent.none", in_ours and asked(w) == [OURS], {**told, "useAccent": asked(w)})
    finally:
        w.stop()


def painter(work):
    if not os.access(COMPOSITOR, os.X_OK):
        check("accent.painter", False, {"missing": COMPOSITOR}) if os.path.exists(os.path.join(os.path.dirname(COMPOSITOR), "required")) else \
            print("UNJUDGED accent.painter: SKIPPED, no compositor", flush=True)
        return
    app = os.path.join(KIT, "apps", "shell-painter")
    comp, log, log_path, ctl = start(1, work, "accent", f"{NODE} {CLI} start --app {app} --bundle {app}/dist/app.mjs")
    lines = lambda *words: [l for l in open(log_path, errors="replace").read().splitlines() if all(w in l for w in words)]

    def shown(name, color, timeout):
        # The close control, 20 points a side with its corner at 160, 20.
        is_in, told = settled(lambda: [pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"]), 170, 30)], [color], timeout)
        sets = [l.split("`")[1] for l in lines("switched to set `")]
        ended = lines("protocol error") + lines("too_many_hellos") + lines("shell process", "ended")
        check(f"accent.painter.{name}", is_in and sets[-1:] == [f"rouge-1-{color[1:]}"] and not ended, {**told, "sets": sets, "ended": ended[:3]})

    try:
        wait_for(lambda: os.path.exists(ctl))
        wait_for(lambda: lines("switched to set `"), 30)
        ask(ctl, {"cmd": "test_piece", "kind": 3, "state": 0, "width": 20, "height": 20, "text": "", "x": 160, "y": 20, "dark": False})
        shown("first", BLUE, 10)
        write_state({"scheme": 2, "accent": RED})
        shown("follows", RED, 10)
        # (The last is none of those that there was room to say at once.)
        for color in (GREEN, RED, GREEN, RED, GREEN, BLUE):
            write_state({"scheme": 2, "accent": color})
            time.sleep(0.4)
        shown("many", BLUE, 15)
        write_state({"scheme": 2, "accent": RED})
        shown("after", RED, 8)
    finally:
        stop(comp, log, log_path, "compositor-accent.log")


def main():
    for case, state in ((follows, {"scheme": 2, "accent": OURS}), (first_frame, {"scheme": 2, "accent": BLUE}),
                        (late, {"scheme": 2, "accent": BLUE, "delay": LATE_S}), (none, {"scheme": None}),
                        (painter, {"scheme": 2, "accent": BLUE})):
        work = tempfile.mkdtemp(prefix="kit-accent-", dir="/tmp")
        p = portal(state)
        try:
            case(work)
        except Exception as e:
            check(f"accent.{case.__name__.replace('_', '-')}.ran", False, {"error": str(e)[:800]})
        finally:
            p.kill()
            p.wait()
            shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
