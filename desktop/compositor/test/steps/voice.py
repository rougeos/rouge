"""What the compositor has said aloud (T2603, voice.rs): at the locked screen, the sign-in screen and in setup, with
the screen reader on. The voice is a stand-in that speaks its protocol (SSIP), writes down what it is told, and can
be wrong in every way that the other end of that socket can be.

Each of these is a fault that was put back and seen here: said on the open desktop; said with the reader off; no word
of the reader turned on; the oldest order winning; no cancel at Control, at a sleep, as the screen opens; said behind
another session; a connection that was there not tried anew; no limit on a connect or on an answer's time; no limit on
its length; nonsense taken for yes; a sentence that ends its own text; the log's line said each time, and the words in
it."""

import os
import socket
import time

SECONDS = (30, 0)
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
        cancels = lambda n, within=3: bool(hc.wait_for(lambda: voice.asked("CANCEL self") > n, within, 0.02))
        quiet = lambda: (time.sleep(0.4), voice.asked("CANCEL self"))[1]

        chord(F5, META)
        say(hc.wait_for(lambda: reader() is True), "the reader turned on at the desktop")
        is_said = said(f"{WORD} desktop")
        time.sleep(0.5)
        say(not is_said and voice.conns == [], f"on the open desktop nothing is said and the socket is not opened: {is_said}, {len(voice.conns)}")
        chord(F5, META)
        hc.wait_for(lambda: reader() is False)

        hc.told_to(ctl, {"cmd": "lock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")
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

        # The newest wins: the voice takes its time with one, and four come meanwhile.
        voice.held.clear()
        n = voice.asked("SPEAK")
        said(f"{WORD} 1")
        hc.wait_for(lambda: voice.asked("SPEAK") > n)
        for i in range(2, 6):
            said(f"{WORD} {i}")
        voice.held.set()
        heard(f"{WORD} 5")
        time.sleep(0.3)
        got = [t for t in voice.texts() if t[-1].isdigit()]
        say(got == [f"{WORD} 1", f"{WORD} 5"], f"the newest sentence wins: {got}")

        n = quiet()
        hc.press(ctl, CTRL)
        say(cancels(n), "Control alone stops what is said")
        n = quiet()
        hc.press(ctl, CTRL, held=(SHIFT,))
        hc.press(ctl, CTRL, held=(META,))
        say(quiet() == n, "not with Shift or Command held")
        n = quiet()
        event("sleep")
        say(cancels(n), "a sleep stops it")
        n = quiet()
        event("away")
        say(cancels(n) and not said(f"{WORD} behind"), "another session in front stops it, and nothing is said behind it")
        event("front")
        hc.wait_for(lambda: said(f"{WORD} front"))
        heard(f"{WORD} front")
        n = quiet()
        chord(F5, META)
        say(heard("Screen reader off") and voice.asked("CANCEL self") > n and not said(f"{WORD} after"), "turned off: stopped, \"off\" said once, and nothing after")
        chord(F5, META)
        hc.wait_for(lambda: voice.texts().count("Screen reader on") == 2)
        n = quiet()
        hc.told_to(ctl, {"cmd": "unlock"})
        say(cancels(n) and hc.wait_for(lambda: all(c["gone"] for c in voice.conns)), "as the screen opens it stops, and the connection is left")
        hc.told_to(ctl, {"cmd": "lock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")

        # Row 1 of the list: the lock's field, with the reader turned off and on while a password is typed.
        types(SECRET[:5])
        chord(F5, META)
        heard("Screen reader off")
        types(SECRET[5:])
        chord(F5, META)
        hc.wait_for(lambda: voice.texts().count("Screen reader on") == 3)
        hc.press(ctl, CTRL)
        time.sleep(0.4)
        found = hc.never_said(voice, logged(), [SECRET])
        say(found == [], f"row 1: of the password typed at the lock nothing is told the voice or the log: {found}")
        said(f"{SECRET} {len(SECRET)}")
        heard(f"{SECRET} {len(SECRET)}")
        found = hc.never_said(voice, logged(), [SECRET])
        say("marker 0 told to the voice" in found and "the length of marker 0 said" in found, f"and the check would see it: {found}")
        hc.press(ctl, ESCAPE)

        # A server that was started again.
        said(f"{WORD} before")
        heard(f"{WORD} before")
        voice.drop()
        said(f"{WORD} again")
        say(heard(f"{WORD} again"), "a server that was started again hears the next sentence")

        # An end that is wrong in every way. Each time the compositor answers, its keys work, and the voice that
        # is right again is heard.
        def rss():
            with open(f"/proc/{comp.pid}/status") as f:
                return next(int(l.split()[1]) for l in f if l.startswith("VmRSS:"))

        def answers():
            began = time.monotonic()
            for _ in range(5):
                hc.ask(ctl, {"cmd": "lock_state"})
            hc.press(ctl, CTRL)
            return time.monotonic() - began

        failed = lambda: logged().count("the voice does not say it")
        before = rss()
        for n, mode in enumerate(("hang", "drip", "close", "nonsense", "flood", "no"), 1):
            voice.mode = mode
            voice.drop()
            time.sleep(0.1)
            came = len(voice.conns)
            said(f"{WORD} {mode}")
            hc.wait_for(lambda: len(voice.conns) > came, 3, 0.01)
            took = []
            for i in range(30):
                said(f"{WORD} {mode} {i}")
                took.append(answers())
            logs = hc.wait_for(lambda: failed() == n, 5, 0.05)
            over = hc.wait_for(lambda: all(c["gone"] for c in voice.conns), 5, 0.05)
            lived = max((c["gone"] or time.monotonic()) - c["came"] for c in voice.conns[came:])
            say(max(took) < 0.5 and logs and over and lived < 1.6,
                f"an end that is wrong ({mode}): the compositor answers ({max(took):.2f} s), one line in the log ({failed()}), "
                f"the connection is given up ({lived:.2f} s)")
            if mode == "flood":
                say(lived < 0.5, f"and no more than so much of it is read: given up after {lived:.2f} s")
            if mode in ("hang", "drip"):
                say(lived > 0.8, f"and not before its second ({mode}: {lived:.2f} s)")
            voice.mode = "ok"
            time.sleep(1.2)
            said(f"{WORD} back from {mode}")
            say(heard(f"{WORD} back from {mode}"), f"the voice that is right again is heard after {mode}")
        grown = rss() - before
        say(grown < 16000, f"none of it costs memory: {grown} KiB more")

        # No socket, and one whose line is full.
        voice.mode = "ok"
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
        say(answers() < 0.5, "a socket whose line is full holds nothing up")
        time.sleep(1.3)
        # (The full one stays, without its name: whoever waits on it waits on.)
        os.unlink(voice.path)
        os.rename(voice.path + ".gone", voice.path)
        said(f"{WORD} at last")
        say(heard(f"{WORD} at last"), "and the thread was not left waiting on it")
        for s in (*waits, full):
            s.close()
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
            hc.press(ctl, F5, held=(META,))
            say(hc.wait_for(lambda: voice.texts() == ["Screen reader on"]), f"{name}: Command-F5 says so: {voice.texts()}")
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
