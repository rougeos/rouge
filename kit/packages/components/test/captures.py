"""What of an app stays out of captures (T1139, T2694; crates/backend-rune/src/capture.rs; the
compositor's half is desktop/compositor/src/capture.rs). The compositor, headless, and in it
test/app/captures.tsx, read back through the compositor's control socket (`windows`, each window's
`capture`) and the app's inspect tree:

- a window hidden from its start is told so, and its password field with it, before the window's
  first picture is attached;
- a password field is covered where it is drawn, and follows as its scroll view scrolls (cut at the
  view's edge, and nothing once it is out), as what is above it grows, and as it goes;
- the window is hidden as a whole while the app says so, and no longer;
- a password field of a popover that is drawn in its window is covered where it is;
- a popover that leaves its window in a surface of its own (KIT_OVERLAY_SURFACES=1) and has a
  password field is hidden as a whole, from before its first picture.

UNJUDGED without the compositor's binary (KIT_COMPOSITOR, or target/compositor/rouge-compositor),
except where the run must have one.

    python3 packages/components/test/captures.py     # after building test/app/captures.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, signal, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from shape import OBJECT, requests  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "captures.mjs")
NAME = "kit-captures"


def start(rt):
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log = open(os.path.join(rt, "compositor.log"), "w")
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", "1000x700", "--renderer", "pixman", "--socket", NAME, "--control",
         "--wallpaper", "none", "--no-shell-folders"],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, NAME + ".control")
    if not wait_for(lambda: os.path.exists(ctl), 15):
        raise RuntimeError("the compositor did not start: " + open(log.name, errors="replace").read()[-2000:])
    return comp, log, ctl


def open_app(rt, ctl, is_hidden, is_popup=False):
    token = ask(ctl, {"cmd": "test_token"})["token"]
    env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=NAME, XDG_ACTIVATION_TOKEN=token, WAYLAND_DEBUG="client",
               CAPTURES_HIDDEN="1" if is_hidden else "0",
               CAPTURES_TALL="1" if is_popup else "0", KIT_OVERLAY_SURFACES="1" if is_popup else "0")
    a = App(bundle=BUNDLE, size="480x420", n=2 if is_popup else int(is_hidden), env=env, cwd=KIT)
    a.wait_first_frame(30)
    a.wait_sockets()
    return a


def the_capture(ctl):
    ws = [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
    return ws[0].get("capture") if len(ws) == 1 else None


def covered(ctl):
    """The rectangles covered in a screenshot of a window that is not hidden; none, the empty list."""
    shown = (the_capture(ctl) or {}).get("screenshot")
    return shown["covered"] if isinstance(shown, dict) else []


def first_frame(a):
    """What was told of the mark before the window's first picture was attached."""
    window, told = None, []
    for _, id_, what, args in requests(a.err_path):
        if what == "get_xdg_surface" and window is None:
            window = OBJECT.findall(args)[1][1]
        elif what == "set_hidden":
            told.append(args)
        elif what == "attach" and id_ == window:
            return told
    return None


def popup_first_frame(a):
    """What was told of a popup's mark before its first picture was attached; none when no popup was
    opened or nothing was attached to it."""
    surfaces, popup, marks, told = {}, None, set(), []
    for _, id_, what, args in requests(a.err_path):
        named = [number for _, number in OBJECT.findall(args)]
        if what == "get_xdg_surface":
            surfaces[named[0]] = named[1]
        elif what == "get_popup":
            popup = surfaces.get(id_)
        elif what == "get_capture" and named[1] == popup:
            marks.add(named[0])
        elif what == "set_hidden" and id_ in marks:
            told.append(args)
        elif what == "attach" and id_ == popup:
            return told
    return None


def popup(rt, ctl):
    a = open_app(rt, ctl, False, is_popup=True)
    try:
        a.inspect.act("remove")
        a.inspect.act("more")
        whole = lambda: len(covered(ctl)) == 1 and covered(ctl)[0][2] >= 240 and covered(ctl)[0][3] >= 440
        check("captures.popup", wait_for(whole, 5), {"covered": covered(ctl)})
        told = popup_first_frame(a)
        check("captures.popup.told", bool(told) and told[-1].replace(" ", "").endswith(",1"), {"before the first attach": told})
    finally:
        a.stop()


