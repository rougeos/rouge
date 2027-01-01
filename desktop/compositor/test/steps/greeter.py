"""The sign-in screen (T2326, T1755; greet.rs): somebody is chosen and signs in, with a
stand-in for the account service (`Accounts`, with people).

Each of these is a fault that was put back and seen here:
1. a field with nobody who could sign in;
2. nobody put in the place of one who leaves the list, or what was typed for them kept (T2472);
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
15. a list that is legal and too long;
16. the name of another on the screen than the one who is asked for;
17. a choice of the program's that counts without a press on it;
18. one that does not give up the sign-in that runs;
19. a reason that stays when its sign has gone;
20. another piece of the shell started here;
21. a socket that any program can come to;
22. an Escape on an empty field that leaves the choice where it is;
23. a choice that counts after a press of another button than the first;
24. a letter for the next person under the picture of the one before;
25. the setup of a new computer taken for this screen (T2432);
26. a level told of a key that no desktop's program has;
27. a restart that is asked for here, where no desktop could do it;
28. a Tab that takes the arrows from the choice.

What this cannot try, and an image's test has to: that the service takes the compositor of the
sign-in screen for what it is, and that the session it starts comes to the front."""

import json
import os
import re
import socket
import time

SECONDS = (39, 0)
LEFT, RIGHT = 105, 106
LIMIT_S = 1.5  # for the 45 s of check.rs


def letters():
    """The dots of each character, as src/letters.rs has them."""
    with open(os.path.join(os.path.dirname(__file__), "..", "..", "src", "letters.rs")) as f:
        blocks = re.findall(r'\("([^"]+)", \[\n((?: +"[.# ]+",\n){9})', f.read())
    rows = [(of, re.findall(r'"(.*)"', text)) for of, text in blocks]
    return {c: [r[n * 6:n * 6 + 5] for r in lines] for of, lines in rows for n, c in enumerate(of)}


