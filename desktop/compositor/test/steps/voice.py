"""What the compositor has said aloud (T2603, voice.rs): at the locked screen, the sign-in screen and in setup, with
the screen reader on. The voice is a stand-in that speaks its protocol (SSIP), writes down what it is told, and can
be wrong in every way that the other end of that socket can be.

Each of these is a fault that was put back and seen here: a sentence held at `SPEAK` kept; no `CANCEL` on the
connection that has what was sent; the screen left keeping its connection; a sentence sent again after its text left;
more than the longest answer read; a refused `CANCEL` unseen; an event taken for an answer; the connection staying
after the reader is off; no longer wait for a voice just started; Control waking the thread on the open desktop; a full
socket not tried again; any yes taken; no limit of time; no word of the reader turned on or off."""

import os
import select
import socket
import time

SECONDS = (70, 0)
F5, META, ALT, CTRL, SHIFT, ESCAPE = 63, 125, 56, 29, 42, 1
WORD = "Zanzibar"  # in every sentence of the check's own: in no line of the log
SECRET = "vexqjypzwkbm"  # the password typed


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: the voice: {what} (T2603)")
    person(hc, renderer, target, work, say)
    nobody(hc, renderer, target, work, say)


def begin(hc, renderer, target, work, name, extra, how, args=("--no-shell-folders",)):
    rt = os.path.join(work, f"{renderer}-voice-{name}")
    desktop = os.path.join(rt, "desktop")
    for d in (rt, desktop):
        os.mkdir(d, 0o700)
    os.mkdir(os.path.join(rt, "speech-dispatcher"), 0o700)
    voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
    # Somebody to sign in, so that the sign-in screen has a field.
    people = [{"user": "annwyl", "name": "Ann", "state": "inactive", "unsaved": False}] if name == "sign-in" else []
    accounts = hc.Accounts(os.path.join(rt, "accounts"), "right", None if name == "person" else people)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": desktop,
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/no-bus", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(rt, "accounts"),
           "ROUGE_COMPOSITOR_LOG": "trace", **extra}
    comp, ctl, _, log = hc.lock_start(renderer, target, rt, f"wayland-voice-{name}", None, env, args, how=how)
    logged = lambda: open(os.path.join(rt, f"wayland-voice-{name}.log"), errors="replace").read()

    def end():
        hc.stop(comp, log)
        accounts.stop()
        voice.close()

    return comp, ctl, voice, logged, end, accounts


