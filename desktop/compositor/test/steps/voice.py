"""What the compositor has said aloud (T2603, voice.rs): at the locked screen, the sign-in screen and in setup, with
the screen reader on. The voice is a stand-in that speaks its protocol (SSIP), writes down what it is told, and can
be wrong in every way that the other end of that socket can be.

Each of these is a fault that was put back and seen here: a sentence held at `SPEAK` kept; no `CANCEL` on the
connection that has what was sent; the screen left keeping its connection; a sentence sent again after its text left;
more than the longest answer read; a refused `CANCEL` unseen; an event taken for an answer; the connection staying
after the reader is off; no longer wait for a voice just started; Control waking the thread on the open desktop; a full
socket not tried again; any yes taken; no limit of time; no word of the reader turned on or off.

And the volume keys there (T2675, volume.rs), with a stand-in for the sound server's tool.
Faults put back and seen there: the keys taken with the reader off, or in a person's session; no floor; the mute key
muting; the tool given our environment, or a descriptor of ours, or on the stick not the voice's folder; no repeat of a
held key; no limit of time; a failure's status unread; a line for every failure; a tool that outlives the compositor;
no figure said; the keys left to the app; a key that waits for the
tool's run."""

import json
import os
import select
import socket
import sys
import time

SECONDS = (70, 0)
F5, META, ALT, CTRL, SHIFT, ESCAPE = 63, 125, 56, 29, 42, 1
MUTE, DOWN, UP = 113, 114, 115
WORD = "Zanzibar"  # in every sentence of the check's own: in no line of the log
SECRET = "vexqjypzwkbm"  # the password typed


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: the voice: {what} (T2603)")
    person(hc, renderer, target, work, say)
    nobody(hc, renderer, target, work, say)
    volume_nobodys(hc, renderer, target, work, say)
    volume_person(hc, renderer, target, work, say)


def begin(hc, renderer, target, work, name, extra, how, args=("--no-shell-folders",)):
    rt = os.path.join(work, f"{renderer}-voice-{name}")
    desktop = os.path.join(rt, "desktop")
    for d in (rt, desktop):
        os.mkdir(d, 0o700)
    os.mkdir(os.path.join(rt, "speech-dispatcher"), 0o700)
    voice = hc.Voice(os.path.join(rt, "speech-dispatcher", "speechd.sock"))
    # Somebody to sign in, so that the sign-in screen has a field.
    people = [{"user": "annwyl", "name": "Ann", "state": "inactive", "unsaved": False}] if name.endswith("sign-in") else []
    accounts = hc.Accounts(os.path.join(rt, "accounts"), "right", None if name.endswith("person") else people)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": desktop,
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/no-bus", "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(rt, "accounts"),
           "ROUGE_COMPOSITOR_LOG": "trace", **extra}
    comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, f"wayland-voice-{name}", None, env, args, how=how)
    logged = lambda: open(os.path.join(rt, f"wayland-voice-{name}.log"), errors="replace").read()

    def end():
        hc.stop(comp, log)
        accounts.stop()
        voice.close()

    return comp, ctl, voice, logged, end, accounts, cenv


def person(hc, renderer, target, work, say):
    comp, ctl, voice, logged, end, _, _ = begin(hc, renderer, target, work, "person", {}, "open")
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
        comp, ctl, voice, logged, end, accounts, _ = begin(hc, renderer, target, work, name, {"XDG_SESSION_CLASS": "greeter"}, how)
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
            # (With no program to draw the screen the compositor says the cover's name with it, T2709; in the
            # setup the reader itself says that it is on.)
            on = "Screen reader on. annwyl" if is_sign_in else "Starting the screen reader"
            say(hc.wait_for(lambda: voice.texts() == [on], 4), f"{name}: Command-F5 says so, to a voice that takes two seconds to answer: {voice.texts()}")
            voice.slow = 0
            if is_sign_in:
                types(SECRET[5:])
            hc.press(ctl, F5, held=(META,))
            # (At sign-in each character typed is a mark.)
            def is_off():
                t = voice.texts()
                marks = t[1:-1]
                return t[:1] == [on] and t[-1:] == ["Screen reader off"] and set(marks) <= {"tick"} and bool(marks) is is_sign_in and len(marks) <= len(SECRET[5:])
            say(hc.wait_for(is_off), f"{name}: and off: {voice.texts()}")
            if is_sign_in:
                hc.press(ctl, hc.ENTER)
                # (The password was in the field: it is what the service is sent.)
                sent = bool(hc.wait_for(lambda: accounts.tries, 5)) and accounts.tries[0].raw == SECRET.encode()
                found = hc.never_said(voice, logged(), [SECRET])
                say(sent and found == [], f"row 2: of the password typed at sign-in nothing is told the voice or the log: {sent}, {found}")
        finally:
            end()