def name_is(hc, rows, text, table):
    """Whether the plain screen has `text` over the field, dot by dot, and nothing beside it.
    lock.rs: 29 points under the middle; a dot is 2 points, six of them a character."""
    dots = [".".join(table.get(c, ["....."] * 9)[y] for c in text) for y in range(9)]
    width = len(rows[0]) // 4
    left, top = (width - 2 * len(dots[0])) // 2, len(rows) // 2 + 29
    light = lambda x, y: min(hc.pixel(rows, x, y)) > 150
    return all(light(x, top + 2 * y) == (0 <= (x - left) // 2 < len(line) and line[(x - left) // 2] == "#")
               for y, line in enumerate(dots) for x in range(0, width))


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

    table = letters()
    assert len(table) == 40, f"the letters: {''.join(table)}"
    # What the plain screen has over the field.
    named = lambda text, within=2: bool(hc.wait_for(lambda: name_is(hc, picture(), text, table), within, 0.03))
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
        say(named(f"  {ann}  "), "but the name is there, with no mark, as there is nobody else")
        a.people = [someone(ann)]
        say(shows((0, None)), f"and once that is over there is one, empty: {seen()}")
        # An account of an earlier version of the system: said by its row of the list, or by the refusal of a try.
        heard = are([dict(someone(ann), old_layout=True)])
        types("vex")
        keys(hc.ENTER)
        time.sleep(0.3)
        say(heard and seen() is None and not a.tries, f"an account of an earlier version, by its row: no field, and nothing typed is tried (T2984): {seen()}")
        say(named(f"  {ann}  "), "but the name is there (T2984)")
        heard = are([someone(ann), someone(mei)])
        say(heard and shows((0, None)), f"an account as today's has one (T2984): {seen()}")
        t = tries("vex", says=b'{"answer":"unavailable","reason":"old_layout"}\n')
        say(whose(t) == (ann, "vex") and shows(None), f"refused with that word: the field goes (T2984): {whose(t)}, {seen()}")
        keys(RIGHT)
        say(shows((0, None)), f"and another person has theirs (T2984): {seen()}")
        keys(LEFT)
        say(shows(None), f"and it is still so of the first (T2984): {seen()}")
        heard = are([someone(ann)])
        say(heard and shows((0, None)), f"until the list says otherwise (T2984): {seen()}")
        a.stop()
        say(shows((0, "cannot")), f"the service gone: the field stays, with its sign: {seen()}")
        a.people, a.last = everyone, tom
        a.start()
        say(shows((0, None), 15), f"and back again: {seen()}")

        # Who is chosen: ann from before, though tom was the last.
        t = tries("wrong")
        say(whose(t) == (ann, "wrong") and shows((0, "wrong")), f"who was chosen stays so, and a wrong password has its sign: {whose(t)}, {seen()}")
        say(named(f"  {ann} >"), "the name, and the mark for those after")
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
        say(shows((0, None)) and named(f"< {mei} >"), f"another person, by name, and the sign is not theirs: {seen()}")
        t = tries("mm")
        say(whose(t) == (mei, "mm"), f"Right, and it is the next: {whose(t)}")
        then((0, "wrong"))
        keys(RIGHT, RIGHT, RIGHT, LEFT, RIGHT)
        t = tries("tt")
        say(whose(t) == (tom, "tt") and named(f"< {tom}  "), f"and it stops at the last: {whose(t)}")
        then((0, "wrong"))

        # The chosen one goes from the list while a password is typed (T2472): the next is there, or the one before.
        types("vexq")
        then((4, None))
        a.people = everyone[:2]
        say(shows((0, None)) and named(f"< {mei}  "), f"the last of the list has no account any more: the one before is there, with an empty field: {seen()}")
        t = tries("jyp")
        say(whose(t) == (mei, "jyp"), f"what is typed from then on is theirs, and nothing of what was typed before: {whose(t)}")
        then((0, "wrong"))
        heard = are(everyone)
        say(heard and seen() == (0, "wrong") and named(f"< {mei} >"), f"and they stay as the other is back: {seen()}")
        types("vex")
        then((3, None))
        a.people = [everyone[0], everyone[2]]
        say(shows((0, None)) and named(f"< {tom}  "), f"one in the middle goes: the next is there: {seen()}")
        t = tries("z")
        say(whose(t) == (tom, "z"), f"with only what is typed since: {whose(t)}")
        then((0, "wrong"))
        types("vex")
        then((3, None))
        n, gone = len(a.tries), are([])
        types("qj")
        keys(hc.ENTER)
        time.sleep(0.3)
        say(gone and seen() is None and len(a.tries) == n, f"nobody is left: no field, and nothing typed goes anywhere: {seen()}, {len(a.tries) - n}")
        back = are(everyone)
        say(back and shows((0, None)) and named(f"< {tom}  "), f"and somebody again: as at the start, who signed in last: {seen()}")
        t = tries("y")
        say(whose(t) == (tom, "y"), f"and what was typed before is in nobody's try: {whose(t)}")
        then((0, "wrong"))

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
            (b'{"answer":"done"' + b" " * 2000 + b"}\n", "cannot"),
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
            keys(RIGHT, RIGHT)  # (It chose the first.)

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
    program(hc, renderer, target, rt, say, right, everyone)
    setup(hc, renderer, target, rt)
    last_is_gone(hc, renderer, target, rt, say, right, everyone)


def setup(hc, renderer, target, rt):
    """The setup of a new computer (os/services/setup): a session of the same class, nobody's, that
    starts open and has one program, by `--shell`."""
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: the setup of a new computer: {what} (T2432)")
    name, path, sock = "wayland-setup", os.path.join(rt, "setup-draws"), os.path.join(rt, "accounts-3")
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    a, p = hc.Accounts(sock, "vexqjypzwkbm"), None
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock}
    comp, ctl, _, log = hc.lock_start(renderer, target, rt, name, None, env, ("--no-shell-folders", "--shell", f"{probe} --connect {path}"), how="open")
    try:
        try:
            p = hc.ShellProbe(listener, 10)
        except TimeoutError:
            pass
        say(p, "its program is started")
        # (Not in the middle, where the pointer is.)
        shown = lambda: hc.pixel(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2], hc.SIZE[0] // 4, hc.SIZE[1] // 4)
        up = p and p("layer setup top %d %d 3355aa anchor=tblr" % hc.SIZE)
        say(p and hc.wait_for(lambda: shown() == (0x33, 0x55, 0xAA), 3, 0.05), f"and is on the screen: {up}, {shown()}")
        say(os.path.exists(os.path.join(rt, name)), "a program that it starts has a socket to come to")
        # (By the key: the test tool's own order asks for no way back.)
        hc.press(ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        text = lambda: open(os.path.join(rt, name + ".log"), errors="replace").read()
        is_refused = hc.wait_for(lambda: "the screen is not locked (the key)" in text(), 3, 0.05)
        stage = hc.lock_state(ctl)["stage"]
        say(is_refused and stage == "open" and not a.came, f"nobody is asked who can sign in, and it is not locked, as nothing could open it: {bool(is_refused)}, {stage}, {a.came}")
    finally:
        if p:
            p.close()
        if comp.poll() is None:
            hc.stop(comp, log)
        log.close()
        listener.close()
        a.stop()


def last_is_gone(hc, renderer, target, rt, say, right, everyone):
    """A start where who signed in last has no account any more (T2472)."""
    sock, name = os.path.join(rt, "accounts-3"), "wayland-greeter-4"
    a = hc.Accounts(sock, right, everyone[:2])
    a.last = everyone[2]["user"]
    comp, ctl, _, log = hc.lock_start(renderer, target, rt, name, None, {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock})
    try:
        seen = lambda: hc.field_seen(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2])
        there = hc.wait_for(lambda: seen() == (0, None), 10, 0.03)
        hc.press(ctl, *(hc.KEYS[c] for c in "vex"), hc.ENTER)
        hc.wait_for(lambda: a.tries, 3, 0.01)
        asked = [(t.user, t.raw.decode()) for t in a.tries]
        say(there and asked == [(everyone[0]["user"], "vex")], f"a start where who signed in last has gone: the first of the list, with a field: {bool(there)}, {asked}")
    finally:
        hc.stop(comp, log)
        a.stop()


