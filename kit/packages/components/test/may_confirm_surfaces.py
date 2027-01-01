#!/usr/bin/env python3
"""A press that confirms, on a shell surface (T2956; docs/app-structure.md, "A press that confirms"): the
window's rules (may_confirm.py) hold on a surface that takes the keyboard, on sway and on our compositor.
The app is test/app/confirmSurfaces.tsx: `ask` has the keyboard while it is shown, `tap` when pressed,
`mute` never, `thief` takes it from another. `SIDE` is `sway` or `ours`.

- `surfaces.SIDE.return`: Return pressed again and again from when `ask` is mounted confirms only half a
  second on, and then it does. `.held`: a Return held over that confirms nothing, the next does.
- `.pointer`: the same for a button pressed at once and let go late; quick presses get through.
- `.late-content`: a surface long there with nothing in it, then given its content: early again, to
  Return (`ask`) and to assistive technology (`tap`, which has no keyboard, so only this rule holds it).
  `.taken-over`: another element of the same name: early again, the same way.
- `.keyboard`: `ask`, given the keyboard back: Return at once does not confirm, later it does.
- `.assistive`: assistive technology's press confirms, and not at once.
- `.repeats`: a held key that comes again confirms once. `.menu` (sway): a choice in a menu
  confirms. (On our compositor this check did not get a menu of the surface open, with or without the
  rules above.)
- `.first-click`: a click on `tap`, which does not have the keyboard, gives it that and does not confirm,
  however long the pointer has been there; the next one does. (A window's first click acts on our
  compositor, which sends it before the keyboard; to a surface it gives the keyboard first.)
- `.shown-again` (sway): a surface whose display went and that is shown on the main one: early again.
- `.inside`: a `<Dialog isUnasked>` that opens in a surface long there: its button takes a press, by
  Return and by assistive technology, only half a second on.
- `.waited` (sway): one that was not shown, as its display was not there, confirms once it is there and
  shown, and not at once.
- `.never`: nothing confirms on `mute`, however long it has been there.

Linux, in the shard's sway session, after building test/app/confirmSurfaces.tsx:

    python3 packages/components/test/may_confirm_surfaces.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, sys, tempfile, time, types

from may_confirm import ESCAPE, HALF_MS, RETURN, SETTLED_S, Y, Person  # noqa: E402
from several_windows import COMPOSITOR, KIT, Client, InspectError, assistive, check, failures, find, judge, line_call, wait_for  # noqa: E402
import compositor  # noqa: E402
from kitapp import CLI, NODE, App, Inspect  # noqa: E402
from shell import sway  # noqa: E402

BUNDLE = os.path.join(KIT, "packages", "components", "test", "app", "dist", "confirmSurfaces.mjs")
# The React commit comes before the frame: a loaded runner may show it this much later.
LATE_MS = 700
SIZE = (1280, 720)
# A time of the app's, in whole ms, against one of the backend's.
ROUND_MS = 2
# No surface's box is here.
AWAY = (1100, 650)


class Surfaces:
    """The app, started on one side."""

    def __init__(self, work, side):
        self.name = side
        where = os.path.join(work, side)
        os.mkdir(where)
        self.out, self.sock = os.path.join(where, "events.jsonl"), os.path.join(where, "app.sock")
        env = {"KIT_SHELL": "1", "KIT_TRACE_WINDOW": "1", "CONFIRM_OUT": self.out, "CONFIRM_SOCK": self.sock}
        if side == "ours":
            insp = os.path.join(where, "inspect.sock")
            self.comp, self.log, self.err_path, self.ctl = compositor.start(1, work, "confirm", f"{NODE} {CLI} start --bundle {BUNDLE}", {**env, "KIT_INSPECT": insp}, size=SIZE)
            self.app, self.inspect = None, Inspect(insp)
        else:
            self.app = App(bundle=BUNDLE, painter="cpu", cwd=where, env=env)
            self.err_path, self.inspect = self.app.err_path, self.app.inspect
        if not wait_for(lambda: os.path.exists(self.sock), 40, 0.02):
            raise RuntimeError("the app did not start: " + open(self.err_path, errors="replace").read()[-1500:])
        self.pid = self.cmd("pid")["pid"]

    def cmd(self, cmd, **more):
        return line_call(self.sock, {"cmd": cmd, **more}, 10)

    def events(self, event, /, **want):
        try:
            all_ = [json.loads(l) for l in open(self.out).read().splitlines() if l.endswith("}")]
        except OSError:
            return []
        return [e for e in all_ if e["event"] == event and all(e.get(k) == v for k, v in want.items())]

    def node(self, surface, id):
        try:
            return find(self.inspect.call("tree", surface=surface), id)
        except (InspectError, OSError):
            return None

    def at(self, surface, id):
        n = wait_for(lambda: (lambda n: n if n and n["bounds"][2] > 0 else None)(self.node(surface, id)), 10, 0.05)
        b = n["bounds"]
        return b[0] + b[2] / 2, b[1] + b[3] / 2

    def trace(self):
        return [l for l in open(self.err_path, errors="replace").read().splitlines() if not re.match(r"\[ *\d+[.:]\d+", l)][-25:]

    def stop(self):
        if self.app:
            self.app.stop()
        else:
            compositor.stop(self.comp, self.log, self.err_path, "may-confirm-surfaces.log")


class Surface:
    def __init__(self, s, name):
        self.s, self.name = s, name

    def since(self):
        """When its box was last mounted, or when it was last told that it has the keyboard."""
        times = [e["at"] for e in self.s.events("mounted", name=self.name)[-1:]]
        times += [e["ms"] for e in self.s.events("signal", name=self.name, kind="focus")[-1:]]
        return max(times or [float("nan")])

    def answers(self, n=0):
        return self.s.events("confirm", name=self.name)[n:]

    def comes(self, act):
        """Does `act`, which brings its box: returns once it is mounted, with the number of answers so far."""
        n, mounted = len(self.answers()), len(self.s.events("mounted", name=self.name))
        act()
        if not wait_for(lambda: len(self.s.events("mounted", name=self.name)) > mounted, 5, 0.005):
            raise RuntimeError(f"{self.name} did not come")
        return n

    def alone(self):
        self.s.cmd("set", names=[])
        time.sleep(0.3)
        return self.comes(lambda: self.s.cmd("set", names=[self.name]))

    def ready(self, at=None):
        """Alone, and as soon as a device's input reaches it: once it has the keyboard, and with the pointer,
        which was at `at`, told that it is on it (a compositor says that as the pointer moves)."""
        told = len(self.s.events("signal", name=self.name, kind="focus"))
        n = self.alone()
        wait_for(lambda: len(self.s.events("signal", name=self.name, kind="focus")) > told, 3, 0.005)
        # The part that takes the pointer is told with a frame, which may come after the keyboard.
        time.sleep(0.15)
        if at:
            p, (x, y) = at
            p.move((x + 1, y))
            p.move((x, y))
        return n

    def settled(self):
        time.sleep(max(0, SETTLED_S - (time.time() - self.since() / 1000)))


def seen(q, answers, since=None):
    since = since or q.since()
    return [[round(e["at"] - since), e["by"], e["isConfirmed"]] for e in answers]


def heard(q, n, count, timeout=2):
    wait_for(lambda: len(q.answers(n)) >= count, timeout, 0.01)
    return q.answers(n)


def pressed_on(q, press, n, since=None):
    """`press` every 60 ms until one confirms: whether that was the first that could, and not the first."""
    end = time.time() + 4
    while time.time() < end and not any(e["isConfirmed"] for e in q.answers(n)):
        press()
        time.sleep(0.06)
    time.sleep(0.2)
    answers = q.answers(n)
    first = next((i for i, e in enumerate(answers) if e["isConfirmed"]), None)
    since = since or q.since()
    ok = first is not None and first > 0 and answers[first]["at"] - since >= HALF_MS - ROUND_MS and all(e["at"] - since < HALF_MS + LATE_MS for e in answers[:first])
    return answers, bool(ok)


def saver(s, q, reader):
    """Assistive technology's press of the surface's Save."""
    name = f"Save {q.name}"
    path = wait_for(lambda: next((w["path"] for w in reader.walk() if w["name"] == name), None), 10, 0.1)
    if not path:
        raise RuntimeError(f"assistive technology finds no {name}")
    return lambda: reader.call(path, "org.a11y.atspi.Action.DoAction", "0")


def at_once(s, p, q, how, act):
    """`act` brings `q`'s box: the answers to `how`, tried from then on."""
    began = time.time() * 1000
    n = q.comes(act)
    if how == "return":
        return began, pressed_on(q, lambda: p.key(RETURN), n)
    reader = Client(s.pid)
    press = saver(s, q, reader)
    return began, pressed_on(q, press, n)


