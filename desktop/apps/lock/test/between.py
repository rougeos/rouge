#!/usr/bin/env python3
"""The way to another person on one's own locked screen, as the program of the locked screen draws it, as it
ships, under our compositor (T2316). The compositor's own check (desktop/compositor/test/steps/between_people.py)
holds what is asked and answered, and when a key counts; this one holds the program:

- the button for somebody else is there only where the account service can bring somebody, and shows its name
  under the pointer; a press asks once, and while a change runs it takes none;
- where the computer is known to have one account, there is no such button;
- while a change runs there is no field, the line under it stays where it is, and a change that takes long is
  said; and each reason for one that came to nothing has its sentence, also a reason that is not known here;
- a screen that nobody picked has no field, and says how it comes: by Escape, or a press anywhere on it. One
  that was picked never says so;
- after an hour behind another session its first picture has the time of that moment.

The account service is a stand-in, with the words of desktop/compositor/docs/proposals/between-people-line.md.
Our compositor's binary as for the locked screen's check (lock.py). Linux:

    python3 ../desktop/apps/lock/test/between.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, re, shutil, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
APP = os.path.join(KIT, "..", "desktop", "apps", "lock")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, start, stop, wait_for  # noqa: E402
from kitapp import Inspect, InspectError, find, inspect_path  # noqa: E402

BUILT = os.path.join(APP, "dist", "app.mjs")
BUNDLE = os.path.join(APP, "dist", "between.mjs")  # a copy, whose clock can be put forward
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 1200, 800
V, ESCAPE = 47, 1
# A shared runner is slow: how long something may take that is not timed here.
SOON = 20
ADA = "ada"
# Where the program reads the list of accounts (packages/system/src/accountsList.ts), here a folder of the check's.
LISTS = "/run/rouge/accounts-list/"
FIELD, BUTTON, NOTE = f"Password for {ADA}", "Sign In as Someone Else", "Signed in"
HINT = "Click or press Escape to enter your password."
CLOCK = """import { readFileSync as readAhead } from "node:fs";
const Clock = globalThis.Date;
const ahead = () => Number(readAhead(process.env.CHECK_AHEAD, "utf8"));
globalThis.Date = class extends Clock {
  constructor(...of) { if (of.length > 0) { super(...of); } else { super(Clock.now() + ahead()); } }
  static now() { return Clock.now() + ahead(); }
};
"""


class Accounts:
    """The account service's socket, for one's own locked screen: `heard` has what was asked on it."""

    def __init__(self, path):
        self.others, self.heard, self.number, self.line = False, [], 0, None
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(path)
        self.listener.listen(4)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        with contextlib.suppress(OSError):
            while True:
                s, _ = self.listener.accept()
                threading.Thread(target=self.hear, args=(s,), daemon=True).start()

    def hear(self, s):
        with contextlib.suppress(OSError, ValueError), s, s.makefile("rb") as told:
            s.sendall(json.dumps({"answer": "ready", "people": 1, **({"others": True} if self.others else {})}).encode() + b"\n")
            self.line = s
            for line in iter(told.readline, b""):
                self.heard.append(json.loads(line))

    def say(self, **word):
        self.line.sendall(json.dumps(word).encode() + b"\n")

    def begins(self):
        """The change that is asked for is taken."""
        self.number += 1
        self.say(step="changing", change=self.number)

    def changes(self):
        return [asked for asked in self.heard if asked["op"] == "change"]


def main():
    if not os.path.exists(BUILT):
        check("between.app", False, f"no bundle at {os.path.relpath(BUILT, KIT)} (behaviour.sh builds it)")
        return
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("between.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED between: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-between-", dir="/tmp")
    # (Its first line says which framework it was built for.)
    first, rest = open(BUILT).read().split("\n", 1)
    with open(BUNDLE, "w") as f:
        f.write(f"{first}\n{CLOCK}{rest.replace(LISTS, work + '/lists/')}")
    try:
        run(work)
    finally:
        os.remove(BUNDLE)
        saved = os.path.join(KIT, "tests", "results", "between")
        os.makedirs(saved, exist_ok=True)
        for name in os.listdir(work):
            if name.endswith(".png"):
                shutil.copy(os.path.join(work, name), saved)
        shutil.rmtree(work, ignore_errors=True)


def run(work):
    folder, ahead, script = (os.path.join(work, n) for n in ("shell.d", "ahead", "start"))
    lists = os.path.join(work, "lists")
    os.mkdir(lists, 0o700)

    def list_accounts(*names):
        """The account service's list for this person, an administrator: the first name is theirs."""
        rows = [{"account": name, "revision": 1, "name": name, "administrator": name == names[0], "own": name == names[0], "may": []} for name in names]
        with open(os.path.join(lists, "new"), "w") as f:
            json.dump({"version": 1, "complete": True, "accounts": rows}, f)
        os.replace(os.path.join(lists, "new"), os.path.join(lists, f"{os.getuid()}.json"))
    os.mkdir(folder, 0o700)
    with open(ahead, "w") as f:
        f.write("0")
    inspect = Inspect(inspect_path(os.path.join(work, "inspect")))
    # No system bus, so no battery in the bar: the pictures are the same on every machine.
    with open(script, "w") as f:
        f.write(f"rm -f {inspect.path} {inspect.path}.renderer\nexec env CHECK_AHEAD={ahead} KIT_INSPECT={inspect.path} "
                f"DBUS_SYSTEM_BUS_ADDRESS=unix:path={work}/no-bus {shutil.which('node')} {CLI} start --app {APP} --bundle {BUNDLE}\n")
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /bin/sh {script}\nlock = yes\n")
    accounts = Accounts(os.path.join(work, "accounts"))
    env = {"USER": ADA, "KIT_LANG": "en", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(work, "accounts")}
    comp, log, log_path, ctl = start(1, work, "between", "/bin/true", env, (W, H), more=("--shell-folders", folder, "--start", "locked"))

    def told(**order):
        answer = ask(ctl, order)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    program = lambda: told(cmd="lock_state")["program"]
    key = lambda code: told(cmd="test_key", code=code)
    event = lambda name: told(cmd="test_lock", event=name)

    def picture(name):
        with open(os.path.join(work, f"{name}.png"), "wb") as f:
            f.write(told(cmd="picture")["png"])

    def is_seen():
        """The program has drawn all that it was told, and it is what is seen."""
        p = program()
        return p["runs"] and p["told"] and p["drawn"] == p["told"] and p["shown"] == 1 and not told(cmd="frames")["due"]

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
        """What the screen says: by what assistive technology hears of it, and the line as it is drawn."""
        tree = inspect.tree()
        field, button, line = (find(tree, n) or {} for n in ("lock-field", "lock-somebody-else", "lock-message"))
        return {
            "field": field.get("label"), "button": button.get("label"), "is off": "disabled" in (button.get("states") or []),
            "line": "".join(texts(inspect.call("nodes"), "lock-message")), "spoken": line.get("label") or "", "line at": (line.get("bounds") or [0, 0])[1],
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

    def click(x, y):
        for state in ("press", "release"):
            told(cmd="test_button", x=round(x), y=round(y), state=state)

    def button():
        x, y, w, h = (find(inspect.tree(), "lock-somebody-else") or {"bounds": (0, 0, 0, 0)})["bounds"]
        assert w >= 30 and h >= 30 and x >= 0 and y >= 0 and x + w <= W and y + h <= H, f"the button is not on the screen: {x, y, w, h}"
        return x + w / 2, y + h / 2

    def power():
        return (find(inspect.tree(), "lock-power") or {}).get("bounds")

    def press():
        click(*button())

    def named():
        """The button's name is on the screen, as a text."""
        return BUTTON in texts(inspect.call("nodes"))

    def asks():
        """A press on the button: whether the service was asked, once."""
        n = len(accounts.changes())
        press()
        wait_for(lambda: len(accounts.changes()) > n, 3, 0.01)
        time.sleep(0.2)
        return accounts.changes()[n:] == [{"op": "change"}]

    try:
        if not wait_for(lambda: os.path.exists(ctl), 15) or not wait_for(is_seen, SOON):
            check("between.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return

        # A service that can bring nobody, and then one that can.
        ok, saw = says(SOON, field=FIELD, button=None, line=NOTE)
        check("between.no-button-where-nobody-can-come", ok and accounts.heard[:1] and accounts.heard[0]["op"] == "people", {"says": saw, "heard": accounts.heard[:1]})
        accounts.others = True
        accounts.line.shutdown(socket.SHUT_RDWR)
        # Until the accounts are read, nothing says that there is anybody to go to (T2595). That the service's
        # word was heard is seen by the button's coming with the list alone.
        again = wait_for(lambda: [asked["op"] for asked in accounts.heard].count("people") > 1, SOON)
        time.sleep(1)
        ok, saw = says(field=FIELD, button=None, line=NOTE)
        check("between.no-button-before-the-accounts-are-known", bool(again) and ok, saw)
        at, bar = saw.get("line at"), power()
        list_accounts(ADA)
        time.sleep(1)
        ok, saw = says(field=FIELD, button=None)
        picture("one-account")
        check("between.no-button-where-there-is-one-account", ok, saw)
        list_accounts(ADA, "meifang")
        ok, saw = says(SOON, field=FIELD, button=BUTTON, line=NOTE, **{"is off": False})
        picture("somebody-else")
        check("between.a-button-where-somebody-can", ok, saw)
        if not ok:
            print("without it nothing else can be asked for: the rest is not run", flush=True)
            return
        check("between.nothing-else-moves-as-the-button-comes", saw.get("line at") == at and power() == bar, {"line": [at, saw.get("line at")], "power": [bar, power()]})
        # And it goes with the second account, and comes back with one.
        list_accounts(ADA)
        gone, saw = says(field=FIELD, button=None)
        list_accounts(ADA, "meifang")
        back, after = says(field=FIELD, button=BUTTON)
        check("between.the-button-follows-the-accounts", gone and back, {"with one": saw, "with two": after})
        at_first = named()
        x, y = button()
        told(cmd="test_motion", x=x, y=y)
        shown = wait_for(named, 5, 0.05)
        wait_for(is_seen, 3)
        picture("its-name")
        told(cmd="test_motion", x=W / 2, y=H / 2)
        gone = wait_for(lambda: not named(), 5, 0.05)
        check("between.the-button-shows-its-name-under-the-pointer", not at_first and bool(shown) and bool(gone), {"before": at_first, "shown": bool(shown), "gone": bool(gone)})

        # A change that takes long.
        key(V)
        asked = asks()
        none, before = says(field=None, line=NOTE, **{"is off": True})
        accounts.begins()
        ok, saw = says(field=None, button=BUTTON, line="One moment…", spoken="One moment…", **{"is off": True, "line at": at})
        picture("changing")
        n = len(accounts.changes())
        press()
        time.sleep(0.5)
        check("between.a-change-has-no-field-and-is-said", asked and none and ok, {"asked once": asked, "at first": before, "then": saw, "the line was at": at})
        check("between.it-is-asked-for-once", asked and len(accounts.changes()) == n, {"asked": len(accounts.changes()), "before the second press": n})

        # What came of it.
        accounts.say(answer="back", change=accounts.number, reason="silent")
        words = {"silent": "The sign-in screen does not answer."}
        came = {"silent": says(field=FIELD, line=words["silent"], spoken=words["silent"], **{"is off": False})}
        for why, words[why] in (("memory", "There is not enough memory until someone signs out or closes apps."), ("error", "Cannot change now."), ("moon", "Cannot change now."),
                                ("closing", "Still signing out. Try again in a moment."), ("busy", "Try again in a moment.")):
            asked = asks()
            accounts.say(**({"answer": "busy"} if why == "busy" else {"answer": "unavailable", "reason": why}))
            ok, saw = says(field=FIELD, line=words[why], spoken=words[why], **{"is off": False})
            picture(f"refused-{why}")
            came[why] = (asked and ok, saw)
        check("between.each-reason-has-its-sentence", all(ok for ok, _ in came.values()), {why: saw for why, (ok, saw) in came.items() if not ok} or list(words.values()))

        # Nobody picked it: by Escape, and by a press.
        for how, comes in (("escape", lambda: key(ESCAPE)), ("a-press", lambda: click(W / 2, H / 2))):
            event("away")
            time.sleep(0.3)
            event("front")
            ok, saw = says(field=None, line=HINT, spoken=HINT, button=BUTTON, **{"line at": at})
            picture(f"unpicked-{how}")
            key(V)
            time.sleep(0.3)
            still, then = says(1, field=None, line=HINT)
            comes()
            back, after = says(field=FIELD, line=NOTE)
            check(f"between.a-screen-that-nobody-picked-by-{how}", ok and still and back, {"says": saw, "after a letter": then, "and then": after})

        # Brought back while a change ran: why, also once Escape has brought the field. The next takes it away.
        asked = asks()
        accounts.begins()
        time.sleep(0.2)
        event("away")
        time.sleep(0.3)
        event("front")
        accounts.say(answer="back", change=accounts.number, reason="silent")
        ok, saw = says(field=None, line=words["silent"], spoken=words["silent"], **{"is off": False, "line at": at})
        key(ESCAPE)
        then, after = says(field=FIELD, line=words["silent"])
        key(ESCAPE)
        back, last = says(field=FIELD, line=NOTE)
        check("between.brought-back-it-says-why", asked and ok and then and back, {"says": saw, "after Escape": after, "after another": last})

        # Picked: the field is there with no word of how it comes. And an hour later.
        hour = 61 * 60
        event("away")
        time.sleep(0.5)
        with open(ahead, "w") as f:
            f.write(str(hour * 1000))
        accounts.number += 1
        accounts.say(say="get_ready", change=accounts.number, picked=True)
        ready = wait_for(lambda: {"op": "drawn", "change": accounts.number} in accounts.heard, 3, 0.01)
        time.sleep(0.5)
        event("front")
        began, lines, times = time.monotonic(), set(), []
        while time.monotonic() < began + 2.5:
            with contextlib.suppress(OSError, InspectError):
                tree = inspect.tree()
                lines.add((find(tree, "lock-message") or {}).get("label") or "")
                clock = re.findall(r'"label": "(\d+:\d\d)[^"]*, [A-Z][a-z]+day', json.dumps(tree, ensure_ascii=False))
                if clock and clock[0] not in times:
                    times.append(clock[0])
        ok, saw = says(field=FIELD, line=NOTE)
        now = [time.strftime("%I:%M", time.localtime(time.time() + hour - earlier)).lstrip("0") for earlier in (0, 60)]
        picture("an-hour-later")
        check("between.a-screen-that-was-picked-does-not-say-how", bool(ready) and ok and lines == {NOTE}, {"drawn": bool(ready), "lines": sorted(lines), "says": saw})
        check("between.the-first-time-is-the-right-one", bool(times) and set(times) <= set(now), {"showed": times, "it is": now[0]})
    finally:
        stop(comp, log, log_path, "between.log")


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
