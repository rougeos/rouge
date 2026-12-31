"""Text that the desktop puts in an app's field, on the app's side (T1922, piece 1a; src/text_input.rs)."""
import os

SECONDS = (2, 3)  # pixman and gles on a hosted runner, as the check prints them

INPUT = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
PER_CLIENT = 32
NORMAL, PASSWORD, PIN = 0, 8, 9
HIDDEN, SENSITIVE, NO_EMOJI = 0x40, 0x80, 0x800


class App:
    """A probe, and the commits that each of its text inputs has sent."""

    def __init__(self, hc, target, cenv, probes):
        self.probe = hc.Probe(target, cenv)
        probes.append(self.probe)
        self.commits = {}

    def __call__(self, i, words):
        self.commits[i] = self.commits.get(i, 0) + words.split().count("commit")
        return self.probe(f"t {i} {words}")

    def told(self):
        return self.probe("t told")


def each(what, inputs, surface):
    return [f"{i}:{what}:{surface}" for i in inputs]


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-text-input")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: text input: {what}")
    probes = []

    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-no-text", INPUT)
    hc.ask(ctl, {"cmd": "test_typing", "added": True})
    try:
        a = App(hc, target, cenv, probes)
        a.probe("toplevel 300 200 3355aa")
        r = a.probe("t new 1")
        say(r == "not offered", f"an app of no toolkit that was tried is not offered it (step text_offer has them all): {r}")
    finally:
        probes.pop().close()
        hc.stop(comp, log)

    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-text", INPUT)
    hc.ask(ctl, {"cmd": "test_typing", "added": True})
    # The probe is a GTK 3 app, as far as its files say.
    cenv = dict(cenv, PROBE_MAPS=os.path.join(rt, "libgdk-3.so.0"))
    with open(cenv["PROBE_MAPS"], "wb") as f:
        f.write(b"x" * 4096)
    text = lambda **q: hc.ask(ctl, {"cmd": "test_text", **q})
    field = lambda: text()["field"]
    put = lambda f, **q: text(field=f["number"], **q)["put"]
    try:
        a = App(hc, target, cenv, probes)
        a.probe("toplevel 300 200 3355aa")
        win = hc.window(ctl)

        # Who is asked, and when.
        made = a.probe("t new 2")
        a(0, "enable commit")
        r = a.told()
        say((made, r, field()) == ("inputs 2", "-", None), f"an app is told nothing until somebody asks, and what it says is dropped: {made}, {r}, {field()}")
        text(ask=True)
        r = a.told()
        say(r.split() == each("enter", (0, 1), "main"), f"then the app with the keyboard is told on each of its text inputs: {r}")
        a.probe("t new 1 v1")
        r = a.told()
        say(r.split() == each("enter", (2,), "main"), f"and so is one that it makes while it has the keyboard: {r}")

        # What it says counts from its commit.
        a(2, f"enable kind=0,{PASSWORD} caret=10,20,2,16")
        r = field()
        a(2, "commit")
        f = field()
        say(r is None and f and f["secret"] and f["caret"] == [10, 20, 2, 16], f"a field counts from its commit: {r}, then {f}")
        a(2, "disable")
        r = field()
        a(2, "commit")
        say(r == f and field() is None, f"and until the commit that takes it back: {r}, then {field()}")
        a(0, "enable caret=10,20,2,16 commit")
        r = field()
        a(0, "picture")
        say(r["caret"] is None and field()["caret"] == [10, 20, 2, 16],
            f"in the protocol's version 2 the caret counts with the window's next picture: {r['caret']}, then {field()['caret']}")

        # What is put in.
        f = field()
        done = f"0:done:{a.commits[0]}"
        ok = put(f, unfinished="하", marked=[0, 3]), put(f, finished="한", unfinished="그"), put(f)
        r = a.told()
        say(ok == (True, True, True) and r.split() == ["0:unfinished:하:0:3", done, "0:finished:한", "0:unfinished:그:-1:-1", done, done],
            f"unfinished text, finished text and neither arrive in the order they were put: {r}")
        ok = put(f, finished="a" * 4000), put(f, finished="a" * 4001), put(f, finished="a\0b"), put(f, unfinished="한", marked=[1, 3])
        r = a.told()
        say(ok == (True, False, False, False) and r.split() == ["0:finished:" + "a" * 4000, done],
            f"what the protocol can't carry is refused, and the rest arrives whole: {ok}, {len(r)} letters")

        # Which fields refuse.
        a(0, f"kind=0,{PASSWORD}")
        before = put(f, finished="1")
        a(0, "commit")
        r = [before, put(f, finished="2")]
        for hint, purpose in ((0, PASSWORD), (HIDDEN, NORMAL), (0, PIN), (SENSITIVE | NO_EMOJI, NORMAL)):
            a(0, f"kind={hint},{purpose} commit")
            r.append(put(field(), finished="3"))
        now, told = field(), a.told()
        say(r == [True, False, False, False, False, True] and told.split() == ["0:finished:1", done, "0:finished:3", f"0:done:{a.commits[0]}"],
            f"a field that becomes a password's, a hidden one or a PIN's gets nothing from its commit on: {r}, {told}")
        say(now["number"] != f["number"] and (now["secret"], now["sensitive"], now["refuses_emoji"]) == (False, True, True) and put(f, finished="x") is False,
            f"what it is now is known, and it is another field than before: {now}")
        f = now
        a(0, "enable commit")
        r = put(f, finished="x")
        say(r is False and field()["number"] != f["number"] and a.told() == "-", f"text for a field that was enabled anew since goes nowhere: {r}")
        a(1, "enable commit")
        r = field()
        a(1, "disable commit")
        say(r is None and field() is not None, f"of two fields at once none is taken: {r}")

        # The caret is cut to the window.
        got = []
        for caret in ("-50,-60,100,9000", "5000,50,2,16", "-2147483648,2147483647,2147483647,2147483647"):
            a(0, f"caret={caret} commit picture")
            got.append(field()["caret"])
        w, h = win["width"], win["height"]
        say(got == [[0, 0, 50, h], [w, 50, 0, 16], [0, h, 0, 0]], f"a caret outside the window ({w} by {h}) is brought to its edge: {got}")

        # The keyboard goes, and what goes with it.
        mine = (0, 1, 2)
        f = field()
        a.probe("d open two 200 100 aa5533")
        r = a.told()
        say(r.split() == each("leave", mine, "main") + each("enter", mine, "other") and field() is None and put(f, finished="x") is False,
            f"another window of the app has the keyboard: each is told, and the field is void: {r}, {field()}")
        a.probe("d close two")
        r = a.told()
        say(r.split() == each("leave", mine, "other") + each("enter", mine, "main") and field() is None,
            f"that window has gone, and the first is asked anew: {r}, {field()}")
        hc.ask(ctl, {"cmd": "test_click", "x": win["x"] + 50, "y": win["y"] + 50})
        menu = a.probe("popup 40 40 ff0000 grab last")
        r = a.told()
        say(menu == "ok done 0" and r.split() == each("leave", mine, "main") + each("enter", mine, "other"), f"a menu with the keyboard: {menu}, {r}")
        a.probe("popup-destroy")
        hc.wait_for(lambda: a.probe("kfocus") == "kfocus main", 5)
        r = a.told()
        say(r.split() == each("leave", mine, "other") + each("enter", mine, "main"), f"and after it the window again: {r}")
        a(0, "enable commit")
        f = field()
        hc.ask(ctl, {"cmd": "lock"})
        r = a.told()
        say(f is not None and r.split() == each("leave", mine, "main") and field() is None and put(f, finished="x") is False,
            f"as the screen locks nobody has the keyboard, and the app is told: {r}, {field()}")
        hc.ask(ctl, {"cmd": "unlock"})
        hc.wait_for(lambda: a.probe("kfocus") == "kfocus main", 5)
        r = a.told()
        say(r.split() == each("enter", mine, "main"), f"and asked anew once it is open: {r}")

        # Nobody wants to know any more.
        text(ask=False)
        r = a.told()
        a(0, "enable commit commit")
        say(r.split() == each("leave", mine, "main") and field() is None, f"nobody asks any more: {r}, {field()}")
        text(ask=True)
        r = field()
        a(0, "enable commit")
        put(field(), finished="x")
        told = a.told()
        say(r is None and told.split() == each("enter", mine, "main") + ["0:finished:x", f"0:done:{a.commits[0]}"],
            f"what it said meanwhile is void, and its commits were counted ({a.commits[0]}): {r}, {told}")

        # What one app can cost.
        b = App(hc, target, cenv, probes)
        b.probe("toplevel 200 100 55aa33")
        made = b.probe(f"t new {PER_CLIENT + 8}")
        r, counted = b.told().split(), text()["inputs"]
        say(made == f"inputs {PER_CLIENT + 8}" and r == each("enter", range(PER_CLIENT), "main") and counted == PER_CLIENT + 3,
            f"of {PER_CLIENT + 8} text inputs of an app {len(r)} count ({counted} with the other app's)")
        b(0, "destroy")
        b.probe("t new 1")
        r = b.told()
        say(r.split() == each("enter", (PER_CLIENT + 8,), "main"), f"one that goes makes room for the next: {r}")

        def held():
            with open(f"/proc/{comp.pid}/status") as f:
                return int(next(line for line in f if line.startswith("VmRSS:")).split()[1]) // 1024

        hc.caught_up(ctl, b.probe)
        drawn = lambda: hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
        last, frames, memory = text()["field"], drawn(), held()
        r = b.probe("t flood 1 20000 never", 60)
        grew, now = held() - memory, field()
        say((r, last, now) == ("ok", None, None) and grew < 8, f"20000 times a field, its kind, its caret and 1000 bytes of its text, never committed (20 MB): {r}, {grew} MB more held, {now}")
        r = b.probe("t flood 1 20000", 60)
        grew, now = held() - memory, field()
        is_put = put(now, finished="x")
        told = b.told()
        say(r == "ok" and grew < 8 and is_put and told.split() == ["1:finished:x", "1:done:20000"] and drawn() == frames,
            f"and each of them committed: {r}, {grew} MB more held, {drawn() - frames} frames drawn, text still goes in: {told}")
        probes.pop().close()
        left = hc.wait_for(lambda: text()["inputs"] == 3, 5)
        hc.wait_for(lambda: a.probe("kfocus") == "kfocus main", 5)
        r = a.told()
        say(left and r.split() == each("leave", mine, "main") + each("enter", mine, "main"), f"the app ends, its text inputs with it, and the one before is asked: {text()['inputs']}, {r}")
        say(comp.poll() is None, "the compositor has run through all of it")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