def appearing(s, p, at):
    q = Surface(s, "ask")
    n = q.alone()
    answers, ok = pressed_on(q, lambda: p.key(RETURN), n)
    judge(f"{at}.return", ok, {"answers": seen(q, answers)}, s)

    n = q.ready()
    p.key(RETURN, "press")
    time.sleep(1)
    p.key(RETURN, "release")
    held = heard(q, n, 1)
    time.sleep(0.2)
    held = q.answers(n)
    p.key(RETURN)
    then = heard(q, n + len(held), 1)
    judge(f"{at}.held", bool(held) and not any(e["isConfirmed"] for e in held) and [e["isConfirmed"] for e in then] == [True], {"held": seen(q, held), "then": seen(q, then)}, s)

    q.alone()
    save = s.at("ask", "save-ask")
    p.move(save)
    n = q.ready((p, save))
    p.button(save, "press")
    time.sleep(1)
    p.button(save, "release")
    held = heard(q, n, 1)
    time.sleep(0.45)
    p.button(save)
    then = heard(q, n + len(held), 1)
    saw = {"held": seen(q, held), "then": seen(q, then)}
    n = q.alone()
    run, ok = pressed_on(q, lambda: p.button(save), n)
    judge(f"{at}.pointer", [e["isConfirmed"] for e in held] == [False] and [e["isConfirmed"] for e in then] == [True] and ok, {**saw, "one_after_the_other": seen(q, run)}, s)
    p.move(AWAY)


