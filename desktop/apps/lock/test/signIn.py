#!/usr/bin/env python3
"""The sign-in screen as the program of the locked screen draws it, as it ships, under our compositor (T2398).
The compositor's own check (desktop/compositor/test/steps/greeter.py) holds whom it chooses, what it asks the
account service and that a choice of the program's counts only after a press; this one holds the program:

- while it is not there yet, stopped, or killed, the cover is seen and a sign-in works by the keys alone;
- with nobody to sign in: no person, no field, no pictures; with one: their picture and the field, no row;
- the account that is shown goes, with something typed: the next one is there with an empty field, and what is typed
  then is theirs (T2472);
- with several: a picture each, in order, the chosen one ringed; and beyond five, four of them, the chosen one
  among them, and how many more there are;
- each step of a sign-in and each reason for one that came to nothing has its sentence, also a reason that
  is not known here, and a wrong password that an administrator has changed (T2499);
- while everybody is being signed out there is no field;
- the longest name there can be, of characters that take two units of a text, stays on its line; two people of
  one name have their sign-in names beside it;
- the arrows and a press on a picture choose, and the round button is Return; the pointer is the program's over
  those alone, and over the button only while something is typed; a press is for whom it began on, also where the
  list changes before it is let go;
- another choice while the large name crosses takes the arriving one's place, and a letter ends the crossing; what
  is said under the field of the one before goes at once;
- a wait is counted, also with Caps Lock on, and ends by itself;
- assistive technology hears the line under the field, and the person's name where there is no field;
- a thousand people are drawn, also while somebody types; the longest list that the service can make is more
  than the program's socket takes, and has the cover (lock-line.md): signing in works there too;
- Tab goes to the bar's menu, which has Restart and Shut Down and no Sleep; it asks, says who is signed in, by the names
  on the screen, and while the computer goes has the time and that alone (T2455);
- the pointer is our arrow beside the field and our text cursor over it (T2741), from the theme as no painter
  runs here; a press on the field gives it no caret;
- it needs no session bus and nothing in the home folder; it leaves nothing there but the caches of what draws, and
  neither those nor the log, once all of it has ended, have a name of the check's people, its password or the first
  six letters of that, as they are written here. (No other form of them is looked for, and no other place.)

The account service is a stand-in, with the words of os/accounts/src/greet.rs, and so is the leave service, with those of
os/services/leave/examples.jsonl. Our compositor's binary as for
the locked screen's check (lock.py). Linux:

    python3 ../desktop/apps/lock/test/signIn.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, re, shutil, signal, socket, struct, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
APP = os.path.join(KIT, "..", "desktop", "apps", "lock")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, start, stop, wait_for  # noqa: E402
from kitapp import Inspect, InspectError, find, inspect_path  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from uses import FakeUses  # noqa: E402

BUNDLE = os.path.join(APP, "dist", "app.mjs")
# Our cursor theme, as the image has it under /usr/share/icons/rouge.
THEME = os.path.join(KIT, "..", "desktop", "cursor-theme", "rouge")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 1200, 800
PASSWORD = "zaymaxqw"
KEYS = dict(zip("qwertyuiopasdfghjklzxcvbnm", (*range(16, 26), *range(30, 39), *range(44, 51))))
ESCAPE, TAB, ENTER, CAPS, LEFT, RIGHT, DOWN = 1, 15, 28, 58, 105, 106, 108
COVER = (15, 15, 18)  # desktop/compositor/src/lock.rs, COLOR
# The field on the program's picture (packages/lock-look/src/places.ts): its middle.
FIELD_Y = H - round(H * 0.1) - 212 + 156 + 14
# A shared runner is slow: how long something may take that is not timed here.
SOON = 20
# Names that are in no other word of a log.
ANN, MEI, TOM = "annwyl", "meifang", "tomasz"
DAMAGED = "This account cannot be opened ({}).".format
GENERAL = "Signing in did not work."


def someone(user, state="inactive", unsaved=False):
    return {"user": user, "name": user.title() + " Ordinary", "state": state, "unsaved": unsaved}


EVERYONE = [someone(ANN), someone(MEI, "active"), dict(someone(TOM), name=None)]


class Accounts:
    """The account service's socket: the list, said again at each change, and one sign-in a connection."""

    def __init__(self, path):
        self.people, self.last, self.tries = [], None, []
        self.says = {"answer": "done"}
        self.holds = self.at = None  # the step that a sign-in stays at, and the last one that was said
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
                self.at = step
                while self.holds == step:
                    time.sleep(0.01)
            say(says)