def run(rt, ctl):
    a = open_app(rt, ctl, True)
    try:
        hidden = lambda: (the_capture(ctl) or {}).get("kept") == "nothing"
        check("captures.first-frame.window", wait_for(hidden, 10), the_capture(ctl))
        told = first_frame(a)
        check("captures.first-frame.told", bool(told) and told[-1].replace(" ", "").endswith(",1") and "wl_region" in told[-1], {"before the first attach": told})
    finally:
        a.stop()
    wait_for(lambda: the_capture(ctl) is None, 5)

    a = open_app(rt, ctl, False)
    try:
        def bounds(id_):
            a.inspect.idle(3)
            return (find(a.tree(), id_) or {}).get("bounds")

        def one(what, want):
            """One rectangle covered, for which `want(x, y, width, height)` holds."""
            got = wait_for(lambda: len(covered(ctl)) == 1 and want(*covered(ctl)[0]) and covered(ctl)[0], 5)
            check(f"captures.{what}", got, {"covered": covered(ctl), "field": bounds("secret"), "view": bounds("scroll")})
            return got

        def none(what):
            check(f"captures.{what}", wait_for(lambda: (the_capture(ctl) or {}).get("screenshot") == "as_it_is", 5), the_capture(ctl))

        field, view = bounds("secret"), bounds("scroll")

        def within(x, y, w, h):
            fx, fy, fw, fh = field
            return x >= fx - 1 and y >= fy - 1 and x + w <= fx + fw + 1 and y + h <= fy + fh + 1 and w >= fw / 2 and h >= 10

        at = one("field", within)
        if not at:
            return
        x, y, w, h = at
        a.inspect.call("scroll", id="scroll", y=16)
        one("scrolled", lambda x2, y2, w2, h2: (x2, w2, h2) == (x, w, h) and abs(y2 - (y - 16)) <= 1)
        # Half of the field past the view's top: cut there.
        gone_by = int(y - view[1] + h / 2)
        a.inspect.call("scroll", id="scroll", y=gone_by)
        one("cut", lambda x2, y2, w2, h2: abs(y2 - view[1]) <= 1 and h2 <= h / 2 + 1)
        a.inspect.call("scroll", id="scroll", y=400)
        none("scrolled-out")
        a.inspect.call("scroll", id="scroll", y=0)
        one("scrolled-back", lambda *r: list(r) == [x, y, w, h])
        a.inspect.act("move")
        one("moved", lambda x2, y2, w2, h2: (x2, w2, h2) == (x, w, h) and abs(y2 - (y + 30)) <= 1)

        a.inspect.act("hide")
        check("captures.window", wait_for(hidden, 5), the_capture(ctl))
        kept = (the_capture(ctl) or {}).get("picked")
        check("captures.window.field", isinstance(kept, dict) and len(kept["covered"]) == 1, the_capture(ctl))
        a.inspect.act("hide")
        check("captures.window.shown-again", wait_for(lambda: not hidden() and len(covered(ctl)) == 1, 5), the_capture(ctl))

        a.inspect.act("remove")
        none("field-gone")

        a.inspect.act("more")
        wait_for(lambda: covered(ctl), 5)
        field = bounds("other")
        one("popover", within)
    finally:
        a.stop()
    wait_for(lambda: the_capture(ctl) is None, 5)
    popup(rt, ctl)


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("captures.compositor", False, f"no compositor at {where}, and this run must have one")
            return len(failures)
        print(f"UNJUDGED captures: SKIPPED, no compositor at {where}")
        return 0
    if not os.path.exists(BUNDLE):
        check("captures.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-captures-", dir="/tmp")
    comp = None
    try:
        comp, log, ctl = start(work)
        run(work, ctl)
    finally:
        if comp:
            comp.send_signal(signal.SIGTERM)
            try:
                comp.wait(10)
            except subprocess.TimeoutExpired:
                comp.kill()
            log.close()
            saved = os.path.join(KIT, "tests", "results", "captures")
            os.makedirs(saved, exist_ok=True)
            shutil.copy(log.name, saved)
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