def changing(s, p, at):
    for name, how in (("ask", "return"), ("tap", "assistive")):
        q = Surface(s, name)
        s.cmd("set", names=[])
        time.sleep(0.3)
        s.cmd("blank", name=name)
        time.sleep(1.5)
        _, (answers, ok) = at_once(s, p, q, how, lambda: s.cmd("fill", name=name))
        judge(f"{at}.late-content.{how}", ok, {"answers": seen(q, answers)}, s)
        q.settled()
        _, (answers, ok) = at_once(s, p, q, how, lambda: s.cmd("swap", name=name))
        judge(f"{at}.taken-over.{how}", ok, {"answers": seen(q, answers)}, s)


def given_the_keyboard(s, p, at):
    q = Surface(s, "ask")
    q.alone()
    q.settled()
    s.cmd("set", names=["ask", "thief"])
    time.sleep(1)
    focus = len(s.events("signal", name="ask", kind="focus"))
    n = len(q.answers())
    s.cmd("set", names=["ask"])
    wait_for(lambda: len(s.events("signal", name="ask", kind="focus")) > focus, 3, 0.005)
    p.key(RETURN)
    first = heard(q, n, 1)
    q.settled()
    p.key(RETURN)
    then = heard(q, n + len(first), 1)
    judge(f"{at}.keyboard", [e["isConfirmed"] for e in first + then] == [False, True], {"at_once": seen(q, first), "then": seen(q, then)}, s)


def assistively(s, p, at):
    q = Surface(s, "tap")
    q.alone()
    _, (answers, ok) = at_once(s, p, q, "assistive", lambda: (s.cmd("set", names=[]), time.sleep(0.5), s.cmd("set", names=["tap"])))
    judge(f"{at}.assistive", ok, {"answers": seen(q, answers)}, s)