# The session manager's tool, for the check: it keeps the output in the file `state` beside it, writes down how it
# was started, and does what the file `mode` says.
STAND_IN = """
import json, os, sys, time
here = os.path.dirname(os.path.abspath(__file__))


def read(name, other):
    try:
        with open(os.path.join(here, name)) as f:
            return f.read()
    except FileNotFoundError:
        return other


def note(what):
    with open(os.path.join(here, "asked"), "a") as f:
        f.write(json.dumps(what) + "\\n")


with open("/proc/self/environ", "rb") as f:
    env = sorted(v.decode() for v in f.read().split(b"\\0") if v)
more = []
for fd in os.listdir("/proc/self/fd"):
    try:
        link = os.readlink("/proc/self/fd/" + fd)
    except OSError:
        continue
    if int(fd) > 2 and not link.startswith("/proc/") and link != os.path.abspath(__file__):
        more.append(link)
verb, mode = sys.argv[1], read("mode", "ok")
note({"args": sys.argv[1:], "env": env, "more": more, "pid": os.getpid()})
if mode == "hang":
    time.sleep(60)
if mode == "slow":
    time.sleep(0.15)
if mode == "fail" or mode == "fail-set" and verb == "set-volume":
    sys.exit(1)
state = read("state", "0.60").split()
if verb == "get-volume":
    print("Volume: loud" if mode == "nonsense" else "Volume: " + " ".join(state))
elif verb == "inspect":
    # A headset with its own volume unless a check says else: there the tool's figure is the position.
    print(read("node", '    device.api = "bluez5"'))
else:
    if verb == "set-volume":
        state[0] = "%.2f" % (int(sys.argv[3][:-1]) / 100 if sys.argv[3].endswith("%") else float(sys.argv[3]))
    elif sys.argv[3] == "0":
        state = state[:1]
    else:
        state = [state[0], "[MUTED]"]
    with open(os.path.join(here, "state"), "w") as f:
        f.write(" ".join(state))
note({"end": os.getpid()})
"""


class Tool:
    """The stand-in in a folder, and what it was asked."""

    def __init__(self, folder):
        self.folder, self.path = folder, os.path.join(folder, "wpctl")

    def make(self):
        self.write("wpctl", f"#!{sys.executable} -I\n" + STAND_IN)
        os.chmod(self.path, 0o700)

    def write(self, name, text):
        with open(os.path.join(self.folder, name), "w") as f:
            f.write(text)

    def notes(self):
        try:
            with open(os.path.join(self.folder, "asked")) as f:
                return [json.loads(line) for line in f if line.endswith("\n")]
        except FileNotFoundError:
            return []

    def runs(self):
        return [n for n in self.notes() if "args" in n]


