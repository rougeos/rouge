#!/usr/bin/env python3
"""A window's header (src/windowHeader.tsx, src/navigationButtons.tsx; T545), in the app of
test/app/windowHeader.tsx under our compositor, headless, with its test input: once as the app's
own window (`window-header.app.…`), whose controls the compositor draws, and once with a drawn frame
(`window-header.drawn.…`).

- `place`: on each of three pages, the title is on the window's center, Back starts right after the
  window's controls (at 80 points), the search field ends 8 points from the window's end, and all
  of them are on the controls' line; the controls are where a toolbar's are;
- `clicks`: Back is disabled at the first place; a button of the page goes on; Back, Forward, the
  end button and typing in the search field each reach the app;
- `keys`: Control-[ and Control-], then Alt-Left and Alt-Right with a button focused;
- `mouse`: the back and forward buttons, over the title and over the page;
- `title` (the app's window): from a short title to a long one and back to a shorter one, the
  middle of every title drawn, the one leaving and the one arriving, is within half a point of the
  window's center in every frame;
- `narrow` (a 470 point window): the long title slides off center and nothing lies over anything;
  the search field keeps 120 points or more;
- `controls`: the controls under the header take their presses: the drawn frame's three, and the
  close button the compositor draws over the app's own window.

The compositor's binary as for the painter's check (painter.py): without one the part prints
UNJUDGED, except on arm64 in the workflow, where a missing one is a FAIL.

    python3 packages/components/test/window_header.py   # after building test/app/windowHeader.tsx

Exit status: the number of failures."""
import json, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from back_forward import OursPointer, click  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "windowHeader.mjs")
WIDTH, NARROW, HEIGHT = 800, 470, 360
KEYS = dict(OursPointer.KEYS, **{"Control": 29, "[": 26, "]": 27})
# The toolbar's controls' line, where the first button starts, and the room after the last one.
LINE, FIRST, END = 22, 80, 8
NEAR = 0.5
# The drawn lights' middles, and the close button's in the app's own window (start 16, center 22,
# 12 points wide).
CLOSE_AT = (22, 22)


class Window:
    """The app, and what its tree and its log say."""

    def __init__(self, rt, header, width):
        env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="wh", HEADER=header, HEADER_WIDTH=str(width),
                   KIT_WATCH_DRAWN="head-title-text,head-title-text-*")
        self.app = App(bundle=BUNDLE, size=f"{width}x{HEIGHT}", env=env, cwd=KIT, args=("--title-bar", "hidden"))
        self.app.wait_first_frame(30)
        self.app.wait_sockets()
        self.app.inspect.idle(5)

    def node(self, id):
        return find(self.app.inspect.tree(), id)

    def box(self, id):
        return self.node(id)["bounds"]

    def middle(self, id):
        x, y, w, h = self.box(id)
        return x + w / 2, y + h / 2

    def state(self, name):
        said = [l for l in open(self.app.err_path, errors="replace").read().split("\n")[:-1] if l.startswith('{"event":"state"')]
        return json.loads(said[-1])[name] if said else None

    def becomes(self, name, want):
        wait_for(lambda: self.state(name) == want, 3)
        return self.state(name)

    def settle(self):
        self.app.inspect.idle(5)
        time.sleep(0.4)


def press(a, hand, id):
    hand.move(*a.middle(id))
    click(hand, "left")


def places(a, width):
    """Where the header's parts are on the page shown."""
    nav, title, search, more = (a.box(id) for id in ("nav-back", "head-title", "search", "more"))
    return {"title middle": title[0] + title[2] / 2, "back": nav[0], "search end": search[0] + search[2],
            "lines": [round(b[1] + b[3] / 2, 2) for b in (nav, title, more, search)]}


def placed(seen):
    return (abs(seen["title middle"] - WIDTH / 2) <= NEAR and abs(seen["back"] - FIRST) <= NEAR
            and abs(seen["search end"] - (WIDTH - END)) <= NEAR and all(abs(y - LINE) <= 1 for y in seen["lines"]))


def title_frames(a, hand):
    """The frames drawn while the page's button is pressed and the title changes."""
    hand.move(*a.middle("next"))
    a.settle()
    a.app.inspect.call("lists", record=True)
    time.sleep(0.05)
    click(hand, "left")
    time.sleep(0.9)
    a.app.inspect.idle(5)
    a.app.inspect.present()
    run = a.app.inspect.call("lists", record=False)
    return [f["nodes"] for f in run.get("drawn") or []]


def strays(frames):
    """How far the middle of any title drawn is from the window's, and in how many frames two were."""
    far, both = 0, 0
    for f in frames:
        texts = [n for id, n in f.items() if re.fullmatch(r"head-title-text-\d+-text", id) and f.get(id[:-5], n)["opacity"] > 0.01]
        both += len(texts) == 2
        for n in texts:
            far = max(far, abs(n["rect"][0] + n["rect"][2] / 2 - WIDTH / 2))
    return {"frames": len(frames), "with both titles": both, "strays by": round(far, 2)}


