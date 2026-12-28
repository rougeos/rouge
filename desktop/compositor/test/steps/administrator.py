"""The account service puts a question for an administrator (T2380; administrator.rs), and nothing here can show one
yet: each is declined, whatever it asks and wherever the compositor is. The service is the check's own, and the
questions are the base system's (test/administrator-lines.jsonl).

And nothing that the service says of a question opens the lock, or gets in the way of its check."""
import contextlib
import json
import os
import time

SECONDS = (16, 0)
LINES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "administrator-lines.jsonl")


def step(hc, renderer, target, work):
    # (Nothing of it is drawn.)
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-administrator")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2380)")
    with open(LINES, encoding="utf-8") as f:
        asks = [l["to_compositor"] for l in map(json.loads, f) if l.get("to_compositor", {}).get("say") == "ask"]
    person(hc, renderer, target, rt, say, asks)
    greeter(hc, renderer, target, rt, say, asks[0])


def line(**said):
    return json.dumps(said, ensure_ascii=False, separators=(",", ":")).encode() + b"\n"


def declined(question):
    return {"op": "decline", "question": question, "why": "cannot"}


def person(hc, renderer, target, rt, say, asks):
    right = "vexqjypzwkbm"
    with hc.lock_with(renderer, target, rt, "wayland-administrator", right) as c:
        a = c.accounts
        assert hc.wait_for(c.can_lock, 5), "the service is not found"
        words = lambda since: [asks for _, asks in a.words[since:]]
        number = iter(range(1, 1000))

        def puts(*lines):
            """(On a connection that has ended by itself nobody hears them, and what comes next tells.)"""
            with contextlib.suppress(OSError):
                a.speaker.sendall(b"".join(lines))

        def tells(*lines, n=1, within=3):
            """What the compositor says after these lines: `n` words, and nothing more for a while."""
            since = len(a.words)
            puts(*lines)
            hc.wait_for(lambda: len(a.words) >= since + n, within, 0.01)
            time.sleep(0.1)
            return words(since)

        def is_declined(ask):
            """A question is, and the connection goes on."""
            n, came = next(number), a.came
            got = tells(line(**{**ask, "question": n}))
            puts(line(say="ended", question=n, how="not_shown"))
            return got == [declined(n)] and a.came == came

        def ends(*lines, first=()):
            """These end the connection, after `first` is said; whether the next one takes questions."""
            came = a.came
            got = tells(*lines, n=len(first) + 1, within=8)
            is_over = got[:-1] == list(first) and got[-1:] and got[-1]["op"] == "people" and a.came == came + 1
            return is_over and is_declined(asks[0])

        def opens():
            """By the password."""
            hc.press(c.ctl, hc.ESCAPE)
            c.type(right)
            hc.press(c.ctl, hc.ENTER)
            return hc.stage_is(c.ctl, "open")

        # A service that has not said that it knows the words. (One space more, so that the stand-in leaves it as it is.)
        a.stop()
        a.knows, a.first = 2, b'{"answer": "ready"}\n'
        a.start()
        assert hc.wait_for(lambda: a.conns and c.can_lock(), 8), "the service is not found again"
        came = a.came
        time.sleep(0.2)
        a.conns[-1].sendall(line(**asks[0]))
        ok = hc.wait_for(lambda: a.came == came + 1 and a.words, 5)
        say(ok and [w["op"] for w in words(0)] == ["people"], f"a question from a service that never said that it knows the words has no answer, and ends the connection: {words(0)}")
        say(ok and words(0)[0]["version"] == 1, f"it is still told version 1, with which it puts none: {words(0)[:1]}")

        got = [a_ask["what"] for a_ask in asks if not is_declined(a_ask)]
        say(len(asks) == 11 and not got, f"each question of the base system's lines is declined, on one connection: not {got}")
        # Without its end a line has 8,191 bytes at most.
        long = {"say": "ask", "question": 1000, "what": "app_data", "by": [{"name": "", "user": "paul"}]}
        long["by"][0]["name"] = "é" * ((8192 - len(line(**long))) // 2)
        size = len(line(**long))
        got = tells(line(**long))
        puts(line(say="ended", question=1000, how="not_shown"))
        say(got == [declined(1000)] and size > 8190, f"one of {size} bytes, the longest that there can be: {got}")
        long["by"][0]["name"] += "é"
        say(ends(line(**long)), "one that is longer ends the connection, and the next one takes questions")

        # Its turns.
        n = next(number)
        say(ends(line(**{**asks[0], "question": n}), line(**{**asks[0], "question": n + 500}), first=[declined(n)]), "so does a second one before the first has ended")
        say(ends(line(say="ended", question=1, how="time")), "and `ended` with no question")
        say(ends(line(answer="right", question=1)) and c.stage() == "open", "and an answer to a password that nobody sent")

        def locks():
            """From the menu, whose order needs a press there."""
            c.click_menu()
            c.orders()
            assert hc.stage_is(c.ctl, "locked"), "it is not locked"

        # At the lock.
        locks()
        say(is_declined(asks[0]) and c.stage() == "locked", "locked: declined too")
        say(ends(line(answer="right", question=1)) and c.stage() == "locked", "`right` for a question does not open the lock")

        def checks():
            """The right password is being checked."""
            c.type(right)
            n = len(a.asked)
            hc.press(c.ctl, hc.ENTER)
            assert hc.wait_for(lambda: len(a.asked) > n, 3), "no check"

        a.takes = 1.0
        checks()
        ok = ends(line(answer="right", question=1))
        time.sleep(a.takes + 0.2)
        say(ok and c.stage() == "locked", f"nor does it while the right password is checked: that check is over: {c.stage()}")
        checks()
        # (The stand-in reads the answer after its check.)
        say(is_declined(asks[0]) and hc.stage_is(c.ctl, "open"), f"a question that is put and declined meanwhile leaves the check alone, which opens it: {c.stage()}")
        a.takes = 0
        locks()
        say(opens(), f"and the lock is as it was: the password opens it: {c.stage()}")
        names = {p["name"] for ask in asks for p in ask["by"] + ask.get("people", [])} | {ask["thing"] for ask in asks if "thing" in ask}
        found = sorted(n for n in names if n in c.logged())
        say(names and not found, f"no name of a question is in the log: {found}")


def greeter(hc, renderer, target, rt, say, ask):
    """The sign-in screen has its own connection for these words."""
    name = "wayland-administrator-greeter"
    sock = os.path.join(rt, name + ".accounts")
    a = hc.Accounts(sock, "right", [{"user": "tomasz", "name": "Tomasz", "state": "inactive", "unsaved": False}])
    a.knows, a.most, a.greets = 2, 6, ask
    env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock}
    comp, _, _, log = hc.lock_start(renderer, target, rt, name, None, env, ("--no-shell-folders",))
    try:
        want = declined(ask["question"])
        ok = hc.wait_for(lambda: want in [asks for _, asks in a.words], 5)
        say(ok, f"the sign-in screen declines one too: {[asks for _, asks in a.words]}")
    finally:
        hc.stop(comp, log)
        a.stop()
