#!/usr/bin/env python3
"""A press that was meant for something else confirms nothing (T949; docs/app-structure.md, "A press that
confirms"), on sway and on our compositor. The app is several_windows.py's: a window whose name begins with
`d` or `q` asks a question, with a default button, a cancel button, a field and a menu, each of which asks
`mayConfirm()`; `a` is an ordinary one beside it, long there, that has the keyboard first. `SIDE` is `sway`
or `ours`.

- `confirm.SIDE.return`: a question that comes late, while `a` is used. Return pressed again and again
  from its first frame on confirms only once the question has been there, with the keyboard, for half a
  second; and then it does. `.shown`: `onShown` is called once for each, and for one that takes the window over.
- `.held`: Return pressed at once and held over the half second confirms nothing, nor do its repeats.
  The next press does.
- `.pointer`: the same for a button pressed at once and let go after the half second; and for quick presses
  one after the other, which get through.
- `.cancel`: Escape cancels at once.
- `.repeats`: once there, a held key that the app listens for confirms once, however often it comes again; and
  Return held in the field is one submit.
  `.menu`: a choice in the menu, and one made by letting go of it, confirm.
- `.keyboard`: a question that is given the keyboard back: Return at once does not confirm, later it does.
  `.assistive` (sway): nor does the press of assistive technology.
- `.first-click` (ours): with the keyboard in `a`, and the pointer resting on the question, the first click
  confirms. `.came-just-now`: with the pointer just come it does not, and the next one does.
- `.stacked`: a double press on a question that goes at its first press: the second lands on the question
  under it, 0 to 100 ms later, and confirms nothing.

`CONFIRM_MEASURE=1`: how long after it was sent a key counts as pressed, on an app at rest and on a busy
one: the renderer times input on Linux as the window reads it.

Our compositor's half prints UNJUDGED without its binary, except where the run must have one
(painter.py). Linux, in the shard's sway session:

    python3 packages/components/test/may_confirm.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, statistics, subprocess, sys, tempfile, threading, time

from several_windows import (  # noqa: E402
    COMPOSITOR, KIT, Client, InspectError, Ours, Several, Sway, ask, assistive, check, failures, find, judge, pointer, send_input, wait_for,
)
from checks import not_judged  # noqa: E402

RETURN, ESCAPE, Y = 28, 1, 21
HALF_MS = 500
# Past the half second, with room for a loaded runner.
SETTLED_S = 0.75
# A handler runs in the app's own thread: this long after the input at most, there.
LATE_MS = 250


class Person:
    """Hands on the keyboard and the mouse of one side."""

    def __init__(self, side):
        self.side = side

    def key(self, code, *states):
        for state in states or ("press", "release"):
            if self.side.name == "ours":
                ask(self.side.ctl, {"cmd": "test_key", "code": code, "state": state})
            else:
                send_input(f"key {code} {'down' if state == 'press' else 'up'}\n")

    def move(self, at):
        if self.side.name == "ours":
            ask(self.side.ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})
        else:
            pointer("move", int(at[0]), int(at[1]))

    def button(self, at, *states):
        for state in states or ("press", "release"):
            if self.side.name == "ours":
                ask(self.side.ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state})
            else:
                send_input("down\n" if state == "press" else "up\n")


class Question:
    """The question `id` of the app `s`."""

    def __init__(self, s, id):
        self.s, self.id = s, id

    def told(self, kind):
        """Since when, on the wall clock: the last time it told so."""
        return (self.s.events("signal", id=self.id, kind=kind) or [{"ms": float("nan")}])[-1]["ms"]

    def since(self):
        return max(self.told("shown"), self.told("focus"))

    def answers(self, n=0):
        return self.s.events("confirm", id=self.id)[n:]

    def anew(self):
        """Another takes its window over: returns as it is on the screen, with the number of answers so far."""
        n, shown = len(self.answers()), len(self.s.events("signal", id=self.id, kind="shown"))
        self.s.cmd("swap", id=self.id)
        wait_for(lambda: len(self.s.events("signal", id=self.id, kind="shown")) > shown and self.told("focus") >= self.told("shown") - 100, 3, 0.005)
        return n

    def at(self, of):
        w, b = self.s.window(self.id), find(self.s.tree(self.id), f"{of}-{self.id}" if of in ("save", "cancel") else of)["bounds"]
        return w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2


def seen(q, answers):
    return {"since_ms": [[round(e["at"] - q.since()), e["by"], e["isConfirmed"]] for e in answers]}


def heard(q, n, count, timeout=2):
    """The answers after the `n`th, once there are `count`."""
    wait_for(lambda: len(q.answers(n)) >= count, timeout, 0.01)
    return q.answers(n)


def pressed_on(q, press, n):
    """`press` every 60 ms until one confirms: whether that was the first that could."""
    end = time.time() + 3
    while time.time() < end and not any(e["isConfirmed"] for e in q.answers(n)):
        press()
        time.sleep(0.06)
    answers = q.answers(n)
    after = [e["at"] - q.since() for e in answers]
    return answers, bool(answers) and answers[-1]["isConfirmed"] and after[-1] >= HALF_MS \
        and all(ms < HALF_MS + LATE_MS for ms, e in zip(after, answers) if not e["isConfirmed"])


def place(s, id, to):
    """On our compositor a window opens where the last one did not; it is moved by its title bar."""
    w = s.window(id)
    if (w["x"], w["y"]) != to:
        s.side.drag(w["x"] + 100, w["y"] + 12, (to[0] - w["x"], to[1] - w["y"]))
        wait_for(lambda: (s.window(id)["x"], s.window(id)["y"]) == to, 3, 0.02)


def settled(q):
    time.sleep(max(0, SETTLED_S - (time.time() - q.since() / 1000)))


def by_the_keyboard(s, p, at):
    # The question's window waits for its content, while `a` draws and is pressed in.
    s.cmd("blank", id="d1")
    q = Question(s, "d1")
    for _ in range(4):
        s.cmd("tick", id="a")
        p.key(RETURN)
        time.sleep(0.2)
    early = q.answers()
    s.cmd("fill", id="d1")
    wait_for(lambda: s.events("signal", id="d1", kind="focus"), 3, 0.005)
    answers, ok = pressed_on(q, lambda: p.key(RETURN), 0)
    judge(f"{at}.return", ok and not early and len(answers) > 2, {**seen(q, answers), "before": len(early)}, s)

    n = q.anew()
    p.key(RETURN, "press")
    time.sleep(0.9)
    p.key(RETURN, "release")
    held = heard(q, n, 1)
    time.sleep(0.1)
    held = q.answers(n)
    p.key(RETURN)
    then = heard(q, n + len(held), 1)
    judge(f"{at}.held", [e["isConfirmed"] for e in held] == [False] and [e["isConfirmed"] for e in then] == [True], {"held": seen(q, held), "then": seen(q, then)}, s)
    shown = {id: [len(s.events(e, id=id, **more)) for e, more in (("on-shown", {}), ("signal", {"kind": "shown"}))] for id in ("a", "d1")}
    judge(f"{at}.shown", shown == {"a": [1, 1], "d1": [2, 2]}, shown, s)

    cancels = len(s.events("cancel"))
    q.anew()
    p.key(ESCAPE)
    wait_for(lambda: len(s.events("cancel")) > cancels, 2, 0.01)
    canceled = [round(e["at"] - q.since()) for e in s.events("cancel")[cancels:]]
    judge(f"{at}.cancel", len(canceled) == 1 and canceled[0] < HALF_MS, {"since_ms": canceled}, s)


def by_the_pointer(s, p, at):
    q = Question(s, "d1")
    save = q.at("save")
    p.move(save)
    n = q.anew()
    p.button(save, "press")
    time.sleep(0.9)
    p.button(save, "release")
    held = heard(q, n, 1)
    time.sleep(0.45)
    p.button(save)
    then = heard(q, n + len(held), 1)
    saw = {"held": seen(q, held), "then": seen(q, then)}
    n = q.anew()
    run, ok = pressed_on(q, lambda: p.button(save), n)
    judge(f"{at}.pointer", [e["isConfirmed"] for e in held] == [False] and [e["isConfirmed"] for e in then] == [True] and ok and len(run) > 2,
          {**saw, "one_after_the_other": seen(q, run)}, s)


def by_the_field_and_the_menu(s, p, at):
    q = Question(s, "d1")
    settled(q)

    def held(code):
        n = len(q.answers())
        p.key(code, "press")
        time.sleep(1.2)
        p.key(code, "release")
        time.sleep(0.2)
        return [e["isConfirmed"] for e in q.answers(n)]

    key = held(Y)
    field = q.at("field")
    p.move(field)
    p.button(field)
    time.sleep(0.2)
    submit = held(RETURN)
    judge(f"{at}.repeats", len(key) > 2 and key[0] and not any(key[1:]) and submit == [True], {"key": key, "submit": submit}, s)
    n = len(q.answers())

    menu = q.at("menu")
    item = lambda: find(s.tree("d1"), "menu-menu-one")
    p.move(menu)
    time.sleep(0.45)
    p.button(menu)
    one = wait_for(item, 3, 0.05)
    s.rest("d1")
    if one:
        w, b = s.window("d1"), item()["bounds"]
        choice = (w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)
        p.move(choice)
        p.button(choice)
        heard(q, n, 1)
        time.sleep(0.5)
        # Held from the trigger to the item.
        p.move(menu)
        p.button(menu, "press")
        wait_for(item, 3, 0.05)
        time.sleep(0.2)
        for part in (0.3, 0.7, 1):
            p.move((menu[0] + (choice[0] - menu[0]) * part, menu[1] + (choice[1] - menu[1]) * part))
            time.sleep(0.05)
        p.button(choice, "release")
        heard(q, n, 2)
    answers = [[e["by"], e["isConfirmed"]] for e in q.answers(n)]
    judge(f"{at}.menu", answers == [["menu", True]] * 2, {"answers": answers, "item": bool(one)}, s)


def given_the_keyboard(s, p, at):
    q = Question(s, "d1")

    def back():
        s.focus("a")
        time.sleep(0.2)
        had = q.told("focus")
        s.focus("d1")
        wait_for(lambda: q.told("focus") > had, 3, 0.005)
        return len(q.answers())

    n = back()
    p.key(RETURN)
    first = heard(q, n, 1)
    settled(q)
    p.key(RETURN)
    then = heard(q, n + 1, 1)
    judge(f"{at}.keyboard", [e["isConfirmed"] for e in first + then] == [False, True], {"at_once": seen(q, first), "then": seen(q, then)}, s)
    if s.side.name != "sway":
        return
    reader = Client(s.a.p.pid)
    save = next((w["path"] for w in reader.walk() if w["name"] == "Save"), None)
    press = lambda: reader.call(save, "org.a11y.atspi.Action.DoAction", "0")
    n = back()
    press()
    first = heard(q, n, 1)
    settled(q)
    press()
    then = heard(q, n + 1, 1)
    judge(f"{at}.assistive", save and [e["isConfirmed"] for e in first + then] == [False, True], {"save": bool(save), "at_once": seen(q, first), "then": seen(q, then)}, s)


def first_click(s, p, at):
    """The keyboard is in `a`, and the question is beside it."""
    q = Question(s, "d1")
    place(s, "d1", (460, 60))
    place(s, "a", (20, 60))
    save, away = q.at("save"), Question(s, "a").at("line-a")

    def click():
        """As long as a hand's: our compositor gives the keyboard as it is let go."""
        p.button(save, "press")
        time.sleep(0.08)
        p.button(save, "release")

    p.move(away)
    s.focus("a")
    time.sleep(0.2)
    p.move(save)
    time.sleep(SETTLED_S)
    n = len(q.answers())
    click()
    rested = heard(q, n, 1)
    judge(f"{at}.first-click", [e["isConfirmed"] for e in rested] == [True], {"answers": seen(q, rested)}, s)
    p.move(away)
    s.focus("a")
    time.sleep(0.5)
    had = q.told("focus")
    p.move(save)
    click()
    came = heard(q, n + 1, 1)
    at_once, why = seen(q, came), traced(s, "early")[-1]
    # The keyboard comes with the click's end.
    wait_for(lambda: q.told("focus") > had, 3, 0.005)
    settled(q)
    p.button(save)
    then = heard(q, n + 2, 1)
    judge(f"{at}.came-just-now", [e["isConfirmed"] for e in came + then] == [False, True] and why == "pointer", {"at_once": at_once, "why": why, "then": seen(q, then)}, s)


