#!/usr/bin/env python3
"""The sign-in screen as the program of the locked screen draws it, as it ships, under our compositor (T2398).
The compositor's own check (desktop/compositor/test/steps/greeter.py) holds whom it chooses, what it asks the
account service and that a choice of the program's counts only after a press; this one holds the program:

- while it is not there yet, stopped, or killed, the cover is seen and a sign-in works by the keys alone;
- with nobody to sign in: no person, no field, no pictures; with one: their picture and the field, no row;
  and with one who is not chosen, as the chosen one's account has gone: a small picture to press;
- with several: a picture each, in order, the chosen one ringed; and beyond five, four of them, the chosen one
  among them, and how many more there are;
- each step of a sign-in and each reason for one that came to nothing has its sentence, also a reason that
  is not known here;
- while everybody is being signed out there is no field;
- the longest name there can be, of characters that take two units of a text, stays on its line;
- the arrows and a press on a picture choose; a press beside one, or on the number of the others, does not;
- another choice while the large name crosses takes the arriving one's place, and a letter ends the crossing;
- a thousand people are drawn, also while somebody types; the longest list that the service can make is more
  than the program's socket takes, and has the cover (lock-line.md): signing in works there too;
- it needs no session bus and nothing in the home folder; it leaves nothing there but the caches of what draws,
  and no name and nothing typed comes into those or into the log.

The account service is a stand-in, with the words of os/accounts/src/greet.rs. Our compositor's binary as for
the locked screen's check (lock.py). Linux:

    python3 apps/lock/test/signIn.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, re, shutil, signal, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
APP = os.path.join(KIT, "apps", "lock")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, start, stop, wait_for  # noqa: E402
from kitapp import Inspect, InspectError, find, inspect_path  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402

BUNDLE = os.path.join(APP, "dist", "app.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 1200, 800
PASSWORD = "zaymaxqw"
KEYS = dict(zip("qwertyuiopasdfghjklzxcvbnm", (*range(16, 26), *range(30, 39), *range(44, 51))))
ESCAPE, ENTER, LEFT, RIGHT = 1, 28, 105, 106
COVER = (15, 15, 18)  # desktop/compositor/src/lock.rs, COLOR
# The field on the program's picture (packages/lock-look/src/places.ts): its middle.
FIELD_Y = H - round(H * 0.1) - 212 + 156 + 14
# A shared runner is slow: how long something may take that is not timed here.
SOON = 20
# Names that are in no other word of a log.
ANN, MEI, TOM = "annwyl", "meifang", "tomasz"
DAMAGED = "This account cannot be opened ({}).".format
GENERAL = "The password cannot be checked now."


def someone(user, state="inactive", unsaved=False):
    return {"user": user, "name": user.title() + " Ordinary", "state": state, "unsaved": unsaved}


EVERYONE = [someone(ANN), someone(MEI, "active"), dict(someone(TOM), name=None)]


class Accounts:
    """The account service's socket: the list, said again at each change, and one sign-in a connection."""

    def __init__(self, path):
        self.people, self.last, self.tries = [], None, []
        self.says = {"answer": "done"}
        self.holds = None  # the step that a sign-in stays at
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(16)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        with contextlib.suppress(OSError):
            while True:
                s, _ = self.listener.accept()
                threading.Thread(target=self.answer, args=(s,), daemon=True).start()

    def answer(self, s):
        say = lambda o: s.sendall((json.dumps(o, ensure_ascii=False) + "\n").encode())
        with contextlib.suppress(OSError, ValueError), s, s.makefile("rb") as told:
            say({"answer": "ready"})
            asks = json.loads(told.readline())
            if asks["op"] == "list":
                said = None
                while True:
                    now = {"accounts": self.people, "last": self.last}
                    if now != said:
                        say(now)
                        said = now
                    time.sleep(0.02)
            self.tries.append((asks["user"], told.read(asks["length"]).decode()))
            says = self.says
            for step in {"done": ("checking", "starting", "showing"), "failed": ("checking", "starting")}.get(says["answer"], ("checking",)):
                say({"step": step})
                while self.holds == step:
                    time.sleep(0.01)
            say(says)


