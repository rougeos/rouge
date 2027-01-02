#!/usr/bin/env python3
"""An app of several windows (T820; docs/app-structure.md, "Several windows"), on sway and on our
compositor. The app (test/app/severalWindows.tsx, built by behaviour.sh) renders the windows a check
names, each with a title bar of its own, a button, a field and a menu; it runs without a window
(`kit.runsWithoutWindow`) but where a name says `plain`. `SIDE` is `sway` or `ours`.

Two windows, `a` the app's first and `b` opened after it:

- `several.SIDE.open`: each opens at its own first size, with its own title and content, and `a` is as
  it was. `.minimum`: each has its own smallest size.
- `.keys`: a key goes to the window that has the keyboard, and no other hears it. `.field`: so does
  what is typed into a field. `.press`: a press is of the window under the pointer.
- `.held-order`: a key pressed in `b` while the answer to a press there is not drawn in it waits for that,
  though a later change is drawn in `a`.
- `.commands`: each has the commands it published, and a request that names none is answered with those of
  the window used last.
- `.menu`: a menu opens in its own window, is of that one to the display server and to the inspect
  interface, and Escape closes it alone.
- `.frames`: what changes in `b` draws no frame in `a`, and the other way round. `.title`: a title is
  its own window's.
- `.resized` (ours): a drag of `b`'s corner is told of `b`, with its size. `.moved`: a drag of its title
  bar moves it and not `a`. `.shape`: each has a radius, and a part that moves it, of its own.
- `.shown-in` (sway, `presentedIn`): two windows changed in one commit, one wholly under the other: the one
  on top answers, and the other only once it is seen, whichever of them the tree has first.
  `.shown-in.unchanged`: with nothing changed it is answered all the same. `.shown-in.closed`: a covered one
  that closes has not shown it. `.shown-in.given-up`: nor one whose caller gave up, and it draws as before.
- `.close`: the person's close of `b` is told of `b`, once; `a` stays. `.again`: `b` opened again is a
  new window, at its first size, with its content as new.

The app's own window, the first, closed while `b` stays (nothing may lean on it):

- `.own-first`: `a` goes, is told, and the process stays. `.own-first.goes-on`: `b` draws what changes.
  `.own-first.keys`: it hears the keyboard. `.own-first.launch`: a launch brings it forward and opens
  none. `.own-first.new-window`: another opens beside it. `.own-first.reader` (sway): assistive
  technology reads it, and presses its button. `.own-first.work`: with work under way its close is
  held, and answered. `.own-first.last`: the app goes on with none, and opens one again.
- `.own-first.sign-out`: with only `b` open, SIGTERM ends the app, told `ended`, with 0. It starts with
  both, on sway `b` wholly over `a`: its first frame is told all the same.

What a window tells of itself (`windowshown`, `windowfocus`):

- `.signals.shown`: each its own first frame, once, at a time between the command and now.
  `.signals.focus`: the keyboard's going from one to the other, and nothing for a menu of its own.
- `.signals.late`: one without content tells nothing while another draws, and its frame is told after it
  was given some. `.signals.taken-over`: another `<Window>` of the same `id` hears both for itself.

A window that makes way for another, in one commit, with a third beside them (`a` for `b`, beside `c`):

- `.handover.waits`: `a` stays on the screen while `b` has nothing to show, whatever `c` draws, and goes
  once `b` is there. `.handover.bound`: it goes after half a second when `b` never is.
- `.handover.replaced`: `b` makes way for another before it was shown: `a` stays for that one, and so for
  another `<Window>` of `b`'s `id`. `.handover.taken-away`: `b` goes with nothing in its place: so does `a`.
- `.handover.held`: the person's close of `a`, with work under way, answered with `b`: one of the two is on
  the screen at every look. `.handover.closed`: the person closes `a` while it stays: it goes at once.
- `.handover.keys`: a key pressed in `a` while it stays is nobody's.
- `.work.of-another`: with work said to be `b`'s, the close of `c` is not held, and `b`'s is.

A window that is another's (a file dialog, in an app that is asked for one):

- `.dialog.no-window`: in an app started with none, it is the first; one opened after it stays as it
  closes. `.dialog.alone`: it closes with nothing else open, and the app goes on.

Which window comes forward (ours; `a` and `b`, with another app's window in front, where the person is):

- `.launch.nothing`: a launch with their press, and no answer: the window used last, with the keyboard.
  `.launch.named`: the one it is answered with. `.launch.opened`: the one its handler opens, though it does
  not say so. `.launch.refused`: none, and none asks for attention.
- `.launch.slow`: answered after a while with one that opens then: nothing moves before that.
  `.launch.too-slow`: after half a second the window used last comes forward, and what the handler opens
  after that comes in front too.
- `.bring.pressed`: after a press in `b`, `bringForward` brings `a`. `.bring.again`: and then `b`, with no
  press since. `.bring.elsewhere`: while the person is in the other app it takes nothing from it: `b` asks
  for attention.
- `.bring.order`: asked for one after the other in one go, the windows end in that order, the last with the
  keyboard, also where that one is in front and has not heard yet that another was asked (T3057).
  `.bring.order.no-press`: the same with no press since. `.bring.order.three`: three of them, the one in
  front asked for last, and `.three.back`: first. `.bring.front`: asked for alone, the window in front
  already is left as it is, and no press is spent. `.bring.told`: after each of twelve turns about,
  the app was last told of the window in front, not of the one behind it. `.bring.typed`: the keyboard
  goes back and forth with nothing pressed, and each field takes what is typed.

An app that ends with its last window (`plain`):

- `.plain.bring-then-close` (ours): its first window is asked forward after a press and taken away in
  the same turn: it does not come back. The desktop stands still for that, so that its answer comes
  after the window is gone.
- `.plain.first-closed`: its first window closes, told, while another stays: no `closing`.
- `.plain.taken-away`: the app renders none: the window used last stays, empty, and the next one is
  drawn in it. `.plain.last`: the person's close of the last ends it, told `closed`, with 0.

The material of each (ours; T1068), whose frame has it behind its chrome:

- `.material`: each is told its own rectangle; the compositor's blur turned off, and on again, is told to
  both and seen in both, though neither draws anything by itself.
- `.material.closed`: with `b` closed, `a` is told as before.
- `.material.none`: with `a` closed too, every object of a window's is let go, and the app hears the
  compositor's answer change with nothing to draw. `.material.again`: a window opened then has it.
  All of it by one connection of the app's, with one thread that reads it.

What is typed and dragged in one of two windows, with fields and a knob of the same names in both:

- `.spelling.marks`: a misspelled word is marked in the window it was typed in alone; `.spelling.frames`:
  the other draws nothing for it. `.spelling.corrects`: a slip is corrected in the field it was typed in.
  `.spelling.other-closed`: both go on in the window that stays when the other closes.
- `.drag.own`: a drag moves the knob of its own window, tells that one alone and has the other draw nothing,
  and a change in the other leaves it. `.drag.other-closes`: it goes on when the other window closes.
  `.drag.its-own-goes`: when its own window goes in the middle of it, the knob of the other is dragged as
  before.

`several.sway.cost`: what a second and a third window take, in private memory and in time from the
command to their first frame, and what is kept of a first window that closed. `.sway.come-and-go`: what
each of 320 windows leaves that opened in the place of the one before, by what the allocator has in use.

Our compositor's half prints UNJUDGED without its binary, except where the run must have one
(painter.py). Linux, in the shard's sway session:

    python3 packages/components/test/several_windows.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, signal, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import shape  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import App, InspectError, find, line_call, pointer, send_input  # noqa: E402
from overlay_surfaces import assistive  # noqa: E402
from lifetime import activate, folder  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import png_rows  # noqa: E402
from reading import walk  # noqa: E402
from threads import of_threads  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "severalWindows.mjs")
KEPT = {"id": "com.rougeos.test.Several", "runsWithoutWindow": True, "opens": ["inode/directory"], "titleBar": "hidden", "size": [380, 280], "minSize": [280, 180]}
PLAIN = {"id": "com.rougeos.test.SeveralPlain", "titleBar": "hidden", "size": [380, 280], "minSize": [280, 180]}
ASKER = {**KEPT, "id": "com.rougeos.test.SeveralAsker"}
# As the app has them (severalWindows.tsx).
SIZES = {"a": [420, 300], "b": [520, 360], "c": [460, 330]}
MINIMUMS = {"a": [300, 200], "b": [340, 240]}
KEY = {"z": 44, "k": 37, "Escape": 1, "a": 30, "b": 48, "c": 46, "e": 18, "g": 34, "h": 35, "i": 23, "n": 49, "o": 24, "r": 19, "s": 31, "t": 20, "u": 22, "w": 17, " ": 57}
# The dictionary of the spelling check, of eight words, and the shipped lists that corrections come from
# (autocorrect.py has them too): the test container has none.
SPELLING = {
    "DICPATH": os.path.join(HERE, "fixtures", "hunspell"),
    "KIT_AUTOCORRECT_DIR": os.path.join(KIT, "crates", "autocorrect", "data"),
    "LANGUAGE": "en_US", "LANG": "en_US.UTF-8", "LC_ALL": "", "LC_MESSAGES": "",
}
# The window's trace in the log, for a line that fails.
TRACED = {"KIT_TRACE_WINDOW": "1"}
# How long something that must not happen is waited for.
QUIET_S = 0.4


class Sway:
    """Each window is put in a place of its own: sway opens all in the middle, and one that another covers
    whole is given no frames, so it never comes to rest."""
    name = "sway"
    env = {}
    PLACES = {"Window a": (20, 60), "Window b": (460, 60), "Window c": (1000, 60)}

    def __init__(self):
        self.placed = set()

    def windows(self, a):
        """The app's windows by title."""
        found = self.found(a)
        new = {title: w for title, w in found.items() if w["id"] not in self.placed and title in self.PLACES}
        for title, w in new.items():
            self.on(w, "move", "position", *map(str, self.PLACES[title]))
            self.placed.add(w["id"])
        return self.found(a) if new else found

    def found(self, a):
        tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
        out, stack = {}, [tree]
        while stack:
            n = stack.pop()
            if n.get("pid") == a.p.pid and n.get("type") in ("con", "floating_con"):
                r = n["rect"]
                out[n["name"]] = {"id": n["id"], "x": r["x"], "y": r["y"], "size": [r["width"], r["height"]], "focused": n["focused"]}
            stack += n.get("nodes", []) + n.get("floating_nodes", [])
        return out

    def on(self, w, *what):
        subprocess.run(["swaymsg", f"[con_id={w['id']}]", *what], capture_output=True, timeout=5)

    def close(self, w):
        self.on(w, "kill")

    def focus(self, w):
        self.on(w, "focus")

    def key(self, name):
        send_input(f"key {KEY[name]} down\nkey {KEY[name]} up\n")

    def click(self, x, y):
        pointer("move", int(x), int(y))
        pointer("click")

    def press(self, x, y):
        pointer("move", int(x), int(y))
        pointer("down")

    def move(self, x, y):
        pointer("move", int(x), int(y))

    def release(self, x, y):
        pointer("up")

    def end(self):
        pass


