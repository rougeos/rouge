#!/usr/bin/env python3
"""Integrity G50 (task T2650): sound and voice at a screen before sign-in, only while asked.

Run as root in the TEST image:

    screen-voice-guest.py screen USER UNIT   the screen of UNIT is in front, run by USER (rouge-greeter, rouge-setup)
    screen-voice-guest.py person USER        a signed-in person's session is in front: the same machine's sound there

Prints one line of JSON: the checks, and what was seen. The desktop's compositor is played by calls of
`systemctl --user` as the screen's user. No key is pressed.
"""
import array
import contextlib
import json
import os
import pwd
import socket
import subprocess
import sys
import threading
import time
import traceback

mode, name = sys.argv[1], sys.argv[2]
me = pwd.getpwnam(name)
RUN = f"/run/user/{me.pw_uid}"
AS = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
      f"XDG_RUNTIME_DIR={RUN}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN}/bus"]
TARGET = "rouge-voice.target"
UP = ("rouge-voice-asked.service", "pipewire.socket", "pipewire-pulse.socket", "wireplumber.service", "speech-dispatcher.socket")
ALL = (*UP, "pipewire.service", "pipewire-pulse.service", "speech-dispatcher.service")
NEVER = ("filter-chain.service", "mpris-proxy.service")
PROGRAMS = ("pipewire", "wireplumber", "speech-dispatcher", "sd_espeak", "filter-chain", "mpris-proxy")
SOCKETS = tuple(f"{RUN}/{s}" for s in ("pipewire-0", "pulse/native", "speech-dispatcher/speechd.sock", "pipewire-0-manager"))
RATE = 22050
checks, seen = {}, {}


