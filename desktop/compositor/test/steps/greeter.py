"""The sign-in screen (T2326, T1755; greet.rs): somebody is chosen and signs in, with a
stand-in for the account service (`Accounts`, with people).

Each of these is a fault that was put back and seen here:
1. a field with nobody who could sign in;
2. the next person put in the place of one who leaves the list;
3. a choice that keeps what was typed;
4. a try that is given up and whose connection stays;
5. a try given up as the session it brings comes to the front;
6. one kept there that was not sent yet;
7. a limit that does not begin anew at each step;
8. a sign-in that opens this screen;
9. a name in the log;
10. a connection that is given up while it is made, and is the next try's;
11. a limit that is renewed when it is over;
12. a step that is said again and again, and renews it;
13. the last try's sign, when there has been no field meanwhile;
14. the sign to wait for a sign-out that is over;
15. a list that is legal and too long.

What this cannot try, and an image's test has to: that the service takes the compositor of the
sign-in screen for what it is, and that the session it starts comes to the front."""

import json
import os
import socket
import time

SECONDS = (60, 0)
LEFT, RIGHT = 105, 106
LIMIT_S = 1.5  # for the 45 s of check.rs


def someone(user, state="inactive"):
    return {"user": user, "name": user.title() + " Ordinary", "state": state, "unsaved": False}


