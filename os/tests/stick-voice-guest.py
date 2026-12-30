"""I9's rows on sound, voice and the screen reader on the installer's stick (tasks T2650, T2711). As os/tests/stick-guest.py: the TEST
stick runs it as root from the system credential rouge.test, on a machine with 1 GiB of memory, a sound card
and one empty disk (serial i9-v). It prints one line a check, "I9 <key> ok|FAIL: what", and "I9 end" last,
then switches the machine off.

The desktop's compositor is played by a client of the voice's socket, run as the screen's user: it connects,
says lines, and is killed. No key is pressed.
"""
import array
import json
import os
import re
import subprocess
import sys
import threading
import time

# Only in a test's own virtual machine, before anything else runs: it installs onto a disk and switches off.
if not (os.path.isdir("/usr/libexec/rouge-test") and subprocess.run(["systemd-detect-virt", "--vm", "--quiet"]).returncode == 0):
    raise SystemExit("stick-voice-guest.py: refused: not a test's virtual machine")

FOLDER = "/run/rouge-voice"
SOCKET = f"{FOLDER}/speech-dispatcher/speechd.sock"
SCREEN = "rouge-setup-screen.service"
INSTALLER = "/run/rouge-installer/installer"
MAY_RUN = "/usr/lib/rouge/installer/may-run"
HOME = "/usr/share/rouge/voice/empty"
SLICE = "rouge-voice.slice"
SERVICES = ("rouge-voice.service", "rouge-voice-pipewire.service", "rouge-voice-pulse.service",
            "rouge-voice-wireplumber.service")
UNITS = (*SERVICES, "rouge-voice-pipewire.socket", "rouge-voice-pulse.socket")
PROGRAMS = ("pipewire", "wireplumber", "speech-dispatcher", "sd_espeak")
AS = ["setpriv", "--reuid=rouge-setup", "--regid=rouge-setup", "--init-groups", "--"]
ENV = ["env", "-i", "PATH=/usr/bin:/bin", f"HOME={FOLDER}", f"XDG_RUNTIME_DIR={FOLDER}",
       f"PULSE_SERVER=unix:{FOLDER}/pulse/native", "PULSE_CLIENTCONFIG=/usr/share/rouge/reader/pulse-client.conf"]
RATE = 22050

# The client: says how long the first answer took, then a line for each line it is given.
CLIENT = r'''
import socket, sys, time
began = time.monotonic()
s = socket.socket(socket.AF_UNIX)
s.settimeout(60)
s.connect(sys.argv[1])
f = s.makefile("rb")

def block():
    lines = []
    while True:
        line = f.readline().decode().rstrip("\r\n")
        if not line:
            raise SystemExit("closed")
        lines.append(line)
        if line[3:4] == " ":
            return lines

def ask(command):
    s.sendall(command.encode() + b"\r\n")
    said = block()
    while said[-1].startswith("7"):
        said = block()
    if not said[-1].startswith("2"):
        raise SystemExit(f"{command!r}: {said}")
    return said

ask("SET self CLIENT_NAME rouge:screen:main")
print(f"answered {time.monotonic() - began:.3f}", flush=True)
ask("SET self NOTIFICATION ALL ON")
for text in sys.stdin:
    began = time.monotonic()
    ask("SPEAK")
    message = ask(text.strip() + "\r\n.")[0][4:]
    # The end of this line, not of an earlier one.
    while (event := block())[-1][:3] not in ("702", "703") or event[0][4:] != message:
        pass
    print(f"said {time.monotonic() - began:.3f} {event[-1][:3]}", flush=True)
'''


def say(key, good, what):
    print(f"I9 voice: {key} {'ok' if good else 'FAIL'}: {what}", flush=True)


def sh(*cmd, timeout=120):
    return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)


def own(*cmd, timeout=60):
    return sh(*AS, *ENV, *cmd, timeout=timeout)


def until(holds, seconds):
    """Seconds until HOLDS, or None."""
    start = time.monotonic()
    while time.monotonic() < start + seconds:
        if holds():
            return round(time.monotonic() - start, 2)
        time.sleep(0.05)
    return None