def keys_and_menu(s, p, at):
    q = Surface(s, "ask")
    q.alone()
    q.settled()

    def held(code):
        n = len(q.answers())
        p.key(code, "press")
        time.sleep(1.2)
        p.key(code, "release")
        time.sleep(0.2)
        return [e["isConfirmed"] for e in q.answers(n)]

    key = held(Y)
    field = s.at("ask", "field-ask")
    p.move(field)
    p.button(field)
    time.sleep(0.3)
    submit = held(RETURN)
    judge(f"{at}.repeats", len(key) > 2 and key[0] and not any(key[1:]) and submit == [True], {"key": key, "submit": submit}, s)

    if s.name != "sway":
        return
    q.alone()
    q.settled()
    n = len(q.answers())
    menu = s.at("ask", "menu-ask")
    p.move(menu)
    time.sleep(0.45)
    # As long as a hand's.
    p.button(menu, "press")
    time.sleep(0.08)
    p.button(menu, "release")
    reader = Client(s.pid)
    is_open = wait_for(lambda: any(w["name"] == "One" for w in reader.walk()), 5, 0.2)
    time.sleep(0.5)
    # The menu has the keyboard: the first item, then Return.
    p.key(108)
    time.sleep(0.2)
    p.key(RETURN)
    got = heard(q, n, 1)
    judge(f"{at}.menu", [[e["by"], e["isConfirmed"]] for e in got] == [["menu", True]], {"answers": seen(q, got), "open": bool(is_open)}, s)
    p.key(ESCAPE)
    p.move(AWAY)


def first_click(s, p, at):
    q = Surface(s, "tap")
    p.move(AWAY)
    q.alone()
    save = s.at("tap", "save-tap")
    p.move(save)
    time.sleep(SETTLED_S)
    n = len(q.answers())
    p.button(save, "press")
    time.sleep(0.08)
    p.button(save, "release")
    first = heard(q, n, 1)
    time.sleep(SETTLED_S)
    p.button(save)
    then = heard(q, n + 1, 1)
    judge(f"{at}.first-click", [e["isConfirmed"] for e in first + then] == [False, True], {"first": seen(q, first), "then": seen(q, then)}, s)
    p.move(AWAY)


def shown_again(s, p, at):
    """A display that goes takes the surface away; given no display's name it is shown on the main one."""
    q = Surface(s, "tap")
    outputs = lambda: [o["name"] for o in json.loads(sway("-t", "get_outputs", "-r"))]
    before = outputs()
    name = "HEADLESS-%d" % (max(int(o.split("-")[-1]) for o in before) + 1)
    sway("output", before[0], "position", "0", "0")
    try:
        sway("create_output")
        wait_for(lambda: name in outputs(), 5)
        # Shown on the main one first, so that it is known to have been on a screen.
        s.cmd("set", names=[])
        q.comes(lambda: s.cmd("set", names=["tap"]))
        time.sleep(1)
        s.cmd("display", name="tap", to=name)
        time.sleep(1)
    finally:
        sway("output", name, "unplug")
    wait_for(lambda: s.events("closed", name="tap"), 10, 0.02)
    # `thief` has the keyboard, so that `tap` is not given it as it comes: only the first frame holds it.
    s.cmd("set", names=["tap", "thief"])
    time.sleep(1)
    n = len(q.answers())
    began = time.time() * 1000
    s.cmd("display", name="tap")
    answers, ok = pressed_on(q, saver(s, q, Client(s.pid)), n, began)
    judge(f"{at}.shown-again", ok, {"answers": seen(q, answers, began), "closed": len(s.events("closed", name="tap"))}, s)


