#!/usr/bin/env python3
"""Integrity G47 (task T2423): the screen reader's voice. speech-dispatcher with eSpeak NG speaks into the
default output in English, German and Korean, with no network and without the person's folder.

Run as root in the TEST image, beside a signed-in person's sound servers:

    voice-guest.py USER       prints one line of JSON: the checks, and what was seen

What is judged is what was recorded from the output's monitor. The same digits are said in the three
languages: their words differ, so German and Korean do not sound as long as English does.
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

me = pwd.getpwnam(sys.argv[1])
RUN = f"/run/user/{me.pw_uid}"
AS = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
      f"HOME={me.pw_dir}", f"XDG_RUNTIME_DIR={RUN}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN}/bus"]
UNITS = ("speech-dispatcher.socket", "speech-dispatcher.service")
SOCKET = f"{RUN}/speech-dispatcher/speechd.sock"
TEXT = "77777 777"
RATE = 22050
LOUD = 500  # of 32767
checks, seen = {}, {}


def own(*cmd, timeout=30):
    p = subprocess.run(AS + list(cmd), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return p.returncode, (p.stdout + p.stderr).strip()


def active(unit):
    return own("systemctl", "--user", "is-active", unit)[1]


class Speechd:
    """A client of the SSIP protocol, as the desktop would be one."""

    def __init__(self):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(30)
        self.s.connect(SOCKET)
        self.f = self.s.makefile("rb")
        self.ask(f"SET self CLIENT_NAME {me.pw_name}:test:g47")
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
        while said[-1].startswith("7"):  # an event of an earlier message
            said = self.reply()
        if not said[-1].startswith("2"):
            raise OSError(f"{command!r}: {said}")
        return said

    def say(self, language, text):
        self.ask(f"SET self LANGUAGE {language}")
        self.ask("SPEAK")
        self.ask(f"{text}\r\n.")

    def ended(self):
        while (said := self.reply())[-1][:3] not in ("702", "703"):
            pass
        return said[-1][:3] == "702"


def running(name):
    """The person's processes whose command line holds NAME."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                if os.stat(f"/proc/{pid}").st_uid == me.pw_uid and name.encode() in f.read():
                    found.append(pid)
        except OSError:
            pass
    return found


