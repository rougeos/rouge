"""I9's rows on sound and voice on the installer's stick (task T2650). As os/tests/stick-guest.py: the TEST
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

def reply():
    while True:
        line = f.readline().decode().rstrip("\r\n")
        if not line:
            raise SystemExit("closed")
        if line[3:4] == " ":
            return line

def ask(command):
    s.sendall(command.encode() + b"\r\n")
    said = reply()
    while said.startswith("7"):
        said = reply()
    if not said.startswith("2"):
        raise SystemExit(f"{command!r}: {said}")

ask("SET self CLIENT_NAME rouge:screen:main")
print(f"answered {time.monotonic() - began:.3f}", flush=True)
ask("SET self NOTIFICATION ALL ON")
for text in sys.stdin:
    began = time.monotonic()
    ask("SPEAK")
    ask(text.strip() + "\r\n.")
    while (event := reply())[:3] not in ("702", "703"):
        pass
    print(f"said {time.monotonic() - began:.3f} {event[:3]}", flush=True)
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
    return {"processes": processes(), "sockets": listening(), "units": sorted(u for u, s in states().items() if s == "active")}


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
        self.answered = self.word("answered")

    def word(self, first):
        got = []
        reader = threading.Thread(target=lambda: got.append(self.p.stdout.readline()), daemon=True)
        reader.start()
        reader.join(90)
        words = got[0].split() if got else []
        if not words or words[0] != first:
            self.p.kill()
            raise RuntimeError(f"the client: {got} {self.p.stderr.read()[-500:]!r}")
        return float(words[1])

    def say(self, text):
        self.p.stdin.write(text + "\n")
        self.p.stdin.flush()
        return self.word("said")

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


def call(method, **parameters):
    r = sh(*AS, "varlinkctl", "--json=short", "call", "--timeout=180", INSTALLER, f"com.rougeos.Installer.{method}",
           json.dumps(parameters), timeout=200)
    return (None, (r.stderr or r.stdout).strip()[-300:]) if r.returncode else (json.loads(r.stdout or "{}"), None)


def installed(client=None):
    """An installation onto the disk i9-v, watched to its end; a line is said every 10 s by CLIENT."""
    got, why = call("Probe")
    disk = {d["serial"]: d for d in (got or {}).get("disks", [])}.get("i9-v", {}).get("id")
    got, why = call("Plan", disk=disk)
    _, why = call("Start", plan=(got or {}).get("plan", {}).get("plan", ""))
    began, least, said, lines, state = time.monotonic(), memory(), time.monotonic(), [], {"state": "running"}
    while state.get("state") == "running" and time.monotonic() - began < 2400:
        least = min(least, memory())
        if client and time.monotonic() - said > 10:
            said = time.monotonic()
            lines.append(client.say("Installing."))
        time.sleep(0.5)
        state = call("Watch")[0] or {"state": "running"}
    return {"state": state.get("state"), "note": state.get("note"), "refused": why, "seconds": round(time.monotonic() - began),
            "least MiB available": least, "lines said": len(lines), "slowest line s": max(lines, default=0),
            "voice MiB": held() if client else {}}


def killed_for_memory():
    return [l for l in sh("dmesg").stdout.splitlines() if "Out of memory" in l or "oom-kill" in l]


def main():
    say("the screen is up", until(lambda: active(SCREEN), 180) is not None, str(states((SCREEN,))))
    time.sleep(10)
    print(f"I9 voice: memory: {memory('MemTotal')} MiB in all, {memory()} available with the screen up", flush=True)
    say("before the ask nothing of sound runs", nothing() and active("rouge-voice.socket"), json.dumps(left()))

    # Nothing may be asked of the manager by the screen's user: not for another unit, not another verb.
    asked = [("start", "rouge-voice.service"), ("start", "rouge-voice.target"), ("stop", "rouge-voice.socket"),
             ("start", "rouge-voice-pipewire.service"), ("restart", "rouge-installer.service"), ("start", "getty@tty1.service")]
    answers = {f"{v} {u}": (r := own("systemctl", "--no-ask-password", v, u)).returncode != 0 and r.stderr.strip()[-90:] for v, u in asked}
    say("the same user is refused every unit and verb", all(answers.values()) and nothing()
        and active("rouge-voice.socket") and not active("polkit.service"), json.dumps(answers))
    other = sh("setpriv", "--reuid=65534", "--regid=65534", "--clear-groups", "python3", "-I", "-c",
               f"import socket; socket.socket(socket.AF_UNIX).connect({SOCKET!r})")
    say("another user cannot reach the voice", "PermissionError" in other.stderr and nothing(), other.stderr.strip().splitlines()[-1:])

    before = memory()
    client = Client()
    first = client.answered
    say("the first line starts it", first < 10, f"first answer {first} s after the connection")
    ready = until(lambda: "alsa_output" in own("pactl", "list", "short", "sinks").stdout, 20)
    got = recorded(client, "Welcome. Press Return to sign in.")
    say("a line is heard from the output", got["loud"] > RATE // 4, f"{got}; output seen after {ready} s")
    levels = [l.strip() for l in own("pactl", "list", "sinks").stdout.splitlines() if l.strip().startswith(("Volume:", "Mute:"))]
    sources = [l.split("\t")[1] for l in own("pactl", "list", "short", "sources").stdout.splitlines() if "\t" in l]
    say("outputs only at 60 percent", levels and all("60%" in l or l == "Mute: no" for l in levels)
        and sources and all(s.endswith(".monitor") for s in sources), f"{levels}; sources: {sources}")
    wp = own("wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@")
    say("the sound server's tool reads the level", wp.stdout.strip() == "Volume: 0.60", wp.stdout + wp.stderr)
    after = memory()
    print(f"I9 voice: memory: available fell from {before} to {after} MiB; the units hold {held()}", flush=True)
    running = sh("systemctl", "list-units", "--state=active", "--type=service,socket", "--plain", "--no-legend").stdout
    with open("/usr/lib/rouge/installer/may-run") as f:
        may = {l.strip() for l in f}
    others = [u for l in running.splitlines() if (u := l.split()[0]) not in may and "@" not in u]
    say("only what may run", not others and all(s == "active" for s in states().values()), f"not listed: {others}; {states()}")

    # The compositor killed, in the middle of a line, with the connection that dies with it.
    pid = int(sh("systemctl", "show", "-P", "MainPID", SCREEN).stdout or 0)
    client.p.stdin.write("This sentence is long, and nobody hears its end, because everything is killed while it is said.\n")
    client.p.stdin.flush()
    time.sleep(0.5)
    if pid > 1:
        os.kill(pid, 9)
    client.end()
    gone = until(nothing, 30)
    back = until(lambda: active(SCREEN) and int(sh("systemctl", "show", "-P", "MainPID", SCREEN).stdout or 0) not in (0, pid), 60)
    say("when the compositor dies nothing of sound stays", pid > 1 and gone is not None and back is not None,
        f"gone after {gone} s; the screen back after {back} s; {json.dumps(left())}")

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

    # A line asked while it is ending, 5 s after the last client went.
    rows = []
    for pause in (4.7, 5.0, 5.05, 5.3):
        time.sleep(pause)
        client = Client()
        rows.append((pause, client.answered, client.say("Again.")))
        client.end()
    say("a line asked while it ends is answered", True, f"(pause, first answer, line said) s: {rows}")
    say("nothing is left once nobody speaks", until(nothing, 30) is not None, json.dumps(left()))

    quiet = installed()
    say("installed with no voice on 1 gib", quiet["state"] == "installed", json.dumps(quiet))
    client = Client()
    loud = installed(client)
    ends = killed_for_memory()
    say("installed while the voice speaks on 1 gib", loud["state"] == "installed" and loud["lines said"] > 0 and not ends,
        f"{json.dumps(loud)}; ended for memory: {ends[-5:]}")
    client.end()
    say("switched off with the voice gone", until(nothing, 30) is not None, json.dumps(left()))


try:
    main()
except Exception as e:  # noqa: BLE001 (the host must hear of it)
    say("the script", False, repr(e))
    print(f"I9 voice: {sh('journalctl', '-b', '--no-pager', '-o', 'short-monotonic', *(x for u in (*SERVICES, 'rouge-voice.socket') for x in ('-u', u))).stdout[-4000:]}", flush=True)
print("I9 end", flush=True)
subprocess.run(["systemctl", "poweroff"])
