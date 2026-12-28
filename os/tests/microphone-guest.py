#!/usr/bin/env python3
"""Integrity G34 (task T2299): an app gets nothing from the microphone until the person said yes to that app
(os/files/microphone/README.md).

Run as root in the TEST image, beside a signed-in person's sound servers, which it starts again:

    microphone-guest.py USER       prints one line of JSON: the checks, and what was seen
    microphone-guest.py desktop PLAN LOG
                                   (as the person) the desktop's part: answers each question as the file PLAN
                                   says, and writes the questions and the list of who records to LOG
    microphone-guest.py call SOCKET METHOD PARAMETERS
                                   (as the person) one call; prints when the reply came, and the reply

The microphone is made up and plays a tone. What an app recorded is compared with it: "tone", "silence" (it got
sound, all of it zero) and "nothing" are measured, and read from no state. At the end the same is asked of a sound
server without the rule, where the apps must hear the tone: a test that cannot fail shows nothing.
"""
import array
import json
import math
import os
import pwd
import re
import socket
import subprocess
import sys
import threading
import time

ME = os.path.abspath(__file__)
WORK = "/run/g34"
ONE, TWO = "org.rouge.Test.Sound", "org.rouge.Test.Listen"
REASON = "To test the microphone"  # of ONE's package (flatpak-repo.sh)
SERVERS = ("pipewire.service", "pipewire-pulse.service", "wireplumber.service")
ANSWERS = "/run/rouge-answers/answers"
RULE = ("/usr/share/wireplumber/wireplumber.conf.d/60-rouge-microphone.conf",
        "/usr/share/pipewire/pipewire.conf.d/60-rouge-stand-in.conf")
STAND_IN = "rouge-microphone-stand-in"
TONE, OTHER = 440, 1500  # the microphone's, and what another program plays
RATE = 16000
RAW = ["--raw", f"--rate={RATE}", "--channels=1", "--format=s16le", "--latency-msec=20"]
# A no while an app records: the last sound comes this long after the no is kept, at the most. 60 ms on a quiet machine.
MOST_AFTER_NO_MS = 250
checks, seen = {}, {}


# --- As the person.


def messages(s):
    rest = b""
    while piece := s.recv(65536):
        *whole, rest = (rest + piece).split(b"\0")
        yield from map(json.loads, whole)


def open_call(path, method, parameters, more=False):
    s = socket.socket(socket.AF_UNIX)
    s.connect(path)
    s.sendall(json.dumps({"method": method, "parameters": parameters, **({"more": True} if more else {})}).encode() + b"\0")
    return s


def desktop(plan, log):
    path = f"{os.environ['XDG_RUNTIME_DIR']}/rouge-permissions/questions"
    lock = threading.Lock()

    def say(**what):
        with lock, open(log, "a") as f:
            f.write(json.dumps({"at": time.monotonic(), **what}) + "\n")

    def plan_says():
        with open(plan) as f:
            return json.load(f)

    def press(question):
        number = question["number"]
        one = lambda method, **p: next(messages(open_call(path, f"com.rougeos.Permissions.{method}", {"number": number, **p})), None)
        say(shown=one("Shown"))
        time.sleep(0.5)
        while (yes := plan_says()) is None:
            time.sleep(0.05)
        sent = time.monotonic()
        say(answered=one("Answer", answers=[{"word": p["word"], "yes": yes} for p in question["permissions"]]), sent=sent)

    def watch(method):
        while True:  # again whenever it ends: another dialog may take the place
            try:
                for message in messages(open_call(path, f"com.rougeos.Permissions.{method}", {}, more=True)):
                    said = message.get("parameters", {})
                    if method == "Uses":
                        say(uses=said.get("uses"))
                    elif said.get("question"):
                        say(question=said["question"])
                        threading.Thread(target=press, args=(said["question"],), daemon=True).start()
            except OSError as e:
                say(failed=f"{method}: {e}")
            time.sleep(0.2)
    threading.Thread(target=watch, args=("Uses",), daemon=True).start()
    watch("Watch")


# --- As root.