def own(*cmd, timeout=60):
    p = subprocess.run(AS + list(cmd), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout.strip() or p.stderr.strip()  # a warning must not end up inside an answer


def ctl(*args):
    return own("systemctl", "--user", *args)


def states(units):
    return dict(zip(units, ctl("is-active", *units)[1].split()))


def processes():
    """The user's processes of sound, by their program's name."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            if os.stat(f"/proc/{pid}").st_uid != me.pw_uid:
                continue
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                program = os.path.basename(f.read().split(b"\0")[0]).decode(errors="replace")
        except OSError:
            continue
        if program.startswith(PROGRAMS):
            found.append(program)
    return sorted(found)


def listening():
    """The listening sockets under the user's runtime folder."""
    with open("/proc/net/unix") as f:
        rows = [line.split() for line in f.readlines()[1:]]
    return sorted({r[7] for r in rows if len(r) > 7 and r[7].startswith(RUN + "/") and int(r[3], 16) & 0x10000})


def left():
    """What of sound is there: anything of it that is not at rest, its sockets and the folder that opens it."""
    return {"processes": processes(), "sockets": [s for s in listening() if s in SOCKETS],
            "not inactive": {u: s for u, s in states((TARGET, *ALL)).items() if s != "inactive"},
            "folder": os.path.exists(f"{RUN}/rouge-voice")}


def nothing():
    return left() == {"processes": [], "sockets": [], "not inactive": {}, "folder": False}


@contextlib.contextmanager
def as_user():
    """The screen's own user while a socket is connected: what it may reach, and whom the server sees."""
    groups = os.getgroups()
    os.initgroups(name, me.pw_gid)
    os.setegid(me.pw_gid)
    os.seteuid(me.pw_uid)
    try:
        yield
    finally:
        os.seteuid(0)
        os.setegid(0)
        os.setgroups(groups)


def until(what, seconds):
    """Seconds until WHAT holds, or None."""
    start = time.monotonic()
    while time.monotonic() < start + seconds:
        if what():
            return round(time.monotonic() - start, 3)
        time.sleep(0.02)
    return None


class Speechd:
    """A client of the voice's protocol, as the compositor will be one."""

    def __init__(self):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(30)
        with as_user():
            self.s.connect(SOCKETS[2])
        self.f = self.s.makefile("rb")
        self.ask("SET self CLIENT_NAME rouge:test:g50")
        self.ask("SET self NOTIFICATION ALL ON")

    def reply(self):
        lines = []
        while True:
            line = self.f.readline().decode().rstrip("\r\n")
            if not line:
                raise OSError("speech-dispatcher closed the connection")
            lines.append(line)
            if line[3:4] == " ":
                return lines

    def ask(self, command):
        self.s.sendall(command.encode() + b"\r\n")
        said = self.reply()
        while said[-1].startswith("7"):
            said = self.reply()
        if not said[-1].startswith("2"):
            raise OSError(f"{command!r}: {said}")
        return said

    def say(self, text):
        """The message's number."""
        self.ask("SPEAK")
        return self.ask(f"{text}\r\n.")[0][4:]

    def ended(self, message):
        while (said := self.reply())[-1][:3] not in ("702", "703") or said[0][4:] != message:
            pass
        return said[-1][:3] == "702"


def manager(member, unit):
    """The compositor's own call to its user's service manager (desktop/compositor/src/voice.rs, T2603)."""
    return own("busctl", "--user", "call", "org.freedesktop.systemd1", "/org/freedesktop/systemd1",
               "org.freedesktop.systemd1.Manager", member, "ss", unit, "replace")


class Screen:
    """The compositor's voice client: its requests in its order, and every line that comes back."""

    def __init__(self, until):
        while True:
            self.s = socket.socket(socket.AF_UNIX)
            self.s.settimeout(max(0.01, until - time.monotonic()))
            try:
                with as_user():
                    self.s.connect(SOCKETS[2])
                break
            except (FileNotFoundError, ConnectionRefusedError):
                self.s.close()
                if time.monotonic() > until:
                    raise
                time.sleep(0.02)
        self.buffer = b""
        self.events = []

    def line(self, until):
        while b"\n" not in self.buffer:
            self.s.settimeout(max(0.01, until - time.monotonic()))
            block = self.s.recv(512)
            if not block:
                raise OSError("the voice closed the connection")
            self.buffer += block
        line, self.buffer = self.buffer.split(b"\n", 1)
        return line.decode(errors="replace").rstrip("\r")

    def block(self, until):
        """The lines of one answer or event."""
        lines = [self.line(until)]
        while lines[-1][3:4] != " ":
            lines.append(self.line(until))
        return lines

    def ask(self, request):
        """The answer's lines; events that come before it are kept."""
        self.s.sendall(request.encode() + b"\r\n")
        until = time.monotonic() + 20
        while (got := self.block(until))[-1].startswith("7"):
            self.events.append(got)
        if not got[-1].startswith("2"):
            raise OSError(f"{request!r}: {got}")
        return got

    def say(self, text):
        """The message's number."""
        for request in ("CANCEL self", "SET self LANGUAGE en", "SET self NOTIFICATION END on",
                        "SET self NOTIFICATION CANCEL on", "SPEAK"):
            self.ask(request)
        return self.ask(f"{text}\r\n.")[0][4:]

    def end(self, message, seconds=5):
        """The event that ends MESSAGE, `702 END` or `703 CANCELED`, or None after SECONDS. Those of earlier
        messages are dropped."""
        until = time.monotonic() + seconds
        try:
            while True:
                while self.events:
                    event = self.events.pop(0)
                    if event[-1][:3] in ("702", "703") and event[0][4:] == message:
                        return event[-1]
                self.events.append(self.block(until))
        except TimeoutError:
            return None


def first_words():
    """As the compositor turns its reader on: the start, then its first sentence. Seconds from the call's
    return, which is where its limit of 1 s begins."""
    rc, out = manager("StartUnit", TARGET)
    if rc:
        raise OSError(f"StartUnit: {out}")
    began = time.monotonic()
    client = Screen(began + 30)
    client.ask("SET self CLIENT_NAME rouge:screen:main")
    named = time.monotonic() - began
    message = client.say("Screen reader on")
    queued = time.monotonic() - began
    end = client.end(message)
    client.s.close()
    return {"named": round(named, 3), "queued": round(queued, 3), "end": end}


def cold(label):
    """first_words from nothing, with the files read from the disk again."""
    ctl("stop", TARGET)
    until(nothing, 10)
    subprocess.run(["sync"])
    with open("/proc/sys/vm/drop_caches", "w") as f:
        f.write("3\n")
    return first_words() | {"case": label}


def ends():
    """Which event ends a line that is said, one cancelled, and ones with nothing to say."""
    got = {}
    client = Screen(time.monotonic() + 10)
    client.ask("SET self CLIENT_NAME rouge:screen:main")
    got["said"] = client.end(client.say("Press Return to sign in."))
    message = client.say("This sentence is long, and nobody hears its end, because it is cancelled while it is said.")
    time.sleep(0.5)
    client.ask("CANCEL self")
    got["cancelled"] = client.end(message)
    message = client.say("Said and cancelled at once.")
    client.ask("CANCEL self")
    got["cancelled at once"] = client.end(message)
    for label, text in (("a dot", ".."), ("brackets", "()"), ("a space of no width", "\u200b"), ("a dash", "-")):
        got[label] = client.end(client.say(text))
    client.s.close()
    return got


def sentence():
    """What the default output gave while a sentence was said: the number of loud samples of its monitor."""
    sink = own("pactl", "get-default-sink")[1]
    rec = subprocess.Popen(AS + ["pacat", "--record", "--raw", f"--device={sink}.monitor", "--format=s16le",
                                 f"--rate={RATE}", "--channels=1", "--latency-msec=20"],
                           stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    got = bytearray()

    def drain():
        while block := rec.stdout.read1(4096):
            got.extend(block)

    reader = threading.Thread(target=drain, daemon=True)
    reader.start()
    try:
        time.sleep(0.5)
        began = time.monotonic()
        client = Speechd()
        ended = client.ended(client.say("Welcome. Press Return to sign in."))
        took = round(time.monotonic() - began, 3)
        client.s.close()
        time.sleep(0.6)
    finally:
        rec.kill()
        rec.wait()
        reader.join(5)
    a = array.array("h")
    a.frombytes(bytes(got[:len(got) // 2 * 2]))
    return {"sink": sink, "ended": ended, "seconds": took, "loud": sum(abs(x) > 500 for x in a)}


def heard(s):
    return s["sink"].startswith("alsa_output") and s["ended"] and s["loud"] > RATE // 4


def volumes():
    """Of every output: its levels in percent and whether it is muted."""
    out = json.loads(own("pactl", "--format=json", "list", "sinks")[1] or "[]")
    return {s["name"]: [sorted({c["value_percent"].strip() for c in s["volume"].values()}), s["mute"]] for s in out}


def sources():
    out = own("pactl", "list", "short", "sources")[1]
    return [line.split("\t")[1] for line in out.splitlines() if "\t" in line]


def libraries():
    """Which of the sound server's camera, Bluetooth and MIDI-less device libraries its programs have loaded."""
    found = set()
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            if os.stat(f"/proc/{pid}").st_uid != me.pw_uid:
                continue
            with open(f"/proc/{pid}/maps") as f:
                maps = f.read()
        except OSError:
            continue
        found |= {w for w in ("v4l2", "libcamera", "bluez5") if f"/spa-0.2/{w}/" in maps}
    return sorted(found)


def main_pid(unit):
    return int(subprocess.run(["systemctl", "show", "-P", "MainPID", unit], capture_output=True, text=True).stdout or 0)


def screen(unit):
    checks["the screen is up and its user has a service manager"] = (
        until(lambda: subprocess.run(["systemctl", "-q", "is-active", unit]).returncode == 0
              and ctl("show-environment")[0] == 0, 90) is not None)
    time.sleep(2)  # what a session starts by itself has started
    seen["before"] = {"units": states(ALL), **left()}
    checks["before it is asked for, no program of sound runs and no socket of it listens"] = nothing()
    ctl("start", *UP[1:], *NEVER)
    seen["started by hand"] = {"units": states((*UP[1:], *NEVER)), **left()}
    checks["a start of any part by hand starts nothing"] = (
        set(seen["started by hand"]["units"].values()) == {"inactive"} and nothing())

    # The first start of this boot, asked for and spoken to as the compositor does it.
    seen["first words"] = [first_words() | {"case": "the first"}]
    seen["start"] = {"units": states(UP)}
    checks["the target brings the sockets and the session manager"] = (
        set(seen["start"]["units"].values()) == {"active"} and set(SOCKETS) <= set(listening()))
    checks["the outputs are there"] = until(lambda: any(n.startswith("alsa_output") for n in volumes()), 15) is not None
    seen["first sentence"] = sentence()
    checks["a sentence is heard from the output"] = heard(seen["first sentence"])
    seen["running"] = {"processes": processes(), "never": states(NEVER), "sources": sources(), "libraries": libraries(),
                       "volumes": volumes()}
    checks["filter-chain and the Bluetooth keys' program stay off"] = set(seen["running"]["never"].values()) == {"inactive"}
    checks["no source is listed but what outputs play"] = (
        bool(seen["running"]["sources"]) and all(s.endswith(".monitor") for s in seen["running"]["sources"]))
    checks["no camera or Bluetooth library is loaded"] = seen["running"]["libraries"] == []
    start_level = list(seen["running"]["volumes"].values())
    checks["every output starts at 60 percent and not muted"] = bool(start_level) and all(
        v == [["60%"], False] for v in start_level)
    # The volume keys, as the compositor would act on them.
    own("wpctl", "set-volume", "-l", "1.0", "@DEFAULT_AUDIO_SINK@", "5%+")
    seen["level up"] = own("wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@")[1]
    own("wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", "30%")
    own("wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "toggle")
    seen["level muted"] = own("wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@")[1]
    checks["the sound server's own tool sets the level and mutes"] = (
        seen["level up"] == "Volume: 0.65" and seen["level muted"] == "Volume: 0.30 [MUTED]")

    # Stopped in the middle of a sentence.
    client = Speechd()
    client.say("This sentence is long, and nobody hears its end, because the reader is turned off while it is said.")
    time.sleep(0.3)
    began = time.monotonic()
    rc, out = ctl("stop", TARGET)
    gone = until(nothing, 20)
    client.s.close()
    seen["stop"] = {"rc": rc, "seconds": None if gone is None else round(time.monotonic() - began, 3), **left(),
                    "units": states(ALL)}
    if "failed" in seen["stop"]["units"].values():
        seen["stop"]["journal"] = subprocess.run(["journalctl", "-b", "--no-pager", "-o", "cat", "-n", "30",
                                                  f"_UID={me.pw_uid}", "+", f"USER_UNIT=speech-dispatcher.service"],
                                                 capture_output=True, text=True).stdout[-2500:]
    checks["a stop is over within 2 s"] = gone is not None and seen["stop"]["seconds"] < 2
    checks["after a stop nothing of sound is left"] = nothing()

    # The first sentence, from nothing: the compositor gives all of it 1 s from its call.
    seen["first words"] += [cold(f"cold {n}") for n in range(3)]
    checks["the first sentence is taken within 1 s of the start and said, also with cold caches"] = all(
        r["queued"] < 1.0 and (r["end"] or "").startswith("702") for r in seen["first words"])
    busy = [subprocess.Popen(["python3", "-c", "while True: pass"]) for _ in range(2 * os.cpu_count())]
    try:
        seen["first words, processors busy"] = [cold(f"busy {n}") for n in range(3)]
    finally:
        for p in busy:
            p.kill()
            p.wait()
    seen["processors"] = os.cpu_count()
    seen["ends"] = ends()
    wanted = {"said": "702", "cancelled": "703", "cancelled at once": "703"}
    checks["the voice says of each line when it is over, said, cancelled or with nothing to say"] = all(
        e is not None and e.startswith(wanted.get(k, "70")) for k, e in seen["ends"].items())
    ctl("stop", TARGET)
    until(nothing, 10)

    # A start that comes while the stop is under way.
    seen["start over a stop"] = []
    won = True
    for pause in (0, 0.02, 0.1, 0.3):
        ctl("start", TARGET)
        Speechd().s.close()  # the voice's server runs, so there is something to stop
        ctl("stop", "--no-block", TARGET)
        time.sleep(pause)
        rc, out = ctl("start", TARGET)
        time.sleep(1.5)
        row = {"pause": pause, "rc": rc, "said": out[-300:], "units": states(UP), "target": states((TARGET,))[TARGET],
               "sockets": sorted(set(SOCKETS) & set(listening()))}
        seen["start over a stop"].append(row)
        won &= (rc == 0 and row["target"] == "active" and set(row["units"].values()) == {"active"}
                and row["sockets"] == sorted(SOCKETS))
    checks["a start that comes while it is stopping wins"] = won
    seen["after those"] = sentence()
    seen["after those"]["volumes"] = volumes()
    checks["and speaks, at 60 percent and not muted again"] = heard(seen["after those"]) and bool(
        seen["after those"]["volumes"]) and all(
        v == [["60%"], False] for v in seen["after those"]["volumes"].values())

    # The compositor dies while the voice speaks.
    client = speaking()
    pid = main_pid(unit)
    seen["compositor"] = {"pid": pid}
    if pid > 1:
        os.kill(pid, 9)
    gone = until(nothing, 10)
    again = until(lambda: main_pid(unit) not in (0, pid)
                  and subprocess.run(["systemctl", "-q", "is-active", unit]).returncode == 0, 30)
    time.sleep(3)
    seen["compositor"] |= {"gone_after": gone, "back_after": again, "left": left(),
                           # Look only: what the screen's OnFailure= did at this one crash.
                           "the failed run": subprocess.run(
                               ["journalctl", "-b", "--no-pager", "-o", "short-monotonic", "-u", "rouge-screen@-failed.service"],
                               capture_output=True, text=True).stdout[-800:]}
    client.s.close()
    checks["when the compositor dies, nothing of sound stays"] = (
        pid > 1 and gone is not None and again is not None and nothing())

    # The compositor dies while its user's manager does not answer, with the voice up: the screen is not held
    # back by the stop, and the voice is ended once the manager answers again.
    client = speaking()
    manager_pid = main_pid(f"user@{me.pw_uid}.service")
    old = main_pid(unit)
    started = ready = None
    if manager_pid > 1 and old > 1:
        os.kill(manager_pid, 19)
        try:
            began = time.monotonic()
            os.kill(old, 9)
            if until(lambda: main_pid(unit) not in (0, old), 30) is not None:
                started = round(time.monotonic() - began, 3)
                if until(lambda: subprocess.run(["systemctl", "-q", "is-active", unit]).returncode == 0, 30) is not None:
                    ready = round(time.monotonic() - began, 3)
        finally:
            os.kill(manager_pid, 18)
    seen["manager stopped"] = {"manager": manager_pid, "compositor started after": started, "screen ready after": ready}
    # The stop holds back the new compositor's start: 2 s at most. What that compositor itself then waits for is
    # its own: the setup's asks the manager for an environment and gives up after 5 s (measured, T2650), so the
    # time until it is ready is held to 5 s at the sign-in screen alone.
    checks["a manager that does not answer holds the screen back under 5 s"] = (
        started is not None and started < 4 and ready is not None and (unit != "rouge-greeter.service" or ready < 5))
    # What comes after meets the screen as it was: its manager answers again and it has settled.
    until(lambda: ctl("show-environment")[0] == 0, 30)
    gone = until(nothing, 15)
    seen["manager stopped"] |= {"voice gone after it answers": gone, "left": left()}
    checks["a manager that answers again ends the voice it was asked to end"] = gone is not None
    client.s.close()
    time.sleep(5)


def speaking():
    """The voice asked for as the compositor does it, in the middle of a long line."""
    rc, out = manager("StartUnit", TARGET)
    if rc:
        raise OSError(f"StartUnit: {out}")
    client = Screen(time.monotonic() + 30)
    client.ask("SET self CLIENT_NAME rouge:screen:main")
    client.say("This sentence is long, and nobody hears its end, because everything is stopped while it is said.")
    time.sleep(0.5)
    return client


def person():
    subprocess.run(["systemctl", "start", f"user@{me.pw_uid}.service"], timeout=60)
    checks["a person's sound starts as before"] = (
        own("pactl", "info")[0] == 0 and until(lambda: any(s.startswith("alsa_input") for s in sources()), 20) is not None)
    time.sleep(2)
    seen.update(sources=sources(), libraries=libraries(), target=states((TARGET,))[TARGET])
    if not any(s.startswith("alsa_input") for s in seen["sources"]):
        seen["no card"] = subprocess.run(["sh", "-c", "loginctl list-sessions --no-legend; loginctl seat-status seat0 | head -20; "
                                          "getfacl -p /dev/snd/controlC0"], capture_output=True, text=True).stdout[-2000:]
    checks["a person has a source to record from and the camera's library, on the same machine"] = (
        "v4l2" in seen["libraries"] and seen["target"] == "inactive")
    # At the lock the compositor asks for the voice's socket alone, as before.
    rc, out = manager("StartUnit", "speech-dispatcher.socket")
    client = Screen(time.monotonic() + 1)
    client.ask("SET self CLIENT_NAME rouge:screen:main")
    message = client.say("Screen reader on")
    seen["at the lock"] = {"rc": rc, "end": client.end(message), "target": states((TARGET,))[TARGET]}
    client.s.close()
    checks["at a person's lock the voice's socket alone is asked for, and speaks"] = (
        rc == 0 and (seen["at the lock"]["end"] or "").startswith("702") and seen["at the lock"]["target"] == "inactive")


try:
    person() if mode == "person" else screen(sys.argv[3])
except Exception as e:  # noqa: BLE001
    checks["the test ran to its end"] = False
    seen["error"] = f"{type(e).__name__}: {e} at {traceback.extract_tb(e.__traceback__)[-4:]}"
finally:
    if mode != "person":
        ctl("stop", TARGET)
print(json.dumps({"checks": checks, "seen": seen}))