def judge(a, hand, ctl, header):
    said = lambda name, ok, seen: check(f"window-header.{header}.{name}", ok, seen)
    a.settle()

    seen = []
    for page in (0, 1, 2):
        if page:
            press(a, hand, "next")
            a.becomes("place", page)
            a.settle()
        seen.append(places(a, WIDTH))
    said("place", all(map(placed, seen)), seen)
    if header == "app":
        room = (a.app.inspect.call("drawn", ids=["win-controls"]) or {}).get("win-controls", {}).get("bounds")
        shape = (the_window(ctl).get("shape") or {}).get("controls")
        said("place.controls", shape == [16, LINE] and room is not None and abs(room[0] - 16) <= NEAR and abs(room[2] - 52) <= NEAR,
             {"declared": shape, "element": room})
    else:
        lights = [a.middle(f"win-{kind}") for kind in ("close", "minimize", "zoom")]
        said("place.controls", [[round(x), round(y)] for x, y in lights] == [[22, LINE], [42, LINE], [62, LINE]], {"lights": lights})

    # Back to the first place, then on from it.
    for want in (1, 0):
        press(a, hand, "nav-back")
        a.becomes("place", want)
    seen = {"at first": a.state("place"), "back disabled": "disabled" in a.node("nav-back")["states"]}
    press(a, hand, "next")
    seen["next"] = a.becomes("place", 1)
    press(a, hand, "nav-back")
    seen["back"] = a.becomes("place", 0)
    press(a, hand, "nav-forward")
    seen["forward"] = a.becomes("place", 1)
    press(a, hand, "more")
    seen["more"] = a.becomes("more", 1)
    press(a, hand, "search")
    wait_for(lambda: "focused" in a.node("search")["states"], 3)
    hand.key("a")
    seen["typed"] = a.becomes("query", "a")
    said("clicks", seen == {"at first": 0, "back disabled": True, "next": 1, "back": 0, "forward": 1, "more": 1, "typed": "a"}, seen)

    hand.key("Control", "[")
    seen = {"back": a.becomes("place", 0)}
    hand.key("Control", "]")
    seen["forward"] = a.becomes("place", 1)
    press(a, hand, "next")
    seen["next"] = a.becomes("place", 2)
    hand.key("Alt", "Left")
    seen["alt back"] = a.becomes("place", 1)
    hand.key("Alt", "Right")
    seen["alt forward"] = a.becomes("place", 2)
    said("keys", seen == {"back": 0, "forward": 1, "next": 2, "alt back": 1, "alt forward": 2}, seen)

    seen = {}
    hand.move(*a.middle("head-title"))
    click(hand, "back")
    seen["over the title"] = a.becomes("place", 1)
    click(hand, "forward")
    seen["and forward"] = a.becomes("place", 2)
    hand.move(WIDTH / 2, HEIGHT - 40)
    click(hand, "back")
    seen["over the page"] = a.becomes("place", 1)
    said("mouse", seen == {"over the title": 1, "and forward": 2, "over the page": 1}, seen)

    if header == "app":
        # From the first place, "Wi-Fi": to the long title, then to the shorter "Network".
        press(a, hand, "nav-back")
        a.becomes("place", 0)
        for way in ("longer", "shorter"):
            seen = strays(title_frames(a, hand))
            print(f"MEASURE window-header.title.{way}: {json.dumps(seen)}", flush=True)
            said(f"title.{way}", seen["with both titles"] > 0 and seen["strays by"] <= NEAR, seen)

    # Last: the controls, which close the app's own window.
    if header == "app":
        hand.move(*CLOSE_AT)
        click(hand, "left")
        gone = bool(wait_for(lambda: the_window(ctl) is None, 5))
        said("controls", gone, {"window gone": gone})
    else:
        for kind in ("close", "minimize", "zoom"):
            press(a, hand, f"win-{kind}")
        seen = a.becomes("lights", ["close", "minimize", "zoom"])
        said("controls", seen == ["close", "minimize", "zoom"], {"pressed": seen})


def narrow(a):
    a.settle()
    a.app.action("next", "press")
    a.becomes("place", 1)
    a.settle()
    b = {id: a.box(id) for id in ("nav", "head-title", "more", "search")}
    order = [b["nav"], b["head-title"], b["more"], b["search"]]
    clear = all(x[0] + x[2] <= y[0] + NEAR for x, y in zip(order, order[1:]))
    middle = b["head-title"][0] + b["head-title"][2] / 2
    check("window-header.drawn.narrow", clear and b["search"][2] >= 120 - NEAR and middle < NARROW / 2 - 2
          and b["search"][0] + b["search"][2] <= NARROW - END + NEAR, {"boxes": b, "title middle": middle})


def the_window(ctl):
    mapped = [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
    return mapped[0] if mapped else None


def session(work, name, header, width):
    """The app under a compositor of its own."""
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "wh",
                             "--control", "--no-shell-folders", "--wallpaper", "none"], cwd=KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
    ctl, a = os.path.join(rt, "wh.control"), None
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-1500:])
        a = Window(rt, header, width)
        hand = OursPointer(lambda req: ask(ctl, req), lambda: the_window(ctl))
        hand.KEYS = KEYS
        if width == NARROW:
            narrow(a)
        else:
            judge(a, hand, ctl, header)
    except Exception as e:
        check(f"window-header.{name}.run", False, {"error": repr(e), "app": a and open(a.app.err_path, errors="replace").read()[-800:]})
    finally:
        if a:
            a.app.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()


def main():
    if not os.path.exists(BUNDLE):
        check("window-header.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
    elif os.access(COMPOSITOR, os.X_OK):
        work = tempfile.mkdtemp(prefix="wh-", dir="/tmp")
        try:
            session(work, "app", "app", WIDTH)
            session(work, "drawn", "drawn", WIDTH)
            session(work, "narrow", "drawn", NARROW)
        finally:
            shutil.rmtree(work, ignore_errors=True)
    elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
        check("window-header.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
    else:
        print(f"UNJUDGED window-header: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