def states(units=UNITS):
    return dict(zip(units, sh("systemctl", "is-active", *units).stdout.split()))


def shown(unit, what):
    return sh("systemctl", "show", "-P", what, unit).stdout.strip()


def mib(value):
    """systemd's count of bytes in MiB; 0 where it says [not set]."""
    return int(value) >> 20 if value.isdigit() else 0


def active(unit):
    return sh("systemctl", "is-active", "--quiet", unit).returncode == 0


def processes():
    uid = int(sh("id", "-u", "rouge-setup").stdout)
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            if os.stat(f"/proc/{pid}").st_uid != uid:
                continue
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                program = os.path.basename(f.read().split(b"\0")[0]).decode(errors="replace")
        except OSError:
            continue
        if program.startswith(PROGRAMS):
            found.append(program)
    return sorted(found)


def listening():
    with open("/proc/net/unix") as f:
        rows = [line.split() for line in f.readlines()[1:]]
    return sorted({r[7] for r in rows if len(r) > 7 and r[7].startswith(FOLDER + "/") and int(r[3], 16) & 0x10000})


def left():
    """What of sound is not at rest: a unit that failed, starts or stops counts."""
    return {"processes": processes(), "sockets": listening(),
            "units": sorted(f"{u} {s}" for u, s in states().items() if s != "inactive")}


def nothing():
    """Nothing of sound but the one socket that systemd holds."""
    return left() == {"processes": [], "sockets": [SOCKET], "units": []}


def memory(name="MemAvailable"):
    with open("/proc/meminfo") as f:
        return int(re.search(rf"{name}: +(\d+)", f.read())[1]) >> 10


def held():
    """MiB that the voice's units hold, by their cgroups."""
    got = sh("systemctl", "show", "-P", "MemoryCurrent", *SERVICES).stdout.split()
    return {u.removeprefix("rouge-voice").removesuffix(".service") or "speech": int(v) >> 20
            for u, v in zip(SERVICES, got) if v.isdigit()}