def stacked(s, p, at):
    below, places, landed, wrong, went = Question(s, "d2"), [], [], [], []
    s.set("a", "d2")
    for gap in (0, 10, 30, 100):
        s.rest("d2")
        time.sleep(0.2)
        s.set("a", "d2", "q1")
        over = Question(s, "q1")
        s.rest("q1")
        if s.side.name == "ours":
            place(s, "q1", (s.window("d2")["x"], s.window("d2")["y"]))
        save = over.at("save")
        places = [save, below.at("save")]
        p.move(save)
        settled(over)
        n, over_n = len(below.answers()), len(over.answers())
        p.button(save)
        if gap:
            time.sleep(gap / 1000)
        if s.side.name == "sway":
            # It says which window the pointer is in only as it moves.
            p.move((save[0] + 1, save[1]))
        p.button(save)
        wait_for(lambda: s.window("q1") is None, 3, 0.01)
        time.sleep(0.25)
        went.append([e["isConfirmed"] for e in over.answers(over_n)][:1] == [True])
        second = below.answers(n)
        landed += [gap] * len(second)
        wrong += [gap for e in second if e["isConfirmed"]]
    saw = {"places": places, "landed_on_the_one_below": landed, "confirmed_there": wrong, "the_one_above_went": went}
    if all(went) and not wrong and not landed:
        not_judged(f"{at}.stacked", "no second press reached the one below", saw)
    else:
        judge(f"{at}.stacked", all(went) and not wrong, saw, s)