def person(hc, renderer, target, work, say):
    comp, ctl, voice, logged, end, _ = begin(hc, renderer, target, work, "person", {}, "open")
    try:
        chord = lambda code, *held: hc.press(ctl, code, held=held)
        reader = lambda: hc.ask(ctl, {"cmd": "lock_state"})["reader"]
        event = lambda name: hc.told_to(ctl, {"cmd": "test_lock", "event": name})
        said = lambda text, lang="en": hc.told_to(ctl, {"cmd": "voice_say", "text": text, "lang": lang})["said"]
        heard = lambda text, within=3: bool(hc.wait_for(lambda: text in voice.texts(), within, 0.02))
        times = lambda text, n, within=3: bool(hc.wait_for(lambda: voice.texts().count(text) >= n, within, 0.02))
        cancels = lambda n, within=3: bool(hc.wait_for(lambda: voice.asked("CANCEL self") > n, within, 0.02))
        quiet = lambda: (time.sleep(0.4), voice.asked("CANCEL self"))[1]
        last = lambda: voice.conns[-1]
        gone = lambda conn, within=3: bool(hc.wait_for(lambda: conn["gone"], within, 0.02))
        failed = lambda: logged().count("the voice does not say it")

        # The compositor's end of a connection is closed, also where the stand-in does not read just then.
        def closed(conn):
            try:
                return conn["conn"].recv(1, socket.MSG_PEEK | socket.MSG_DONTWAIT) == b""
            except BlockingIOError:
                return False
            except OSError:
                return True
        # The one thread that speaks, and how often it was woken.
        def wakes():
            for task in os.listdir(f"/proc/{comp.pid}/task"):
                with open(f"/proc/{comp.pid}/task/{task}/comm") as f:
                    if f.read().strip() == "voice":
                        with open(f"/proc/{comp.pid}/task/{task}/status") as g:
                            return next(int(l.split()[1]) for l in g if l.startswith("voluntary_ctxt_switches"))

        def lock():
            hc.told_to(ctl, {"cmd": "lock"})
            hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")

        def reads(is_on):
            chord(F5, META)
            return bool(hc.wait_for(lambda: reader() is is_on))

        say(reads(True), "the reader turned on at the desktop")
        is_said = said(f"{WORD} desktop")
        time.sleep(0.5)
        say(not is_said and voice.conns == [], f"on the open desktop nothing is said and the socket is not opened: {is_said}, {len(voice.conns)}")
        say(reads(False), "and off again")

        lock()
        is_said = said(f"{WORD} off")
        time.sleep(0.5)
        say(not is_said and voice.conns == [], f"locked, with the reader off, neither: {is_said}, {len(voice.conns)}")
        types = lambda text: hc.press(ctl, *(hc.KEYS[c] for c in text))
        chord(F5, META)
        say(heard("Screen reader on"), f"Command-F5 at the lock says so: {voice.texts()}")
        first = voice.conns[0]["asked"]
        say(first == ["SET self CLIENT_NAME rouge:screen:main", "CANCEL self", "SET self LANGUAGE en", "SPEAK"], f"in the protocol's words: {first}")
        say(said(f"{WORD} eins", "de") and heard(f"{WORD} eins") and voice.asked("SET self LANGUAGE de") == 1, "a sentence, in its language")
        said(f"{WORD} a\r\n.\r\nQUIT", "de\r\nQUIT")
        said_dot = heard(f"{WORD} a  .  QUIT")
        said(".")
        say(said_dot and heard(".") and voice.asked("QUIT") == 0, f"no sentence and no language ends the text or asks anything: {voice.texts()[-2:]}")
        say(len(voice.conns) == 1, f"all on one connection: {len(voice.conns)}")

        # What no longer counts never reaches the socket: the answer to SPEAK is held, something newer is asked,
        # and only then the answer comes.
        def unlocked():
            hc.told_to(ctl, {"cmd": "unlock"})

        newer = (("unlock", unlocked), ("a newer sentence", lambda: said(f"{WORD} newer")), ("a sleep", lambda: event("sleep")),
                 ("Control", lambda: hc.press(ctl, CTRL)), ("another session in front", lambda: event("away")), ("the reader off", lambda: chord(F5, META)))
        for n, (what, does) in enumerate(newer):
            old = f"{WORD} stale {n}"
            voice.held.clear()
            asked = voice.asked("SPEAK")
            said(old)
            is_held = bool(hc.wait_for(lambda: voice.asked("SPEAK") > asked, 3, 0.01))
            conn = last()
            does()
            let_go = bool(hc.wait_for(lambda: closed(conn), 0.5, 0.01))
            voice.held.set()
            time.sleep(0.5)
            say(is_held and let_go and old.encode() not in voice.told(), f"held at SPEAK, then {what}: the sentence never leaves, and its connection goes at once: {is_held}, {let_go}")
            if what == "a newer sentence":
                say(heard(f"{WORD} newer"), "and the newer one is said")
            if what == "unlock":
                lock()
            if what == "another session in front":
                say(not said(f"{WORD} behind"), "nothing is said behind it")
                event("front")
                hc.wait_for(lambda: said(f"{WORD} front"))
                heard(f"{WORD} front")
            if what == "the reader off":
                say(heard("Screen reader off"), f"and \"off\" is said: {voice.texts()[-2:]}")
                say(reads(True) and times("Screen reader on", 2), "and it is on again")

        # What was sent is cancelled on the connection that has it.
        for what, does in (("Control", lambda: hc.press(ctl, CTRL)), ("a sleep", lambda: event("sleep"))):
            said(f"{WORD} {what}")
            heard(f"{WORD} {what}")
            conn, n = last(), last()["asked"].count("CANCEL self")
            does()
            say(hc.wait_for(lambda: conn["asked"].count("CANCEL self") > n), f"{what} stops what was sent, on its own connection")
        conns, n = len(voice.conns), quiet()
        hc.press(ctl, CTRL, held=(SHIFT,))
        hc.press(ctl, CTRL, held=(META,))
        say(quiet() == n, "not with Shift or Command held")

        # The screen left, and locked again at once: nothing more on the connection of the first.
        said(f"{WORD} first lock")
        heard(f"{WORD} first lock")
        conn = last()
        event("sleep")
        hc.told_to(ctl, {"cmd": "unlock"})
        hc.told_to(ctl, {"cmd": "lock"})
        said(f"{WORD} second lock")
        is_heard = heard(f"{WORD} second lock")
        say(is_heard and gone(conn) and f"{WORD} second lock" not in conn["texts"], f"locked again, it speaks on a new connection: {is_heard}, {len(voice.conns) - conns}")

        # The farewell, with events among the answers: it is said, and its connection stays for it to be cancelled
        # over, ten seconds at most. With the reader off nothing else is sent.
        voice.is_stray = True
        offs = voice.texts().count("Screen reader off")
        began = time.monotonic()
        chord(F5, META)
        is_heard = times("Screen reader off", offs + 1)
        conn = last()
        time.sleep(1.5)
        is_open = not closed(conn)
        is_closed = bool(hc.wait_for(lambda: closed(conn), 12, 0.02))
        took = time.monotonic() - began
        say(is_heard and is_open and is_closed and 9.5 < took < 11.5 and failed() == 0,
            f"\"off\" is said, and its connection goes ten seconds after the keys: {is_heard}, {is_open}, {took:.1f} s, {failed()} failures")
        voice.is_stray = False
        say(not said(f"{WORD} after") and voice.texts().count("Screen reader off") == offs + 1, "off said once, and nothing after")
        n = len(voice.conns)
        hc.press(ctl, CTRL)
        event("sleep")
        time.sleep(0.4)
        say(len(voice.conns) == n, "with the reader off Control and a sleep open no connection")
        say(reads(True) and times("Screen reader on", 3), "on")
        offs = voice.texts().count("Screen reader off")
        chord(F5, META)
        times("Screen reader off", offs + 1)
        conn = last()
        hc.press(ctl, CTRL)
        say(hc.wait_for(lambda: conn["asked"][-1:] == ["CANCEL self"]) and gone(conn, 0.5), "Control stops the farewell too, on its connection")
        say(reads(True) and times("Screen reader on", 4), "on once more")

        # Row 1 of the list: the lock's field, with the reader turned off and on while a password is typed.
        offs = voice.texts().count("Screen reader off")
        types(SECRET[:5])
        chord(F5, META)
        times("Screen reader off", offs + 1)
        types(SECRET[5:])
        chord(F5, META)
        times("Screen reader on", 5)
        hc.press(ctl, CTRL)
        time.sleep(0.4)
        found = hc.never_said(voice, logged(), [SECRET])
        say(found == [], f"row 1: of the password typed at the lock nothing is told the voice or the log: {found}")
        said(f"{SECRET} {len(SECRET)}")
        heard(f"{SECRET} {len(SECRET)}")
        found = hc.never_said(voice, logged(), [SECRET])
        say("marker 0 told to the voice" in found and "the length of marker 0 said" in found, f"and the check would see it: {found}")
        hc.press(ctl, ESCAPE)

        # A server that was started again; one that refuses to cancel; one that ends with the sentence taken.
        said(f"{WORD} before")
        heard(f"{WORD} before")
        voice.drop()
        said(f"{WORD} again")
        say(heard(f"{WORD} again"), "a server that was started again hears the next sentence")
        said(f"{WORD} kept")
        heard(f"{WORD} kept")
        conn, n = last(), failed()
        voice.refuses = "CANCEL"
        hc.press(ctl, CTRL)
        say(gone(conn) and hc.wait_for(lambda: failed() == n + 1), f"a refused CANCEL ends the connection, with one line: {failed() - n}")
        voice.refuses = None
        time.sleep(1.1)
        said(f"{WORD} fine")
        heard(f"{WORD} fine")
        last()["mode"] = "cut"
        said(f"{WORD} cut")
        time.sleep(1.2)
        say(voice.texts().count(f"{WORD} cut") == 1, f"a sentence that may have been taken is not sent again: {voice.texts().count(f'{WORD} cut')}")
        voice.mode = "ok"

        # The longest answer that is read, to the byte.
        for length, is_taken in ((4096, True), (4097, False)):
            voice.drop()
            time.sleep(1.2)
            voice.pad = length
            said(f"{WORD} {length}")
            is_heard = heard(f"{WORD} {length}", 1.5)
            say(is_heard is is_taken, f"an answer of {length} bytes is {'taken' if is_taken else 'too long'}: {is_heard}")
        voice.pad = 0

        # An end that is wrong in every way. Each time the compositor answers, its keys work, and the voice that
        # is right again is heard.
        def rss():
            with open(f"/proc/{comp.pid}/status") as f:
                return next(int(l.split()[1]) for l in f if l.startswith("VmRSS:"))

        def answers():
            began = time.monotonic()
            for _ in range(5):
                hc.ask(ctl, {"cmd": "lock_state"})
            return time.monotonic() - began

        voice.drop()
        said(f"{WORD} well")
        heard(f"{WORD} well")
        before = rss()
        for mode in ("hang", "drip", "close", "nonsense", "flood", "no", "code"):
            voice.mode = mode
            voice.drop()
            time.sleep(0.1)
            n, came = failed(), len(voice.conns)
            began = time.monotonic()
            said(f"{WORD} {mode}")
            took = [answers() for _ in range(5)]
            logs = hc.wait_for(lambda: failed() == n + 1, 5, 0.02)
            after = time.monotonic() - began
            over = hc.wait_for(lambda: all(c["gone"] for c in voice.conns[came:]), 5, 0.05)
            say(max(took) < 0.5 and logs and over and after < 1.6,
                f"an end that is wrong ({mode}): the compositor answers ({max(took):.2f} s), one line in the log ({failed() - n}), "
                f"the connection is given up ({after:.2f} s)")
            if mode in ("hang", "drip"):
                say(after > 0.8, f"and not before its second ({mode}: {after:.2f} s)")
            voice.mode = "ok"
            said(f"{WORD} back from {mode}")
            say(heard(f"{WORD} back from {mode}"), f"the voice that is right again is heard after {mode}")
        grown = rss() - before
        say(grown < 16000, f"none of it costs memory: {grown} KiB more")

        # No socket, and one whose line is full.
        voice.drop()
        time.sleep(0.1)
        os.rename(voice.path, voice.path + ".gone")
        n = failed()
        said(f"{WORD} missing")
        say(hc.wait_for(lambda: failed() == n + 1) and answers() < 0.5, "no socket: silence and one line")
        full = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        full.bind(voice.path)
        full.listen(0)
        waits = []
        try:
            while len(waits) < 64:
                s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                waits.append(s)
                s.setblocking(False)
                s.connect(voice.path)
        except BlockingIOError:
            pass
        said(f"{WORD} full")
        time.sleep(0.2)
        is_answering = answers() < 0.5
        # Room is made: the thread that was turned away comes, within its second.
        full.settimeout(0.5)
        taken, got = [], b""
        try:
            while b"CLIENT_NAME" not in got:
                conn, _ = full.accept()
                taken.append(conn)
                conn.settimeout(0.1)
                try:
                    got = conn.recv(100)
                except OSError:
                    pass
        except OSError:
            pass
        say(is_answering and b"CLIENT_NAME" in got, f"a socket whose line is full holds nothing up, and is tried until there is room: {is_answering}, {got[:20]}")
        for c in (*taken, *waits, full):
            c.close()
        os.unlink(voice.path)
        os.rename(voice.path + ".gone", voice.path)
        time.sleep(1.2)
        said(f"{WORD} at last")
        say(heard(f"{WORD} at last"), "and the voice is heard again")

        # On the open desktop Control wakes nothing.
        hc.told_to(ctl, {"cmd": "unlock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "open")
        time.sleep(1.2)
        n = wakes()
        for _ in range(20):
            hc.press(ctl, CTRL)
        time.sleep(0.2)
        say(n is not None and wakes() == n, f"on the open desktop Control does not wake the thread: {n}, {wakes()}")
        say(WORD not in logged() and "Screen reader on" not in logged(), "no word of what is said is in the log")
    finally:
        voice.held.set()
        end()


def nobody(hc, renderer, target, work, say):
    for name, how in (("sign-in", "locked"), ("setup", "open")):
        comp, ctl, voice, logged, end, accounts = begin(hc, renderer, target, work, name, {"XDG_SESSION_CLASS": "greeter"}, how)
        try:
            time.sleep(0.3)
            early = hc.told_to(ctl, {"cmd": "voice_say", "text": WORD, "lang": "en"})["said"]
            say(not early and voice.conns == [], f"{name}: nothing at the start, with the reader off")
            types = lambda text: hc.press(ctl, *(hc.KEYS[c] for c in text))
            is_sign_in = name == "sign-in"
            if is_sign_in:
                hc.wait_for(lambda: hc.field_seen(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2]) is not None)
                types(SECRET[:5])
            # The first answer of a voice that was just started is slow: the first sentence is said all the same.
            voice.slow = 2
            hc.press(ctl, F5, held=(META,))
            say(hc.wait_for(lambda: voice.texts() == ["Screen reader on"], 4), f"{name}: Command-F5 says so, to a voice that takes two seconds to answer: {voice.texts()}")
            voice.slow = 0
            if is_sign_in:
                types(SECRET[5:])
            hc.press(ctl, F5, held=(META,))
            say(hc.wait_for(lambda: voice.texts() == ["Screen reader on", "Screen reader off"]), f"{name}: and off: {voice.texts()}")
            if is_sign_in:
                hc.press(ctl, hc.ENTER)
                # (The password was in the field: it is what the service is sent.)
                sent = bool(hc.wait_for(lambda: accounts.tries, 5)) and accounts.tries[0].raw == SECRET.encode()
                found = hc.never_said(voice, logged(), [SECRET])
                say(sent and found == [], f"row 2: of the password typed at sign-in nothing is told the voice or the log: {sent}, {found}")
        finally:
            end()