def step(hc, renderer, target, work):
    # (It draws the lock's field and nothing of its own: lock_password looks at that with both.)
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-greeter")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2326)")
    right = "vexqjypzwkbm"
    # Names that are in no other word of a log.
    ann, mei, tom = "annwyl", "meifang", "tomasz"
    everyone = [someone(u) for u in (ann, mei, tom)]
    sock = os.path.join(rt, "accounts")
    env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock,
           "ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000)), "ROUGE_COMPOSITOR_LOG": "trace"}
    comp, ctl, _, log = hc.lock_start(renderer, target, rt, "wayland-greeter", None, env)
    a = None
    logged = lambda: open(os.path.join(rt, "wayland-greeter.log"), errors="replace").read()
    picture = lambda: hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]
    seen = lambda: hc.field_seen(picture())
    # (Drawn at the next frame: looked for until it is there.)
    shows = lambda want, within=2: bool(hc.wait_for(lambda: seen() == want, within, 0.03))
    stage = lambda: hc.lock_state(ctl)["stage"]
    keys = lambda *codes: hc.press(ctl, *codes)
    types = lambda text: hc.press(ctl, *(hc.KEYS[c] for c in text))
    event = lambda name: hc.told_to(ctl, {"cmd": "test_lock", "event": name})
    lists = lambda: logged().count("the accounts: ")

    def then(want):
        """What the step goes on from."""
        if not shows(want):
            say(False, f"waited for {want}: {seen()}")

    def are(people):
        """The list is this now. Whether the compositor has heard it, and has had the time to draw."""
        n, a.people = lists(), people
        heard = hc.wait_for(lambda: lists() > n, 10, 0.02)
        time.sleep(0.1)
        return bool(heard)

    def tries(text=right, within=3, **how):
        """The password and Return, in an empty field: the try that the service has, or None."""
        a.takes, a.starts, a.brings = (how.get(k, 0) for k in ("takes", "starts", "brings"))
        a.says, a.repeats = how.get("says", "its answer"), how.get("repeats")
        n = len(a.tries)
        types(text)
        keys(hc.ENTER)
        return a.tries[n] if hc.wait_for(lambda: len(a.tries) > n, within, 0.01) else None

    ended = lambda t, how, within=3: bool(t and hc.wait_for(lambda: t.ended == how, within, 0.01))
    whose = lambda t: t and (t.user, t.raw.decode())
    DONE = b'{"answer":"done"}\n'

    try:
        # Nobody to ask.
        first = picture()
        below = first[len(first) // 2 + hc.FIELD_DOWN - 1:]
        bare = all(bytes(r) == bytes(first[0][:4]) * (len(r) // 4) for r in below)
        say(bare and hc.padlock_seen(first) and hc.beside_cover(first) is None, f"with nobody to ask: the padlock alone, no field: {hc.field_seen(first)}")
        types("vexq")
        keys(hc.BACKSPACE, hc.ENTER, RIGHT)
        types("vex")
        time.sleep(0.3)
        say(picture() == first, f"nor after keys, Return and an arrow: {seen()}")

        # A service that has nobody, or is not heard.
        a = hc.Accounts(sock, right, [])
        a.ready.clear()
        came = hc.wait_for(lambda: a.conns, 15)
        time.sleep(0.3)
        say(came and seen() is None, f"a service that has not said that it answers: no field: {seen()}")
        a.ready.set()
        heard = hc.wait_for(lambda: lists() == 1, 3)
        types("vex")
        time.sleep(0.3)
        say(heard and seen() is None, f"no account at all: no field, and no key makes one: {seen()}")
        heard = are([someone(ann, "closing")])
        say(heard and seen() is None, f"one who is just being signed out: no field: {seen()}")
        a.people = [someone(ann)]
        say(shows((0, None)), f"and once that is over there is one, empty: {seen()}")
        a.stop()
        say(shows((0, "cannot")), f"the service gone: the field stays, with its sign: {seen()}")
        a.people, a.last = everyone, tom
        a.start()
        say(shows((0, None), 15), f"and back again: {seen()}")

        # Who is chosen: ann from before, though tom was the last.
        t = tries("wrong")
        say(whose(t) == (ann, "wrong") and shows((0, "wrong")), f"who was chosen stays so, and a wrong password has its sign: {whose(t)}, {seen()}")
        keys(LEFT)
        time.sleep(0.2)
        say(seen() == (0, "wrong"), f"the first has none before, and the sign is still theirs: {seen()}")
        types("a")
        then((1, None))
        keys(RIGHT)
        t = tries("b")
        say(whose(t) == (ann, "ab"), f"with something typed an arrow chooses nobody: {whose(t)}")
        then((0, "wrong"))
        keys(RIGHT)
        say(shows((0, None)), f"another person, and the sign is not theirs: {seen()}")
        t = tries("mm")
        say(whose(t) == (mei, "mm"), f"Right, and it is the next: {whose(t)}")
        then((0, "wrong"))
        keys(RIGHT, RIGHT, RIGHT, LEFT, RIGHT)
        t = tries("tt")
        say(whose(t) == (tom, "tt"), f"and it stops at the last: {whose(t)}")
        then((0, "wrong"))

        # The chosen one goes from the list while a password is typed.
        types("vexq")
        then((4, None))
        a.people = everyone[:2]
        say(shows(None), f"the chosen person has no account any more: no field, and nobody in their place: {seen()}")
        n = len(a.tries)
        types("jyp")
        keys(hc.ENTER)
        time.sleep(0.3)
        say(len(a.tries) == n and seen() is None, f"what is typed on goes into nobody's field: asked {len(a.tries) - n} times, {seen()}")
        heard = are(everyone)
        say(heard and seen() is None, f"nor as they are back: {seen()}")
        keys(LEFT)
        say(shows((0, None)), f"an arrow chooses, and the field is empty: {seen()}")
        t = tries("z")
        say(whose(t) == (tom, "z"), f"with only what is typed since: {whose(t)}")
        then((0, "wrong"))
        # (The list that had them back empties the field too. Here none comes in between.)
        types("vexq")
        then((4, None))
        a.people = everyone[:2]
        then(None)
        keys(LEFT)
        say(shows((0, None)), f"they go once more, and an arrow chooses at once: {seen()}")
        t = tries("y")
        say(whose(t) == (mei, "y"), f"and what was typed before it is in nobody's try: {whose(t)}")
        then((0, "wrong"))
        heard = are(everyone)
        keys(RIGHT)
        say(heard and shows((0, None)), f"and back to them: {seen()}")

        # A sign that is not true any more goes.
        closing = lambda *who: [someone(u, "closing" if u in who else "inactive") for u in (ann, mei, tom)]
        t = tries("k")
        then((0, "wrong"))
        gone = are(closing(ann, mei, tom)) and shows(None)
        say(t and gone and are(everyone) and shows((0, None)), f"for a while nobody can sign in: the field comes back without the last try's sign: {seen()}")
        t = tries("w")
        then((0, "wrong"))
        stays = are(closing(ann)) and seen() == (0, "wrong") and are(everyone)
        say(t and stays and seen() == (0, "wrong"), f"while others are signed out it stays: {seen()}")
        t = tries(says=b'{"answer":"unavailable","reason":"closing"}\n')
        then((0, "wait"))
        stays = are(closing(tom)) and seen() == (0, "wait")
        say(t and stays and are(everyone) and shows((0, None)), f"the chosen person is being signed out: a sign to wait, until that is over: {seen()}")

        # Each end of a try. The next one is asked all the same, on a connection of its own.
        for says, sign in (
            ({"answer": "wrong", "seconds": 5}, "wrong"),
            ({"answer": "early", "seconds": 5}, "wait"),
            ({"answer": "busy"}, "wait"),
            ({"answer": "unavailable", "reason": "closing"}, "wait"),
            *(({"answer": "unavailable", "reason": why}, "cannot") for why in ("memory", "space", "image", "repair", "account", "error", "request")),
            *(({"answer": "failed", "at": at}, "cannot") for at in ("start", "ready", "frame", "front")),
            ({"answer": "right"}, "cannot"),
            ({"answer": "yes"}, "cannot"),
            (b"done\n", "cannot"),
            (b'{"answer":"done"' + b" " * 300 + b"}\n", "cannot"),
            (b"", "cannot"),
        ):
            t = tries(says=says if isinstance(says, bytes) else (json.dumps(says) + "\n").encode())
            alone = hc.wait_for(lambda: len(a.conns) == 1, 3)
            say(t and alone and shows((0, sign)) and stage() == "locked", f"{says}: the sign `{sign}`, it stays locked, and the connection has ended: {seen()}, {stage()}, {len(a.conns)}")
        t = tries(says=None)
        say(t and shows((12, "wait"), 0.5) and shows((0, "cannot"), LIMIT_S + 1) and ended(t, a.GONE), f"silence: a sign that it waits, then that it cannot, and the try is given up: {seen()}, {t and t.ended}")
        # It says something all the time, and nothing new.
        for step in ("checking", "starting"):
            t = tries(repeats=step, **({"says": b""} if step == "checking" else {}))
            say(ended(t, a.GONE, 1) and shows((0, "cannot")), f"`{step}` again and again: out of turn, and the try is given up: {t and t.ended}, {seen()}")
            keys(hc.ESCAPE)
            then((0, None))

        # Given up.
        for what, does in (("Escape", lambda: keys(hc.ESCAPE)), ("a sleep", lambda: event("sleep"))):
            for at, how in (("while it is checked", {"takes": 5}), ("while the desktop starts", {"starts": 5})):
                t = tries(**how)
                is_waiting = shows((12, "wait"), 0.5)
                time.sleep(0.1)
                does()
                say(is_waiting and ended(t, a.GONE, 1) and shows((0, None)), f"{what} {at}: the service is left, so the try is taken back, and there is no sign of it: {t and t.ended}, {seen()}")
                event("front")

        # The limit begins anew at each step: three of two thirds are done.
        step_s = LIMIT_S * 2 / 3
        t0 = time.monotonic()
        t = tries(takes=step_s, starts=step_s, brings=step_s)
        ok = ended(t, DONE, 5) and time.monotonic() - t0 > LIMIT_S * 1.5
        say(ok and shows((0, None)) and stage() == "locked", f"three steps of two thirds of the limit each: signed in, and this screen stays locked: {t and t.ended}, {seen()}, {stage()}")
        t = tries(starts=LIMIT_S + 1)
        say(shows((0, "cannot"), LIMIT_S + 1) and ended(t, a.GONE), f"one step longer than the limit: given up, with the sign: {seen()}, {t and t.ended}")

        # We stand still past the limit, and the next step is there before the clock is looked at.
        t = tries(takes=LIMIT_S * 2 / 3, starts=LIMIT_S * 4 / 3)
        began = shows((12, "wait"), 0.3)
        hc.ask(ctl, {"cmd": "test_stall", "ms": int(LIMIT_S * 1000) + 300}, 20)
        say(began and shows((0, "cannot")) and ended(t, a.GONE), f"a step that comes after the limit does not renew it: {seen()}, {t and t.ended}")

        # The session that is brought comes to the front, before the service has said so.
        t = tries(takes=0.3, starts=0.5, brings=0.3)
        time.sleep(0.5)
        event("away")
        say(ended(t, DONE), f"another session in front ends no try, as that is what it is for: {t and t.ended}")
        event("front")
        say(shows((0, None)) and stage() == "locked", f"back in front it is locked, and empty: {seen()}, {stage()}")
        # One that waits for its connection still has the password here.
        a.ready.clear()
        n = len(a.tries)
        types(right)
        keys(hc.ENTER)
        is_waiting = shows((12, "wait"), 0.5)
        event("away")
        left = hc.found_in(comp.pid, right)
        a.ready.set()
        time.sleep(0.4)
        say(is_waiting and not left and len(a.tries) == n, f"one not sent yet is given up: left in the memory {len(left)} times, and asked {len(a.tries) - n} times")
        event("front")
        say(shows((0, None)), f"and nothing is said of it: {seen()}")
        a.ready.clear()
        types(right)
        keys(hc.ENTER)
        t0 = time.monotonic()
        is_waiting = shows((12, "wait"), 0.5)
        is_over = shows((0, "cannot"), LIMIT_S + 1)
        took = time.monotonic() - t0
        alone = hc.wait_for(lambda: len(a.conns) == 1, 1)
        say(is_waiting and is_over and alone and took > LIMIT_S * 0.8, f"a service that never says that it answers: a sign that it waits, and once the limit is over that it cannot: {seen()}, {took:.1f} s, {len(a.conns)}")
        a.ready.set()

        # Given up while its connection is being made. (Nobody takes one at the other socket, and its
        # queue is full, so that whoever comes waits.)
        here, full, crowd = sock + ".here", sock + ".full", []
        os.link(sock, here)
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as listener:
            listener.bind(full)
            listener.listen(0)
            while True:
                crowd.append(socket.socket(socket.AF_UNIX, socket.SOCK_STREAM))
                crowd[-1].setblocking(False)
                try:
                    crowd[-1].connect(full)
                except BlockingIOError:
                    break
            os.rename(full, sock)
            types(right)
            keys(hc.ENTER)
            is_waiting = shows((12, "wait"), 0.5)
            keys(hc.ESCAPE)
            is_over = shows((0, None))
            os.rename(here, sock)
            t = tries(takes=1)
        # (With the listener closed the first one's thread goes on.)
        for s in crowd:
            s.close()
        say(is_waiting and is_over and ended(t, DONE) and shows((0, None)), f"given up while its connection is made: the next try has one of its own, and what comes of the first is nobody's: {t and t.ended}, {seen()}")

        # Sent, nothing of it is left; and a long list.
        t = tries(takes=0.5)
        left = hc.found_in(comp.pid, right)
        say(t and not left and ended(t, DONE), f"while it is checked nothing of the password is in the memory: {left}")
        # The longest that the service can say: 1023 people, names of 31 bytes and of 256 characters.
        many = [dict(someone(f"person-{i:04}".ljust(31, "x")), name="\U0001F600" * 256) for i in range(1020)]
        heard = are(many + everyone)
        say(heard and seen() == (0, None), f"the longest list is heard, and there is no sign: {seen()}")
        t = tries("c")
        say(whose(t) == (tom, "c"), f"and the chosen one is still so: {whose(t)}")
        then((0, "wrong"))
        keys(LEFT, LEFT, LEFT)
        t = tries("p")
        say(whose(t) == (many[-1]["user"], "p"), f"the others can be chosen: {whose(t)}")

        text, state = logged(), json.dumps([hc.ask(ctl, {"cmd": c}) for c in ("lock_state", "info", "windows", "feed")])
        say(" TRACE " in text and "the sign-in: Done" in text, "the log is at its loudest, and has the answers (set-up)")
        names = [w for w in (ann, mei, tom, "Ordinary", "person-", right[:6], right[6:]) if w.lower() in (text + state).lower()]
        say(not names, f"nobody's name and nothing typed is in the log or on the control socket: {names}")
    finally:
        if comp.poll() is None:
            hc.stop(comp, log)
        log.close()
        if a:
            a.stop()