def inside(s, p, at):
    """The way docs/app-structure.md says for a question that opens in a surface already in use."""
    q = Surface(s, "ask")
    for how in ("return", "assistive"):
        q.alone()
        q.settled()
        n = len(q.answers())
        before = len(s.events("asked", name="ask"))
        s.cmd("inside")
        wait_for(lambda: len(s.events("asked", name="ask")) > before, 5, 0.005)
        asked = s.events("asked", name="ask")[-1]["at"]
        if how == "return":
            press = lambda: p.key(RETURN)
        else:
            reader = Client(s.pid)
            path = wait_for(lambda: next((w["path"] for w in reader.walk() if w["name"] == "Join"), None), 10, 0.1)
            press = lambda: reader.call(path, "org.a11y.atspi.Action.DoAction", "0")
        tries, end = [], time.time() + 4
        while time.time() < end and len(q.answers()) == n:
            tries.append(round(time.time() * 1000 - asked))
            press()
            time.sleep(0.06)
        got = q.answers(n)
        judge(f"{at}.inside.{how}", bool(got) and got[0]["isConfirmed"] and got[0]["at"] - asked >= HALF_MS - ROUND_MS and tries[0] < HALF_MS,
              {"answers": seen(q, got, asked), "tried_at": tries[:5]}, s)


def waited(s, p, at):
    """No batch of the app's comes with the show of a surface that waited for its display."""
    q = Surface(s, "tap")
    outputs = lambda: [o["name"] for o in json.loads(sway("-t", "get_outputs", "-r"))]
    before = outputs()
    name = "HEADLESS-%d" % (max(int(o.split("-")[-1]) for o in before) + 2)
    s.cmd("set", names=[])
    s.cmd("display", name="tap", to=name, required=True)
    q.comes(lambda: s.cmd("set", names=["tap", "thief"]))
    time.sleep(1)
    n = len(q.answers())
    made = []
    try:
        began = time.time() * 1000
        # Numbered in turn: the second one made has the name.
        for _ in range(2):
            sway("create_output")
        made = wait_for(lambda: name in outputs() and [o for o in outputs() if o not in before], 5) or []
        press = saver(s, q, Client(s.pid))
        end = time.time() + 6
        while time.time() < end and not any(e["isConfirmed"] for e in q.answers(n)):
            press()
            time.sleep(0.1)
        got = q.answers(n)
        judge(f"{at}.waited", bool(got) and got[-1]["isConfirmed"] and all(e["at"] - began >= HALF_MS for e in got if e["isConfirmed"]),
              {"answers": seen(q, got, began), "outputs": outputs()}, s)
    finally:
        for o in made:
            sway("output", o, "unplug")
        s.cmd("set", names=[])
        s.cmd("display", name="tap")


def never(s, p, at):
    q = Surface(s, "mute")
    q.alone()
    save = s.at("mute", "save-mute")
    p.move(save)
    time.sleep(1)
    n = len(q.answers())
    p.button(save)
    heard(q, n, 1)
    saver(s, q, Client(s.pid))()
    got = heard(q, n + 1, 1)
    print(f"REPORT {at}.never.assistive-press-arrived: {len(got) > 1}", flush=True)
    judge(f"{at}.never", bool(got) and not any(e["isConfirmed"] for e in got), {"answers": seen(q, got)}, s)


def run(work, side):
    at, s = f"surfaces.{side}", None
    assistive(True)
    try:
        s = Surfaces(work, side)
        p = Person(types.SimpleNamespace(name=side, ctl=getattr(s, "ctl", None)))
        parts = [appearing, changing, given_the_keyboard, assistively, keys_and_menu, inside, never]
        parts += [first_click]
        parts += [shown_again, waited] if side == "sway" else []
        for part in parts:
            try:
                part(s, p, at)
            except (InspectError, OSError, RuntimeError, LookupError, TypeError) as e:
                judge(f"{at}.{part.__name__}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    except (InspectError, OSError, RuntimeError, LookupError, TypeError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        assistive(False)
        if s:
            s.stop()


def main():
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    # A short path: the sockets are in it.
    with tempfile.TemporaryDirectory(prefix="mcs-", dir="/tmp") as work:
        run(work, "sway")
        if os.access(COMPOSITOR, os.X_OK):
            run(work, "ours")
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("surfaces.ours", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED surfaces.ours: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