def program(hc, renderer, target, rt, say, right, everyone):
    """The program that draws the locked screen (lock_program.rs): what it is told here, and its choice."""
    ann, mei, tom = (p["user"] for p in everyone)
    folder, path, sock = (os.path.join(rt, n) for n in ("shell.d", "draws", "accounts-2"))
    os.mkdir(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    others = [os.path.join(rt, n) for n in ("a-piece-ran", "a-command-ran")]
    for piece, text in (("draws", f"command = {probe} --connect {path}\nlock = yes\n"), ("another", f"command = /usr/bin/touch {others[0]}\n")):
        with open(os.path.join(folder, piece + ".shell"), "w") as f:
            f.write(text)
    env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_CHECK": sock, "ROUGE_COMPOSITOR_TEST_CHECK_MS": str(int(LIMIT_S * 1000))}
    a, d = hc.Accounts(sock, right, everyone), None
    a.last = mei
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    comp, ctl, _, log = hc.lock_start(renderer, target, rt, "wayland-greeter-2", None, env, ("--shell-folders", folder, "--shell", f"/usr/bin/touch {others[1]}"))
    try:
        d = hc.LockDrawer(listener, 10)
        until = lambda pred, timeout=3: bool(hc.wait_for(lambda: pred(d.answers()), timeout, 0.03))
        assert until(lambda t: t.get("people")), f"it is told of nobody: {d.told()}"
        assert d.up() == "configured %d %d" % hc.SIZE, "its surface"
        assert until(lambda t: hc.ask(ctl, {"cmd": "lock_state"})["program"]["shown"] == 1), "it is not seen"

        # Nobody else is served here.
        ran, here = [os.path.basename(p) for p in others if os.path.exists(p)], sorted(n for n in os.listdir(rt) if n.startswith("wayland-greeter-2"))
        say(not ran, f"no other piece of the shell is started: {ran}")
        say(here == ["wayland-greeter-2" + end for end in (".control", ".credentials", ".log")], f"and there is no socket but the check's own: {here}")

        def click(button=0x110):
            n = d.p("pointer").split()[3]
            for state in ("press", "release"):
                hc.told_to(ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state, "button": button})
            assert hc.wait_for(lambda: int(d.p("pointer").split()[3]) == int(n) + 2, 2), "a click on it"

        def types(text, *then):
            hc.press(ctl, *(hc.KEYS[c] for c in text), *then)

        def is_not_chosen(user):
            time.sleep(0.3)
            return d.answers()["chosen"] != user

        of = lambda t: {k: t.get(k) for k in ("people", "chosen", "step", "why", "check", "typed")}
        say(of(d.told()) == {"people": everyone, "chosen": mei, "step": None, "why": None, "check": "ready", "typed": 0},
            f"the lock's program is told the people, who is chosen, and nothing else of them: {of(d.told())}")

        # The volume's keys: they are for the program of somebody's desktop, and there is none here (T2219).
        n = len(d.lines())
        hc.press(ctl, 115, 114, 113)
        time.sleep(0.4)
        say(d.lines()[n:] == [], f"a key for the volume types nothing and tells it nothing: {d.lines()[n:]}")

        # Its choice counts after a press on it, once, and only for one of the list.
        d.says({"choose": tom})
        say(is_not_chosen(tom), f"a choice without a press on it is none: {d.told()['chosen']}")
        types("ab")
        assert until(lambda t: t["typed"] == 2), "what is typed"
        click()
        d.says({"choose": tom}, {"choose": ann})
        say(until(lambda t: t["chosen"] == tom and t["typed"] == 0) and is_not_chosen(ann), f"after one it counts, once, and empties the field: {of(d.told())}")
        for button in (0x111, 0x112):
            click(button)
            d.says({"choose": ann})
        say(is_not_chosen(ann), f"only the first button presses: {d.told()['chosen']}")
        for other in ("nobody", tom.title(), ""):
            click()
            d.says({"choose": other})
        time.sleep(0.3)
        say(d.answers()["chosen"] == tom and hc.ask(ctl, {"cmd": "lock_state"})["program"]["runs"], f"one who is not in the list is not chosen, and it goes on: {d.told()['chosen']}")

        # What a locked screen starts through the desktop's program is not started here (T2219; the rest: sign_in_power.py).
        n = len(d.lines())
        for word in ({"start": "sleep"}, {"join": "n1"}):
            click()
            d.says(word)
            time.sleep(0.3)
        came = [l for l in d.lines()[n:] if l.get("leave") or l.get("join")]
        say(came == [], f"no sleep and no network is started here: {came}")
        is_drawn = lambda p: p["drawn"] == p["told"]
        leaves = lambda want: until(lambda t: (t.get("leave") or {}).get("is") == want and is_drawn(hc.ask(ctl, {"cmd": "lock_state"})["program"]), 1)
        click()
        d.says({"start": "restart"})
        asked = leaves("asks")
        click()
        d.says({"answer": "yes"})
        say(asked and leaves("failed"), f"with no service for a restart it says so at once: {asked}, {d.told().get('leave')}")
        types("a", hc.BACKSPACE)  # (Escape would choose whom the screen began with.)
        assert until(lambda t: not t.get("leave") and t["typed"] == 0), "the end of that"

        # Another is chosen, and it stands still for less than the second it has.
        def seen():
            p = hc.ask(ctl, {"cmd": "lock_state"})["program"]
            return p["shown"], p["late"]

        assert until(lambda t: seen() == (1, False)), "it is not seen"
        hc.press(ctl, LEFT)
        hc.wait_for(lambda: d.told()["chosen"] == mei, 0.5, 0.005)
        chosen = seen()
        types("a")
        letter = seen()
        say((chosen, letter) == ((1, False), (0, False)), f"it has not drawn who is chosen now: it is seen until a letter is typed, and then the cover is: {chosen}, {letter}")
        say(until(lambda t: t["typed"] == 1 and seen() == (1, False)), f"and it is seen again once it has: {seen()}")
        hc.press(ctl, hc.ESCAPE, RIGHT)
        assert until(lambda t: t["chosen"] == tom and t["typed"] == 0), "back to the one before"

        # Escape: first what is typed, and then the choice.
        types("ab")
        assert until(lambda t: t["typed"] == 2), "what is typed"
        hc.press(ctl, hc.ESCAPE)
        say(until(lambda t: t["typed"] == 0) and d.answers()["chosen"] == tom, f"Escape empties the field, and the choice stays: {of(d.told())}")
        hc.press(ctl, hc.ESCAPE)
        say(until(lambda t: t["chosen"] == mei), f"on an empty field it chooses whom the screen began with: {of(d.told())}")

        # The steps of a sign-in, and why it came to nothing.
        a.takes = a.starts = a.brings = 0.4
        types(right)
        assert until(lambda t: t["typed"] == len(right)), "what is typed"
        there, its = hc.found_in(comp.pid, right), hc.found_in(d.pid, right)
        hc.press(ctl, hc.ENTER)
        steps = [until(lambda t, step=step: t["step"] == step and t["check"] == "checking") for step in ("checking", "starting", "showing")]
        say(all(steps) and until(lambda t: t["step"] is None and t["check"] == "ready"), f"each step of a sign-in, and none after it: {steps}, {of(d.told())}")
        for says, check, why in (({"answer": "unavailable", "reason": "space"}, "cannot", "space"), ({"answer": "failed", "at": "frame"}, "cannot", "desktop"),
                                 ({"answer": "unavailable", "reason": "closing"}, "wait", "closing"), ({"answer": "wrong", "seconds": 5}, "wrong", None)):
            a.says, a.takes, a.starts = (json.dumps(says) + "\n").encode(), 0, 0
            types("c", hc.ENTER)
            say(until(lambda t: (t["check"], t["why"], t["typed"]) == (check, why, 0)), f"{says}: `{check}`, and why: {of(d.told())}")
            types("c")
            say(until(lambda t: (t["check"], t["why"], t["typed"]) == ("ready", None, 1)), f"and neither once something is typed: {of(d.told())}")
            hc.press(ctl, hc.BACKSPACE)

        # Who set the password that counts, and when (T2499): beside a wrong one alone. The name is the longest there can be.
        def tells(**answer):
            a.says, n = (json.dumps(answer, ensure_ascii=False) + "\n").encode(), len(d.lines())
            types("c", hc.ENTER)
            checks = lambda: [l["check"] for l in d.lines()[n:] if "n" in l]
            is_over = until(lambda t: "checking" in checks() and checks()[-1] != "checking")
            return is_over and (d.told()["check"], d.told().get("password_set"))

        was_set = {"what": "password_by_administrator", "time": 1798459200, "by": {"name": "e" * 31, "display_name": "\U0001f511" * 256}}
        early = any("password_set" in l for l in d.lines())
        got = tells(answer="wrong", seconds=0, password_set=was_set)
        say(got == ("wrong", was_set) and not early, f"how the password was set, as the service says it, and never before: {str(got)[:200]}, {early}")
        types("c")
        say(until(lambda t: t["typed"] == 1 and "password_set" not in t), f"it goes as something is typed: {list(d.told())}")
        hc.press(ctl, hc.BACKSPACE)
        assert tells(answer="wrong", seconds=0, password_set=was_set) == ("wrong", was_set), "it is told again"
        theirs = d.told()["chosen"]
        hc.press(ctl, LEFT)
        say(until(lambda t: t["chosen"] != theirs and "password_set" not in t), f"and as another is chosen: {list(d.told())}")
        hc.press(ctl, RIGHT)
        assert until(lambda t: t["chosen"] == theirs), "back to them"
        for answer, check in (({"answer": "early", "seconds": 1}, "wait"), ({"answer": "unavailable", "reason": "repair"}, "cannot"), ({"answer": "wrong", "seconds": 0}, "wrong")):
            got = tells(**answer)
            say(got == (check, None), f"{answer}: nothing of it, nor of the one before: {str(got)[:200]}")
        got = [tells(answer="early", seconds=1, password_set=was_set), tells(answer="wrong", seconds=0, password_set="eve")]
        say(got == [("wait", None), ("wrong", None)], f"beside another answer it counts for nothing, and one that cannot be read leaves the answer as it is: {str(got)[:200]}")
        time.sleep(0.05)
        log_says = open(os.path.join(rt, "wayland-greeter-2.log"), errors="replace").read()
        say("the sign-in: Wrong" in log_says and "\U0001f511" not in log_says and "eeee" not in log_says, "and the log has the answers, with nobody's name")
        a.says, a.starts = "its answer", 5
        n = len(a.tries)
        types(right, hc.ENTER)
        assert until(lambda t: t["step"] == "starting"), "a sign-in that runs"
        click()
        d.says({"choose": ann})
        gone = hc.wait_for(lambda: a.tries[n].ended == a.GONE, 1)
        say(gone and until(lambda t: (t["chosen"], t["step"], t["check"]) == (ann, None, "ready")), f"another choice gives up the sign-in that runs: {a.tries[n].ended}, {of(d.told())}")
        a.starts = 0
        a.people = [dict(everyone[0], state="active", unsaved=True), everyone[2]]
        say(until(lambda t: t["people"] == a.people), f"a change of the list is told: {d.told()['people']}")
        types("vex")
        until(lambda t: t["typed"] == 3)
        a.people = [everyone[2]]
        say(until(lambda t: (t["people"], t["chosen"], t["typed"]) == (a.people, tom, 0)), f"the chosen one goes: the next is, with nothing typed (T2472): {of(d.told())}")
        # Refused as an account of an earlier version: out of "checking", into a screen with no field (T2984).
        a.takes, a.says = 0.4, b'{"answer":"unavailable","reason":"old_layout"}\n'
        types("c", hc.ENTER)
        checking = until(lambda t: t["check"] == "checking")
        over = until(lambda t: (t["check"], t["step"], t["typed"], t["people"][0].get("old_layout")) == ("ready", None, 0, True))
        say(checking and over, f"refused as made by an earlier version: out of the check, and it is told whose account that is: {checking}, {of(d.told())}")
        types("x")
        time.sleep(0.3)
        say(d.answers()["typed"] == 0, f"and nothing is typed for them: {d.told()['typed']}")
        a.takes, a.says = 0, "its answer"
        text = json.dumps(d.lines()) + open(os.path.join(rt, "wayland-greeter-2.log"), errors="replace").read()
        say(right not in text and right[:6] not in text, "and never what is typed")
        left = hc.found_in(d.pid, right)
        say(there and not its and not left, f"nor is that in the program's memory, as it is typed ({len(there)} places in the lock's) or later: {its}, {left}")
    finally:
        if d:
            d.p.close()
        if comp.poll() is None:
            hc.stop(comp, log)
        log.close()
        listener.close()
        a.stop()