class Ours:
    name = "ours"

    def __init__(self, work):
        self.comp, self.log, self.log_path, rt, self.ctl = shape.start(1, work, "several")
        self.env = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "several"}

    def windows(self, a):
        # One app at a time here.
        ws = [w for w in ask(self.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
        return {w["title"]: {"id": w["id"], "x": w["x"], "y": w["y"], "size": [w["width"], w["height"]], "focused": w["focused"], "shape": w["shape"]} for w in ws}

    def close(self, w):
        ask(self.ctl, {"cmd": "close", "id": w["id"]})

    def focus(self, w):
        ask(self.ctl, {"cmd": "test_focus", "id": w["id"]})

    def key(self, name):
        ask(self.ctl, {"cmd": "test_key", "code": KEY[name]})

    def click(self, x, y):
        ask(self.ctl, {"cmd": "test_click", "x": x, "y": y})

    def drag(self, x, y, by):
        ask(self.ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + by[0], "to_y": y + by[1]})

    def pull(self, x, y, by):
        """A drag in steps, as a hand makes it: an app is told that its edge is held before it is let go."""
        at = lambda part: (x + by[0] * part, y + by[1] * part)
        self.press(*at(0))
        for i in range(1, 6):
            self.move(*at(i / 5))
            time.sleep(0.05)
        self.release(*at(1))

    def press(self, x, y):
        ask(self.ctl, {"cmd": "test_button", "state": "press", "x": x, "y": y})

    def move(self, x, y):
        ask(self.ctl, {"cmd": "test_motion", "x": x, "y": y})

    def release(self, x, y):
        ask(self.ctl, {"cmd": "test_button", "state": "release", "x": x, "y": y})

    def apart(self, s):
        """`b`, which opened over `a`, and then `a`, each to a place where the other does not cover it."""
        for id, (x, y) in (("b", (460, 60)), ("a", (20, 60))):
            w = s.window(id)
            self.drag(w["x"] + 100, w["y"] + 12, (x - w["x"], y - w["y"]))
            wait_for(lambda: s.window(id)["x"] != w["x"], 3, 0.02)

    def end(self):
        shape.stop(self.comp, self.log, self.log_path, "several.log")


class Several:
    """The app, started on one side."""

    def __init__(self, work, side, label, kit=KEPT, ids="a", args=(), env=None, n=0):
        self.side = side
        where = folder(work, f"{side.name}-{label}", kit)
        self.out, self.sock = os.path.join(where, "events.jsonl"), os.path.join(where, "app.sock")
        extra = {"SEVERAL_OUT": self.out, "SEVERAL_SOCK": self.sock, "SEVERAL_IDS": ids, "WAYLAND_DEBUG": "client", **TRACED, **side.env, **(env or {})}
        # It owns its name on the bus, for a launch that reaches it.
        self.a = App(bundle=BUNDLE, size=None, n=n, painter="cpu", cwd=where, args=args, env={"KIT_NEW_INSTANCE": None, **extra})
        if ids and not args:
            self.a.wait_first_frame(30)
        if not wait_for(lambda: os.path.exists(self.sock) or self.a.p.poll() is not None, 30, 0.01) or self.a.p.poll() is not None:
            raise RuntimeError("the app did not start: " + open(self.a.err_path, errors="replace").read()[-1500:])
        self.a.wait_sockets()

    def cmd(self, cmd, **more):
        return line_call(self.sock, {"cmd": cmd, **more}, 10)

    def set(self, *ids):
        """Renders these windows; returns once they are what the display server has, with the answer."""
        r = self.cmd("set", ids=list(ids))
        self.opened(*ids)
        return r

    def opened(self, *ids):
        return wait_for(lambda: sorted(self.windows()) == sorted(f"Window {i}" for i in ids), 5, 0.02)

    def windows(self):
        return self.side.windows(self.a)

    def window(self, id):
        return self.windows().get(f"Window {id}")

    def events(self, event, /, **want):
        try:
            all_ = [json.loads(l) for l in open(self.out).read().splitlines() if l.endswith("}")]
        except OSError:
            return []
        return [e for e in all_ if e["event"] == event and all(e.get(k) == v for k, v in want.items())]

    def closed(self):
        return [e["id"] for e in self.events("window-closed")]

    def tree(self, id):
        return self.a.inspect.call("tree", surface=id)

    def said(self, id, of):
        """The label or the value of a node, in the window `id`."""
        n = find(self.tree(id), of) or {}
        return n.get("value") or n.get("label")

    def frames(self, id):
        return self.a.inspect.call("frames", surface=id)

    def rest(self, *ids):
        for id in ids:
            self.a.inspect.idle(5, surface=id)

    def click(self, id, of):
        w, b = self.window(id), find(self.tree(id), of)["bounds"]
        self.side.click(w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)

    def focus(self, id):
        self.side.focus(self.window(id))
        return wait_for(lambda: (self.window(id) or {}).get("focused"), 3, 0.02)

    def asked(self):
        return shape.requests(self.a.err_path)

    def alive(self):
        return self.a.p.poll() is None

    def ended(self, timeout=8):
        try:
            return self.a.p.wait(timeout)
        except subprocess.TimeoutExpired:
            return None

    def private_kb(self):
        return sum(int(l.split()[1]) for l in open(f"/proc/{self.a.p.pid}/smaps_rollup") if l.startswith("Private_Dirty:"))

    def trace(self):
        """The end of its log, without the requests, for a check that fails."""
        lines = [l for l in open(self.a.err_path, errors="replace").read().splitlines() if not re.match(r"\[ *\d+[.:]\d+", l)]
        return lines[-25:]

    def stop(self):
        self.a.stop()


def judge(name, ok, seen, s=None):
    check(name, bool(ok), seen if ok or s is None else {**seen, "log": s.trace()})


def two_windows(s, at):
    """`a` and `b`, one after the other."""
    before = s.window("a")
    s.set("a", "b")
    s.rest("a", "b")
    now = s.windows()
    a, b = s.window("a"), s.window("b")
    named = s.a.inspect.call("window").get("windows")
    trees = {i: [bool(find(s.tree(i), f"line-{j}")) for j in "ab"] for i in "ab"}
    judge(f"{at}.open", a and b and a["size"] == SIZES["a"] and b["size"] == SIZES["b"] and a["id"] == before["id"] and len(now) == 2
          and sorted(named) == ["a", "b"] and trees == {"a": [True, False], "b": [False, True]},
          {"windows": now, "named": named, "content": trees}, s)

    titles, minimum = {}, {}
    for kind, id_, what, args in s.asked():
        if kind == "xdg_toplevel" and what == "set_title":
            titles[id_] = args.strip('"')
        elif kind == "xdg_toplevel" and what == "set_min_size":
            minimum[id_] = [int(n) for n in re.findall(r"\d+", args)]
    got = {titles.get(i): m for i, m in minimum.items()}
    judge(f"{at}.minimum", got == {f"Window {i}": m for i, m in MINIMUMS.items()}, {"told": got}, s)
    if s.side.name == "ours":
        s.side.apart(s)


def input_goes_to_its_window(s, at):
    heard = {}
    for id in "ba":
        s.focus(id)
        before = len(s.events("key"))
        s.side.key("z")
        wait_for(lambda: len(s.events("key")) > before, 3, 0.02)
        time.sleep(QUIET_S)
        heard[id] = [[e["id"], e["key"]] for e in s.events("key")[before:]]
    judge(f"{at}.keys", heard == {i: [[i, "z"]] for i in "ab"}, {"heard": heard}, s)

    values, places = {}, {}
    for id in "ab":
        s.focus(id)
        s.click(id, "field")
        wait_for(lambda: "focused" in (find(s.tree(id), "field") or {}).get("states", []), 3, 0.02)
        for _ in range(1 if id == "a" else 2):
            s.side.key("k")
        wait_for(lambda: s.said(id, "field") in ("k", "kk"), 3, 0.05)
        time.sleep(QUIET_S)
        values[id] = [s.said(i, "field") for i in "ab"]
        places[id] = s.cmd("place", id=id).get("place")
    judge(f"{at}.field", values["a"][0] == "k" and values["b"] == ["k", "kk"] and len(s.events("key")) == 2, {"after": values}, s)
    # Both fields have the same id: each window looks its own up.
    judge(f"{at}.focus-place", all((places[i] or {}).get("rect") for i in "ab"), {"places": places}, s)

    s.focus("b")
    s.click("b", "press-b")
    wait_for(lambda: s.events("press"), 3, 0.02)
    s.rest("a", "b")
    labels = [s.said(i, f"press-{i}") for i in "ab"]
    published = {i: s.a.inspect.call("commands", surface=i) for i in "ab"}
    last = s.a.inspect.call("commands")
    judge(f"{at}.commands", published == {i: {"menus": [f"Menus of {i}"]} for i in "ab"} and last == published["b"], {"published": published, "used_last": last}, s)
    judge(f"{at}.press", [e["id"] for e in s.events("press")] == ["b"] and labels == ["pressed 0", "pressed 1"], {"labels": labels}, s)


def held_order(work, side):
    """What a person does in `b` waits for `b`'s own changes, also when a later one is drawn in `a`
    already. `b` is kept from taking what the answer to its press changed (KIT_TEST_HOLD_SHARES, the
    checks' build), `a` is changed after it, and `z` is pressed in `b`."""
    held = os.path.join(work, f"{side.name}-held")
    s = Several(work, side, "held-order", env={"KIT_TEST_HOLD_SHARES": held})
    at = f"several.{side.name}"
    try:
        s.set("a", "b")
        s.rest("a", "b")
        if side.name == "ours":
            side.apart(s)
            s.rest("a", "b")
        s.focus("b")
        open(held, "w").close()
        s.click("b", "press-b")
        is_answered = wait_for(lambda: s.events("press") and s.a.inspect.call("busy")["unanswered_events"] == 0, 5, 0.02)
        s.cmd("tick", id="a")
        side.key("z")
        time.sleep(QUIET_S)
        early = [[e["id"], e["key"]] for e in s.events("key")]
        # `a` goes on drawing meanwhile: each tick answers once it is on the screen.
        is_drawing = "ms" in s.cmd("tick", id="a")
        os.remove(held)
        s.cmd("tick", id="a")
        wait_for(lambda: s.events("key"), 3, 0.02)
        s.rest("a", "b")
        late = [[e["id"], e["key"]] for e in s.events("key")]
        judge(f"{at}.held-order", is_answered and is_drawing and early == [] and late == [["b", "z"]],
              {"answered": bool(is_answered), "drawing": is_drawing, "heard_while_held": early, "heard_after": late}, s)
    finally:
        if os.path.exists(held):
            os.remove(held)
        s.stop()


def menu(s, at):
    s.focus("b")
    s.click("b", "menu")
    is_open = lambda id: find(s.tree(id), "menu-menu") is not None
    opened = wait_for(lambda: is_open("b"), 3, 0.05)
    in_a = is_open("a")
    # The popup's parent, to the display server, is the surface of the toplevel called "Window b".
    title, toplevel_of, parent = {}, {}, None
    for kind, id_, what, args in s.asked():
        named = dict(shape.OBJECT.findall(args))
        if what == "get_toplevel":
            toplevel_of[id_] = named.get("xdg_toplevel")
        elif what == "set_title":
            title[id_] = args.strip('"')
        elif what == "get_popup":
            parent = next((i for k, i in shape.OBJECT.findall(args) if k == "xdg_surface"), None)
    keys = len(s.events("key"))
    s.side.key("Escape")
    gone = wait_for(lambda: not is_open("b"), 3, 0.05)
    time.sleep(QUIET_S)
    # A menu that the window draws itself has no popup.
    is_of_b = parent is None or title.get(toplevel_of.get(parent)) == "Window b"
    judge(f"{at}.menu", opened and not in_a and gone and is_of_b
          and len(s.events("key")) == keys and s.window("a") and s.window("b"),
          {"opened": bool(opened), "in_a": in_a, "parent": title.get(toplevel_of.get(parent)), "popup": parent is not None, "gone": bool(gone),
           "keys_heard": len(s.events("key")) - keys}, s)


def each_draws_its_own(s, at):
    s.side.click(1, 1)  # the pointer off both, where the output has room for that
    drawn = {}
    for id in "ba":
        s.rest("a", "b")
        time.sleep(QUIET_S)
        before = {i: s.frames(i) for i in "ab"}
        for _ in range(5):
            s.cmd("tick", id=id)
        s.rest("a", "b")
        drawn[id] = {i: s.frames(i) - before[i] for i in "ab"}
    lines = [s.said(i, f"line-{i}") for i in "ab"]
    judge(f"{at}.frames", drawn["b"]["a"] == 0 and drawn["b"]["b"] >= 5 and drawn["a"]["b"] == 0 and drawn["a"]["a"] >= 5 and lines == ["a at 5", "b at 5"],
          {"drawn": drawn, "lines": lines}, s)

    s.cmd("title", id="b", to="Renamed")
    renamed = wait_for(lambda: sorted(s.windows()) == ["Renamed", "Window a"], 3, 0.02)
    s.cmd("title", id="b", to="Window b")
    back = s.opened("a", "b")
    judge(f"{at}.title", renamed and back, {"windows": sorted(s.windows())}, s)


def shown_in(s, at):
    """`presentedIn`: each window answers for itself. A window that another covers whole is given no frames by
    sway, so which of two answers first is chosen here, and is not a matter of luck."""
    s.set("a", "b", "c")
    s.rest("a", "b", "c")
    told = lambda n: [[e["id"], e["isShown"]] for e in s.events("presented-in")[n:]]
    seen = {}

    def under_b(id):
        w = s.window("b")
        s.side.on(s.window(id), "move", "position", str(w["x"] + 20), str(w["y"] + 20))
        s.focus("b")
        # What it still had to show from before.
        time.sleep(QUIET_S)

    def apart(id):
        s.side.on(s.window(id), "move", "position", *map(str, s.side.PLACES[f"Window {id}"]))

    # `a` is before `b` in the tree, and `c` after it.
    for id in "ac":
        under_b(id)
        n = len(told(0))
        s.cmd("shown", ids=[id, "b"])
        wait_for(lambda: told(n), 3, 0.02)
        time.sleep(QUIET_S)
        covered = told(n)
        apart(id)
        wait_for(lambda: len(told(n)) > 1, 3, 0.02)
        seen[id] = {"covered": covered, "seen": told(n)[1:], "line": s.said(id, f"line-{id}")}
    judge(f"{at}.shown-in", all(v["covered"] == [["b", True]] and v["seen"] == [[id, True]] for id, v in seen.items()), seen, s)

    s.rest("a", "b", "c")
    n = len(told(0))
    s.cmd("shown", ids=["a", "b"], of="none")
    wait_for(lambda: len(told(n)) > 1, 3, 0.02)
    judge(f"{at}.shown-in.unchanged", sorted(told(n)) == [["a", True], ["b", True]], {"told": told(n)}, s)

    under_b("a")
    n = len(told(0))
    s.cmd("shown", ids=["a"], after=300)
    wait_for(lambda: told(n), 3, 0.02)
    given_up = told(n)
    apart("a")
    s.rest("a")
    judge(f"{at}.shown-in.given-up", given_up == [["a", False]] and told(n) == given_up and s.said("a", "line-a") == "a at 2",
          {"told": told(n), "line": s.said("a", "line-a")}, s)

    under_b("c")
    n = len(told(0))
    s.cmd("shown", ids=["c"])
    time.sleep(QUIET_S)
    waits = told(n) == []
    s.set("a", "b")
    wait_for(lambda: told(n), 3, 0.02)
    judge(f"{at}.shown-in.closed", waits and told(n) == [["c", False]], {"waits": waits, "told": told(n)}, s)


def by_the_mouse(s, at):
    """Our compositor's: what a person does at a window's frame."""
    a, b = s.window("a"), s.window("b")
    of = {i: w["shape"] or {} for i, w in (("a", a), ("b", b))}
    bars = {i: next(([r[1], r[3]] for r in (o.get("drag") or []) if r[0] == "add"), None) for i, o in of.items()}
    judge(f"{at}.shape", all(o.get("radius") for o in of.values()) and all(bars[i] and bars[i][0] == 0 and bars[i][1] == w["size"][0] for i, w in (("a", a), ("b", b))),
          {"radius": [o.get("radius") for o in of.values()], "bars": bars}, s)

    s.focus("b")
    s.side.drag(b["x"] + 300, b["y"] + 12, (-60, 40))
    wait_for(lambda: s.window("b")["x"] != b["x"], 3, 0.02)
    a2, b2 = s.window("a"), s.window("b")
    judge(f"{at}.moved", [b2["x"] - b["x"], b2["y"] - b["y"]] == [-60, 40] and (a2["x"], a2["y"]) == (a["x"], a["y"]), {"b": [b["x"], b["y"], b2["x"], b2["y"]]}, s)

    s.side.pull(b2["x"] + b2["size"][0] - 1, b2["y"] + b2["size"][1] - 1, (50, 30))
    wait_for(lambda: s.events("resized"), 3, 0.02)
    time.sleep(QUIET_S)
    told, size = [[e["id"], e["size"]] for e in s.events("resized")], s.window("b")["size"]
    judge(f"{at}.resized", told == [["b", size]] and size != SIZES["b"] and s.window("a")["size"] == SIZES["a"], {"told": told, "size": size}, s)


def closes(s, at):
    was = s.window("b")["id"]
    s.side.close(s.window("b"))
    gone = s.opened("a")
    time.sleep(QUIET_S)
    judge(f"{at}.close", gone and s.closed() == ["b"] and s.cmd("state")["ids"] == ["a"] and s.alive() and not s.events("closing"),
          {"closed": s.closed(), "windows": sorted(s.windows())}, s)
    s.set("a", "b")
    s.rest("a", "b")
    b = s.window("b")
    judge(f"{at}.again", b and b["id"] != was and b["size"] == SIZES["b"] and s.said("b", "line-b") == "b at 0" and s.said("b", "field") != "kk",
          {"window": b, "line": s.said("b", "line-b")}, s)


def own_first(s, at):
    told = len(s.closed())
    s.side.close(s.window("a"))
    gone = s.opened("b")
    time.sleep(QUIET_S)
    judge(f"{at}.own-first", gone and s.closed()[told:] == ["a"] and s.alive() and not s.events("closing"), {"closed": s.closed()[told:]}, s)

    shown = s.cmd("tick", id="b")
    s.rest("b")
    judge(f"{at}.own-first.goes-on", s.said("b", "line-b") == "b at 1", {"line": s.said("b", "line-b"), "shown_ms": shown.get("ms")}, s)
    s.focus("b")
    keys = len(s.events("key"))
    s.side.key("z")
    heard = wait_for(lambda: s.events("key")[keys:], 3, 0.02)
    judge(f"{at}.own-first.keys", heard and [[e["id"], e["key"]] for e in heard] == [["b", "z"]], {"heard": heard}, s)

    launches = len(s.events("launch"))
    code = activate(KEPT["id"])
    came = wait_for(lambda: len(s.events("launch")) > launches, 5, 0.02)
    front = wait_for(lambda: (s.window("b") or {}).get("focused"), 3, 0.02)
    judge(f"{at}.own-first.launch", code == 0 and came and front and len(s.windows()) == 1, {"status": code, "windows": s.windows()}, s)

    s.set("b", "c")
    s.rest("b", "c")
    c = s.window("c")
    judge(f"{at}.own-first.new-window", c and c["size"] == SIZES["c"] and s.said("c", "line-c") == "c at 0" and s.window("b"), {"windows": s.windows()}, s)

    if s.side.name == "sway":
        try:
            reader = Client(s.a.p.pid)
            line = wait_for(lambda: reader.find("b at 1"), 5, 0.2)
            buttons = [n for n in reader.walk() if n["name"] == "pressed 0"]
            presses = len(s.events("press"))
            for n in buttons:
                reader.call(n["path"], "org.a11y.atspi.Action.DoAction", "0")
            pressed = wait_for(lambda: len(s.events("press")) - presses == 2, 3, 0.05)
            judge(f"{at}.own-first.reader", line and len(buttons) == 2 and pressed and sorted(e["id"] for e in s.events("press")[presses:]) == ["b", "c"],
                  {"line": bool(line), "buttons": len(buttons), "pressed": [e["id"] for e in s.events("press")[presses:]]}, s)
        except (LookupError, RuntimeError) as e:
            judge(f"{at}.own-first.reader", False, {"error": str(e)[:400]}, s)

    s.cmd("work")
    told = len(s.closed())
    s.side.close(s.window("c"))
    went = s.opened("b")
    s.cmd("done")
    judge(f"{at}.own-first.work", went and s.closed()[told:] == ["c"] and any('"close-held"' in l for l in s.trace()) and s.alive(), {"closed": s.closed()[told:]}, s)

    s.side.close(s.window("b"))
    none = wait_for(lambda: not s.windows(), 5, 0.02)
    time.sleep(QUIET_S)
    goes_on = s.alive() and not s.events("closing")
    if goes_on:
        s.set("a")
        s.rest("a")
    judge(f"{at}.own-first.last", none and goes_on and s.window("a") and s.window("a")["size"] == SIZES["a"] and s.said("a", "line-a") == "a at 0",
          {"none": bool(none), "goes_on": goes_on, "windows": s.windows()}, s)


def series(work, side):
    at = f"several.{side.name}"
    # For `.own-first.reader`: a window keeps what it found as it was made.
    assistive(side.name == "sway")
    s = None
    try:
        s = Several(work, side, "series")
        two_windows(s, at)
        input_goes_to_its_window(s, at)
        menu(s, at)
        each_draws_its_own(s, at)
        if side.name == "ours":
            by_the_mouse(s, at)
        closes(s, at)
        own_first(s, at)
    except (InspectError, OSError, RuntimeError, TypeError, KeyError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        assistive(False)
        if s:
            s.stop()


def sign_out(work, side):
    s = Several(work, side, "sign-out", ids="a,b")
    try:
        both = s.opened("a", "b")
        s.side.close(s.window("a"))
        s.opened("b")
        s.a.p.send_signal(signal.SIGTERM)
        code = s.ended()
        reasons = [e["reason"] for e in s.events("closing")]
        judge(f"several.{side.name}.own-first.sign-out", both and code == 0 and reasons == ["ended"], {"status": code, "closing": reasons}, s)
    finally:
        s.stop()


def shown(work, side):
    s = Several(work, side, "shown")
    try:
        shown_in(s, f"several.{side.name}")
    except (InspectError, OSError, RuntimeError, TypeError, KeyError) as e:
        judge(f"several.{side.name}.shown-in.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        s.stop()


def signals(work, side):
    """What a window tells of itself (`windowshown`, `windowfocus`): each its own, and in time."""
    at = f"several.{side.name}.signals"
    s = Several(work, side, "signals")
    told = lambda n=0: [[e["id"], e["kind"]] for e in s.events("signal")[n:]]
    try:
        s.rest("a")
        asked = time.time() * 1000
        s.set("a", "b")
        s.rest("a", "b")
        wait_for(lambda: ["b", "focus"] in told(), 3, 0.02)
        shown = {e["id"]: e for e in s.events("signal", kind="shown")}
        now = time.time() * 1000
        judge(f"{at}.shown", [k for k in told() if k[1] == "shown"] == [["a", "shown"], ["b", "shown"]]
              and shown["a"]["ms"] < asked < shown["b"]["ms"] < now and all(abs(e["at"] - e["ms"]) < 1000 for e in shown.values()), {"told": s.events("signal"), "asked": asked}, s)

        if side.name == "ours":
            # The press on its menu is to reach `a`, which `b` opened over.
            side.apart(s)
            s.focus("b")
            time.sleep(QUIET_S)
        n = len(told())
        s.focus("a")
        wait_for(lambda: ["a", "focus"] in told(n), 3, 0.02)
        time.sleep(QUIET_S)
        moved = told(n)
        n = len(told())
        s.click("a", "menu")
        opened = wait_for(lambda: find(s.tree("a"), "menu-menu"), 3, 0.05)
        time.sleep(QUIET_S)
        s.side.key("Escape")
        wait_for(lambda: not find(s.tree("a"), "menu-menu"), 3, 0.05)
        time.sleep(QUIET_S)
        judge(f"{at}.focus", sorted(moved) == [["a", "focus"], ["b", "blur"]] and opened and told(n) == [], {"moved": moved, "menu_opened": bool(opened), "with_a_menu": told(n)}, s)

        # One whose content comes late, while the others draw.
        s.side.close(s.window("b"))
        s.opened("a")
        n = len(told())
        s.cmd("blank", id="c")
        for _ in range(3):
            s.cmd("tick", id="a")
            time.sleep(QUIET_S / 2)
        early, filled = told(n), time.time() * 1000
        s.cmd("fill", id="c")
        s.opened("a", "c")
        wait_for(lambda: ["c", "focus"] in told(n), 3, 0.02)
        late = [e for e in s.events("signal")[n:] if e["kind"] == "shown"]
        judge(f"{at}.late", not [k for k in early if k[0] == "c"] and [e["id"] for e in late] == ["c"] and late[0]["ms"] > filled, {"before": early, "filled": filled, "after": s.events("signal")[n:]}, s)

        # Another `<Window>` in its place: nothing changes on the screen, and it hears both for itself.
        n, was, before = len(told()), s.window("c")["id"], time.time() * 1000
        s.cmd("swap", id="c")
        wait_for(lambda: len(told(n)) >= 2, 3, 0.02)
        time.sleep(QUIET_S)
        again = s.events("signal")[n:]
        judge(f"{at}.taken-over", sorted(told(n)) == [["c", "focus"], ["c", "shown"]] and all(e["ms"] > before for e in again) and s.window("c")["id"] == was,
              {"told": again, "before": before}, s)
    except (InspectError, TypeError, KeyError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        s.stop()


def handover(work, side):
    """One window goes and another comes in the same commit, while a third is open."""
    at = f"several.{side.name}.handover"
    s = Several(work, side, "handover", ids="a,c")
    names = lambda: "".join(sorted(t.removeprefix("Window ") for t in s.windows()))
    stay = lambda ids, blank: s.cmd("set", ids=list(ids), blank=list(blank))

    def seen_for(seconds):
        """The names on the screen, each time they changed, for so long."""
        out, end = [], time.monotonic() + seconds
        while time.monotonic() < end:
            now = names()
            if not out or out[-1] != now:
                out.append(now)
        return out

    def back():
        s.set("a", "c")
        s.rest("a", "c")

    try:
        s.opened("a", "c")
        s.rest("a", "c")
        stay("bc", "b")
        s.cmd("tick", id="c")
        waiting = seen_for(0.25)
        s.cmd("fill", id="b")
        filled = time.monotonic()
        went = s.opened("b", "c")
        took = time.monotonic() - filled
        judge(f"{at}.waits", waiting == ["ac"] and went and took < 0.25 and not s.closed(), {"while_empty": waiting, "gone_after_s": round(took, 3), "told": s.closed()}, s)

        back()
        asked = time.monotonic()
        stay("bc", "b")
        gone = wait_for(lambda: names() == "c", 3, 0.01)
        took = time.monotonic() - asked
        judge(f"{at}.bound", gone and 0.45 < took < 1, {"gone_after_s": round(took, 3)}, s)

        back()
        stay("bc", "b")
        time.sleep(0.1)
        stay("dc", "d")
        first = seen_for(0.05)
        s.cmd("swap", id="d", blank=["d"])
        again = seen_for(0.05)
        s.cmd("fill", id="d")
        went = s.opened("d", "c")
        judge(f"{at}.replaced", first == again == ["ac"] and went, {"before": [first, again], "after": names()}, s)

        back()
        stay("bc", "b")
        time.sleep(0.1)
        asked = time.monotonic()
        s.cmd("set", ids=["c"])
        gone = wait_for(lambda: names() == "c", 3, 0.01)
        took = time.monotonic() - asked
        judge(f"{at}.taken-away", gone and took < 0.3, {"gone_after_s": round(took, 3)}, s)

        back()
        s.focus("a")
        stay("bc", "b")
        keys = len(s.events("key"))
        s.side.key("z")
        time.sleep(0.1)
        told = len(s.closed())
        here = names()
        s.side.close(s.window("a"))
        asked = time.monotonic()
        gone = wait_for(lambda: names() == "c", 3, 0.01)
        took = time.monotonic() - asked
        judge(f"{at}.keys", here == "ac" and len(s.events("key")) == keys, {"windows": here, "heard": s.events("key")[keys:]}, s)
        judge(f"{at}.closed", gone and took < 0.25 and len(s.closed()) == told and s.alive(), {"gone_after_s": round(took, 3), "told": s.closed()[told:]}, s)

        s.cmd("fill", id="b")
        back()
        s.cmd("work")
        s.cmd("heir", id="b")
        told = len(s.closed())
        s.side.close(s.window("a"))
        looks = seen_for(0.7)
        s.cmd("done")
        judge(f"{at}.held", looks and looks[0] == "ac" and looks[-1] == "bc" and all("a" in l or "b" in l for l in looks) and s.closed()[told:] == ["a"], {"looks": looks}, s)

        held = lambda: sum('"close-held"' in l for l in open(s.a.err_path, errors="replace"))
        s.cmd("work", id="b")
        before = held()
        s.side.close(s.window("c"))
        s.opened("b")
        of_c = held() - before
        s.set("b", "c")
        s.side.close(s.window("b"))
        s.opened("c")
        of_b = held() - before - of_c
        s.cmd("done")
        judge(f"several.{side.name}.work.of-another", (of_c, of_b) == (0, 1), {"held": {"c": of_c, "b": of_b}}, s)
    except (InspectError, TypeError, KeyError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        s.stop()


def comes_forward(work, side):
    """On ours: the other has no word for who the person asked for."""
    if side.name != "ours":
        return
    at = "several.ours"
    other = Several(work, side, "asker", kit=ASKER, ids="other", n=1)
    # At the bottom left, where no window of the app's covers its corner.
    w = other.window("other")
    side.drag(w["x"] + 100, w["y"] + 12, (10 - w["x"], 410 - w["y"]))
    folders, s = os.path.join(work, "folders"), None
    os.makedirs(folders)
    try:
        s = Several(work, side, "launched", ids="a,b")
        s.rest("a", "b")
        other.rest("other")

        def state():
            """The window in front, those with the keyboard, and those that ask for attention."""
            ws = [w for w in ask(side.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
            name = lambda w: w["title"].removeprefix("Window ")
            return {"front": name(ws[-1]) if ws else None, "keyboard": [name(w) for w in ws if w["focused"]], "attention": sorted(name(w) for w in ws if w["attention"])}

        def is_at(id):
            now = state()
            return now["front"] == id and now["keyboard"] == [id]

        def away():
            """The person goes to the other app's window, by a press in its corner."""
            side.focus(other.window("other"))
            w = other.window("other")
            side.click(w["x"] + 12, w["y"] + w["size"][1] - 12)
            return wait_for(lambda: is_at("other"), 3, 0.02)

        def launch(name, **plan):
            """The person's press there opens the folder `name` with the app: when, by our clock."""
            path = os.path.join(folders, name)
            os.makedirs(path, exist_ok=True)
            s.cmd("plan", of=name, **plan)
            before = len(s.events("launch"))
            token = ask(side.ctl, {"cmd": "test_token"})["token"]
            subprocess.run(["gdbus", "call", "--session", "--dest", KEPT["id"], "--object-path", "/" + KEPT["id"].replace(".", "/"), "--method",
                            "org.freedesktop.Application.Open", f"['file://{path}']", f"{{'activation-token': <'{token}'>}}"], capture_output=True, timeout=15)
            at = time.monotonic()
            return bool(wait_for(lambda: len(s.events("launch")) > before, 5, 0.005)), at

        def judge_front(name, id, ready, arrived, attention=()):
            came = wait_for(lambda: is_at(id), 3, 0.01)
            time.sleep(QUIET_S)
            now = state()
            judge(f"{at}.{name}", ready and arrived and came and now == {"front": id, "keyboard": [id], "attention": list(attention)}, {"ready": bool(ready), "arrived": arrived, "state": now, "wanted": id}, s)

        s.focus("a")
        s.focus("b")
        judge_front("launch.nothing", "b", away(), launch("nothing")[0])
        judge_front("launch.named", "a", away(), launch("named", to="a")[0])
        judge_front("launch.opened", "c", away(), launch("opened", ids=["a", "b", "c"])[0])
        judge_front("launch.refused", "other", away(), launch("refused", to=False)[0])

        ready = away()
        arrived, since = launch("slow", ids=["a", "b", "c", "d"], to="d", after=300)
        stayed = True
        while time.monotonic() - since < 0.2:
            stayed = stayed and is_at("other")
            time.sleep(0.02)
        judge_front("launch.slow", "d", ready and stayed, arrived)

        ready = away()
        arrived, since = launch("too-slow", ids=["a", "b", "c", "d", "e"], to="e", after=1500)
        came = wait_for(lambda: is_at("d"), 1.4, 0.01)
        took = round((time.monotonic() - since) * 1000)
        judge_front("launch.too-slow", "e", ready and came and 350 <= took <= 1200, arrived)
        print(f"INFO {at}.launch.too-slow: the one used last after {took} ms", flush=True)

        # Two at once, and one refused between them: each answer is its own launch's, the first's comes last.
        for n in range(3):
            time.sleep(0.6 if n else 0)  # A machine too slow for it: once more, after the last answer.
            ready = away()
            arrived, since = launch(f"first-{n}", to="a", after=450)
            refused, _ = launch(f"between-{n}", to=False)
            second, at_ = launch(f"second-{n}", to="b")
            if at_ - since < 0.35:
                break
        came = wait_for(lambda: is_at("b"), 0.45 - (at_ - since), 0.01)
        judge_front("launch.two-at-once", "a", ready and came and refused and second, arrived)

        s.cmd("set", ids=["a", "b"])
        wait_for(lambda: not s.window("e"), 3, 0.02)
        s.focus("b")
        s.rest("b")
        # In its corner: `a` lies over the rest of it.
        w = s.window("b")
        side.click(w["x"] + w["size"][0] - 12, w["y"] + w["size"][1] - 12)
        wait_for(lambda: is_at("b"), 3, 0.02)
        judge_front("bring.pressed", "a", s.cmd("bring", id="a").get("isOpen"), True)
        judge_front("bring.again", "b", s.cmd("bring", id="b").get("isOpen"), True)
        def order():
            return [w["title"].removeprefix("Window ") for w in ask(side.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

        def press(id):
            """The person's press in the window's bottom right corner, which none of the others covers."""
            w = s.window(id)
            side.click(w["x"] + w["size"][0] - 12, w["y"] + w["size"][1] - 12)

        def judge_order(name, ids):
            """`ids`, back to front, asked for in one go."""
            ready = s.cmd("bring", ids=ids).get("isOpen")
            came = wait_for(lambda: order()[-len(ids):] == ids and is_at(ids[-1]), 3, 0.01)
            time.sleep(1)  # Nothing turns it again.
            seen = {"ready": bool(ready), "order": order(), "state": state(), "wanted": ids}
            judge(f"{at}.{name}", ready and came and seen["order"][-len(ids):] == ids and seen["state"]["keyboard"] == [ids[-1]], seen, s)

        press("b")
        s.rest("a", "b")
        judge_order("bring.order", ["a", "b"])
        judge_order("bring.order.no-press", ["a", "b"])

        def tokens():
            return sum("get_activation_token" in l for l in open(s.a.err_path, errors="replace"))

        press("b")
        time.sleep(QUIET_S)
        before = tokens()
        s.cmd("bring", id="b")
        time.sleep(QUIET_S)
        judge(f"{at}.bring.front", is_at("b") and tokens() == before, {"tokens": [before, tokens()], "state": state()}, s)

        s.set("a", "b", "c")
        s.rest("a", "b", "c")
        judge_order("bring.order.three.back", ["c", "b", "a"])
        press("a")
        judge_order("bring.order.three", ["b", "c", "a"])
        judge_order("bring.order.three.back-again", ["a", "c", "b"])

        def told(ids):
            """The window that the app was last told has the keyboard, and what each was told last."""
            signals = [e for e in s.events("signal") if e["kind"] in ("focus", "blur")]
            last = [e["id"] for e in signals if e["kind"] == "focus"][-1:]
            return last, {i: ([e["kind"] for e in signals if e["id"] == i] or ["blur"])[-1] for i in ids}

        # One forward and then the other, over and over: a window's word that it had the keyboard for a
        # moment in between comes with its next frame, long after, and counts for nothing (T3057).
        s.set("a", "b")
        s.rest("a", "b")
        wrong = []
        for n in range(12):
            front, behind = ("a", "b") if n % 4 < 2 else ("b", "a")
            s.focus(front)
            wait_for(lambda: is_at(front), 3, 0.01)
            time.sleep(QUIET_S)
            # Both in one go: the one behind has the keyboard for a moment.
            s.cmd("bring", ids=[behind, front])
            came = wait_for(lambda: is_at(front), 3, 0.01)
            time.sleep(QUIET_S)
            want = ([front], {behind: "blur", front: "focus"})
            if not came or told([behind, front]) != want:
                wrong.append({"round": n, "front": front, "told": told([behind, front]), "state": state()})
        judge(f"{at}.bring.told", not wrong, {"wrong": wrong[:3]}, s)

        # The keyboard goes back and forth with nothing pressed in either window: each field takes
        # what is typed at once, and the app is told of the one that has it.
        side.apart(s)
        for id in ("a", "b"):
            s.focus(id)
            wait_for(lambda: is_at(id), 3, 0.01)
            s.click(id, "field")
            wait_for(lambda: "focused" in (find(s.tree(id), "field") or {}).get("states", []), 3, 0.02)
        before = {i: s.said(i, "field") for i in "ab"}
        heard = []
        for id in "abab":
            s.focus(id)
            wait_for(lambda: is_at(id), 3, 0.01)
            s.side.key("k")
            time.sleep(QUIET_S)
            heard.append(told("ab")[0] == [id])
        typed = {i: s.said(i, "field") or "" for i in "ab"}
        nodes = {i: {k: v for k, v in (find(s.tree(i), "field") or {}).items() if k in ("value", "label", "states", "bounds")} for i in "ab"}
        judge(f"{at}.bring.typed", all(heard) and typed == {i: "kk" for i in "ab"}, {"before": before, "after": typed, "told": heard, "fields": nodes, "windows": s.windows()}, s)
        # As the checks below have them.
        s.set("a", "b", "c")
        s.rest("a", "b", "c")
        s.set("a", "b")
        s.cmd("bring", ids=["b", "a"])
        wait_for(lambda: is_at("a"), 3, 0.02)
        ready = away()
        judge_front("bring.elsewhere", "other", ready and s.cmd("bring", id="b").get("isOpen") and not s.cmd("bring", id="gone").get("isOpen"), True, attention=["b"])
    finally:
        other.stop()
        if s:
            s.stop()


def dialog(work, side):
    at = f"several.{side.name}.dialog"
    s = Several(work, side, "dialog", ids="", args=("--windowless",))
    try:
        none = not s.windows()
        s.set("b")
        alone = s.window("b")
        s.set("b", "a")
        s.rest("b", "a")
        beside = s.window("a")
        s.side.close(s.window("b"))
        left = s.opened("a")
        s.cmd("tick", id="a")
        s.rest("a")
        judge(f"{at}.no-window", none and alone and alone["size"] == SIZES["b"] and beside and beside["size"] == SIZES["a"] and left and s.closed() == ["b"]
              and s.said("a", "line-a") == "a at 1", {"alone": alone, "beside": beside, "left": sorted(s.windows())}, s)
        s.side.close(s.window("a"))
        wait_for(lambda: not s.windows(), 5, 0.02)
        s.set("b")
        s.side.close(s.window("b"))
        gone = wait_for(lambda: not s.windows(), 5, 0.02)
        time.sleep(QUIET_S)
        judge(f"{at}.alone", gone and s.closed() == ["b", "a", "b"] and s.alive() and not s.events("closing"), {"closed": s.closed()}, s)
    finally:
        s.stop()


def material(work, side):
    at = f"several.{side.name}.material"
    s = Several(work, side, "material", ids="a,b", env={"SEVERAL_LAYOUT": "unified"})

    def told(id):
        m = s.a.inspect.call("window", surface=id).get("material") or {}
        w = s.window(id)
        # In the middle of its bar, over the title. The desktop: at the top, clear of the screen's
        # corner, which is black (T431).
        x, y = int(w["x"] + w["size"][0] / 2), int(w["y"]) + 3
        rows = png_rows(ask(side.ctl, {"cmd": "picture"})["png"], y + 1)
        return {"rects": m.get("rects"), "drawn": m.get("drawn"), "fill": m.get("fill"), "seen": list(rows[y][x * 4:x * 4 + 3]), "desktop": list(rows[0][400:403])}

    def comes(is_on, *ids):
        """What each is told and shows, once all have the blur or none: the opaque fill as it is, or
        what is behind through the tint, neither that fill nor the bare desktop."""
        def is_so(id, t):
            fill = [int((t["fill"] or "#000000")[i:i + 2], 16) for i in (1, 3, 5)]
            is_near = lambda color: max(abs(p - q) for p, q in zip(t["seen"], color)) <= 1
            is_seen = not is_near(fill) and not is_near(t["desktop"]) if is_on else is_near(fill)
            return t["rects"] == [[0, 0, *SIZES[id], 0]] and t["drawn"] is is_on and t["fill"].endswith("ff") is (not is_on) and is_seen

        def now():
            all_ = {id: told(id) for id in ids}
            return all_ if all(is_so(id, t) for id, t in all_.items()) else None
        got = wait_for(now, 5, 0.05)
        return bool(got), got or {id: told(id) for id in ids}

    def turned(*ids):
        """The blur off, and on again."""
        seen = []
        for is_on in (False, True):
            ask(side.ctl, {"cmd": "set_material", "on": is_on})
            seen.append(comes(is_on, *ids))
        return all(ok for ok, _ in seen), [t for _, t in seen]

    def threads():
        return sum(name.strip() == "kit-material" for name in of_threads(s.a.p.pid, "comm").values())

    def objects():
        """The compositor's: how many were asked for a surface, and how many let go."""
        asked = [(kind, what) for kind, _, what, _ in s.asked()]
        return [asked.count(("rouge_material_manager_v1", "get_material")), asked.count(("rouge_material_v1", "destroy"))]

    try:
        s.opened("a", "b")
        side.apart(s)
        s.rest("a", "b")
        first, both = comes(True, "a", "b")
        follow, then = turned("a", "b")
        judge(at, first and follow and threads() == 1, {"opened": both, "off_and_on": then, "threads": threads()}, s)

        side.close(s.window("b"))
        s.opened("a")
        follow, then = turned("a")
        judge(f"{at}.closed", follow and threads() == 1 and s.alive(), {"off_and_on": then, "threads": threads()}, s)

        side.close(s.window("a"))
        gone = wait_for(lambda: not s.windows(), 5, 0.02)
        time.sleep(QUIET_S)
        made, let_go = objects()
        for is_on in (False, True):
            ask(side.ctl, {"cmd": "set_material", "on": is_on})
            time.sleep(QUIET_S)
        judge(f"{at}.none", gone and s.alive() and made == let_go == 2 and threads() == 1, {"made_and_let_go": [made, let_go], "threads": threads()}, s)

        s.set("a")
        s.rest("a")
        first, one = comes(True, "a")
        follow, then = turned("a")
        judge(f"{at}.again", first and follow and threads() == 1, {"opened": one, "off_and_on": then, "threads": threads()}, s)
    finally:
        ask(side.ctl, {"cmd": "set_material", "on": True})
        s.stop()


def spelling(work, side):
    """The same two fields in each of two windows: a word is marked, and one is corrected, where it was
    typed."""
    at = f"several.{side.name}.spelling"
    s = Several(work, side, "spelling", env={**SPELLING, "SEVERAL_OWN": "1"})

    def types(id, field, text, every=0):
        s.focus(id)
        s.click(id, field)
        for c in text:
            s.side.key(c)
            time.sleep(every)

    # As a person types: the lists are loaded from the first focus of a field that corrects, and a word that
    # ends before they are there stays as it is (autocorrect.rs).
    slips = lambda id: types(id, "prose", "becasue ", every=0.06)

    marks = lambda id: [w for n in walk(find(s.tree(id), "field") or {}) for w in n.get("misspelled", [])]
    marked = lambda want: bool(wait_for(lambda: {i: marks(i) for i in want} == want, 10, 0.05))
    texts = lambda: {i: [s.said(i, "field"), s.said(i, "prose")] for i in "ab"}
    try:
        s.set("a", "b")
        if side.name == "ours":
            side.apart(s)
        s.rest("a", "b")
        types("b", "field", "wrnog ")
        first = marked({"a": [], "b": ["wrnog"]})
        types("a", "field", "right ")
        time.sleep(QUIET_S)
        second = {i: marks(i) for i in "ab"}
        judge(f"{at}.marks", first and second == {"a": [], "b": ["wrnog"]}, {"in b alone": first, "then": second, "texts": texts()}, s)

        s.focus("b")
        s.click("b", "field")
        s.rest("a", "b")
        time.sleep(QUIET_S)
        before = {i: s.frames(i) for i in "ab"}
        for c in "wrnog ":
            side.key(c)
        both = marked({"b": ["wrnog", "wrnog"]})
        drawn = {i: s.frames(i) - before[i] for i in "ab"}
        judge(f"{at}.frames", both and drawn["a"] == 0 and drawn["b"] > 0, {"drawn": drawn, "marked": marks("b")}, s)

        slips("b")
        in_b = wait_for(lambda: s.said("b", "prose") == "because ", 3, 0.05)
        after_b = texts()
        slips("a")
        in_a = wait_for(lambda: s.said("a", "prose") == "because ", 3, 0.05)
        judge(f"{at}.corrects", in_b and in_a and after_b["a"][1] != "because " and texts()["b"][1] == "because ", {"after b": after_b, "after a": texts()}, s)

        side.close(s.window("b"))
        s.opened("a")
        slips("a")
        types("a", "field", "wrnog ")
        goes_on = marked({"a": ["wrnog"]})
        judge(f"{at}.other-closed", goes_on and s.said("a", "prose") == "because because ", {"prose": s.said("a", "prose"), "marked": marks("a")}, s)
    except (InspectError, TypeError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        s.stop()


def drags(work, side):
    """A knob of the same name in each of two windows, dragged in one."""
    at = f"several.{side.name}.drag"
    s = Several(work, side, "drag", env={"SEVERAL_OWN": "1"})
    knob = lambda id: s.a.inspect.drawn("knob", surface=id)
    left = lambda id: round(knob(id)["bounds"][0])
    held = lambda id: knob(id).get("dragging", {}).get("held")

    def takes(id):
        """Holds the knob of that window; what moves it on by so many points, and what lets it go."""
        s.focus(id)
        w, b = s.window(id), knob(id)["bounds"]
        x, y = w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2
        now = [x]
        side.press(x, y)

        def on(by):
            for _ in range(by // 6):
                now[0] += 6
                side.move(now[0], y)
                time.sleep(0.02)
        return on, lambda: side.release(now[0], y)

    told = lambda since: s.events("drag")[since:]
    ended = lambda id, since: wait_for(lambda: [e for e in told(since) if e["id"] == id and e["phase"] == "up"], 3, 0.02)
    try:
        s.set("a", "b")
        if side.name == "ours":
            side.apart(s)
        s.rest("a", "b")
        start = {i: left(i) for i in "ab"}
        on, let_go = takes("b")
        time.sleep(QUIET_S)
        drawn = s.frames("a")
        on(30)
        time.sleep(0.1)
        drawn = s.frames("a") - drawn
        s.cmd("tick", id="a")
        on(30)
        time.sleep(0.1)
        during = {i: [left(i) - start[i], held(i)] for i in "ab"}
        let_go()
        up = ended("b", 0)
        s.rest("a", "b")
        after = {i: [left(i) - start[i], held(i)] for i in "ab"}
        seen = {"a drew": drawn, "during": during, "after": after, "told": sorted({(e["id"], e["phase"]) for e in told(0)}), "up": up}
        judge(f"{at}.own", drawn == 0 and during == {"a": [0, False], "b": [60, True]} and after == {"a": [0, False], "b": [60, False]}
              and {e["id"] for e in told(0)} == {"b"} and up and up[0]["x"] == 60 and not up[0]["isCanceled"] and s.said("a", "line-a") == "a at 1", seen, s)

        n = len(told(0))
        on, let_go = takes("b")
        on(12)
        side.close(s.window("a"))
        gone = s.opened("b")
        on(24)
        let_go()
        up = ended("b", n)
        s.rest("b")
        judge(f"{at}.other-closes", gone and up and up[0]["x"] == 96 and not up[0]["isCanceled"] and left("b") - start["b"] == 96 and not held("b"),
              {"up": up, "left": left("b") - start["b"], "held": held("b")}, s)

        s.set("a", "b")
        if side.name == "ours":
            side.apart(s)
        s.rest("a", "b")
        on, let_go = takes("b")
        on(12)
        s.set("a")
        on(12)
        let_go()
        n = len(told(0))
        on, let_go = takes("a")
        on(48)
        let_go()
        up = ended("a", n)
        s.rest("a")
        judge(f"{at}.its-own-goes", up and up[0]["x"] == 48 and not up[0]["isCanceled"] and {e["id"] for e in told(n)} == {"a"} and left("a") - start["a"] == 48 and not held("a"),
              {"up": up, "told": told(n)[-3:], "left": left("a") - start["a"]}, s)
    except (InspectError, TypeError, KeyError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        s.stop()


def plain(work, side):
    """An app that ends with its last window."""
    at = f"several.{side.name}.plain"
    s = Several(work, side, "plain", kit=PLAIN, ids="a,b")
    try:
        both = s.opened("a", "b")
        if side.name == "ours":
            # After a press, the window asked forward is shown once the desktop has answered for the
            # press. Taken away in between, it stays away (T3057).
            side.apart(s)
            w = s.window("b")
            side.click(w["x"] + w["size"][0] - 12, w["y"] + w["size"][1] - 12)
            wait_for(lambda: (s.window("b") or {}).get("focused"), 3, 0.02)
            # The desktop stands still until the window is gone, so that its answer comes after.
            side.comp.send_signal(signal.SIGSTOP)
            try:
                s.cmd("bring-close", id="a", ids=["b"])
                time.sleep(1)
            finally:
                side.comp.send_signal(signal.SIGCONT)
            gone = s.opened("b")
            time.sleep(1)
            judge(f"{at}.bring-then-close", gone and sorted(s.windows()) == ["Window b"] and s.alive(), {"windows": s.windows()}, s)
            s.set("a", "b")
            s.rest("a", "b")
        s.side.close(s.window("a"))
        left = s.opened("b")
        time.sleep(QUIET_S)
        judge(f"{at}.first-closed", both and left and s.closed() == ["a"] and s.alive() and not s.events("closing"), {"closed": s.closed()}, s)
        was = s.window("b")["id"]
        s.cmd("set", ids=[])
        time.sleep(QUIET_S)
        kept = s.windows()
        s.set("c")
        s.rest("c")
        judge(f"{at}.taken-away", [w["id"] for w in kept.values()] == [was] and s.window("c") and s.window("c")["id"] == was and s.said("c", "line-c") == "c at 0",
              {"kept": kept, "after": s.windows()}, s)
        s.side.close(s.window("c"))
        code = s.ended()
        reasons = [e["reason"] for e in s.events("closing")]
        judge(f"{at}.last", code == 0 and reasons == ["closed"], {"status": code, "closing": reasons}, s)
    except (InspectError, TypeError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        s.stop()


def come_and_go(s):
    """390 windows, each in the place of the one before: nothing is kept of them. By what the allocator has in
    use, as what the process holds moves by whole pools. The first reading is at the 70th, as 3 to 5 MB fill
    once until then and no more after. One reading alone is up to 1.8 MB off on x86_64, so it is the slope of
    the line through nine of them: -6 to 5 KB a window in 36 runs where nothing was kept (T1752)."""
    at, after = range(70, 391, 40), []
    for n in range(1, at[-1] + 1):
        s.set("b", f"x{n % 2}")
        if n in at:
            s.rest("b")
            after.append(s.a.inspect.call("memory", trim=True)["malloc"]["in_use"])
    a_window_kb = round(statistics.linear_regression(at, after).slope / 1024, 1)
    judge("several.sway.come-and-go", a_window_kb < 10, {"a_window_leaves_kb": a_window_kb, "in_use": after}, s)


def cost(work, side):
    """What a second and a third take, and what the first leaves, in an app of each kind."""
    seen = {}
    for name, kit in (("kept", KEPT), ("plain", PLAIN)):
        s = Several(work, side, f"cost-{name}", kit=kit)
        try:
            mb = lambda: round(s.private_kb() / 1024, 1)
            s.rest("a")
            time.sleep(QUIET_S)
            memory, ms = [mb()], []
            for ids in ("ab", "abc"):
                ms.append(s.set(*ids).get("ms"))
                s.rest(*ids)
                time.sleep(QUIET_S)
                memory.append(mb())
            s.side.close(s.window("a"))
            s.opened("b", "c")
            time.sleep(1)
            seen[name] = {"mb": memory, "ms": ms, "first_closed_mb": mb()}
            if name == "kept":
                come_and_go(s)
        finally:
            s.stop()
    # Room for a loaded runner: 25 ms and 1 to 11 MB a window were read there (docs/ci.md).
    ok = all(max(r["ms"]) < 150 and r["mb"][2] - r["mb"][0] < 40 for r in seen.values())
    judge("several.sway.cost", ok, seen)


def run(work, side):
    series(work, side)
    held_order(work, side)
    sign_out(work, side)
    signals(work, side)
    handover(work, side)
    comes_forward(work, side)
    dialog(work, side)
    spelling(work, side)
    drags(work, side)
    plain(work, side)


def main():
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="sw-", dir=os.path.join(KIT, "build")) as work:
        run(work, Sway())
        shown(work, Sway())
        cost(work, Sway())
        if os.access(COMPOSITOR, os.X_OK):
            side = Ours(work)
            try:
                run(work, side)
                material(work, side)
            finally:
                side.end()
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("several.ours", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED several.ours: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