class Client:
    def __init__(self):
        self.p = subprocess.Popen([*AS, "python3", "-I", "-c", CLIENT, SOCKET], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.answered = float(self.word("answered")[0])

    def word(self, first):
        got = []
        reader = threading.Thread(target=lambda: got.append(self.p.stdout.readline()), daemon=True)
        reader.start()
        reader.join(90)
        words = got[0].split() if got else []
        if not words or words[0] != first:
            self.p.kill()
            raise RuntimeError(f"the client: {got} {self.p.stderr.read()[-500:]!r}")
        return words[1:]

    def send(self, text):
        self.p.stdin.write(text + "\n")
        self.p.stdin.flush()

    def say(self, text):
        """Seconds until the line was over; one that was not said to its end is an error."""
        self.send(text)
        took, code = self.word("said")
        if code != "702":
            raise RuntimeError(f"{text!r} ended with {code}, not said")
        return float(took)

    def end(self):
        self.p.kill()
        self.p.wait()


def recorded(client, text):
    """What the default output gave while TEXT was said: the loud samples of its monitor."""
    sink = own("pactl", "get-default-sink").stdout.strip()
    rec = subprocess.Popen([*AS, *ENV, "pacat", "--record", "--raw", f"--device={sink}.monitor", "--format=s16le",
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
        took = client.say(text)
        time.sleep(0.6)
    finally:
        rec.kill()
        rec.wait()
        reader.join(5)
    a = array.array("h")
    a.frombytes(bytes(got[:len(got) // 2 * 2]))
    return {"sink": sink, "seconds": took, "loud": sum(abs(x) > 500 for x in a)}


def volumes():
    """Of every output: its levels in percent, channel by channel, and whether it is muted."""
    out = json.loads(own("pactl", "--format=json", "list", "sinks").stdout or "[]")
    return {s["name"]: ([int(c["value_percent"].strip().rstrip("%")) for c in s["volume"].values()], s["mute"]) for s in out}


def call(method, **parameters):
    r = sh(*AS, "varlinkctl", "--json=short", "call", "--timeout=180", INSTALLER, f"com.rougeos.Installer.{method}",
           json.dumps(parameters), timeout=200)
    return (None, (r.stderr or r.stdout).strip()[-300:]) if r.returncode else (json.loads(r.stdout or "{}"), None)


def installed(client=None):
    """An installation onto the disk i9-v, watched to its end; a line is said every 10 s by CLIENT."""
    got, why = call("Probe")
    disk = {d["serial"]: d for d in (got or {}).get("disks", [])}.get("i9-v", {}).get("id")
    got, why2 = call("Plan", disk=disk)
    _, why3 = call("Start", plan=(got or {}).get("plan", {}).get("plan", ""))
    refused = why or why2 or why3
    # Its own Watch: right after a Start that was taken the run is this one. What an earlier one ended with is not.
    first = (call("Watch")[0] or {}).get("state")
    if refused or first != "running":
        return {"state": "not started", "refused": refused, "first state": first, "lines said": 0}
    began, least, said, lines, state = time.monotonic(), memory(), time.monotonic(), [], {"state": "running"}
    while state.get("state") == "running" and time.monotonic() - began < 2400:
        least = min(least, memory())
        if client and time.monotonic() - said > 10:
            said = time.monotonic()
            lines.append(client.say("Installing."))
        time.sleep(0.5)
        state = call("Watch")[0] or {"state": "running"}
    return {"state": state.get("state"), "note": state.get("note"), "seconds": round(time.monotonic() - began),
            "least MiB available": least, "lines said": len(lines), "slowest line s": max(lines, default=0),
            "voice MiB": held() if client else {},
            "slice peak MiB": mib(shown(SLICE, "MemoryPeak")) if client else 0}


# The screen reader (task T2711): the desktop's compositor is played by a client of the reader's socket.
READER = "rouge-screen-reader.service"
READER_SOCKET = "/run/rouge-reader/reader.sock"
BUS = "/run/rouge-reader/bus"
READER_UNITS = ("rouge-reader.socket", "rouge-reader-bus.socket", "rouge-reader-bus.service", READER)
VOICE_LOG = "/run/rouge-voice-speech/speech-dispatcher.log"
FORM_ORDERS = "/run/rouge-test-form"
# Typed into the password's field, a letter at a time: none of these letters is in a word the form or Orca says alone.
MARKER = "zqxjvk"
# Connects, says so, and says when the other end closes. Killing it is the compositor closing.
LINE = r'''
import socket, sys, time
s = socket.socket(socket.AF_UNIX)
s.settimeout(600)
s.connect(sys.argv[1])
print("on", flush=True)
while s.recv(64):
    pass
print("eof", flush=True)
time.sleep(600)
'''
# A form of a plain field, a list and a password's field, which does what a line of the FIFO says.
FORM = r'''
import os, sys
import gi
gi.require_version("Gtk", "3.0")
from gi.repository import GLib, Gtk
w = Gtk.Window(title="Trial form")
w.set_decorated(False)
box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
fields = {}
for key, name in (("plain", "Your name"), ("secret", "Password")):
    fields[key] = Gtk.Entry()
    fields[key].get_accessible().set_name(name)
    box.add(Gtk.Label(label=name))
    box.add(fields[key])
fields["secret"].set_visibility(False)
fields["list"] = Gtk.ComboBoxText()
fields["list"].append_text("Portuguese")
fields["list"].set_active(0)
box.add(fields["list"])
w.add(box)
w.show_all()

def command(fd, _):
    for line in os.read(fd, 4096).decode().splitlines():
        word, _, rest = line.partition(" ")
        if word == "focus":
            fields[rest].grab_focus()
        elif word == "type":
            entry = fields["secret"]
            at = entry.get_position()
            entry.insert_text(rest, at)
            entry.set_position(at + 1)
    return True

GLib.io_add_watch(os.open(sys.argv[1], os.O_RDWR | os.O_NONBLOCK), GLib.IO_IN, command)
Gtk.main()
'''


class Line:
    def __init__(self):
        self.p = subprocess.Popen([*AS, "python3", "-I", "-c", LINE, READER_SOCKET], stdout=subprocess.PIPE, text=True)
        self.words = []
        threading.Thread(target=lambda: self.words.extend(w.strip() for w in self.p.stdout), daemon=True).start()

    def closed(self):
        return "eof" in self.words

    def end(self):
        self.p.kill()
        self.p.wait()


def reader_processes():
    uid = int(sh("id", "-u", "rouge-setup").stdout)
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            if os.stat(f"/proc/{pid}").st_uid != uid:
                continue
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                if b"/usr/bin/orca" in f.read().split(b"\0"):
                    found.append(pid)
        except OSError:
            continue
    return found


def reader_gone():
    return not reader_processes() and states((READER,))[READER] in ("inactive", "failed")


def heard_lines():
    try:
        with open(VOICE_LOG, errors="replace") as f:
            return [re.sub(r"<[^<>]*>", "", l.split("Command sent to output module: |<speak>", 1)[1]).strip()
                    for l in f if "Command sent to output module: |<speak>" in l]
    except OSError:
        return []


def hear(pattern, since=0, seconds=30):
    return until(lambda: any(re.search(pattern, l, re.I) for l in heard_lines()[since:]), seconds)


def order(line):
    try:
        fd = os.open(FORM_ORDERS, os.O_WRONLY | os.O_NONBLOCK)
        os.write(fd, f"{line}\n".encode())
        os.close(fd)
    except OSError:
        pass


def log_the_voice():
    """A drop-in that makes the voice write down what it is given to say. It takes the voice's next start."""
    with open("/usr/lib/systemd/system/rouge-voice.service") as f:
        line = next(l.strip() for l in f if l.startswith("ExecStart="))
    os.makedirs("/run/systemd/system/rouge-voice.service.d", exist_ok=True)
    with open("/run/systemd/system/rouge-voice.service.d/i9-log.conf", "w") as f:
        f.write(f"[Service]\nExecStart=\n{line} -l 5 -L /run/rouge-voice-speech\n")
    sh("systemctl", "daemon-reload")


def reader_on():
    """A connection to the reader's socket, and the seconds until its first words."""
    since, began = len(heard_lines()), time.monotonic()
    line = Line()
    took = hear("screen reader on", since, 90)
    return line, None if took is None else round(time.monotonic() - began, 2)


def reader_rows():
    say("reader: before the ask it does not run", reader_gone() and active("rouge-reader.socket")
        and states(("rouge-reader-bus.service",))["rouge-reader-bus.service"] == "inactive",
        f"{states(READER_UNITS)}; {reader_processes()}")
    log_the_voice()
    before = memory()
    line, first = reader_on()
    say("reader: a connection starts it and it speaks", first is not None and active(READER) and not line.closed(),
        f"first words {first} s after the connection; {states(READER_UNITS)}")
    line.end()
    until(reader_gone, 15)

    # The form takes the installer's program's place, so that it has the screen and the keyboard as that one does,
    # and is given the screen's own environment by the compositor.
    with open("/run/rouge-test-form.py", "w") as f:
        f.write(FORM)
    os.chmod("/run/rouge-test-form.py", 0o644)
    with open("/run/rouge-test-program", "w") as f:
        f.write(f"#!/bin/sh\nHOME=/run/user/855 exec /usr/bin/python3 -I /run/rouge-test-form.py {FORM_ORDERS}\n")
    os.chmod("/run/rouge-test-program", 0o755)
    os.mkfifo(FORM_ORDERS)
    uid = int(sh("id", "-u", "rouge-setup").stdout)
    os.chown(FORM_ORDERS, uid, uid)
    program = "/usr/libexec/rouge-installer/program"
    with open(f"/usr/lib/systemd/system/{SCREEN}") as f:
        line_of_screen = next(l.strip() for l in f if l.startswith("ExecStart=") and program in l)
    dropin = f"/run/systemd/system/{SCREEN}.d/i9-form.conf"
    os.makedirs(os.path.dirname(dropin), exist_ok=True)
    with open(dropin, "w") as f:
        f.write(f"[Service]\nExecStart=\n{line_of_screen.replace(program, '/run/rouge-test-program')}\n")
    sh("systemctl", "daemon-reload")
    sh("systemctl", "restart", SCREEN)
    time.sleep(8)
    since = len(heard_lines())
    line, _ = reader_on()

    order("focus secret")
    time.sleep(2)
    order("focus plain")
    named = hear("your name", since) is not None
    order("focus list")
    listed = hear("portuguese", since) is not None
    mark = len(heard_lines())
    order("focus secret")
    secret = hear("password", mark) is not None
    for letter in MARKER:
        order(f"type {letter}")
        time.sleep(1)
    order("focus plain")
    time.sleep(1)
    order("focus secret")
    time.sleep(5)
    lines = heard_lines()[since:]
    say("reader: a form is read, its field, list and password's field by name", named and listed and secret, f"{lines[-12:]}")
    said = [l for l in lines if MARKER in l.lower() or l.strip().lower() in set(MARKER)]
    journal = sh("journalctl", "-b", "--no-pager", "-o", "cat").stdout
    say("reader: nothing of the password is said or in the journal", secret and not said and MARKER not in journal
        and len(journal) > 1000, f"said with a letter: {said}; in the journal: {MARKER in journal}; {lines[-6:]}")
    print(f"I9 voice: memory with the screen, the reader and the voice up: available {memory()} of "
          f"{memory('MemTotal')} MiB (was {before}); reader {mib(shown(READER, 'MemoryCurrent'))}, its slice "
          f"{mib(shown('rouge-reader.slice', 'MemoryCurrent'))}, the voice's {mib(shown(SLICE, 'MemoryCurrent'))}", flush=True)
    bus = sh(*AS, "env", "-i", f"DBUS_SESSION_BUS_ADDRESS=unix:path={BUS}", "busctl", "--user", "list", "--no-legend")
    names = sorted(l.split()[0] for l in bus.stdout.splitlines() if l and not l.startswith(":"))
    other = {}
    for path in (READER_SOCKET, BUS):
        r = sh("setpriv", "--reuid=65534", "--regid=65534", "--clear-groups", "python3", "-I", "-c",
               f"import socket; socket.socket(socket.AF_UNIX).connect({path!r})")
        other[path] = (r.stderr.strip().splitlines() or ["connected"])[-1]
    say("reader: the sockets are the screen's alone", all(a.startswith("PermissionError") for a in other.values())
        and {os.stat(p).st_uid for p in other} == {uid}, f"{other}; names on the bus: {names}")
    with open(MAY_RUN) as f:
        may = {l.strip() for l in f if l.strip() and not l.startswith("#")}
    running = sh("systemctl", "list-units", "--state=active,activating,reloading",
                 "--type=service,socket,timer,path,swap,automount", "--plain", "--no-legend").stdout
    others = [u for l in running.splitlines() if l.split() for u in [l.split()[0]]
              if u not in may and not ("@" in u and f"{u.split('@')[0]}@.{u.rpartition('.')[2]}" in may)]
    say("reader: only what may run", READER in running and not others, f"not listed: {others}")

    reached = sh("nsenter", "-t", shown(READER, "MainPID"), "-m", *AS[:], "python3", "-I", "-c",
                 f"import socket; socket.socket(socket.AF_UNIX).connect({INSTALLER!r})")
    say("reader: it cannot reach the installer's service", os.path.exists(INSTALLER) and "Error" in reached.stderr,
        reached.stderr.strip()[-200:] or "connected")

    second = Line()
    refused = until(second.closed, 10)
    say("reader: a second connection is closed at once", refused is not None and not line.closed() and active(READER),
        f"closed after {refused} s")
    second.end()

    line.end()
    ended = until(reader_gone, 15)
    voice = until(nothing, 30)
    say("reader: closing the connection ends it, and the voice after it", ended is not None and voice is not None,
        f"reader gone after {ended} s, the voice {voice} s after that; {states(READER_UNITS)}")

    os.unlink(dropin)
    sh("systemctl", "daemon-reload")
    sh("systemctl", "restart", SCREEN)
    line, again = reader_on()
    was = shown(READER, "MainPID")
    # Off and on again at once, as a person who presses the keys twice does.
    line.end()
    line = Line()
    tries = 1
    while until(line.closed, 1.5) is not None and tries < 5:
        line.end()
        line, tries = Line(), tries + 1
    renewed = until(lambda: shown(READER, "MainPID") not in ("0", was) and active(READER), 60)
    say("reader: off and on again at once gives a new one", again is not None and renewed is not None,
        f"after {tries} connections, {renewed} s; {states(READER_UNITS)}")

    pid = int(shown(READER, "MainPID") or 0)
    if pid > 1:
        os.kill(pid, 9)
    eof = until(line.closed, 10)
    say("reader: its end closes the connection", pid > 1 and eof is not None and reader_gone(),
        f"closed after {eof} s; {states(READER_UNITS)}")
    line.end()

    line, _ = reader_on()
    pid = int(shown(SCREEN, "MainPID") or 0)
    if pid > 1:
        os.kill(pid, 9)
    line.end()  # the kernel closes the compositor's connection with its process
    gone = until(lambda: reader_gone() and nothing(), 30)
    back = until(lambda: active(SCREEN) and int(shown(SCREEN, "MainPID") or 0) not in (0, pid), 60)
    say("reader: when the compositor dies, neither reader nor voice stays", pid > 1 and gone is not None and back is not None,
        f"gone after {gone} s; a new compositor after {back} s; {states(READER_UNITS)}")


def killed_for_memory():
    return [l for l in sh("dmesg").stdout.splitlines() if "Out of memory" in l or "oom-kill" in l]


def main():
    say("the screen is up", until(lambda: active(SCREEN), 180) is not None, str(states((SCREEN,))))
    time.sleep(10)
    print(f"I9 voice: memory: {memory('MemTotal')} MiB in all, {memory()} available with the screen up", flush=True)
    say("before the ask nothing of sound runs", nothing() and active("rouge-voice.socket"), json.dumps(left()))

    # Nothing may be asked of the manager by the screen's user: not for another unit, not another verb. Every
    # unit is there, so that what comes back is a refusal.
    asked = [("start", "rouge-voice.service"), ("stop", "rouge-voice.socket"), ("start", "rouge-voice-pipewire.service"),
             ("start", "rouge-voice-wireplumber.service"), ("restart", "rouge-installer.service"), ("stop", SCREEN)]
    answers = {}
    for verb, unit in asked:
        r = own("systemctl", "--no-ask-password", verb, unit)
        answers[f"{verb} {unit}"] = [shown(unit, "LoadState"), r.returncode, r.stderr.strip()[-90:]]
    say("the same user is refused every unit and verb", all(
        load == "loaded" and code != 0 and re.search(r"Access denied|authentication required|polkit\.service is masked", text)
        for load, code, text in answers.values()) and nothing() and active("rouge-voice.socket") and active(SCREEN)
        and not active("polkit.service"), json.dumps(answers))

    before = memory()
    client = Client()
    first = client.answered
    say("the first line starts it", first < 10, f"first answer {first} s after the connection")
    ready = until(lambda: "alsa_output" in own("pactl", "list", "short", "sinks").stdout, 20)
    got = recorded(client, "Welcome. Press Return to sign in.")
    say("a line is heard from a card", ready is not None and got["sink"].startswith("alsa_output") and got["loud"] > RATE // 4,
        f"{got}; output seen after {ready} s")
    levels = volumes()
    sources = [l.split("\t")[1] for l in own("pactl", "list", "short", "sources").stdout.splitlines() if "\t" in l]
    say("outputs only at 60 percent", bool(levels) and any(n.startswith("alsa_output") for n in levels)
        and all(channels and set(channels) == {60} and mute is False for channels, mute in levels.values())
        and bool(sources) and all(s.endswith(".monitor") for s in sources), f"{levels}; sources: {sources}")

    # The volume tool, in the environment of the screen's own unit, as its compositor would start it.
    with open(f"/proc/{shown(SCREEN, 'MainPID')}/environ", "rb") as f:
        screen_env = [e for e in f.read().decode(errors="replace").split("\0") if e]
    plain = sh(*AS, "env", "-i", *screen_env, "wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@")
    wp = sh(*AS, "env", "-i", *screen_env, f"PIPEWIRE_RUNTIME_DIR={FOLDER}", "wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@")
    say("the volume tool reads the level from the screen's environment", wp.stdout.strip() == "Volume: 0.60",
        f"with PIPEWIRE_RUNTIME_DIR: {wp.stdout + wp.stderr[-200:]!r}; the unit's environment alone: "
        f"{plain.stdout + plain.stderr[-200:]!r}; names: {sorted(e.split('=')[0] for e in screen_env)}")

    # The folders are root's and closed to the screen's user; the sockets are its own alone.
    uid = int(sh("id", "-u", "rouge-setup").stdout)
    folders = {p: (os.stat(p).st_uid, oct(os.stat(p).st_mode & 0o7777)) for p in
               (FOLDER, f"{FOLDER}/pulse", f"{FOLDER}/speech-dispatcher")}
    sockets = {p: (os.stat(p).st_uid, oct(os.stat(p).st_mode & 0o7777)) for p in listening()}
    writes = [own("sh", "-c", c).returncode for c in (f"touch {FOLDER}/x", f"mv {FOLDER}/pulse {FOLDER}/y",
                                                      f"touch {FOLDER}/pulse/x", f"touch {HOME}/x")]
    home = (os.stat(HOME).st_uid, os.listdir(HOME))
    say("the folders are root's and the sockets the screen's alone", set(folders.values()) == {(0, "0o755")}
        and len(sockets) == 4 and set(sockets.values()) == {(uid, "0o600")} and all(writes) and home == (0, []),
        f"folders {folders}; sockets {sockets}; writes refused {writes}; HOME {home}")
    other = {}
    for path in listening():
        r = sh("setpriv", "--reuid=65534", "--regid=65534", "--clear-groups", "python3", "-I", "-c",
               f"import socket; socket.socket(socket.AF_UNIX).connect({path!r})")
        other[path] = (r.stderr.strip().splitlines() or ["connected"])[-1]
    say("another user cannot reach the voice or the sound", len(other) == 4
        and all(a.startswith("PermissionError") for a in other.values()), json.dumps(other))

    after = memory()
    print(f"I9 voice: memory: available fell from {before} to {after} MiB; the units hold {held()}, the slice "
          f"{mib(shown(SLICE, 'MemoryCurrent'))} MiB in {shown(SLICE, 'TasksCurrent')} tasks", flush=True)
    slices = {u: shown(u, "Slice") for u in SERVICES}
    limits = (shown(SLICE, "MemoryMax"), shown(SLICE, "TasksMax"))
    say("one limit holds all four together", set(slices.values()) == {SLICE} and limits == (str(192 << 20), "128"),
        f"{slices}; MemoryMax, TasksMax: {limits}")
    running = sh("systemctl", "list-units", "--state=active,activating,reloading",
                 "--type=service,socket,timer,path,swap,automount", "--plain", "--no-legend").stdout
    with open(MAY_RUN) as f:
        may = {l.strip() for l in f if l.strip() and not l.startswith("#")}

    def listed(unit):  # an instance is judged by its template's line
        name, _, kind = unit.rpartition(".")
        return unit in may or ("@" in name and f"{name.split('@')[0]}@.{kind}" in may)

    others = [u for l in running.splitlines() if l.split() and not listed(u := l.split()[0])]
    say("only what may run", "rouge-voice.service" in running and not others and set(states().values()) == {"active"},
        f"not listed: {others}; {states()}")
    client.end()

    # One of the sound's programs ends: the voice ends with it, and the next line starts all of them again.
    for part in ("wireplumber", "pulse", "pipewire"):
        until(nothing, 30)
        client = Client()
        client.say("Before.")
        was = shown("rouge-voice.service", "MainPID")
        os.kill(int(shown(f"rouge-voice-{part}.service", "MainPID")), 9)
        ended = until(lambda: not processes() and listening() == [SOCKET]
                      and set(states().values()) <= {"inactive", "failed"}, 15)
        seen = left()
        client.end()
        sh("systemctl", "reset-failed")
        client = Client()
        again = recorded(client, "And once more after that.")
        say(f"when the {part} program dies the voice ends and comes back", ended is not None
            and again["loud"] > RATE // 4 and shown("rouge-voice.service", "MainPID") not in ("0", was),
            f"ended after {ended} s: {seen}; then {again}")
        client.end()

    # The compositor killed, in the middle of a line. The client stands for Kit's own connection, which the kernel
    # closes with the compositor's process: the test closes it here.
    until(nothing, 30)
    client = Client()
    client.say("Before.")
    pid = int(shown(SCREEN, "MainPID") or 0)
    client.send("This sentence is long, and nobody hears its end, because everything is killed while it is said.")
    time.sleep(0.5)
    speaking = client.p.poll() is None and active("rouge-voice.service")
    if pid > 1:
        os.kill(pid, 9)
    client.end()
    gone = until(nothing, 30)
    back = until(lambda: active(SCREEN) and int(shown(SCREEN, "MainPID") or 0) not in (0, pid), 60)
    say("when the compositor dies nothing of sound stays", pid > 1 and speaking and gone is not None and back is not None,
        f"gone after {gone} s; a new compositor after {back} s; {json.dumps(left())}")

    cold = []
    for _ in range(3):
        until(nothing, 30)
        os.sync()
        with open("/proc/sys/vm/drop_caches", "w") as f:
            f.write("3\n")
        client = Client()
        cold.append((client.answered, client.say("Screen reader on")))
        client.end()
    say("from nothing with cold caches", all(a < 10 for a, _ in cold), f"(first answer, line said) s: {cold}")

    # A line asked while it is ending, 5 s after the last client went. Where the edge falls is measured: a
    # connection that arrives in that very moment can be closed unanswered, and the compositor then asks once
    # more. A second one that is not answered, or a line not said, ends the script.
    rows = []
    for pause in (4.7, 5.0, 5.05, 5.3):
        time.sleep(pause)
        asks = 1
        try:
            client = Client()
        except RuntimeError:
            asks, client = 2, Client()
        rows.append((pause, asks, client.answered, client.say("Again.")))
        client.end()
    print(f"I9 voice: measured, not a check: around the five seconds (pause s, asks, first answer s, line said s): {rows}", flush=True)
    say("nothing is left once nobody speaks", until(nothing, 30) is not None, json.dumps(left()))

    reader_rows()

    quiet = installed()
    say("installed with no voice on 1 gib", quiet["state"] == "installed", json.dumps(quiet))
    line, _ = reader_on()
    client = Client()
    loud = installed(client)
    loud["reader still up"] = active(READER) and not line.closed()
    ends = killed_for_memory()
    say("installed while the reader is on and the voice speaks on 1 gib",
        loud["state"] == "installed" and loud["lines said"] > 0 and loud["reader still up"] and not ends,
        f"{json.dumps(loud)}; ended for memory: {ends[-5:]}")
    client.end()
    line.end()
    say("switched off with the voice gone", until(nothing, 30) is not None and reader_gone(), json.dumps(left()))


try:
    main()
except Exception as e:  # noqa: BLE001 (the host must hear of it)
    say("the script", False, repr(e))
    print(f"I9 voice: {sh('journalctl', '-b', '--no-pager', '-o', 'short-monotonic', *(x for u in (*SERVICES, 'rouge-voice.socket') for x in ('-u', u))).stdout[-4000:]}", flush=True)
print("I9 end", flush=True)
subprocess.run(["systemctl", "poweroff"])