class Leaving:
    """The leave service's socket: what it was asked, and what the check has it say."""

    def __init__(self, path):
        self.calls, self.conn = [], None
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(4)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        with contextlib.suppress(OSError):
            while True:
                self.conn, _ = self.listener.accept()
                threading.Thread(target=self.hear, args=(self.conn,), daemon=True).start()

    def hear(self, s):
        heard = b""
        with contextlib.suppress(OSError):
            while chunk := s.recv(4096):
                *whole, heard = (heard + chunk).split(b"\0")
                self.calls += [json.loads(one)["method"].rsplit(".", 1)[1] for one in whole]

    def say(self, **answer):
        if self.conn:  # (Nobody asked: the check says so.)
            self.conn.sendall(json.dumps(answer).encode() + b"\0")


def cursor_of(kind):
    """The theme's picture of `kind` at scale 1: (hot x, hot y, the pixels that hide what is under them: x, y, color)."""
    with open(os.path.join(THEME, "cursors", kind), "rb") as f:
        d = f.read()
    u = lambda at: struct.unpack_from("<I", d, at)[0]
    pos = next(u(16 + 12 * k + 8) for k in range(u(12)) if u(16 + 12 * k + 4) == 24)
    w, h, hx, hy = (u(pos + i) for i in (16, 20, 24, 28))
    at = lambda x, y: d[pos + 36 + (y * w + x) * 4:pos + 40 + (y * w + x) * 4]
    return hx, hy, [(x, y, tuple(at(x, y)[2::-1])) for y in range(h) for x in range(w) if at(x, y)[3] == 255]


