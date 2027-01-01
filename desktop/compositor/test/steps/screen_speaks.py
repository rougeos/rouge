"""What the locked screen and the sign-in screen have said of themselves (T2709, spoken.rs): the drawing program's
sentences, the marks of typing, the name on the cover where no program draws, and that the reader was on, kept for
the sign-in screen (reader_kept.rs). The check is the program that draws the screen, the voice (the voice step's
stand-in) and the account service that keeps the word.

The list of secrets (rows of kit/docs/proposals/speech-before-sign-in.md, section 4) is checked over all that the
voice was told and all of the compositor's log: a marker typed or shown is in neither, no letter of one by itself,
nor the number of its characters.

Each of these is a fault that was put back and seen here: at the lock a mark for each character; a mark at Return; a
typed letter said; the number of characters said; a sentence on the open desktop; a sentence of an older screen, or
of another person's, said; no time between two sentences; what is said written to the log; the cover's name not said
under a program that hangs; a session that starts, the kept file or our own shell telling the service; its answer not taken."""

import importlib.util
import json
import os
import socket
import time

SECONDS = (60, 0)  # pixman and gles
F5, META, CTRL, LEFT, RIGHT = 63, 125, 29, 105, 106
# Markers: what is typed for a password and a recovery key, and the name of an app that asks.
PASSWORD, RECOVERY, APP = "vexqjypzwkbm", "qzrtmwpklnv", "Xylophagous"
MARKS = ("tick", "tock")


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: the screens speak: {what} (T2709)")
    person(hc, renderer, target, work, say)
    sign_in(hc, renderer, target, work, say)
    setup(hc, renderer, target, work, say)


class Screen:
    """A compositor's side of one of the two: the drawing program (`d`), the voice, the keys."""

    def __init__(self, hc, ctl, voice, logged):
        self.hc, self.ctl, self.voice, self.logged = hc, ctl, voice, logged
        self.d = None

    def texts(self, since=0):
        return self.voice.texts()[since:]

    def mark(self):
        """From here on."""
        return len(self.voice.texts())

    def heard(self, text, within=3, since=0):
        return bool(self.hc.wait_for(lambda: text in self.texts(since), within, 0.02))

    def marks(self, since):
        return [t for t in self.texts(since) if t in MARKS]

    def marked(self, since, want, within=2):
        """These marks, and no more for a while."""
        self.hc.wait_for(lambda: self.marks(since) == want, within, 0.02)
        time.sleep(0.3)
        return self.marks(since) == want

    def until(self, pred, timeout=5):
        return bool(self.hc.wait_for(lambda: pred(self.d.answers()), timeout, 0.02))

    def now(self):
        self.d.answers()
        return self.d.told()["n"]

    def says(self, *texts, of=None, lang="de"):
        """The program says these, each in a line of its own, all in one write."""
        of = self.now() if of is None else of
        # (Letters as they are, as the real program writes them.)
        self.d.says(*(json.dumps({"say": {"of": of, "lang": lang, "text": t}}, ensure_ascii=False) for t in texts))

    def unsaid(self, text, **how):
        since = self.mark()
        self.says(text, **how)
        time.sleep(0.4)
        return text not in self.texts(since)

    def said(self, text, **how):
        since = self.mark()
        time.sleep(0.15)
        self.says(text, **how)
        return self.heard(text, since=since)

    def types(self, text, pause=0.0):
        for letter in text:
            self.hc.press(self.ctl, self.hc.KEYS[letter])
            time.sleep(pause)

    def key(self, *codes, held=()):
        self.hc.press(self.ctl, *codes, held=held)

    def reader(self, is_on):
        """By Command-F5, until the drawing program is told."""
        self.key(F5, held=(META,))
        return self.until(lambda t: ("reader" in t) is is_on)


def voice_at(hc, rt):
    os.mkdir(os.path.join(rt, "speech-dispatcher"), 0o700)
    return hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))