def volume_nobodys(hc, renderer, target, work, say):
    sink = "@DEFAULT_AUDIO_SINK@"
    for name, how in (("volume-setup", "open"), ("volume-sign-in", "locked"), ("volume-stick", "open")):
        rt = os.path.join(work, f"{renderer}-voice-{name}")
        tool = Tool(rt)
        env = {"XDG_SESSION_CLASS": "greeter", "ROUGE_COMPOSITOR_TEST_WPCTL": tool.path}
        is_stick = name == "volume-stick"
        # The stick's voice is at the socket that its unit names, in a runtime folder of the voice's own.
        stick = os.path.join(rt, "stick")
        if is_stick:
            env["ROUGE_VOICE_SOCKET"] = os.path.join(stick, "speech-dispatcher", "speechd.sock")
        comp, ctl, voice, logged, end, accounts, cenv = begin(hc, renderer, target, work, name, env, how)
        window = None
        try:
            tool.make()
            if is_stick:
                os.makedirs(os.path.join(stick, "speech-dispatcher"), 0o700)
                voice.close()
                voice = hc.Voice(env["ROUGE_VOICE_SOCKET"])
            if how == "open":
                window = hc.Probe(target, cenv)
                window("toplevel 300 200 3355aa")
                hc.wait_for(lambda: any(w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]))

            def reaches(code):
                window("keylog")
                hc.press(ctl, code)
                time.sleep(0.3)
                return sum(k.startswith(f"{code}+") or k.startswith(f"{code}-") for k in window("keylog").split()[1:])

            def reads(is_on):
                hc.press(ctl, F5, held=(META,))
                on = "Screen reader on" if how == "locked" else "Starting the screen reader"
                word = on if is_on else "Screen reader off"
                if is_on and name == "volume-sign-in":
                    word += ". annwyl"
                return bool(hc.wait_for(lambda: voice.texts()[-1:] == [word], 5, 0.02))

            def says(code, figure):
                n = len(voice.texts())
                hc.press(ctl, code)
                is_said = hc.wait_for(lambda: voice.texts()[n:] == [figure], 3, 0.02)
                return bool(is_said), voice.texts()[n:]

            if window:
                got = [reaches(code) for code in (UP, DOWN, MUTE)]
                say(got == [2, 2, 2] and tool.runs() == [], f"{name}: with the reader off the keys are the app's, as before: {got}, {tool.runs()}")
            else:
                for code in (UP, DOWN, MUTE):
                    hc.press(ctl, code)
                time.sleep(0.4)
                say(tool.runs() == [], f"{name}: with the reader off the tool is not run: {tool.runs()}")
            say(reads(True), f"{name}: the reader on")

            is_said, heard = says(UP, "65")
            asked = [r["args"] for r in tool.runs()]
            say(is_said and asked == [["get-volume", sink], ["inspect", sink], ["set-volume", sink, "65%"]], f"{name}: up is 5 percent more, said: {heard}, {asked}")
            folder = stick if is_stick else rt
            envs = {tuple(r["env"]) for r in tool.runs()}
            names = ("PIPEWIRE_RUNTIME_DIR", "XDG_RUNTIME_DIR") if is_stick else ("XDG_RUNTIME_DIR",)
            say(envs == {tuple(f"{n}={folder}" for n in names)}, f"{name}: the tool is given its server's folder and nothing else: {envs}")
            more = [r["more"] for r in tool.runs() if r["more"]]
            say(more == [], f"{name}: and no descriptor of ours: {more}")
            if window:
                got = [reaches(code) for code in (UP, DOWN)]
                say(got == [0, 0], f"{name}: the app gets neither the key nor its release: {got}")
                hc.wait_for(lambda: voice.texts()[-1:] == ["65"], 3, 0.02)
            if name != "volume-setup":
                is_said, heard = says(DOWN, "60")
                say(is_said, f"{name}: down: {heard}")
                continue

            for before, code, figure in (("0.98", UP, "100"), ("1.00", UP, "100"), ("0.60", DOWN, "55"), ("0.33", DOWN, "30"), ("0.30", DOWN, "30"), ("0.10", DOWN, "30")):
                tool.write("state", before)
                is_said, heard = says(code, figure)
                state = tool_state(tool)
                say(is_said and state == "%.2f" % (int(figure) / 100), f"{name}: {'up' if code == UP else 'down'} from {before} is {figure}: {heard}, {state}")

            for before, after in (("0.60", "0.60"), ("0.45 [MUTED]", "0.45")):
                tool.write("state", before)
                n = len(tool.runs())
                is_said, heard = says(MUTE, after.split(".")[1])
                asked = [r["args"][0] for r in tool.runs()[n:]]
                say(is_said and tool_state(tool) == after and asked == ["get-volume", "inspect"] + (["set-mute"] if "M" in before else []),
                    f"{name}: the mute key on {before} leaves it heard: {heard}, {tool_state(tool)}, {asked}")

            # Any other output has macOS's curve: 0.60 of the tool's is 62 percent there, and a step is one
            # of the position (67 percent is 0.64 of the tool's).
            tool.write("node", "")
            tool.write("state", "0.60")
            is_said, heard = says(UP, "67")
            say(is_said and tool_state(tool) == "0.64", f"{name}: up on the curve: {heard}, {tool_state(tool)}")
            tool.write("node", '    device.api = "bluez5"')

            # Held: the key repeats 25 times a second, the tool takes longer than that.
            tool.write("state", "1.00")
            tool.write("mode", "slow")
            n, texts = len(tool.notes()), len(voice.texts())
            hc.told_to(ctl, {"cmd": "test_key", "code": DOWN, "state": "press"})
            time.sleep(2.0)
            hc.told_to(ctl, {"cmd": "test_key", "code": DOWN, "state": "release"})
            time.sleep(1.0)
            notes = tool.notes()[n:]
            gets = sum(x.get("args", [""])[0] == "get-volume" for x in notes)
            one_at_a_time = all(("args" in x) is (i % 2 == 0) for i, x in enumerate(notes))
            last = voice.texts()[texts:][-1:]
            say(3 <= gets <= 9 and one_at_a_time and last == [str(round(float(tool_state(tool)) * 100))],
                f"{name}: a held key: {gets} runs in two seconds, one at a time ({one_at_a_time}), the last figure said: {last}, {tool_state(tool)}")
            n = len(tool.runs())
            time.sleep(0.5)
            say(len(tool.runs()) == n, f"{name}: and none after it: {len(tool.runs()) - n}")

            def answers():
                began = time.monotonic()
                for _ in range(5):
                    hc.ask(ctl, {"cmd": "lock_state"})
                return time.monotonic() - began

            lines = lambda: logged().count("the volume is not set")
            tool.write("state", "0.60")
            for mode in ("hang", "fail", "fail-set", "nonsense", "missing"):
                # (A run that works ends the failure before: the next one has its line.)
                tool.write("mode", "ok")
                tool.write("state", "0.60")
                says(UP, "65")
                tool.write("mode", mode)
                if mode == "missing":
                    os.unlink(tool.path)
                n, texts, runs = lines(), len(voice.texts()), len(tool.runs())
                began = time.monotonic()
                hc.press(ctl, UP)
                if mode != "missing":
                    hc.wait_for(lambda: len(tool.runs()) > runs, 3, 0.005)
                # Again while the tool runs: the compositor takes the key and answers all the same.
                asked = time.monotonic()
                hc.press(ctl, UP)
                answers()
                took = time.monotonic() - asked
                is_told = hc.wait_for(lambda: lines() == n + 1, 4, 0.02)
                after = time.monotonic() - began
                if mode == "hang":
                    pid = tool.runs()[runs]["pid"]
                    say(0.8 < after < 2 and not os.path.exists(f"/proc/{pid}"), f"{name}: a tool that hangs is killed after its second, and reaped: {after:.2f} s")
                time.sleep(1.5 if mode == "hang" else 0.5)
                say(is_told and took < 0.5 and lines() == n + 1 and voice.texts()[texts:] == [],
                    f"{name}: a tool that does not do it ({mode}): the compositor answers ({took:.2f} s), one line ({lines() - n}), nothing said: {voice.texts()[texts:]}")
                if mode == "missing":
                    tool.make()
            tool.write("mode", "ok")
            is_said, heard = says(DOWN, "60")
            say(is_said, f"{name}: the tool that works again is heard: {heard}")

            say(reads(False), f"{name}: the reader off")
            n = len(tool.runs())
            got = [reaches(code) for code in (UP, DOWN, MUTE)]
            say(got == [2, 2, 2] and len(tool.runs()) == n, f"{name}: and the keys are the app's again: {got}, {len(tool.runs()) - n}")

            say(reads(True), f"{name}: on again")
            tool.write("mode", "hang")
            hc.press(ctl, UP)
            hc.wait_for(lambda: len(tool.runs()) > n, 3, 0.02)
            pid = tool.runs()[n]["pid"]
            comp.kill()
            comp.wait()

            def is_gone():
                try:
                    with open(f"/proc/{pid}/stat") as f:
                        return f.read().rsplit(")", 1)[1].split()[0] == "Z"
                except OSError:
                    return True

            say(hc.wait_for(is_gone, 0.5, 0.02), f"{name}: a tool that runs ends with the compositor")
        finally:
            if window:
                window.close()
            voice.close()
            end()