def lag(s, p, at):
    """From the sending of a key to the time it counts from (the trace's `began`)."""
    def keys(count):
        out = []
        for _ in range(count):
            n, sent = len(traced(s, "began")), time.time() * 1000
            p.key(RETURN)
            wait_for(lambda: len(traced(s, "began")) > n, 2, 0.002)
            out += [ms - sent for ms in traced(s, "began")[n:n + 1]]
            time.sleep(0.03)
        return sorted(out)

    def line(v):
        return {"n": len(v), "median": round(statistics.median(v), 1), "p95": round(v[int(len(v) * 0.95)], 1), "max": round(v[-1], 1)} if v else {}

    rest = keys(60)
    stop = threading.Event()

    def busy():
        while not stop.is_set():
            s.cmd("tick", id="a")

    burners = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(2 * (os.cpu_count() or 2))]
    drawing = threading.Thread(target=busy)
    drawing.start()
    try:
        loaded = keys(60)
    finally:
        stop.set()
        drawing.join()
        for b in burners:
            b.kill()
    print(f"MEASURE {at}.lag ms {json.dumps({'at_rest': line(rest), 'busy': line(loaded)})}", flush=True)


def traced(s, what):
    """Of each input that could confirm something, by the window's trace: when it `began`, or how `early` it was."""
    lines = [l for l in open(s.a.err_path, errors="replace").read().splitlines() if '"what":"input"' in l]
    return [json.loads(l[l.index("{"):])[what] for l in lines]


def run(work, side):
    at, p, s = f"confirm.{side.name}", Person(side), None
    assistive(side.name == "sway")
    try:
        s = Several(work, side, "confirm")
        s.rest("a")
        if os.environ.get("CONFIRM_MEASURE"):
            s.set("a", "d1")
            s.rest("d1")
            return lag(s, p, at)
        by_the_keyboard(s, p, at)
        by_the_pointer(s, p, at)
        by_the_field_and_the_menu(s, p, at)
        given_the_keyboard(s, p, at)
        if side.name == "ours":
            first_click(s, p, at)
        stacked(s, p, at)
    except (InspectError, OSError, RuntimeError, LookupError, TypeError) as e:
        judge(f"{at}.ran", False, {"error": f"{type(e).__name__}: {e}"[:600]}, s)
    finally:
        assistive(False)
        if s:
            s.stop()


def main():
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="mc-", dir=os.path.join(KIT, "build")) as work:
        run(work, Sway())
        if os.access(COMPOSITOR, os.X_OK):
            side = Ours(work)
            try:
                run(work, side)
            finally:
                side.end()
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("confirm.ours", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED confirm.ours: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