def own(*cmd, timeout=40):
    p = subprocess.run(AS + list(cmd), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return (p.stdout + p.stderr).strip()


def until(what, seconds):
    end = time.monotonic() + seconds
    while not (got := what()) and time.monotonic() < end:
        time.sleep(0.05)
    return got


def as_unit(*cmd):
    """In a unit of the person's manager, as whatever the desktop starts."""
    return own("systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--", *cmd)


def answers(method, **parameters):
    """(when the reply came, its parameters)"""
    out = as_unit("python3", "-I", ME, "call", ANSWERS, f"com.rougeos.Answers.{method}", json.dumps(parameters))
    came, reply = json.loads(out.splitlines()[-1])
    if "error" in reply:
        raise RuntimeError(f"{method} {parameters}: {reply}")
    return came, reply["parameters"]


def in_settings(app, yes):
    """As Settings does; when the service said that it is kept."""
    _, now = answers("Read")
    return answers("Save", app=app, origin="settings", answers=[{"word": "microphone", "yes": yes}], revision=now["revision"])[0]


def answers_start_after(seconds):
    """rouge-answers ends, and takes so long to start at its next call."""
    path = "/run/systemd/system/rouge-answers.service.d/90-g34.conf"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(f"[Service]\nExecStartPre=/usr/bin/sleep {seconds}\n" if seconds else "")
    subprocess.run("systemctl daemon-reload; systemctl stop rouge-answers.service", shell=True, check=True)


def answers_state():
    return subprocess.run(["systemctl", "is-active", "rouge-answers.service"], capture_output=True, text=True).stdout.strip()


def cover(path):
    """A comment in the place of an image's file."""
    with open(f"{WORK}/away", "w") as f:
        f.write("# G34 takes the rule away here.\n")
    os.chmod(f"{WORK}/away", 0o644)
    subprocess.run(["mount", "--bind", f"{WORK}/away", path], check=True)


def uncover(path):
    subprocess.run(["umount", path], check=True)


def level(samples, hz):
    """How loud this tone is, from 0 to 1 (Goertzel)."""
    k = 2 * math.cos(2 * math.pi * hz / RATE)
    a = b = 0.0
    for x in samples:
        a, b = x / 32768 + k * a - b, a
    return 2 * math.sqrt(max(0.0, a * a + b * b - k * a * b)) / max(1, len(samples))


def heard(data):
    samples = array.array("h", data[: len(data) // 2 * 2])
    if len(samples) < RATE // 50:
        return "nothing"
    if not any(samples):
        return "silence"
    names = [name for name, hz in (("tone", TONE), ("other", OTHER)) if level(samples, hz) > 0.02]
    return "+".join(names) or "noise"


class Recording:
    """One that runs, of an app (or with None of a program outside a sandbox), with the time each piece came."""

    def __init__(self, app, *more, tool=None):
        cmd = tool or ["pacat", "--record", *RAW, *more]
        self.pieces = []
        self.p = subprocess.Popen(AS + (["flatpak", "run", "--die-with-parent", f"--command={cmd[0]}", app, *cmd[1:]] if app else cmd),
                                  stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while piece := os.read(self.p.stdout.fileno(), 65536):
            self.pieces.append((time.monotonic(), piece))

    def between(self, a, b):
        return heard(b"".join(piece for t, piece in list(self.pieces) if a <= t < b))

    def begins(self):
        until(lambda: self.pieces, 15)
        return self

    def now(self, seconds=0.8):
        """What comes in this time from now on."""
        t = time.monotonic()
        time.sleep(seconds)
        return self.between(t, t + seconds)

    def first(self, what, after, seconds=5):
        """Milliseconds until it is heard."""
        def look():
            return next((t for t, _ in list(self.pieces) if t >= after and self.between(t - 0.05, t + 0.001) == what), None)
        t = until(look, seconds)
        return t and round((t - after) * 1000)

    def last(self, what, after):
        """Milliseconds until it is heard for the last time."""
        times = [t for t, _ in list(self.pieces) if self.between(t - 0.05, t + 0.001) == what]
        return round((max(times, default=after) - after) * 1000)

    def end(self):
        self.p.kill()
        self.p.wait()


class Desktop:
    def __init__(self):
        self.plan, self.log, self.unit = f"{WORK}/plan", f"{WORK}/log", "g34-desktop"
        self.answers(None)
        with open(self.log, "w"):
            pass
        os.chmod(self.log, 0o666)
        own("systemd-run", "--user", "--collect", "-q", "-u", self.unit, "python3", "-I", ME, "desktop", self.plan, self.log)

    def answers(self, yes):
        """What the person says to the question on the screen, and to the next; None: nothing yet."""
        with open(f"{self.plan}.new", "w") as f:
            json.dump(yes, f)
        os.chmod(f"{self.plan}.new", 0o644)
        os.rename(f"{self.plan}.new", self.plan)

    def lines(self):
        with open(self.log) as f:
            return [json.loads(line) for line in f.read().splitlines()]

    def all(self, key):
        return [line for line in self.lines() if line.get(key) is not None]

    def states(self):
        """Of the test's apps, now."""
        lists = self.all("uses")
        return {u["app"]: u["state"] for u in lists[-1]["uses"] if u.get("app")} if lists else None

    def told(self, app, state):
        """How many recordings were told so: from one list to the next."""
        has = [any(u.get("app") == app and u["state"] == state for u in line["uses"]) for line in self.all("uses")]
        return sum(now and not before for before, now in zip([False, *has], has))

    def end(self):
        own("systemctl", "--user", "stop", self.unit)


def microphone():
    """The made-up microphone with its tone, and speakers: gone with the sound server, so made after each start."""
    for words in ("node.name=g34-microphone media.class=Audio/Source/Virtual audio.position=[MONO] priority.session=2000",
                  "node.name=g34-speakers media.class=Audio/Sink audio.position=[FL FR] priority.session=1000"):
        own("pw-cli", "-r", f"{RUN}/pipewire-0-manager", "--", "create-node", "adapter",
            f"{{ factory.name=support.null-audio-sink {words} object.linger=true }}")
    player = subprocess.Popen(AS + ["pw-play", "--target", "0", "-P", "{ node.name=g34-tone }", f"{WORK}/{TONE}.wav"],
                              stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    links = lambda: (own("pw-link", "g34-tone:output_MONO", "g34-microphone:input_MONO"), own("pw-link", "-l"))[1]
    if not until(lambda: "g34-microphone:input_MONO" in links(), 10):
        raise RuntimeError(f"the microphone has no tone: {own('pw-link', '-io')[-600:]}")
    return player


def servers_again():
    own("systemctl", "--user", "stop", *SERVERS)
    own("systemctl", "--user", "reset-failed", *SERVERS)
    own("systemctl", "--user", "start", *SERVERS)
    until(lambda: "Default Source" in own("pactl", "info"), 15)


def sources(app=None):
    run = ["flatpak", "run", "--command=pactl", app] if app else ["pactl"]
    names = [line.split("\t")[1] for line in own(*run, "list", "short", "sources").splitlines() if line.count("\t") > 2]
    return [n for n in names if not n.endswith(".monitor")]


def server_version():
    found = re.search(r"Linked with libpipewire (\d+)\.(\d+)\.(\d+)", own("pipewire", "--version"))
    return tuple(map(int, found.groups())) if found else (99,)


def plays(app):
    """A second of silence is played, and in about that time."""
    t = time.monotonic()
    out = own("flatpak", "run", "--command=bash", app, "-c",
              "head -c 96000 /dev/zero | pacat --playback --raw --rate=48000 --channels=1; echo play=$?")
    return "play=0" in out and time.monotonic() - t < 10


def tone(hz):
    import wave
    second = array.array("h", (round(9000 * math.sin(2 * math.pi * hz * i / 48000)) for i in range(48000))).tobytes()
    with wave.open(f"{WORK}/{hz}.wav", "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(48000)
        w.writeframes(second * 240)


def with_the_rule(desk):
    took = []

    def recording(*args, **more):
        took.append(Recording(*args, **more).begins())
        return took[-1]
    state = lambda app, is_so: until(lambda: is_so((desk.states() or {}).get(app)), 5)
    try:
        # Ten times: what is taken from a program a moment after it connected is seen in some of them only.
        s = seen["sources"] = {"outside": sorted({n for _ in range(10) for n in sources()}), "an app": sources(ONE)}
        checks["an app without an answer sees one microphone, the silent one, and other programs see the real one"] = (
            s["an app"] == [STAND_IN] and "g34-microphone" in s["outside"] and STAND_IN not in s["outside"])
        # The person's own programs, outside a sandbox: the sound tools, and the one that the desktop uses itself.
        o = seen["programs outside a sandbox"] = {
            "pacat": recording(None).now(),
            "pw-record": recording(None, tool=["pw-record", "--raw", "--rate", str(RATE), "--channels", "1", "--format", "s16", "-"]).now()}
        checks["programs outside a sandbox hear the tone"] = set(o.values()) == {"tone"}
        while took:
            took.pop().end()

        # Three looks of a tenth of a second.
        own("flatpak", "run", "--command=bash", TWO, "-c",
            f"for i in 1 2 3; do pacat --record {' '.join(RAW)} | head -c 3200 | wc -c; sleep 0.5; done")
        time.sleep(1)
        seen["short looks"] = {"told": desk.told(TWO, "waiting"), "questions": len(desk.all("question"))}
        checks["three short looks are told each, and ask nothing"] = seen["short looks"] == {"told": 3, "questions": 0}

        # No answer yet; the question comes, and is only shown.
        one = recording(ONE)
        h = one.now()
        asked = until(lambda: desk.all("question"), 20)
        q = asked[0]["question"] if asked else {}
        seen["no answer"] = {"hears": h, "question": q, "states": desk.states()}
        checks["without an answer an app hears silence, and is told as one that waits"] = (
            h == "silence" and bool(state(ONE, lambda s: s == "waiting")))
        checks["the question comes, for the microphone alone, its switch off, with the app's reason"] = (
            (q.get("kind"), q.get("id"), q.get("permissions")) == (
                "alone", ONE, [{"word": "microphone", "on": False, "reason": REASON}]) and len(desk.all("question")) == 1)

        # The person says yes.
        desk.answers(True)
        done = until(lambda: desk.all("answered"), 20)
        sent = done[0]["sent"] if done else time.monotonic()
        after = one.first("tone", sent)
        seen["yes"] = {"reply": done, "the tone after ms": after, "then": one.now()}
        checks["with the yes the same recording has the tone"] = after is not None and seen["yes"]["then"] == "tone"
        checks["and is told as open"] = bool(state(ONE, lambda s: s == "open"))

        # The other app, which the person tells no in the question.
        desk.answers(False)
        two = recording(TWO)
        h = two.now(0.3)
        until(lambda: len(desk.all("answered")) == 2, 20)
        time.sleep(0.5)
        seen["the other app"] = {"at first": h, "after a no": two.between(time.monotonic() - 0.4, time.monotonic()),
                                 "states": desk.states(), "the first": one.now()}
        checks["one app's yes gives another one nothing, and a no neither"] = (
            two.between(0, time.monotonic()) in ("silence", "nothing") and h in ("silence", "nothing") and one.now(0.3) == "tone")
        two.end()
        until(lambda: TWO not in (desk.states() or {}), 15)
        n, told = len(desk.all("question")), desk.told(TWO, "refused")
        two = Recording(TWO)
        took.append(two)
        time.sleep(3)
        o = seen["after its no"] = {"hears": two.between(0, time.monotonic()), "sees": sources(TWO), "questions more": len(desk.all("question")) - n}
        checks["after a no it hears and sees nothing, and nobody is asked again"] = o == {"hears": "nothing", "sees": [], "questions more": 0}
        # Today's sound server does not say so of a recording that begins after the no (README.md, "Known limits").
        is_told, version = desk.told(TWO, "refused") > told, server_version()
        o["told as refused"] = is_told if version >= (1, 6, 12) else f"{is_told}, not judged with this sound server"
        checks["and from the sound server's next version on it is told as refused"] = is_told or version < (1, 6, 12)
        two.end()
        checks["it still plays"] = plays(TWO)

        # What the computer plays, with a yes to the microphone.
        player = subprocess.Popen(AS + ["pw-play", f"{WORK}/{OTHER}.wav"], stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        outside, inside = recording(None, "--device=@DEFAULT_MONITOR@"), recording(ONE, "--device=@DEFAULT_MONITOR@")
        time.sleep(0.5)
        seen["what the computer plays"] = {"outside": outside.now(), "an app with a yes": inside.now()}
        checks["what the computer plays is not in a yes to the microphone"] = (
            seen["what the computer plays"] == {"outside": "other", "an app with a yes": "silence"})
        player.kill()
        player.wait()
        for r in (outside, inside):
            r.end()

        # The answers' service goes and takes long to come back: no change is announced. Somebody calls it, as the
        # rule does not without a change, and hears nothing for this time.
        answers_start_after(12)
        t = time.monotonic()
        caller = threading.Thread(target=answers, args=("Read",), daemon=True)
        caller.start()
        time.sleep(4)
        o = seen["the answers' service is silent"] = {
            "a yes goes on": one.now(), "a new recording": recording(ONE).now(), "outside": recording(None).now(), "plays": plays(ONE)}
        state_then, is_silent = answers_state(), caller.is_alive()
        o["the service"] = f"{state_then} after {round(time.monotonic() - t, 1)} s"
        checks["a silent answers' service holds nobody up"] = (
            state_then == "activating" and is_silent and o["a yes goes on"] == o["a new recording"] == o["outside"] == "tone" and o["plays"])
        answers_start_after(0)
        caller.join(15)
        for r in took:
            if r is not one:
                r.end()

        # A no in Settings while it records.
        told = desk.told(ONE, "refused")
        kept = in_settings(ONE, False)
        time.sleep(1)
        last = one.last("tone", kept)
        seen["a no in Settings"] = {"the last tone after ms": last, "then": one.between(time.monotonic() - 0.5, time.monotonic())}
        checks[f"a no ends the sound within {MOST_AFTER_NO_MS} ms"] = (
            last <= MOST_AFTER_NO_MS and seen["a no in Settings"]["then"] in ("silence", "nothing"))
        is_told = desk.told(ONE, "refused") > told
        gone = until(lambda: ONE not in (desk.states() if desk.states() is not None else {ONE: ""}), 15)
        checks["it is told as refused, and no more after ten seconds"] = is_told and bool(gone)

        # And yes again, in Settings.
        in_settings(ONE, True)
        time.sleep(0.5)
        checks["a yes in Settings gives the tone"] = recording(ONE).now() == "tone"
    finally:
        for r in took:
            r.end()


def without_the_rule(desk):
    """The same two apps, one with no answer and one with a no: now they must hear it."""
    answers("Forget", app=ONE)
    player, there = None, [f for f in RULE if os.path.exists(f)]
    for f in there:
        cover(f)
    try:
        servers_again()
        player = microphone()
        n = len(desk.all("question"))
        o = seen["without the rule"] = {}
        for name, app in (("no answer", ONE), ("a no", TWO)):
            r = Recording(app).begins()
            o[name] = r.now()
            r.end()
        o["questions"] = len(desk.all("question")) - n
        checks["without the rule both apps hear the tone, and nobody is asked: this test can fail"] = (
            there == list(RULE) and o == {"no answer": "tone", "a no": "tone", "questions": 0})
    finally:
        if player:
            player.kill()
            player.wait()
        for f in there:
            uncover(f)


def main():
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    began, player, desk = time.monotonic(), None, None
    try:
        for hz in (TONE, OTHER):
            tone(hz)
        out = own("flatpak", "install", "--user", "-y", "--noninteractive", "rouge-test", TWO, timeout=300)
        if TWO not in own("flatpak", "list", "--user", "--app", "--columns=application"):
            raise RuntimeError(f"the second app is not installed: {out[-600:]}")
        # What an earlier test asked for is over.
        for app in (ONE, TWO):
            answers("Forget", app=app)
        servers_again()
        desk = Desktop()
        player = microphone()
        with_the_rule(desk)
        said = subprocess.run(["journalctl", f"_UID={me.pw_uid}", "-b", "-o", "cat", "--no-pager", "-t", "wireplumber"],
                              capture_output=True, text=True).stdout
        faults = seen["the rule's faults"] = [line for line in said.splitlines() if ("rouge-microphone.lua" in line and "cannot be read" not in line) or "traceback" in line][:5]
        checks["the rule has no fault"] = not faults
        player.kill()
        player.wait()
        without_the_rule(desk)
    except Exception as e:  # noqa: BLE001
        checks["harness"] = False
        seen["failed"] = f"{type(e).__name__}: {e} (line {e.__traceback__.tb_lineno})"
    finally:
        # Also where this test stopped halfway: the service starts as it should.
        if answers_state() != "active":
            answers_start_after(0)
        if desk:
            seen["the desktop's log"] = desk.lines()[-12:]
            desk.end()
        if player:
            player.kill()
            player.wait()
        servers_again()
        up = own("systemctl", "--user", "is-active", *SERVERS).split()
        checks["the sound servers run as the image has them again"] = up == ["active"] * 3
        seen["the sound server"] = server_version()
        seen["seconds"] = round(time.monotonic() - began, 1)
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    if sys.argv[1] == "desktop":
        desktop(*sys.argv[2:])
    elif sys.argv[1] == "call":
        reply = next(messages(open_call(sys.argv[2], sys.argv[3], json.loads(sys.argv[4]))), {"error": "closed"})
        print(json.dumps([time.monotonic(), reply]))
    else:
        me = pwd.getpwnam(sys.argv[1])
        RUN = f"/run/user/{me.pw_uid}"
        AS = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
              f"HOME={me.pw_dir}", f"XDG_RUNTIME_DIR={RUN}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN}/bus"]
        # Where the person's apps are is said in their manager alone.
        AS += [line for line in own("systemctl", "--user", "show-environment").splitlines() if line.startswith("FLATPAK_")]
        main()