def tool_state(tool):
    with open(os.path.join(tool.folder, "state")) as f:
        return f.read()


def volume_person(hc, renderer, target, work, say):
    """In a person's session, locked and with the reader on, the keys are the bar's as ever."""
    name = "volume-person"
    rt = os.path.join(work, f"{renderer}-voice-{name}")
    shell = os.path.join(work, f"{renderer}-voice-{name}-shell")
    os.mkdir(shell, 0o700)
    path = os.path.join(shell, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(8)
    with open(os.path.join(shell, "bar.shell"), "w") as f:
        f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {path}\nfeed = yes\nkeys = system\n")
    tool = Tool(rt)
    comp, ctl, voice, logged, end, _, _ = begin(hc, renderer, target, work, name, {"ROUGE_COMPOSITOR_TEST_WPCTL": tool.path}, "open",
                                                ("--shell-folders", shell))
    bar = None
    try:
        tool.make()
        bar = hc.ShellProbe(listener)

        def keys():
            answer = bar("feed")
            lines = json.loads(answer)["lines"] if answer.startswith("{") else []
            return [json.loads(line)["key"] for line in lines if line.startswith('{"key"')]

        def pressed(where):
            n = len(keys())
            for code in (UP, DOWN, MUTE):
                hc.press(ctl, code)
            hc.wait_for(lambda: len(keys()) >= n + 3, 3, 0.02)
            time.sleep(0.3)
            seen = keys()[n:]
            say(seen == ["volumeUp", "volumeDown", "mute"] and tool.runs() == [], f"{name}: {where}: the keys are the bar's: {seen}, {tool.runs()}")

        hc.press(ctl, F5, held=(META,))
        say(hc.wait_for(lambda: hc.ask(ctl, {"cmd": "lock_state"})["reader"]), f"{name}: the reader on")
        pressed("on the desktop")
        hc.told_to(ctl, {"cmd": "lock"})
        hc.wait_for(lambda: hc.lock_state(ctl)["stage"] == "locked")
        pressed("locked")
    finally:
        if bar:
            bar.close()
        end()
        listener.close()