def pid_of_program():
    for p in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            args = open(f"/proc/{p}/cmdline").read().split("\0")
            if args[0].endswith("node") and CLI in args and BUNDLE in args:
                return int(p)
    return None


def main():
    if not os.path.exists(BUNDLE):
        check("sign-in.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("sign-in.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED sign-in: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-sign-in-", dir="/tmp")
    try:
        run(work)
    finally:
        saved = os.path.join(KIT, "tests", "results", "sign-in")
        os.makedirs(saved, exist_ok=True)
        for name in os.listdir(work):
            if name.endswith(".png"):
                shutil.copy(os.path.join(work, name), saved)
        shutil.rmtree(work, ignore_errors=True)


def run(work):
    folder, home, power = (os.path.join(work, n) for n in ("shell.d", "home", "power"))
    for made in (folder, home, power):
        os.mkdir(made, 0o700)
    held, script = os.path.join(work, "held"), os.path.join(work, "start")
    inspect = Inspect(inspect_path(os.path.join(work, "inspect")))
    # The program does not begin while `held` is there: one that starts slowly.
    open(held, "w").close()
    with open(script, "w") as f:
        f.write(f"while [ -e {held} ]; do sleep 0.05; done\nrm -f {inspect.path} {inspect.path}.renderer\n"
                f"exec env KIT_INSPECT={inspect.path} {shutil.which('node')} {CLI} start --app {APP} --bundle {BUNDLE} --power-supply {power}\n")
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /bin/sh {script}\nlock = yes\n")
    accounts = Accounts(os.path.join(work, "accounts"))
    # The user of the sign-in screen has an empty home, and no session of a person's: here no bus at all.
    os.environ.pop("DBUS_SESSION_BUS_ADDRESS", None)
    env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "USER": "greeter-of-the-check", "KIT_LANG": "en", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(work, "accounts")}
    comp, log, log_path, ctl = start(1, work, "sign-in", "/bin/true", env, (W, H), more=("--shell-folders", folder, "--start", "locked"))

    def told(**order):
        answer = ask(ctl, order)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    program = lambda: told(cmd="lock_state")["program"]

    def keys(*codes):
        for code in codes:
            told(cmd="test_key", code=code)

    typed = lambda text, *then: keys(*(KEYS[letter] for letter in text), *then)

    def picture(name=None):
        png = told(cmd="picture")["png"]
        if name:
            with open(os.path.join(work, f"{name}.png"), "wb") as f:
                f.write(png)
        return png_rows(png)

    def is_seen():
        """The program has drawn all that it was told, that is in the frame that `picture` reads, and it is what is seen."""
        p = program()
        return p["runs"] and p["told"] and p["drawn"] == p["told"] and p["shown"] == 1 and not told(cmd="frames")["due"]

    def is_cover(rows):
        """The compositor's own picture: one color from edge to edge."""
        return all(near(pixel(rows, x, y), COVER) for x, y in ((4, 4), (W - 5, 4), (4, H - 5), (W - 5, H - 5), (W // 2, H // 4)))

    def dots():
        """How dark it is in the field, without its button."""
        rows = picture()
        return sum(1 for y in range(FIELD_Y - 10, FIELD_Y + 10) for x in range(W // 2 - 116, W // 2 + 90) if max(pixel(rows, x, y)) < 70)

    def texts(node, inside=None):
        """Every text of the core's tree inside the element of that id."""
        if isinstance(node, list):
            return [t for n in node for t in texts(n, inside)]
        if not isinstance(node, dict):
            return []
        is_in = inside is None or node.get("id") == inside
        own = [node["text"]] if is_in and isinstance(node.get("text"), str) and node["text"] else []
        return own + [t for v in node.values() if isinstance(v, (dict, list)) for t in texts(v, None if is_in else inside)]

    def look():
        """What the screen says, by what assistive technology hears of it and by its texts."""
        tree, nodes = inspect.tree(), inspect.call("nodes")
        field, row, more = (find(tree, n) or {} for n in ("lock-field", "lock-others", "lock-others-more"))
        there = [n for n in row.get("children", []) if (n.get("id") or "").startswith("lock-other-")]
        return {
            "field": field.get("label"), "line": "".join(texts(nodes, "lock-message")), "person": texts(nodes, "lock-chosen"), "more": more.get("label"),
            "row": [n.get("label") for n in there], "chosen": [n["id"][len("lock-other-"):] for n in there if "selected" in (n.get("states") or [])],
        }

    def says(within=5, **want):
        """What the screen says once it says all of `want`, or in the end; and whether it does."""
        last = {}

        def look_again():
            nonlocal last
            with contextlib.suppress(OSError, InspectError):
                last = look() if is_seen() else {"not seen": program()}
                return all(k in last and last[k] == v for k, v in want.items())
        return bool(wait_for(look_again, within, 0.03)), last

    def crossings():
        """How often the large person has crossed to another since they were last drawn at rest (crossFade.tsx numbers its layers)."""
        return int(re.search(r'"lock-person-([0-9]+)"', json.dumps(inspect.call("nodes")))[1])

    def leaving():
        """Whether one who is not chosen any more is still drawn large."""
        return any(e.get("exiting") and str(e["id"]).startswith("lock-person-") for e in inspect.call("unsettled"))

    def while_it_crosses(code, back):
        """An arrow, and once that is drawn the key `code`: how many crossings there were before and in the end, and whether
        somebody was still leaving after the key. Only a try that was shorter than the fade says anything; `back` undoes one."""
        took = []
        for _ in range(10):
            time.sleep(0.4)
            was, t0 = crossings(), time.monotonic()
            for key in (RIGHT, code):
                keys(key)
                wait_for(is_seen, 5, 0.002)
            seen = leaving()
            took.append(round(time.monotonic() - t0, 3))
            # (0.3 s, and the renderer lets go of what leaves a little before: too faint to see.)
            if took[-1] < 0.25:
                time.sleep(0.4)
                return {"crossings": [was, crossings()], "leaving": seen, "took": took}
            keys(*back)
        return {"took": took}

    def box(id):
        x, y, w, h = (find(inspect.tree(), id) or {"bounds": (0, 0, 0, 0)})["bounds"]
        assert w >= 8 and h >= 8 and x >= 0 and y >= 0 and x + w <= W and y + h <= H, f"{id} is not on the screen: {x, y, w, h}"
        return x, y, w, h

    def click(x, y):
        for state in ("press", "release"):
            told(cmd="test_button", x=round(x), y=round(y), state=state)

    def press(id):
        x, y, w, h = box(id)
        click(x + w / 2, y + h / 2)

    def tries(text=PASSWORD, says=None):
        """A password and Return: what the service was asked meanwhile."""
        accounts.says, n = says or {"answer": "done"}, len(accounts.tries)
        typed(text, ENTER)
        wait_for(lambda: len(accounts.tries) > n, 5, 0.01)
        return accounts.tries[n:]

    try:
        # Not there yet. Its first answer has 30 s.
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("sign-in.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return
        accounts.people = [someone(ANN)]
        time.sleep(1.5)
        cover = is_cover(picture("not-there-yet"))
        asked = tries()
        check("sign-in.works-before-the-program-is-there", cover and pid_of_program() is None and asked == [(ANN, PASSWORD)], {"cover": cover, "asked": len(asked)})

        # Nobody at all.
        accounts.people = []
        os.remove(held)
        came = wait_for(is_seen, SOON)
        ok, saw = says(SOON, field=None, person=[], row=[], line="")
        check("sign-in.nobody-has-no-field", bool(came) and ok and find(inspect.tree(), "lock-controls") is not None, saw)
        picture("nobody")

        # One. (The chosen one had gone, so nobody is: greet.rs.)
        accounts.people = [someone(ANN)]
        ok, saw = says(field=None, person=[], row=["Annwyl Ordinary"], chosen=[])
        picture("one-not-chosen")
        check("sign-in.the-one-who-is-left-can-be-pressed", ok, saw)
        if ok:
            press(f"lock-other-{ANN}")
        else:
            keys(RIGHT)
        ok, saw = says(field="Password for Annwyl Ordinary", person=["AO", "Annwyl Ordinary"], row=[], line="")
        check("sign-in.one-person-has-no-row", ok and not is_cover(picture("one")), saw)
        empty = dots()
        typed(PASSWORD[:3])
        three = bool(wait_for(is_seen, 5, 0.01)) and dots()
        picture("one-typed")
        typed(PASSWORD[3:6])
        six = bool(wait_for(is_seen, 5, 0.01)) and dots()
        check("sign-in.a-dot-for-each-letter", empty < 6 and three > 18 and abs(six - 2 * three) <= 8, {"dark in the field": [empty, three, six]})
        keys(ESCAPE)

        # The longest name (greeter.py), of characters that are two units of a JavaScript text each.
        longest = " ".join(["\U0001F600" * 3] * 64)
        tall = lambda: inspect.drawn("lock-chosen")["bounds"]
        usual = tall()
        accounts.people = [dict(someone(ANN), name=longest)]
        ok, saw = says(person=["\U0001F600" * 2, longest], field="Password for " + longest)
        rows = picture("the-longest-name")
        long = tall() if ok else [0, 0, W, H]
        # A name that is not cut is drawn on past its box: anything as light as a letter on its line, beside the box.
        beside = sum(1 for y in range(H - 184, H - 158) for x in (*range(4, W // 2 - 244), *range(W // 2 + 244, W - 4)) if max(pixel(rows, x, y)) > 100)
        # (The pictures' font makes its line a point taller. A second line would be 26.)
        check("sign-in.the-longest-name-stays-on-its-line", ok and long[3] - usual[3] < 6 and long[2] < W / 2 and beside == 0, {"it says it": ok, "drawn beside its box": beside, "initials": saw.get("person", [None])[0], "usual": usual, "long": long})

        # Several, in light and in dark.
        accounts.people = EVERYONE
        row = ["Annwyl Ordinary", "Meifang Ordinary, signed in", TOM]
        ok, saw = says(row=row, chosen=[ANN], more=None, field="Password for Annwyl Ordinary")
        rows = picture("several")
        rings = []
        for user in (ANN, MEI, TOM):
            x, y, w, h = box(f"lock-other-{user}")
            rings.append(pixel(rows, round(x) + 1, round(y + h / 2)))
        check("sign-in.several-people-and-the-chosen-one-ringed", ok and near(rings[1], rings[2], 24) and not near(rings[0], rings[1], 40), {"says": saw, "rings": rings})
        for dark in (True, False):
            inspect.call("appearance", dark=dark)
            time.sleep(0.5)
            picture(f"several-{'dark' if dark else 'light'}")
        inspect.call("appearance", dark=None)

        # The arrows, and a person's own notes.
        keys(RIGHT)
        mei = says(chosen=[MEI], field="Password for Meifang Ordinary", person=["MO", "Meifang Ordinary"], line="Signed in")
        keys(RIGHT)
        tom = says(chosen=[TOM], field=f"Password for {TOM}", line="")
        accounts.people = [*EVERYONE[:2], dict(EVERYONE[2], unsaved=True)]
        unsaved = says(line="Not everything was saved at the last sign-out.")
        accounts.people = EVERYONE
        keys(LEFT, LEFT)
        ann = says(chosen=[ANN], line="")
        check("sign-in.the-arrows-choose", mei[0] and tom[0] and ann[0], {"right": mei[1], "right again": tom[1], "back": ann[1]})
        check("sign-in.says-that-not-everything-was-saved", *unsaved)

        # Two choices in one fade (usePersonFade.ts), and a letter in one.
        two = while_it_crosses(RIGHT, (LEFT, LEFT))
        ok, saw = says(chosen=[TOM], person=[TOM[0].upper(), TOM])
        keys(LEFT, LEFT)
        letter = while_it_crosses(KEYS["a"], (ESCAPE, LEFT))
        if "crossings" in two and "crossings" in letter:
            check("sign-in.a-choice-and-a-letter-while-the-name-crosses", ok and two["crossings"][1] == two["crossings"][0] + 1 and two["leaving"] and letter["crossings"][1] == 0 and not letter["leaving"],
                  {"two choices": two, "a letter": letter, "says": saw})
        else:
            print(f"UNJUDGED sign-in.a-choice-and-a-letter-while-the-name-crosses: no try was shorter than the fade: {two, letter}", flush=True)
        keys(ESCAPE, LEFT)
        says(chosen=[ANN], line="")

        # A press on a person, with something typed; and presses that are on nobody.
        typed("ab")
        press(f"lock-other-{TOM}")
        ok, saw = says(chosen=[TOM], field=f"Password for {TOM}")
        asked = tries("q", {"answer": "wrong", "seconds": 0})
        # (While it is checked a letter is not taken.)
        answered = says(line="Incorrect password. Try again.")[0]
        check("sign-in.a-press-on-a-person-chooses", ok and answered and asked == [(TOM, "q")], {"says": saw, "asked for": [(u, len(p)) for u, p in asked]})
        # (Escape on an empty field would choose whom the screen began with.)
        typed("c")
        keys(ESCAPE)
        x, y, w, h = box(f"lock-other-{ANN}")
        click(x + w + 3, y + h / 2)  # between two of them
        click(W / 2, H / 2)
        time.sleep(0.5)
        check("sign-in.a-press-beside-them-chooses-nobody", *says(chosen=[TOM]))

        # Each step of a sign-in.
        steps = {}
        for step, sentence in (("checking", "Checking…"), ("starting", "Signing in…"), ("showing", "Signing in…")):
            accounts.holds = step
            if step == "checking":
                asked = tries()
            steps[step] = says(line=sentence)
            picture(f"step-{step}")
        accounts.holds = None
        over = says(line="")
        check("sign-in.each-step-is-said", asked == [(TOM, PASSWORD)] and all(ok for ok, _ in steps.values()) and over[0], {**{k: saw.get("line") for k, (_, saw) in steps.items()}, "after it": over[1].get("line"), "asked for": [u for u, _ in asked]})

        # A press on another person while it runs gives it up.
        accounts.holds = "checking"
        tries()
        running = says(line="Checking…")
        press(f"lock-other-{ANN}")
        other = says(chosen=[ANN], line="", field="Password for Annwyl Ordinary")
        accounts.holds = None
        check("sign-in.a-press-gives-up-the-one-that-runs", running[0] and other[0], other[1])

        # Each reason for one that came to nothing.
        refused = lambda reason: {"answer": "unavailable", "reason": reason}
        reasons = [
            ({"answer": "wrong", "seconds": 0}, "Incorrect password. Try again."), ({"answer": "busy"}, "Still checking. Try again in a moment."),
            (refused("closing"), "Still signing out. Try again in a moment."),
            (refused("memory"), "There is not enough memory to open another desktop."), (refused("space"), "There is not enough room to open this account."),
            *((refused(why), DAMAGED(why)) for why in ("image", "repair", "account")), ({"answer": "failed", "at": "frame"}, "The desktop did not start."),
            *((refused(why), GENERAL) for why in ("error", "request", "moon")),
        ]
        wrong = {}
        for says_what, sentence in reasons:
            tries("c", says_what)
            ok, saw = says(line=sentence)
            name = says_what.get("reason", says_what["answer"])
            picture(f"refused-{name}")
            if not ok:
                wrong[name] = saw.get("line", saw)
            typed("c")
            if not (gone := says(line=""))[0]:
                wrong[f"{name}, and then a letter"] = gone[1].get("line", gone[1])
            keys(ESCAPE)
        check("sign-in.each-refusal-has-its-sentence", not wrong, {"sentences": len(reasons), "wrong": wrong})

        # Everybody is being signed out, and then not.
        accounts.people = [dict(p, state="closing") for p in EVERYONE]
        closing = says(field=None, line="Signing out…", person=["AO", "Annwyl Ordinary"])
        picture("signing-out")
        accounts.people = EVERYONE
        back = says(field="Password for Annwyl Ordinary", line="")
        check("sign-in.no-field-while-everybody-is-signed-out", closing[0] and back[0], {"then": closing[1], "after it": back[1]})

        # More than five, the chosen one further on; and a thousand.
        accounts.people = [*EVERYONE, *(someone(f"person{c}") for c in "abcd")]
        says(more="3 more people")
        keys(*[RIGHT] * 5)
        ok, saw = says(chosen=["personc"], more="3 more people", row=[*row, "Personc Ordinary"], person=["PO", "Personc Ordinary"], field="Password for Personc Ordinary")
        picture("many")
        press("lock-others-more")
        time.sleep(0.5)
        check("sign-in.more-than-five-and-a-press-on-the-rest-does-nothing", ok and says(chosen=["personc"])[0], saw)
        keys(*[LEFT] * 5)
        says(chosen=[ANN])
        was, t0 = pid_of_program(), time.monotonic()
        accounts.people = [*EVERYONE, *(someone(f"person-{i:04}") for i in range(1020))]
        ok, saw = says(SOON, more="1,019 more people")
        took = time.monotonic() - t0
        typed("abc")
        drawn = wait_for(is_seen, SOON, 0.01)
        check("sign-in.a-thousand-people", ok and bool(drawn) and pid_of_program() == was, {"drawn after": round(took, 1), "the same program": pid_of_program() == was, "more": saw.get("more")})
        keys(ESCAPE)
        accounts.people = EVERYONE
        says(SOON, row=row)

        # It hangs, or ends, in the middle of a password.
        for how, sent in (("stopped", signal.SIGSTOP), ("killed", signal.SIGKILL)):
            typed(PASSWORD[:3])
            wait_for(is_seen, 5, 0.01)
            was = pid_of_program()
            # (One that ends is started again at once: it is held, so that there is time to look.)
            open(held, "w").close()
            os.kill(was, sent)
            typed(PASSWORD[3:6])
            covered = wait_for(lambda: program()["shown"] == 0 and is_cover(picture(how)), 4, 0.01)
            whose = len(accounts.tries)
            asked = tries(PASSWORD[6:])
            os.remove(held)
            again = wait_for(lambda: is_seen() and pid_of_program() not in (None, was), 40)
            ok, saw = says(SOON, row=row, line="")
            check(f"sign-in.{how}-in-the-middle-of-a-password", bool(covered) and len(accounts.tries) == whose + 1 and [p for _, p in asked] == [PASSWORD] and bool(again) and ok,
                  {"cover": bool(covered), "asked": len(asked), "started again": bool(again), "says": saw})

        # The longest list (greeter.py).
        accounts.people = [*EVERYONE, *(dict(someone(f"person-{i:04}".ljust(31, "x")), name="\U0001F600" * 256) for i in range(1020))]
        covered = wait_for(lambda: program()["shown"] == 0 and is_cover(picture("the-longest-list")), 10)
        asked = tries()
        check("sign-in.the-longest-list-has-the-cover-and-works", bool(covered) and asked == [(ANN, PASSWORD)], {"cover": bool(covered), "asked": len(asked)})

        # Nothing of anybody is left behind.
        files = {os.path.relpath(os.path.join(d, n), home): open(os.path.join(d, n), "rb").read().lower() for d, _, fs in os.walk(home) for n in fs}
        others = [n for n in files if not n.startswith(".cache/")]
        said = open(log_path, "rb").read().lower()
        told_of = lambda text: [w for w in (ANN, MEI, TOM, "ordinary", "person-", PASSWORD, PASSWORD[:6]) if w.encode() in text]
        check("sign-in.leaves-nothing-of-anybody", not others and not any(map(told_of, files.values())) and not told_of(said),
              {"files that are no cache": others, "caches": len(files), "their bytes": sum(map(len, files.values())), "names in the log": len(told_of(said)), "its lines": said.count(b"\n")})
    finally:
        stop(comp, log, log_path, "sign-in.log")


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