def person(hc, renderer, target, work, say):
    rt = os.path.join(work, renderer + "-screen-speaks-person")
    desktop = os.path.join(rt, "desktop")
    for folder in (rt, desktop):
        os.mkdir(folder, 0o700)
    voice = voice_at(hc, rt)
    keeper = hc.ReaderService(os.path.join(rt, "reader.sock"))
    env = {"ROUGE_COMPOSITOR_TEST_READER_KEEPER": keeper.path, "ROUGE_SHORTCUT_KEY_FOLDER": desktop, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/no-bus", "ROUGE_COMPOSITOR_LOG": "trace",
           "ROUGE_COMPOSITOR_TEST_TYPED_MS": "2500"}
    # (A kept choice from before, so that the session starts with the reader on.)
    with open(os.path.join(desktop, "screen-reader.json"), "w") as f:
        f.write('{"isOn": true}\n')
    spec = importlib.util.spec_from_file_location("step_it_is_you", os.path.join(os.path.dirname(os.path.abspath(__file__)), "it_is_you.py"))
    asks_step = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(asks_step)
    with open(os.path.join(os.path.dirname(asks_step.LINES), "administrator-lines.jsonl"), encoding="utf-8") as f:
        admin = next(l["to_compositor"] for l in map(json.loads, f) if l["name"] == "ask-restart")
    try:
        with hc.lock_draws(renderer, target, rt, "wayland-speaks", "right", env) as (c, born):
            logged = c.logged
            s = Screen(hc, c.ctl, voice, logged)
            q = asks_step.Question(hc, c, born, say)
            q.service()
            q.program()
            s.d = q.d
            d = s.d
            words = keeper.words

            # A session that starts says nothing to the service, and neither does the kept file or our shell.
            on = s.until(lambda t: "reader" in t)
            c.menu("feed-write " + b'{"reader":"off"}\n'.hex())
            off = s.until(lambda t: "reader" not in t)

            def is_kept_off():
                try:
                    with open(os.path.join(desktop, "screen-reader.json")) as f:
                        return json.load(f).get("isOn") is False
                except (OSError, ValueError):
                    return False

            # (The compositor's own write of "off" comes after the state: ours is not to be overtaken by it.)
            off = bool(hc.wait_for(is_kept_off)) and off
            with open(os.path.join(desktop, "screen-reader.json"), "w") as f:
                f.write('{"isOn": true}\n')
            again = s.until(lambda t: "reader" in t)
            time.sleep(0.3)
            say(on and off and again and keeper.conns == 0, f"a session that starts, its kept choice and our shell tell the service nothing: {on}, {off}, {again}, {words()}")
            off = s.reader(False)
            hc.wait_for(lambda: len(keeper.lines) == 1)
            on = s.reader(True)
            hc.wait_for(lambda: len(keeper.lines) == 2)
            numbers = [line["number"] for line in keeper.lines]
            say(off and on and words() == [False, True] and keeper.conns == 1 and numbers[0] < numbers[1],
                f"each press of the keys does, on one connection with rising numbers: {keeper.lines}, {keeper.conns}")

            # Rows 3 to 7 and 9 to 11: the open desktop, where the screen reader reads.
            c.win(f"title {APP}")
            since = s.mark()
            say(s.unsaid(f"{APP} Kontoeinstellungen"), "a sentence of the program's on the open desktop is not said")
            c.click_window()
            s.types(PASSWORD)
            time.sleep(0.3)
            say(s.texts(since) == [] and voice.conns == [], f"rows 4 to 7: what is typed in a window is nothing to the voice: {s.texts(since)}")
            n = q.stands(admin)
            s.types(PASSWORD)
            q.until(typed=len(PASSWORD))
            is_unsaid = s.unsaid(f"{APP}: Password for Paul")
            say(q.told().get("typed") == len(PASSWORD) and is_unsaid and s.texts(since) == [],
                f"row 3: of an administrator's question, and of what is typed for it, nothing: {s.texts(since)}")

            # Rows 8 and 9: locked while a question stands, which ends; then the lock speaks.
            old = s.now()
            s.key(hc.KEYS["q"], held=(CTRL, META))
            locked = s.until(lambda t: t["stage"] == "locked" and "question" not in t)
            is_said = s.said("Password for Ada")
            say(locked and is_said and voice.asked("SET self LANGUAGE de") >= 1, f"locked, the program's sentence is said in its language: {s.texts(since)}")
            say(s.unsaid(f"{APP} fragt", of=old), "and one of a state from before the lock is not")
            say(s.said("Restart? Open apps will be closed. Restart, button."), "row 8: the question before a restart is said")
            q.ends(n)

            # Row 1: the password and the recovery key, with the reader turned off and on in the middle.
            time.sleep(0.3)
            since = s.mark()
            s.types(PASSWORD)
            one = s.marked(since, ["tick"])
            s.key(hc.ESCAPE)
            say(one and s.marked(since, ["tick", "tock"]), f"row 1: one mark as the field fills and one as it empties, however long the password: {s.marks(since)}")
            since = s.mark()
            s.types(RECOVERY + RECOVERY + RECOVERY)
            one = s.marked(since, ["tick"])
            for _ in range(len(RECOVERY) * 3):
                s.key(hc.BACKSPACE)
            say(one and s.marked(since, ["tick", "tock"]), f"row 1: and for a recovery key taken back one by one: {s.marks(since)}")
            since = s.mark()
            s.types(PASSWORD)
            s.key(hc.ENTER)
            wrong = s.until(lambda t: t["check"] == "wrong")
            say(wrong and s.marked(since, ["tick"]), f"Return is no mark, nor the field's emptying with the answer: {wrong}, {s.marks(since)}")
            since = s.mark()
            s.types(PASSWORD)
            say(s.marked(since, ["tick", "tock"], 4), f"what is typed goes after its time, which is a mark: {s.marks(since)}")

            # The word has a connection of its own: a password is checked as before, whatever becomes of it.
            def checked():
                """A wrong password, typed and answered soon."""
                s.types(PASSWORD)
                s.until(lambda t: t.get("typed", 0) > 0)
                began = time.monotonic()
                s.key(hc.ENTER)
                is_wrong = s.until(lambda t: t["check"] == "wrong" and t.get("typed", 0) == 0)
                return is_wrong and time.monotonic() - began < 4

            c.accounts.takes = 4.0
            before = len(keeper.lines)
            s.types(PASSWORD)
            s.key(hc.ENTER)
            checking = s.until(lambda t: t["check"] == "checking")
            pressed = s.reader(False) and s.reader(True)
            is_said = bool(hc.wait_for(lambda: words()[-1:] == [True] and len(words()) > before, 1))
            is_checking = s.d.answers().get("check") == "checking"
            wrong = s.until(lambda t: t["check"] == "wrong")
            say(checking and pressed and is_said and is_checking and wrong,
                f"a press while a password is checked is said at once, and the check goes on: {checking}, {is_said}, {is_checking}, {wrong}")
            c.accounts.takes, keeper.says = 0.0, "account"
            lost = logged().count("cannot be checked now")
            time.sleep(0.3)
            pressed = s.reader(False) and s.reader(True)
            is_done = checked()
            say(pressed and is_done and logged().count("cannot be checked now") == lost and "says `unavailable` (account)" in logged(),
                f"an answer of no to the word is a line in the log, and the password is checked as before: {pressed}, {is_done}")
            keeper.says = None
            pressed = s.reader(False) and s.reader(True)
            is_done = checked()
            say(pressed and is_done, f"with a service that does not answer the word, a password is checked as soon as ever: {pressed}, {is_done}")

            # A press counts wherever the screen has gone since. (A new connection after the one that was given up.)
            keeper.says = "on"
            # (It goes once the word before it has been given up.)
            before = len(keeper.lines)
            s.reader(False)
            hc.wait_for(lambda: len(keeper.lines) == before + 1, 14)
            time.sleep(0.3)
            before, conns, keeper.drops = len(keeper.lines), keeper.conns, 1
            on = s.reader(True)
            hc.wait_for(lambda: len(keeper.lines) == before + 2)
            time.sleep(0.3)
            say(on and words()[before:] == [True, True] and keeper.conns == conns + 1,
                f"a connection that closes under the word: it is said once more on a new one: {words()[before:]}, {keeper.conns - conns}")
            keeper.holds.clear()
            before = len(keeper.lines)
            off = s.reader(False)
            hc.wait_for(lambda: len(keeper.lines) == before + 1)
            on = s.reader(True)
            hc.told_to(c.ctl, {"cmd": "test_lock", "event": "away"})
            time.sleep(0.3)
            keeper.holds.set()
            hc.wait_for(lambda: len(keeper.lines) == before + 2)
            hc.told_to(c.ctl, {"cmd": "test_lock", "event": "front"})
            say(off and on and words()[before:] == [False, True], f"a press just before another session is in front is said all the same: {words()[before:]}")
            others = set(c.accounts.ops) - {"check", "people", "change", "drawn", "will_open", "locked", "setting_up", "shown", "no", "asked", "approve", "confirm", "decline"}
            say("check" in c.accounts.ops and not others and c.accounts.readers == [],
                f"on the connection that checks passwords only its words and the changes' are written: {sorted(set(c.accounts.ops))}")
            s.key(hc.ESCAPE)
            s.until(lambda t: t.get("field") is True)
            since = s.mark()
            s.types(PASSWORD[:5])
            # (The first mark is waited for: a sentence that has not left is replaced by the next order, and the
            # keys that turn the reader off would take it with them.)
            s.marked(since, ["tick"])
            s.reader(False)
            s.types(PASSWORD[5:])
            s.reader(True)
            s.key(hc.ESCAPE)
            say(s.marked(since, ["tick", "tock"]), f"row 1: with the reader off and on in the middle: {s.marks(since)}")

            # Rows 9 to 11: nothing of an app's name, at the lock either.
            found = hc.never_said(voice, logged(), [PASSWORD, RECOVERY])
            say(found == [], f"rows 1 and 3 to 7: of what was typed nothing is told the voice or the log: {found}")
            told = voice.told().decode(errors="replace")
            say(APP not in told and APP not in logged(), f"rows 9 to 11: and of an app's name nothing: {APP in told}, {APP in logged()}")

            # What is of an older screen.
            for what, does in (
                ("a sleep", lambda: hc.told_to(c.ctl, {"cmd": "test_lock", "event": "sleep"})),
                ("an unlock and a lock", lambda: (hc.told_to(c.ctl, {"cmd": "unlock"}), s.until(lambda t: t["stage"] == "open"), hc.told_to(c.ctl, {"cmd": "lock"}), s.until(lambda t: t["stage"] == "locked"))),
                ("the reader off and on", lambda: (s.reader(False), s.reader(True))),
                ("another session in front", lambda: (hc.told_to(c.ctl, {"cmd": "test_lock", "event": "away"}), hc.told_to(c.ctl, {"cmd": "test_lock", "event": "front"}))),
            ):
                old = s.now()
                does()
                time.sleep(0.3)
                is_dropped = s.unsaid(f"old before {what}", of=old)
                say(is_dropped and s.said(f"new after {what}"), f"after {what} a sentence of a state from before is not said, a new one is: {is_dropped}")

            # Length and rate.
            time.sleep(0.3)
            since = s.mark()
            s.says(*(f"burst {i}." for i in range(40)))
            every = " ".join(f"burst {i}." for i in range(40))
            is_heard = s.heard(every, since=since)
            say(is_heard, f"what is said at once is said as one, none left out: {s.texts(since)[:4]}")
            since = s.mark()
            time.sleep(0.15)
            s.says("First.")
            time.sleep(0.02)
            s.says("Second.")
            s.says("Third.")
            is_heard = s.heard("Second. Third.", since=since)
            say(is_heard and "First." in s.texts(since), f"nor of those that come within a tenth of a second: {s.texts(since)}")
            since = s.mark()
            time.sleep(0.15)
            s.says(*(f"long {i:03} " + "x" * 90 + "." for i in range(30)))
            is_heard = bool(hc.wait_for(lambda: any("long 029" in t for t in s.texts(since)), 3, 0.02))
            say(is_heard and all(len(t.encode()) <= 1000 for t in s.texts(since)), f"of more than the voice takes the oldest go: {[t[:8] for t in s.texts(since)]}")
            since, n = s.mark(), s.now()
            began = time.monotonic()
            for i in range(60):
                s.says(f"flood {i}.", of=n)
                time.sleep(0.01)
            is_heard = bool(hc.wait_for(lambda: any(t.endswith("flood 59.") for t in s.texts(since)), 3, 0.02))
            most = (time.monotonic() - began) / 0.1 + 2
            floods = [t for t in s.texts(since) if "flood" in t]
            say(is_heard and len(floods) <= most, f"one after the other they are passed on a tenth of a second apart, and the last is said: {len(floods)} of 60, {most:.0f} at most")
            is_cut = s.said("長" * 1000)
            say(not is_cut and any(t.startswith("長") and len(t.encode()) <= 1000 for t in s.texts()), "the longest that the program sends is cut and said")
            since = s.mark()
            # (A session that has been behind another has no field until Escape asks for one.)
            s.key(hc.ESCAPE)
            s.until(lambda t: t.get("field") is True)
            # (From here on it is not answered for a while: what a program that hangs is.)
            s.types("zzz")
            is_marked = s.marked(since, ["tick"])
            say(is_marked, f"a program that does not answer changes nothing of the marks: {s.texts(since)}, {d.told()}, {hc.lock_state(c.ctl)}")
            s.key(hc.ESCAPE)
            # (The mark of the emptying is waited for, so that it is not counted below.)
            s.marked(since, ["tick", "tock"])

            # What ends the program: a line too long, and a word of a state that it was not told.
            for what in ("too long", "of a state to come", "of a state to come after a good one"):
                lines = [{"say": {"of": 1, "lang": "de", "text": "a" * 5000}}] if what == "too long" else [{"say": {"of": s.now() + 100, "lang": "de", "text": "to come"}}]
                if what.endswith("good one"):
                    lines = [{"say": {"of": s.now(), "lang": "de", "text": "of one that is at fault"}}, {"drawn": s.now() + 100}]
                time.sleep(0.15)
                since = s.mark()
                d.says(*lines)
                gone = bool(hc.wait_for(lambda: d.p("pid") == "(probe gone)", 5, 0.05))
                time.sleep(0.3)
                say(gone and s.texts(since) == [], f"a line {what} ends the program, and nothing is said of it: {gone}, {s.texts(since)}")
                d = s.d = born()
                s.until(lambda t: t.get("stage") == "locked")
                d.up()

            # The service gone: the keys work, with one line a press.
            keeper.stop()
            time.sleep(0.3)
            # (A thread of its own writes it, and of two words that wait it says the last alone. So each press has its
            # line before the next.)
            before = logged().count("is not kept")
            lines = lambda: logged().count("is not kept") - before
            works = [s.reader(is_on) and bool(hc.wait_for(lambda: lines() == n, 5, 0.02)) for n, is_on in ((1, False), (2, True))]
            say(works == [True, True] and lines() == 2, f"with no service the keys work, with one line each: {works}, {lines()}")
        say(keeper.words()[-1:] == [True], f"a session that ends tells the service nothing: {keeper.words()[-3:]}")
    finally:
        keeper.stop()
        voice.close()