def samples(raw):
    a = array.array("h")
    a.frombytes(raw[:len(raw) // 2 * 2])
    return a


def spoken(client, sink, language):
    """What the output gave while the client said TEXT: how long, how much of it in 10 ms pieces with
    sound, and how long from the call to the first sound."""
    rec = subprocess.Popen(AS + ["pacat", "--record", "--raw", f"--device={sink}.monitor", "--format=s16le",
                                 f"--rate={RATE}", "--channels=1", "--latency-msec=20"],
                           stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    got = bytearray()

    def drain():  # all the time: a full pipe would stop the recorder, and the end would be lost
        while block := rec.stdout.read1(4096):
            got.extend(block)

    reader = threading.Thread(target=drain, daemon=True)
    reader.start()
    try:
        end = time.monotonic() + 1
        while not got and time.monotonic() < end:  # the recorder runs; a resting output gives nothing yet
            time.sleep(0.02)
        called, seen_to = time.monotonic(), len(got) // 2 * 2
        client.say(language, TEXT)
        first = None
        while first is None and time.monotonic() < called + 20:
            time.sleep(0.005)
            now = len(got) // 2 * 2
            if any(abs(x) > LOUD for x in samples(bytes(got[seen_to:now]))):
                first = round(time.monotonic() - called, 3)
            seen_to = now
        ended = client.ended()
        time.sleep(0.6)  # what is still on its way to the output
    finally:
        rec.kill()
        rec.wait()
        reader.join(5)
    a = samples(bytes(got))
    loud = [i for i, x in enumerate(a) if abs(x) > LOUD]
    part = a[loud[0]:loud[-1] + 1] if loud else a[:0]
    step = RATE // 100  # 10 ms
    voiced = sum(max(map(abs, part[i:i + step]), default=0) > LOUD for i in range(0, len(part), step)) / 100
    return {"ended": ended, "seconds": round(len(part) / RATE, 3), "voiced": voiced, "loud": len(loud),
            "to_first_sound": first}


# What a program sees of the voice: the socket's file, by its path and below the host's folder, a
# connection to it, and the person's service manager over the session bus, which could start a program outside.
LOOK = f"""s={SOCKET}
for p in "$s" "/run/host$s"; do [ -e "$p" ] && echo "seen $p"; done
echo "connect $(gdbus call --address "unix:path=$s" --dest a.b --object-path / --method a.b.c 2>&1 | head -1)"
echo "bus $(gdbus call --session --dest org.freedesktop.systemd1 --object-path /org/freedesktop/systemd1 \
  --method org.freedesktop.systemd1.Manager.ListUnits 2>&1 | head -c 300)"
[ -e /.flatpak-info ] && while read -r line; do case "$line" in filesystems=*) echo "given $line";; esac; done < /.flatpak-info
echo done"""


CEILING = "/usr/share/rouge/flatpak/ceiling"


def sandboxed():
    """An app that asks for the voice's folder, the whole host and the session bus, against the same look outside."""
    unit = ("systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--")
    rc, out = own(*unit, "flatpak", "install", "--user", "-y", "--noninteractive", "rouge-test", "org.rouge.Test.Voice",
                  timeout=600)
    seen["voice app installed"] = {"rc": rc, "said": out[-500:]}
    outside = own(*unit, "bash", "-c", LOOK)[1]
    # An app that declares the host has its first start wait for the person's answer about their files
    # (rouge-permissions), and nobody is here to give it: the ceiling without its questions, for this look.
    with open(CEILING) as f, open("/run/g3/g47-ceiling", "w") as g:
        g.writelines(line for line in f if not line.startswith("ask "))
    os.chmod("/run/g3/g47-ceiling", 0o644)
    subprocess.run(["mount", "--bind", "/run/g3/g47-ceiling", CEILING], check=True)
    try:
        inside = own(*unit, "flatpak", "run", "--command=bash", "org.rouge.Test.Voice", "-c", LOOK, timeout=120)[1]
    finally:
        subprocess.run(["umount", CEILING], check=True)
    seen["look outside"], seen["look in the app"] = outside[-600:], inside[-900:]
    checks["outside a sandbox the look finds the voice's socket"] = (
        f"seen {SOCKET}" in outside.splitlines() and "No such file" not in outside)
    said = inside.splitlines()
    checks["an app that asks for the voice's folder and the whole host finds no socket of it"] = (
        "done" in said and not any(line.startswith(("seen ", "given ")) and "speech-dispatcher" in line for line in said)
        and any(line.startswith("connect ") and "No such file" in line for line in said))
    checks["and its session bus does not reach the person's service manager"] = any(
        line.startswith("bus Error") for line in said)


def main():
    t0 = time.time()
    seen["at_start"] = {u: active(u) for u in UNITS}
    checks["nothing of the voice runs until it is asked for"] = set(seen["at_start"].values()) == {"inactive"}
    checks["the socket starts"] = own("systemctl", "--user", "start", UNITS[0])[0] == 0
    sink = own("pactl", "get-default-sink")[1]
    seen["sink"] = sink
    began = time.monotonic()
    client = Speechd()  # starts the server through its socket
    seen["start_s"] = round(time.monotonic() - began, 3)  # what the first line waits for, more than a later one
    said = {}
    for language in ("en", "de", "ko"):
        said[language] = spoken(client, sink, language)
        checks[f"{language} is spoken into the output"] = said[language]["ended"] and said[language]["loud"] > RATE // 4
    said["en, again"] = spoken(client, sink, "en")
    seen["said"] = said
    # Short lines in a row: 0.12.1 as published stopped after a few and ended none after them (our patch).
    ended = 0
    with contextlib.suppress(OSError):
        for n in range(12):
            client.say("ko" if n % 2 else "en", "7")
            ended += client.ended()
    seen["short lines ended"] = ended
    checks["twelve short lines in a row are each spoken to the end"] = ended == 12
    # Sound alone counts: a busy machine puts silences into a recording, and only loses sound by it, so English is
    # the fuller of its two readings.
    english = max(said[x]["voiced"] for x in ("en", "en, again"))
    checks["German and Korean have their own words for the digits, not the English ones"] = all(
        abs(said[x]["voiced"] - english) > 0.1 for x in ("de", "ko"))
    pid = own("systemctl", "--user", "show", "--property=MainPID", "--value", UNITS[1])[1]
    seen["server"] = {"pid": pid}
    with open(f"/proc/{pid}/cgroup") as f:
        group = f.read()
    checks["the server is in session.slice"] = "/session.slice/speech-dispatcher.service" in group
    with open(f"/proc/{pid}/net/dev") as f:
        nets = [line.split(":")[0].strip() for line in f.readlines()[2:]]
    seen["server"]["nets"] = nets
    checks["the server has no network"] = nets == ["lo"]
    homes = os.listdir(f"/proc/{pid}/root/home")
    checks["no person's folder is there for the server"] = homes == [] and os.path.isdir(me.pw_dir)
    with open(f"/proc/{pid}/task/{pid}/children") as f:
        children = f.read().split()
    loaded = []
    for c in children:
        try:
            loaded.append(os.readlink(f"/proc/{c}/exe"))
        except OSError:  # a module that ended and is not yet collected runs nothing
            pass
    seen["server"]["modules"] = loaded
    checks["its modules are the image's eSpeak NG alone"] = bool(loaded) and set(loaded) == {
        "/usr/libexec/speech-dispatcher-modules/sd_espeak-ng"}
    sandboxed()
    client.s.close()
    own("systemctl", "--user", "stop", *UNITS)
    rc, out = own("spd-say", "--wait", "no")
    seen["a client with no socket"] = {"rc": rc, "said": out[-300:]}
    seen["a client with no socket"]["left"] = running("speech-dispatcher")
    checks["a client cannot start a server of its own"] = rc != 0 and not seen["a client with no socket"]["left"]
    seen["seconds"] = round(time.time() - t0, 1)


try:
    main()
except Exception as e:  # noqa: BLE001
    checks["the test ran to its end"] = False
    seen["error"] = f"{type(e).__name__}: {e}"
finally:
    own("systemctl", "--user", "stop", *UNITS)
print(json.dumps({"checks": checks, "seen": seen}))