def child_that_draws(parent):
    """The program that this compositor has started, by its own number."""
    for p in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            args = open(f"/proc/{p}/cmdline").read().split("\0")
            above = int(open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()[1])
            if above == parent and args[0].endswith("node") and CLI in args and BUNDLE in args:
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
    folder, home = (os.path.join(work, n) for n in ("shell.d", "home"))
    for made in (folder, home):
        os.mkdir(made, 0o700)
    held, script = os.path.join(work, "held"), os.path.join(work, "start")
    inspect = Inspect(inspect_path(os.path.join(work, "inspect")))
    # The program does not begin while `held` is there: one that starts slowly. No system bus, so no battery
    # in the bar: the pictures are the same on every machine.
    open(held, "w").close()
    with open(script, "w") as f:
        f.write(f"while [ -e {held} ]; do sleep 0.05; done\nrm -f {inspect.path} {inspect.path}.renderer\n"
                f"exec env KIT_INSPECT={inspect.path} DBUS_SYSTEM_BUS_ADDRESS=unix:path={work}/no-bus {shutil.which('node')} {CLI} start --app {APP} --bundle {BUNDLE}\n")
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /bin/sh {script}\nlock = yes\n")
    accounts = Accounts(os.path.join(work, "accounts"))
    leaves = Leaving(os.path.join(work, "leave"))
    # The user of the sign-in screen has an empty home, and no session of a person's: here no bus at all.
    os.environ.pop("DBUS_SESSION_BUS_ADDRESS", None)
    env = {"XDG_SESSION_CLASS": "greeter", "HOME": home, "USER": "greeter-of-the-check", "KIT_LANG": "en", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(work, "accounts"),
           "ROUGE_COMPOSITOR_TEST_LEAVE": os.path.join(work, "leave")}
    comp, log, log_path, ctl = start(1, work, "sign-in", "/bin/true", env, (W, H), more=("--shell-folders", folder, "--start", "locked", "--cursor-theme", THEME))
    # As on a computer: the permissions service's socket is there for this user, and nothing answers it. (The
    # program is still held, and has not looked for it.)
    uses = FakeUses(os.path.join(work, "sign-in"))
    uses.tell(None)

    def told(**order):
        answer = ask(ctl, order)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    program = lambda: told(cmd="lock_state")["program"]
    pid_of_program = lambda: child_that_draws(comp.pid)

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

    def pointer_is(kind, x, y):
        """Whether the pointer put at (x, y) comes to be the theme's `kind`: (that, how many of its pixels are off)."""
        x, y = round(x), round(y)
        hx, hy, solid = cursor_of(kind)
        off = [len(solid)]

        def look():
            rows = picture()
            off[0] = sum(1 for dx, dy, color in solid if not near(pixel(rows, x - hx + dx, y - hy + dy), color, 3))
            return off[0] == 0

        told(cmd="test_motion", x=x, y=y)
        return bool(wait_for(look, 3, 0.05)), off[0]

    def texts(node, inside=None):
        """Every text of the core's tree inside the element of that id."""
        if isinstance(node, list):
            return [t for n in node for t in texts(n, inside)]
        if not isinstance(node, dict):
            return []
        is_in = inside is None or node.get("id") == inside
        own = [node["text"]] if is_in and isinstance(node.get("text"), str) and node["text"] else []
        return own + [t for v in node.values() if isinstance(v, (dict, list)) for t in texts(v, None if is_in else inside)]

    def heard(name):
        """Whether assistive technology has that text, beside the row of pictures."""
        def is_in(node):
            here = name in (node.get("label"), node.get("value"))
            return here or any(is_in(n) for n in node.get("children", []) if n.get("id") != "lock-others")
        return is_in(inspect.tree())

    # What was seen in the line under the field, and heard as something else.
    unheard = []

    def look():
        """What the screen says, by what assistive technology hears of it and by its texts."""
        tree, nodes = inspect.tree(), inspect.call("nodes")
        field, row, more, message = (find(tree, n) or {} for n in ("lock-field", "lock-others", "lock-others-more", "lock-message"))
        there = [n for n in row.get("children", []) if (n.get("id") or "").startswith("lock-other-")]
        return {
            "field": field.get("label"), "line": "".join(texts(nodes, "lock-message")), "heard": message.get("label") or "", "person": texts(nodes, "lock-chosen"), "more": more.get("label"),
            "row": [n.get("label") for n in there], "chosen": [n["id"][len("lock-other-"):] for n in there if "selected" in (n.get("states") or [])],
        }

    def says(within=5, **want):
        """What the screen says once it says all of `want` (a value, or what is true of it), or in the end; and whether it does."""
        last = {}

        def look_again():
            nonlocal last
            with contextlib.suppress(OSError, InspectError):
                last = look() if is_seen() else {"not seen": program()}
                return all(k in last and (v(last[k]) if callable(v) else last[k] == v) for k, v in want.items())
        done = bool(wait_for(look_again, within, 0.03))
        # (Heard is read before seen: a state may have come between the two.)
        if done and last["heard"] != last["line"]:
            look_again()
        if done and last.get("heard") != last.get("line"):
            unheard.append((last.get("line"), last.get("heard")))
        return done, last

    def crossings():
        """How often the large person has crossed to another since they were last drawn at rest (crossFade.tsx numbers its layers)."""
        return int(re.search(r'"lock-person-([0-9]+)"', json.dumps(inspect.call("nodes")))[1])

    def leaving():
        """What is still drawn and goes: the large person who is not chosen any more, and anything else."""
        goes = [e for e in inspect.call("unsettled") if e.get("exiting")]
        # (What is in the person goes with them, and is told too. A path is made of ids.)
        others = [e["id"] for e in goes if not any(part.startswith("lock-person-") for part in f"{e.get('path')}/{e['id']}".split("/"))]
        return [len(others) < len(goes), others]

    def while_it_crosses(codes, back):
        """These keys, each once the one before is drawn: how many crossings there were before and in the end, and as the last
        one is drawn what goes and who is there. Only a try that was shorter than the fade says anything; `back` undoes one."""
        took = []
        for _ in range(10):
            time.sleep(0.4)
            was, t0 = crossings(), time.monotonic()
            for code in codes:
                keys(code)
                wait_for(is_seen, 5, 0.002)
            goes = leaving()
            took.append(round(time.monotonic() - t0, 3))
            large = texts(inspect.call("nodes"), "lock-chosen")
            # (0.3 s, and the renderer lets go of what leaves a little before: too faint to see.)
            if took[-1] < 0.25:
                time.sleep(0.4)
                return {"crossings": [was, crossings()], "somebody goes": goes[0], "else goes": goes[1], "large": large, "took": took}
            keys(*back)
        return {"took": took}

    def box(id):
        x, y, w, h = (find(inspect.tree(), id) or {"bounds": (0, 0, 0, 0)})["bounds"]
        assert w >= 8 and h >= 8 and x >= 0 and y >= 0 and x + w <= W and y + h <= H, f"{id} is not on the screen: {x, y, w, h}"
        return x, y, w, h

    def button(state, x, y):
        told(cmd="test_button", x=round(x), y=round(y), state=state)

    def middle(id):
        x, y, w, h = box(id)
        return x + w / 2, y + h / 2

    def click(x, y):
        for state in ("press", "release"):
            button(state, x, y)

    press = lambda id: click(*middle(id))
    # Whether the pointer is the program's at a place.
    hears = lambda x, y: told(cmd="test_motion", x=round(x), y=round(y))["client"]

    def tries(text=PASSWORD, says=None):
        """A password and Return: what the service was asked meanwhile."""
        accounts.says, n = says or {"answer": "done"}, len(accounts.tries)
        typed(text, ENTER)
        wait_for(lambda: len(accounts.tries) > n, 5, 0.01)
        return accounts.tries[n:]

    has_run = False
    try:
        # Not there yet. Its first answer has 30 s.
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("sign-in.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return
        # (Who signed in last has gone.)
        accounts.people, accounts.last = [someone(ANN)], TOM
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

        # One.
        accounts.people = [someone(ANN)]
        ok, saw = says(field="Password for Annwyl Ordinary", person=["AO", "Annwyl Ordinary"], row=[], line="")
        check("sign-in.one-person-has-no-row", ok and not is_cover(picture("one")), saw)
        empty = dots()

        # The pointer (T2741): ours beside the field, our text cursor over it, ours again.
        x, y, w, h = box("lock-field")
        over, beside = (x + w / 3, y + h / 2), (x - 40, y + h / 2)
        saw = {"beside": pointer_is("default", *beside), "over": pointer_is("text", *over), "beside again": pointer_is("default", *beside)}
        check("sign-in.the-pointer-over-the-field-is-a-text-cursor", all(ok for ok, _ in saw.values()), saw)
        for name, at in (("pointer-beside", beside), ("pointer-over-field", over)):
            told(cmd="test_motion", x=round(at[0]), y=round(at[1]))
            time.sleep(0.3)
            picture(name)
        # A press on it gives it no caret, which would blink and wake the computer all night.
        field_rows = lambda name=None: [bytes(v for i in range(round(x), round(x + w)) for v in pixel(rows, i, j)[:3]) for rows in [picture(name)] for j in range(round(y), round(y + h))]
        pointer_is("text", *over)
        before = field_rows("field-before-press")
        click(*over)
        seen = []
        for _ in range(4):
            time.sleep(0.3)
            seen.append(field_rows("field-after-press") == before)
        check("sign-in.a-press-on-the-field-changes-nothing", all(seen), {"the same, four looks": seen})
        told(cmd="test_motion", x=round(beside[0]), y=round(beside[1]))

        typed(PASSWORD[:3])
        three = bool(wait_for(is_seen, 5, 0.01)) and dots()
        picture("one-typed")
        typed(PASSWORD[3:6])
        six = bool(wait_for(is_seen, 5, 0.01)) and dots()
        said = json.dumps(inspect.tree(), ensure_ascii=False).count("•")
        check("sign-in.a-dot-for-each-letter-drawn-and-none-said", empty < 6 and three > 18 and abs(six - 2 * three) <= 8 and said == 0, {"dark in the field": [empty, three, six], "said": said})
        keys(ESCAPE)

        # The longest name (greeter.py), of letters that are one to whoever reads them, and five units of a JavaScript text.
        letter = "\U0001F469\u200D\U0001F467"
        longest = " ".join([letter] * 64) + "\U0001F467"
        # (A name with no letter or digit has its first picture alone in the circle: T2483.)
        assert len(longest) == 256
        tall = lambda: inspect.drawn("lock-chosen")["bounds"]
        usual = tall()
        accounts.people = [dict(someone(ANN), name=longest)]
        ok, saw = says(person=[letter, longest], field="Password for " + longest)
        rows = picture("the-longest-name")
        long = tall() if ok else [0, 0, W, H]
        # A name that is not cut is drawn on past its box: anything as light as a letter on its line, beside the box.
        beside = sum(1 for y in range(H - 184, H - 158) for x in (*range(4, W // 2 - 244), *range(W // 2 + 244, W - 4)) if max(pixel(rows, x, y)) > 100)
        # (The pictures' font makes its line a point taller. A second line would be 26.)
        check("sign-in.the-longest-name-stays-on-its-line", ok and long[3] - usual[3] < 6 and long[2] < W / 2 and beside == 0, {"it says it": ok, "drawn beside its box": beside, "initials": saw.get("person", [None])[0], "usual": usual, "long": long})

        # Two who read the same.
        accounts.people = [dict(someone(ANN), name="Alex Smith"), dict(someone(MEI, "active"), name="ALEX\u200b\nSmith"), EVERYONE[2]]
        both = says(row=["Alex Smith (annwyl)", "ALEX\u200b Smith (meifang), signed in", TOM], person=["AS", "Alex Smith", "(annwyl)"], field="Password for Alex Smith (annwyl)")
        picture("two-of-one-name")
        short = both[0] and inspect.drawn("lock-chosen-beside")["bounds"]
        check("sign-in.two-of-one-name-are-told-apart", *both)
        # The name is cut where it is long, and never what tells the two apart.
        accounts.people = [dict(p, name="Alexandria " * 12 + "Smith") for p in accounts.people]
        long = says(person=["AA", "Alexandria " * 12 + "Smith", "(annwyl)"])
        picture("two-of-one-long-name")
        cut = long[0] and inspect.drawn("lock-chosen-beside")["bounds"]
        check("sign-in.what-tells-them-apart-is-not-cut", bool(short and cut) and short[2] > 40 and abs(cut[2] - short[2]) < 1 and cut[0] + cut[2] <= W / 2 + 241, {"beside a short name": short, "a long one": cut, "says": long[1].get("person")})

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

        # The microphone's sign (T2588). This screen's user has nothing that says who records, so it is "not known"
        # wherever somebody is signed in, or may be; with nobody signed in that is left out. (Not known is said once
        # it has lasted 5 s, so the sign with somebody signed in comes first: the time is over from there on.)
        mic = lambda: find(inspect.tree(), "lock-recording") is not None
        signed_out = [someone(ANN), someone(MEI), EVERYONE[2]]
        stays = bool(wait_for(mic, SOON))
        accounts.people = signed_out
        gone = says(row=[row[0], "Meifang Ordinary", TOM])[0] and bool(wait_for(lambda: is_seen() and not mic(), 8))
        picture("nobody-signed-in")
        other = {}
        for state in ("active", "closing", "opening", "unknown"):
            accounts.people = signed_out
            wait_for(lambda: is_seen() and not mic(), 8)
            accounts.people = [signed_out[0], someone(MEI, state), signed_out[2]]
            other[state] = bool(wait_for(lambda: is_seen() and mic(), 8))
        # Where the service does answer that a program records, that is said, with nobody signed in as well.
        records = lambda: (find(inspect.tree(), "lock-recording") or {}).get("label") == "Microphone in use"
        uses.tell([{"word": "microphone", "state": "open", "app": "org.example.Recorder", "name": "", "since": 5}])
        accounts.people = EVERYONE
        # (The program asks again after a pause, which has grown to 30 s by now: followAlways.ts.)
        arrived = bool(wait_for(lambda: is_seen() and records(), 45))
        accounts.people = signed_out
        time.sleep(2)  # as long as the sign of "not known" may take to go, and more
        says(row=[row[0], "Meifang Ordinary", TOM])
        kept_recording = bool(is_seen() and records())
        uses.tell(None)
        check("sign-in.no-microphone-sign-with-nobody-signed-in", gone, {"not known: gone": gone})
        check("sign-in.a-recording-is-said-with-nobody-signed-in", arrived and kept_recording, {"with somebody": arrived, "with nobody": kept_recording})
        check("sign-in.the-microphone-is-not-known-with-somebody-signed-in", stays and all(other.values()), {"as it began": stays, "with one of them": other})
        accounts.people = EVERYONE
        says(row=row)

        # Two choices in one fade (usePersonFade.ts), a letter in one, and what is said under the field.
        two = while_it_crosses((RIGHT, RIGHT), (LEFT, LEFT))
        ok, saw = says(chosen=[TOM], person=[TOM[0].upper(), TOM])
        keys(LEFT, LEFT)
        letter = while_it_crosses((RIGHT, KEYS["a"]), (ESCAPE, LEFT))
        crossed = "crossings" in two and "crossings" in letter
        check("sign-in.a-choice-and-a-letter-while-the-name-crosses",
              crossed and ok and two["crossings"][1] == two["crossings"][0] + 1 and two["somebody goes"] and TOM in two["large"] and "Meifang Ordinary" not in two["large"]
              and letter["crossings"][1] == 0 and not letter["somebody goes"] and letter["large"] == ["MO", "Meifang Ordinary"],
              {"two choices": two, "a letter": letter, "says": saw})
        keys(ESCAPE)
        says(chosen=[MEI], line="Signed in")
        note = while_it_crosses((RIGHT,), (LEFT,))
        gone = says(chosen=[TOM], line="")
        check("sign-in.the-line-of-the-one-before-goes-at-once", gone[0] and note.get("somebody goes") is True and note["else goes"] == [], note)
        keys(LEFT, LEFT)
        says(chosen=[ANN], line="")

        # The account that is shown goes, with something typed for it (T2472); and then the next one too.
        keys(RIGHT)
        says(chosen=[MEI])
        typed("abc")
        three = bool(wait_for(is_seen, 5, 0.01)) and dots()
        accounts.people = [EVERYONE[0], EVERYONE[2]]
        ok, saw = says(row=[row[0], TOM], chosen=[TOM], person=[TOM[0].upper(), TOM], field=f"Password for {TOM}", line="")
        left = dots()
        picture("one-has-gone")
        asked = tries("q", {"answer": "wrong", "seconds": 0})
        answered = says(line="Incorrect password. Try again.")[0]
        accounts.people = EVERYONE[:1]
        alone = says(row=[], person=["AO", "Annwyl Ordinary"], field="Password for Annwyl Ordinary", line="")
        check("sign-in.one-who-goes-gives-way-to-the-next", ok and three > 18 and left < 6 and answered and asked == [(TOM, "q")] and alone[0],
              {"says": saw, "dark in the field": [three, left], "asked for": [(u, len(p)) for u, p in asked], "and the last who is left": alone[1]})
        accounts.people = EVERYONE
        says(row=row, chosen=[ANN], line="")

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
        between = x + w + 3, y + h / 2
        click(*between)
        click(W / 2, H / 2)
        time.sleep(0.5)
        beside = says(chosen=[TOM])
        # (With nothing typed the button for Return is nothing to press.)
        its = {"on each": [hears(*middle(f"lock-other-{u}")) for u in (ANN, MEI, TOM)], "between them": hears(*between), "the button, empty": hears(*middle("lock-submit"))}
        typed("c")
        wait_for(is_seen, 5, 0.01)
        its["the button"] = bool(wait_for(lambda: hears(*middle("lock-submit")), 2, 0.05))
        keys(ESCAPE)
        check("sign-in.a-press-beside-them-chooses-nobody", *beside)
        check("sign-in.the-pointer-is-its-own-only-where-it-can-press", its == {"on each": [True] * 3, "between them": False, "the button, empty": False, "the button": True}, its)

        # The list changes between a press and its release: the same picture under the pointer, and then another's.
        # (The compositor answers for a frame behind the press that it has sent: then the program has the press.)
        at = middle(f"lock-other-{MEI}")
        button("press", *at)
        inspect.present()
        accounts.people = [*EVERYONE[:2], dict(EVERYONE[2], unsaved=True)]
        changed = says(line="Not everything was saved at the last sign-out.")
        button("release", *at)
        kept = says(chosen=[MEI])
        button("press", *middle(f"lock-other-{ANN}"))
        inspect.present()
        accounts.people = [EVERYONE[2], EVERYONE[0], EVERYONE[1]]
        moved = says(row=[TOM, "Annwyl Ordinary", "Meifang Ordinary, signed in"])
        button("release", *middle(f"lock-other-{TOM}"))
        other = says(chosen=[ANN])
        accounts.people = EVERYONE
        check("sign-in.a-press-is-for-whom-it-began-on", changed[0] and kept[0] and moved[0] and other[0], {"the same place": kept[1].get("chosen"), "another there": other[1].get("chosen")})
        says(row=row)
        press(f"lock-other-{TOM}")
        says(chosen=[TOM], line="")

        # Each step of a sign-in.
        steps = {}
        for step, sentence in (("checking", "Checking…"), ("starting", "Signing in…"), ("showing", "Signing in…")):
            n = program()["told"]
            accounts.holds = step
            if step == "checking":
                asked = tries()
            # (The sentence may be the one that is there already: it counts once the program is told of the step.)
            came = wait_for(lambda: accounts.at == step and program()["told"] > n, 5, 0.01)
            steps[step] = says(line=sentence)
            steps[step] = bool(came) and steps[step][0], steps[step][1]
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

        # Return by the pointer.
        n = len(accounts.tries)
        accounts.says = {"answer": "done"}
        typed(PASSWORD)
        wait_for(is_seen, 5, 0.01)
        press("lock-submit")
        wait_for(lambda: len(accounts.tries) > n, 5, 0.01)
        check("sign-in.the-round-button-is-return", accounts.tries[n:] == [(ANN, PASSWORD)], {"asked for": [u for u, _ in accounts.tries[n:]]})
        says(line="", field="Password for Annwyl Ordinary")

        # A wait, and Caps Lock.
        many = "Too many attempts. Try again in {}.".format
        tries("c", {"answer": "wrong", "seconds": 8})
        waits = says(line=lambda l: re.fullmatch(re.escape(many("SOME")).replace("SOME", "[2-8] seconds"), l) is not None)
        picture("waits")
        keys(CAPS)
        typed("c")
        keys(ESCAPE)
        with_caps = says(line=lambda l: l.startswith("Too many attempts."))
        last = says(10, line=many("1 second"))
        caps = says(line="Caps Lock is on")
        picture("caps-lock")
        keys(CAPS)
        none = says(line="")
        check("sign-in.a-wait-is-counted-and-goes-before-caps-lock", waits[0] and with_caps[0] and last[0] and caps[0] and none[0],
              {"waits": waits[1].get("line"), "with Caps Lock": with_caps[1].get("line"), "the last second": last[1].get("line"), "over": caps[1].get("line"), "Caps Lock off": none[1].get("line")})

        # Each reason for one that came to nothing.
        refused = lambda reason: {"answer": "unavailable", "reason": reason}
        # (An hour that is to come is not said, so the sentence is the same on each day; test/changedPassword.test.mjs has the days.)
        was_set = {"what": "password_by_administrator", "time": 4102444800, "by": {"name": "eve", "display_name": "Eve Quillfeather"}}
        reasons = [
            ({"answer": "wrong", "seconds": 0, "password_set": was_set}, "Your password was changed by Eve Quillfeather."),
            ({"answer": "wrong", "seconds": 0}, "Incorrect password. Try again."), ({"answer": "busy"}, "Another check is going on. Try again in a moment."),
            (refused("closing"), "Still signing out. Try again in a moment."),
            (refused("memory"), "There is not enough memory until someone signs out or closes apps."), (refused("space"), "There is not enough room to open this account."),
            *((refused(why), DAMAGED(why)) for why in ("image", "repair", "account")), ({"answer": "failed", "at": "frame"}, "The desktop did not start."),
            *((refused(why), GENERAL) for why in ("error", "request", "moon")),
        ]
        wrong = {}
        for says_what, sentence in reasons:
            tries("c", says_what)
            ok, saw = says(line=sentence)
            name = "changed" if "password_set" in says_what else says_what.get("reason", says_what["answer"])
            picture(f"refused-{name}")
            if not ok:
                wrong[name] = saw.get("line", saw)
            typed("c")
            if not (gone := says(line=""))[0]:
                wrong[f"{name}, and then a letter"] = gone[1].get("line", gone[1])
            keys(ESCAPE)
        check("sign-in.each-refusal-has-its-sentence", not wrong, {"sentences": len(reasons), "wrong": wrong})

        # With nobody signed in, no other desktop has the memory.
        accounts.people = [EVERYONE[0]]
        tries("c", refused("memory"))
        alone = says(line="There is not enough memory to open the desktop.", row=[])
        check("sign-in.says-what-memory-is-short-for", *alone)
        typed("c")
        keys(ESCAPE)

        # A folder that is open with no desktop to bring forward, and a state that this program does not know (T2507).
        accounts.people = [someone(ANN, "open"), someone(MEI, "moon"), EVERYONE[2]]
        asked = says(field="Password for Annwyl Ordinary", line="", row=["Annwyl Ordinary", "Meifang Ordinary", TOM])
        n = len(accounts.tries)
        keys(ENTER)
        time.sleep(0.4)
        did = len(accounts.tries) - n
        who = [user for user, _ in tries("c", {"answer": "wrong", "seconds": 0})]
        check("sign-in.an-open-folder-needs-the-password", asked[0] and did == 0 and who == [ANN], {**asked[1], "Return alone": did, "with the password": len(who)})
        typed("c")
        keys(ESCAPE)
        accounts.people = [EVERYONE[0]]
        says(line="", row=[])
        with_field = heard("Annwyl Ordinary")
        accounts.people = [dict(EVERYONE[0], state="closing")]
        no_field = says(field=None, line="Signing out…")[0] and heard("Annwyl Ordinary")
        check("sign-in.the-name-is-heard-where-no-field-says-it", no_field and not with_field, {"with a field": with_field, "with none": no_field})

        # Everybody is being signed out, and then not.
        accounts.people = [dict(p, state="closing") for p in EVERYONE]
        closing = says(field=None, line="Signing out…", person=["AO", "Annwyl Ordinary"])
        picture("signing-out")
        accounts.people = EVERYONE
        back = says(field="Password for Annwyl Ordinary", line="")
        check("sign-in.no-field-while-everybody-is-signed-out", closing[0] and back[0], {"then": closing[1], "after it": back[1]})

        # Restart, by the keys, with somebody signed in; and Shut Down, by the pointer, with nobody.
        drawn = lambda: texts(inspect.call("nodes"))
        card = lambda: texts(inspect.call("nodes"), "lock-leave")

        def comes(want, of=card):
            """What is there once it is `want`, or in the end; and whether it is."""
            last = []

            def look_again():
                nonlocal last
                with contextlib.suppress(OSError, InspectError):
                    last = of()
                    return is_seen() and (want(last) if callable(want) else last == want)
            return bool(wait_for(look_again, 5, 0.03)), last

        has_menu = lambda all: {"Restart", "Shut Down"} <= set(all)
        keys(TAB, ENTER)
        menu = comes(has_menu, drawn)
        picture("power-menu")
        keys(ENTER)
        question = comes(["Restart?", "Cancel", "Restart"])
        picture("restart-question")
        keys(ENTER)
        prepared = bool(wait_for(lambda: leaves.calls == ["Prepare"], 5, 0.01))
        goes = comes(["Restarting…"])
        leaves.say(error="com.rougeos.Leave.AdministratorNeeded", parameters={"people": [MEI, "ghost"], "more": 0})
        who = comes(["Everybody has to sign out first.", "Still signed in:", "Meifang Ordinary", "Somebody else"])
        picture("restart-people")
        check("sign-in.a-restart-asks-and-says-who-is-signed-in", menu[0] and "Sleep" not in menu[1] and question[0] and prepared and goes[0] and who[0] and leaves.calls == ["Prepare"],
              {"menu": menu[0], "question": question[1], "then": goes[1], "and": who[1], "called": leaves.calls})
        keys(ESCAPE)
        gone = comes([])
        press("lock-power")
        menu = comes(has_menu, drawn)
        keys(DOWN, DOWN, ENTER)
        question = comes(["Shut Down?", "Cancel", "Shut Down"])
        press("lock-leave-yes")
        wait_for(lambda: leaves.calls[1:] == ["Prepare"], 5, 0.01)
        leaves.say(parameters={"state": "ready"})
        called = bool(wait_for(lambda: leaves.calls[1:] == ["Prepare", "ShutDown"], 5, 0.01))
        leaves.say(parameters={"state": "begun"}, continues=True)
        # (What was there leaves with a fade, or at once.)
        left = lambda: [id for id in ("lock-field", "lock-person", "lock-controls", "lock-leave") if find(inspect.tree(), id)]
        begun = comes([], left)
        said = texts(inspect.call("nodes"), "lock-message")
        picture("shutting-down")
        n = len(accounts.tries)
        typed("abc", ENTER)
        time.sleep(0.3)
        still = left() == [] and is_seen() and len(accounts.tries) == n
        leaves.say(error="com.rougeos.Leave.Failed", parameters={"reason": "takenBack"})
        failed = comes(["The computer could not be shut down."])
        back = says(field="Password for Annwyl Ordinary", row=row, line="")
        check("sign-in.a-shutdown-has-the-time-and-that-alone", gone[0] and menu[0] and question[0] and called and begun[0] and said == ["Shutting down…"] and still and failed[0] and back[0],
              {"question": question[1], "called": leaves.calls[1:], "left": begun[1], "says": said, "nothing counts": still, "after it": failed[1], "back": back[0]})
        keys(ESCAPE)

        # More than five, the chosen one further on; and a thousand.
        accounts.people = [*EVERYONE, *(someone(f"person{c}") for c in "abcd")]
        says(more="3 more people")
        keys(*[RIGHT] * 5)
        ok, saw = says(chosen=["personc"], more="3 more people", row=[*row, "Personc Ordinary"], person=["PO", "Personc Ordinary"], field="Password for Personc Ordinary")
        picture("many")
        press("lock-others-more")
        time.sleep(0.5)
        still, is_its = says(chosen=["personc"])[0], hears(*middle("lock-others-more"))
        check("sign-in.more-than-five-and-a-press-on-the-rest-does-nothing", ok and still and not is_its, {**saw, "the pointer is the program's there": is_its})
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
            check(f"sign-in.{how}-in-the-middle-of-a-password", bool(covered) and len(accounts.tries) == whose + 1 and asked == [(ANN, PASSWORD)] and bool(again) and ok,
                  {"cover": bool(covered), "asked": len(asked), "started again": bool(again), "says": saw})

        # The longest list (greeter.py).
        accounts.people = [*EVERYONE, *(dict(someone(f"person-{i:04}".ljust(31, "x")), name="\U0001F600" * 256) for i in range(1020))]
        covered = wait_for(lambda: program()["shown"] == 0 and is_cover(picture("the-longest-list")), 10)
        asked = tries()
        check("sign-in.the-longest-list-has-the-cover-and-works", bool(covered) and asked == [(ANN, PASSWORD)], {"cover": bool(covered), "asked": len(asked)})
        check("sign-in.what-stands-under-the-field-is-heard", not unheard, {"seen, and heard": unheard[:5]})
        has_run = True
    finally:
        stop(comp, log, log_path, "sign-in.log")
    if has_run:
        # Nothing of anybody is left behind, now that all of it has ended.
        files = {os.path.relpath(os.path.join(d, n), home): open(os.path.join(d, n), "rb").read().lower() for d, _, fs in os.walk(home) for n in fs}
        others = [n for n in files if not n.startswith(".cache/")]
        said = open(log_path, "rb").read().lower()
        told_of = lambda text: [w for w in (ANN, MEI, TOM, "ordinary", "person-", "quillfeather", PASSWORD, PASSWORD[:6]) if w.encode() in text]
        check("sign-in.leaves-nothing-of-anybody", not others and not any(map(told_of, files.values())) and not told_of(said),
              {"files that are no cache": others, "caches": len(files), "their bytes": sum(map(len, files.values())), "names in the log": len(told_of(said)), "its lines": said.count(b"\n")})


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