def sign_in(hc, renderer, target, work, say):
    rt = os.path.join(work, renderer + "-screen-speaks-sign-in")
    folder, draws = os.path.join(rt, "shell.d"), os.path.join(rt, "draws")
    os.makedirs(folder, 0o700)
    with open(os.path.join(folder, "draws.shell"), "w") as f:
        f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {draws}\nlock = yes\n")
    voice = voice_at(hc, rt)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(draws)
    listener.listen(4)
    ann, tom = "annwyl", "tomasz"
    a = hc.Accounts(os.path.join(rt, "accounts"), "right", [{"user": u, "name": u.title(), "state": "inactive", "unsaved": False} for u in (ann, tom)])
    a.last, words = ann, a.readers
    kept = os.path.join(rt, "kept")
    of_all = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(rt, "accounts"), "ROUGE_COMPOSITOR_LOG": "trace",
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/no-bus", "ROUGE_COMPOSITOR_TEST_READER_KEPT": kept}
    runs = []

    def start(name, shell=folder, env={}, is_quiet=False):
        args = ("--shell-folders", shell) if shell else ("--no-shell-folders",)
        comp, ctl, _, log = hc.lock_start(renderer, target, rt, name, None, {**of_all, **env}, args)
        logged = lambda: open(os.path.join(rt, name + ".log"), errors="replace").read()
        runs.append((comp, log, logged))
        s = Screen(hc, ctl, voice, logged)
        if shell:
            s.d = hc.LockDrawer(listener, 10)
            # (`is_quiet`: it is read and not answered, so that no picture of it counts as drawn.)
            told = lambda t: t.get("stage") == "locked" and t.get("people")
            is_told = hc.wait_for(lambda: told(s.d.told()), 5, 0.02) if is_quiet else s.until(told)
            assert is_told, f"it is told nothing: {s.d.told()}"
            s.d.up()
        return s, comp, log

    try:
        # Never on, and every word that is not "on": silent.
        for n, text in enumerate((None, "off\n", "yes\n", "on", "link")):
            if text == "link":
                os.unlink(kept)
                with open(kept + ".on", "w") as f:
                    f.write("on\n")
                os.symlink(kept + ".on", kept)
            elif text is not None:
                with open(kept, "w") as f:
                    f.write(text)
            s, comp, log = start(f"wayland-silent-{n}")
            is_unsaid = s.unsaid("Password for Annwyl")
            say(is_unsaid and "reader" not in s.d.told() and voice.conns == [] and words == [], f"with {text!r} kept the sign-in screen is silent: {s.texts()}")
            if n < 4:
                hc.stop(comp, log)
                s.d.p.close()

        # Turned on by the keys.
        since = s.mark()
        on = s.reader(True)
        hc.wait_for(lambda: words)
        say(on and s.heard("Screen reader on") and words == [True] and a.reader_asks == [{"op": "reader", "on": True}],
            f"Command-F5 there tells the service, with no number: {a.reader_asks}")
        say(s.said("Password for Annwyl"), "and the program's sentence is said")
        since = s.mark()
        for _ in range(10):
            s.now()
            time.sleep(0.2)
        say(s.texts(since) == [], f"while the program draws, the cover's name is not said beside it: {s.texts(since)}")

        # Row 2.
        time.sleep(0.3)
        since = s.mark()
        s.types(PASSWORD, pause=0.15)
        ticks = s.marked(since, ["tick"] * len(PASSWORD))
        say(ticks, f"row 2: a mark for each character: {s.marks(since)}")
        since = s.mark()
        for _ in range(3):
            s.key(hc.BACKSPACE)
            time.sleep(0.15)
        s.key(hc.ESCAPE)
        say(s.marked(since, ["tock"] * 4), f"and another for one taken back, one for all with Escape: {s.marks(since)}")
        s.types(PASSWORD)
        time.sleep(0.3)
        since = s.mark()
        s.key(hc.ENTER)
        sent = bool(hc.wait_for(lambda: a.tries, 5)) and a.tries[0].raw == PASSWORD.encode()
        s.until(lambda t: t["check"] == "wrong")
        found = hc.never_said(voice, s.logged(), [PASSWORD])
        say(sent and s.marks(since) == [] and found == [], f"row 2: Return is no mark, and of the password nothing is told the voice or the log: {sent}, {s.marks(since)}, {found}")

        # The reader comes on under a program that draws, and that hangs with what it is then told.
        off = s.reader(False)
        time.sleep(0.3)
        since = s.mark()
        s.key(F5, held=(META,))
        # (In the language of the screen's sentences before it, which are German.)
        is_both = s.heard(f"Bildschirmleser ein. {ann}", 4, since)
        say(off and is_both, f"it comes on and the program hangs: that it is on and the name are both heard: {s.texts(since)}")
        # (Its number is read and not answered: an answer would be its catching up.)
        say(s.unsaid("Too late", of=s.d.told()["n"]), "and what the late program then says is not said")
        s.until(lambda t: t.get("reader") is not None)
        time.sleep(0.3)

        # Another person.
        s.said("Password for Annwyl")
        cancels = voice.asked("CANCEL self")
        old = s.now()
        s.key(RIGHT)
        chosen = s.until(lambda t: t.get("chosen") == tom)
        is_cut = bool(hc.wait_for(lambda: voice.asked("CANCEL self") > cancels, 2, 0.02))
        say(is_cut, "another is chosen: what is being said of the one before is stopped")
        is_dropped = s.unsaid("Password for Annwyl again", of=old)
        say(chosen and is_dropped and s.said("Password for Tomasz"), f"another is chosen: what was said of the one before is not said: {is_dropped}")

        # One that hangs, as one that is not answered for does: the cover's name, and a new one with another choice.
        since = s.mark()
        s.key(LEFT)
        is_named = s.heard(ann, 4, since)
        s.key(RIGHT)
        say(is_named and s.heard(tom, 4, since) and s.texts(since) == [ann, tom], f"with a program that does not answer the compositor says the name that the cover shows: {s.texts(since)}")

        # Kept: on from the start, with no key, and nothing told to the service.
        hc.stop(comp, log)
        s.d.p.close()
        os.unlink(kept)
        with open(kept, "w") as f:
            f.write("on\n")
        del words[:]
        since = s.mark()
        s, comp, log = start("wayland-kept", is_quiet=True)
        first = next((l for l in s.d.lines() if "n" in l), {})
        since_drawn = s.mark()
        s.d.says({"say": {"of": s.d.told()["n"], "lang": "de", "text": "Before its picture"}})
        time.sleep(0.3)
        is_waiting = "Before its picture" not in s.texts(since_drawn)
        s.d.answers()
        say(is_waiting and s.heard("Before its picture", since=since_drawn), f"what a program says before its picture is here waits for it: {is_waiting}")
        is_said = s.said("Password for Annwyl")
        say("reader" in first and is_said and words == [], f"kept on, the reader is on from the first state and speaks without a key: {first.get('reader')}, {is_said}, {words}")
        off = s.reader(False)
        hc.wait_for(lambda: words)
        say(off and words == [False], f"and the keys turn it off and say so: {words}")
        hc.stop(comp, log)
        s.d.p.close()

        # A screen that goes dark: nothing is said on it.
        since = s.mark()
        s, comp, log = start("wayland-dark", env={"ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS": "60"})
        s.now()
        is_dark = s.until(lambda t: t.get("rests") is True, 15)
        time.sleep(0.5)
        say(is_dark and s.unsaid("Said in the dark"), f"on a screen that is dark nothing is said: {is_dark}, {s.texts(since)}")
        hc.stop(comp, log)
        s.d.p.close()
        del words[:]

        # No program at all.
        since = s.mark()
        s, comp, log = start("wayland-no-program", shell=None)
        say(s.heard(ann, 8, since), f"with no program the cover's name is said: {s.texts(since)}")
    finally:
        for comp, log, _ in runs:
            if comp.poll() is None:
                hc.stop(comp, log)
        a.stop()
        listener.close()
        voice.close()


def setup(hc, renderer, target, work, say):
    """First setup says it too, on a connection of its own."""
    rt = os.path.join(work, renderer + "-screen-speaks-setup")
    os.mkdir(rt, 0o700)
    voice = voice_at(hc, rt)
    a = hc.Accounts(os.path.join(rt, "accounts"), "right", [])
    env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_LOG": "trace", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/no-bus",
           "ROUGE_COMPOSITOR_TEST_READER_KEEPER": a.path}
    comp = None
    try:
        comp, ctl, _, log = hc.lock_start(renderer, target, rt, "wayland-setup", None, env, ("--no-shell-folders",), how="open")
        hc.press(ctl, F5, held=(META,))
        hc.wait_for(lambda: a.readers == [True])
        hc.press(ctl, F5, held=(META,))
        hc.wait_for(lambda: len(a.readers) == 2)
        say(a.readers == [True, False], f"in first setup each press is said: {a.readers}")
    finally:
        if comp is not None:
            hc.stop(comp, log)
        a.stop()
        voice.close()
