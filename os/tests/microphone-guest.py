#!/usr/bin/env python3
"""Integrity G39 (task T2299): an app gets nothing from the microphone until the person said yes to that app
(os/files/microphone/README.md).

microphone-orders.lua beside it is its other part. Run as root in the TEST image, beside a signed-in person's sound
servers, which it starts again:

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
WORK = "/run/g39"
ONE, TWO = "org.rouge.Test.Sound", "org.rouge.Test.Listen"
REASON = "To test the microphone"  # of ONE's package (flatpak-repo.sh)
SERVERS = ("pipewire.service", "pipewire-pulse.service", "wireplumber.service")
ANSWERS = "/run/rouge-answers/answers"
CEILING = "/usr/share/rouge/flatpak/ceiling"
CHANGES = "/run/rouge/answers"  # a file a person, which says that their answers changed
SERVICES = (("systemctl",), ("rouge-answers.socket", "rouge-answers.service")), (
    ("systemctl", "--user"), ("rouge-permissions.socket", "rouge-permissions.service"))
RULE = ("/usr/share/wireplumber/wireplumber.conf.d/60-rouge-microphone.conf",
        "/usr/share/pipewire/pipewire.conf.d/60-rouge-stand-in.conf")
RULE_ITSELF = "/usr/share/wireplumber/scripts/client/rouge-microphone.lua"
STAND_IN, SILENCE = "rouge-microphone-stand-in", "rouge-microphone-silence"
TONE, OTHER = 440, 1500  # the microphone's, and what another program plays
RATE = 16000
RAW = ["--raw", f"--rate={RATE}", "--channels=1", "--format=s16le", "--latency-msec=20"]
# A no while an app records: the last sound comes this long after the no is kept, at the most. 60 ms on a quiet machine;
# the rest is for a busy one, and what it was is in the evidence.
MOST_AFTER_NO_MS = 1000
# A change is announced and not said: the rule waits 2 seconds for it. With what a busy machine adds.
MOST_AFTER_CHANGE_MS = 2000 + MOST_AFTER_NO_MS
STAY = "--property=node.dont-reconnect=true"  # a recording that asks not to be moved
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
        one = lambda method, **p: next(messages(open_call(path, f"com.rougeos.Permissions.{method}", {"number": question["number"], **p})), {})
        say(shown=one("Shown"))
        time.sleep(0.5)
        while (yes := plan_says()) is None:
            time.sleep(0.05)
        # The desktop's own dialog may take this one's place (below), and what was shown counts no more.
        for _ in range(20):
            sent = time.monotonic()
            reply = one("Answer", answers=[{"word": p["word"], "yes": yes} for p in question["permissions"]])
            if reply and "error" not in reply:
                break
            time.sleep(0.05)
            one("Shown")
        say(answered=reply, sent=sent)

    def watch(method):
        known = set()  # it is told of a question again when it watches again
        while True:  # again whenever it ends: another dialog may take the place
            try:
                for message in messages(open_call(path, f"com.rougeos.Permissions.{method}", {}, more=True)):
                    said = message.get("parameters", {})
                    if method == "Uses":
                        say(uses=said.get("uses"))
                    elif said.get("question") and said["question"]["number"] not in known:
                        known.add(said["question"]["number"])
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
    path = "/run/systemd/system/rouge-answers.service.d/90-g39.conf"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(f"[Service]\nExecStartPre=/usr/bin/sleep {seconds}\n" if seconds else "")
    subprocess.run("systemctl daemon-reload; systemctl stop rouge-answers.service", shell=True, check=True)


def calls_waiting():
    """How many wait at rouge-answers' socket while the service does not take them yet."""
    with open("/proc/net/unix") as f:
        return sum(line.split()[6:] == ["0", ANSWERS] for line in f)


def announce():
    """As rouge-answers does it: the person's file is replaced."""
    path = f"{CHANGES}/{me.pw_uid}.json"
    with open(path) as f, open(f"{path}.g39", "w") as new:
        new.write(f.read())
    os.chmod(f"{path}.g39", 0o644)
    t = time.monotonic()
    os.rename(f"{path}.g39", path)
    return t


def answers_state():
    return subprocess.run(["systemctl", "is-active", "rouge-answers.service"], capture_output=True, text=True).stdout.strip()


def cover(path):
    """A comment in the place of an image's file."""
    with open(f"{WORK}/away", "w") as f:
        f.write("# G39 takes the rule away here.\n")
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
    # Each twentieth of a second by itself: a busy machine leaves gaps, and a tone that goes on after one can cancel what
    # was before it. In half of them at least: a short rest of a tone is none.
    parts = [samples[i:i + RATE // 20] for i in range(0, len(samples), RATE // 20)]
    parts = [part for part in parts if len(part) >= RATE // 50]
    names = [name for name, hz in (("tone", TONE), ("other", OTHER)) if sum(level(part, hz) > 0.02 for part in parts) * 2 >= len(parts)]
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
        """Milliseconds until it is heard for the last time. None: it was not heard in the second before either."""
        times = [t for t, _ in list(self.pieces) if t > after - 1 and self.between(t - 0.05, t + 0.001) == what]
        return round((max(times) - after) * 1000) if times else None

    def end(self):
        self.p.kill()
        self.p.wait()


class Desktop:
    def __init__(self):
        self.plan, self.log, self.unit = f"{WORK}/plan", f"{WORK}/log", "g39-desktop"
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


def device(words):
    own("pw-cli", "-r", f"{RUN}/pipewire-0-manager", "--", "create-node", "adapter",
        f"{{ factory.name=support.null-audio-sink {words} object.linger=true }}")


def takers(port):
    """What is linked to this output."""
    found, is_it = [], False
    for line in own("pw-link", "-l").splitlines():
        if not line.startswith(" "):
            is_it = line == port
        elif is_it and "|->" in line:
            found.append(line.split("|-> ")[1])
    return found


def with_a_tone(port):
    player = subprocess.Popen(AS + ["pw-play", "--target", "0", "-P", "{ node.name=g39-tone }", f"{WORK}/{TONE}.wav"],
                              stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    link_the_tone(port)
    return player


def link_the_tone(port):
    links = lambda: (own("pw-link", "g39-tone:output_MONO", port), own("pw-link", "-l"))[1]
    if not until(lambda: f"-> {port}" in links(), 10):
        raise RuntimeError(f"{port} has no tone: {own('pw-link', '-io')[-600:]}")


def microphone():
    """The made-up microphone with its tone, and speakers: gone with the sound server, so made after each start."""
    device("node.name=g39-microphone media.class=Audio/Source/Virtual audio.position=[MONO] priority.session=2000")
    device("node.name=g39-speakers media.class=Audio/Sink audio.position=[FL FR] priority.session=1000")
    return with_a_tone("g39-microphone:input_MONO")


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


def is_shut_out(hears):
    """Of an app that begins to record after a no. Today's sound server turns to what the speakers play for one that sees no
    microphone, and that is silence (README.md, "Known limits")."""
    return hears == "nothing" or hears == "silence" and server_version() < (1, 6, 12)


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
            s["an app"] == [STAND_IN] and "g39-microphone" in s["outside"] and STAND_IN not in s["outside"])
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

        # The person says yes. Another recording of the app asks not to be moved.
        stays = recording(ONE, STAY)
        h = stays.now(0.3)
        desk.answers(True)
        done = until(lambda: desk.all("answered"), 20)
        sent = done[0]["sent"] if done else time.monotonic()
        after = one.first("tone", sent)
        seen["yes"] = {"reply": done, "the tone after ms": after, "then": one.now(),
                       "one that stays": [h, stays.first("tone", sent), stays.now()]}
        checks["with the yes the same recording has the tone"] = after is not None and seen["yes"]["then"] == "tone"
        checks["so has one that asks not to be moved"] = h == "silence" and seen["yes"]["one that stays"][2] == "tone"
        checks["and the app is told as open"] = bool(state(ONE, lambda s: s == "open"))
        checks["with a yes it sees the real microphone alone"] = sources(ONE) == ["g39-microphone"]

        # The other app, which the person tells no in the question.
        listed = sources(TWO)  # not empty now, so that an empty list after the no says something
        desk.answers(False)
        two, stays_two = recording(TWO), recording(TWO, STAY)
        h, silent = two.now(0.3), takers(f"{STAND_IN}:capture_MONO")
        until(lambda: len(desk.all("answered")) == 2, 20)
        time.sleep(0.5)
        ends = until(lambda: stays_two.p.poll() is not None, 5)
        o = seen["the other app"] = {"at first": h, "after a no": two.between(time.monotonic() - 0.4, time.monotonic()),
                                     "states": desk.states(), "the first": one.now(), "one that stays ends": bool(ends),
                                     "on the silent microphone": [silent, takers(f"{STAND_IN}:capture_MONO")]}
        checks["with a no nothing stays on the silent microphone, and a recording that asks not to be moved ends"] = (
            bool(ends) and [len(x) for x in o["on the silent microphone"]] == [2, 0])
        checks["one app's yes gives another one nothing, and a no neither"] = (
            two.between(0, time.monotonic()) in ("silence", "nothing") and h in ("silence", "nothing") and one.now(0.3) == "tone")
        two.end()
        until(lambda: TWO not in (desk.states() or {}), 15)
        n, told = len(desk.all("question")), desk.told(TWO, "refused")
        two = Recording(TWO)
        took.append(two)
        time.sleep(3)
        o = seen["after its no"] = {"hears": two.between(0, time.monotonic()), "saw before": listed, "sees": sources(TWO), "questions more": len(desk.all("question")) - n}
        checks["after a no it gets no sound and sees no source, where it saw one before, and nobody is asked again"] = (
            is_shut_out(o["hears"]) and o["saw before"] == [STAND_IN] and o["sees"] == [] and o["questions more"] == 0)
        # Today's sound server does not say so of a recording that begins after the no (README.md, "Known limits").
        is_told, version = desk.told(TWO, "refused") > told, server_version()
        o["told as refused"] = is_told if version >= (1, 6, 12) else f"{is_told}, not judged with this sound server"
        if version < (1, 6, 12):
            checks["told as refused after a new recording: NOT JUDGED, this sound server is older than 1.6.12"] = True
        else:
            checks["a new recording after the no is told as refused"] = is_told
        two.end()
        checks["it still plays"] = plays(TWO)

        # What the computer plays, with a yes to the microphone and with a no.
        # On the test's own speakers by name: the machine has a sound card too (G24), which comes first.
        player = subprocess.Popen(AS + ["pw-play", "--target", "g39-speakers", f"{WORK}/{OTHER}.wav"], stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        played = [recording(app, "--device=g39-speakers.monitor") for app in (None, ONE, TWO)]
        # The apps' silence says something only while a program outside hears it: before it and after it.
        played[0].first("other", 0, 15)
        o = seen["what the computer plays"] = dict(zip(("outside", "an app with a yes", "one with a no", "outside, after them"),
                                                       [r.now() for r in (*played, played[0])]))
        checks["what the computer plays is silence for an app, whatever the answer"] = (
            list(o.values()) == ["other", "silence", "silence", "other"])
        o = seen["sources meanwhile"] = {app: sources(app) for app in (ONE, TWO)}
        checks["and the source of that silence is listed for no other connection"] = o == {ONE: ["g39-microphone"], TWO: []}
        player.kill()
        player.wait()
        for r in played:
            r.end()

        # The answers' service goes and takes long to come back: no change is announced. Somebody calls it, as the
        # rule does not without a change, and hears nothing for this time. What follows takes about 14 seconds, and
        # then it is let go.
        answers_start_after(30)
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

        # Now a change is announced, and the service does not say which. The rule calls, and so may others that
        # follow the file (rouge-person-net): that the rule heard of it shows in the microphone, which shuts.
        outside, waited = recording(None), calls_waiting()
        t = announce()
        time.sleep(0.5)
        o = seen["a change that is not said"] = {"calls that wait": [waited, calls_waiting()], "at first": one.between(t, t + 0.5)}
        time.sleep(3)
        o |= {"the last tone after ms": one.last("tone", t), "then": one.now(0.5), "outside": outside.now(0.5), "plays": plays(ONE)}
        o["the service"] = answers_state()
        checks["a change that is not said shuts the microphone within three seconds, and nothing else"] = (
            o["the service"] == "activating" and o["calls that wait"][1] > waited and o["at first"] == o["outside"] == "tone"
            and o["the last tone after ms"] is not None and 0 < o["the last tone after ms"] <= MOST_AFTER_CHANGE_MS
            and o["then"] in ("silence", "nothing") and o["plays"])
        answers_start_after(0)
        caller.join(15)
        o["the tone again after s"] = again = one.first("tone", time.monotonic(), 20)
        checks["and the yes counts again once it is said"] = again is not None
        for r in took:
            if r is not one:
                r.end()

        # A no in Settings while it records, twice.
        told, stays = desk.told(ONE, "refused"), recording(ONE, STAY)
        h = stays.now(0.5)
        kept = in_settings(ONE, False)
        time.sleep(1.6)
        o = seen["a no in Settings"] = {name: {"the last tone after ms": r.last("tone", kept), "then": r.between(time.monotonic() - 0.5, time.monotonic())}
                                        for name, r in (("one", one), ("one that stays", stays))}
        checks[f"a no ends the sound within {MOST_AFTER_NO_MS} ms, also where a recording asks not to be moved"] = h == "tone" and all(
            r["the last tone after ms"] is not None and r["the last tone after ms"] <= MOST_AFTER_NO_MS and r["then"] in ("silence", "nothing")
            for r in o.values())
        is_told = desk.told(ONE, "refused") > told
        gone = until(lambda: ONE not in (desk.states() if desk.states() is not None else {ONE: ""}), 15)
        checks["it is told as refused, and no more after ten seconds"] = is_told and bool(gone)

        # One connection from no answer to a yes and a no. With the yes it keeps the silent microphone, that is, nothing goes
        # from its list: Firefox ends a recording whose source goes. With the no both go. A new connection never sees it.
        for r in took:
            r.end()
        answers("Forget", app=ONE)
        time.sleep(0.5)
        n, told = len(desk.all("question")), desk.told(ONE, "waiting")
        r = recording(ONE, "--device=g39-speakers.monitor")
        o = seen["what the computer plays, without an answer"] = {
            "hears": r.now(), "from": {name: len(takers(f"{name}:capture_MONO")) for name in (STAND_IN, SILENCE)},
            "asked": len(desk.all("question")) - n, "told": desk.told(ONE, "waiting") - told}
        checks["an app without an answer that asks for what the computer plays gets its silence, and nobody is asked"] = (
            o == {"hears": "silence", "from": {STAND_IN: 0, SILENCE: 1}, "asked": 0, "told": 0})
        r.end()
        desk.answers(True)
        with open(f"{WORK}/changes", "w+") as f:
            looks = subprocess.Popen(AS + ["flatpak", "run", "--die-with-parent", "--command=pactl", ONE, "subscribe"],
                                     stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.DEVNULL)

            def its_list():
                """What came to its list and went from it, by the sources' numbers."""
                f.seek(0)
                found = re.findall(r"'(new|remove)' on source #(\d+)", f.read())
                return {what: sorted({n for w, n in found if w == what}) for what in ("new", "remove")}
            time.sleep(1)
            r = recording(ONE)
            o = seen["one connection over a yes and a no"] = {"at first": r.now(0.2)}
            r.first("tone", time.monotonic(), 20)
            o["with the yes"] = yes = {"hears": r.now(), "its list": its_list(), "a new one sees": sources(ONE)}
            kept = in_settings(ONE, False)
            time.sleep(1)
            o["after the no"] = no = {"the last tone after ms": r.last("tone", kept), "then": r.now(0.5), "its list": its_list(),
                                      "a new one sees": sources(ONE)}
            looks.kill()
            looks.wait()
        came, went = yes["its list"]["new"], no["its list"]["remove"]
        checks["a connection keeps the silent microphone with a yes, and a new one does not see it"] = (
            o["at first"] == "silence" and yes["hears"] == "tone" and len(came) == 1 and yes["its list"]["remove"] == []
            and yes["a new one sees"] == ["g39-microphone"])
        checks["with a no it goes from there too, and the sound ends"] = (
            no["the last tone after ms"] is not None and no["the last tone after ms"] <= MOST_AFTER_NO_MS
            and no["then"] in ("silence", "nothing") and len(went) == 2 and came[0] in went and no["a new one sees"] == [])

        # And yes again, in Settings.
        in_settings(ONE, True)
        time.sleep(0.5)
        checks["a yes in Settings gives the tone"] = recording(ONE).now() == "tone"
    finally:
        for r in took:
            r.end()


def session_manager_again():
    own("systemctl", "--user", "restart", "wireplumber.service")


def a_new_session_manager():
    """It starts again alone, while three record: a program outside a sandbox; ONE, with a yes; TWO, with a no. It makes the
    connectors of every device anew, and with that each link goes, also the tone's."""
    took = []
    try:
        for app in (None, ONE):
            took.append(Recording(app).begins())
        took.append(Recording(TWO))
        o = seen["the session manager starts again"] = {"before": [r.now(0.5) for r in took[:2]]}
        t = time.monotonic()
        session_manager_again()
        time.sleep(1)
        link_the_tone("g39-microphone:input_MONO")
        o["the tone again after ms"] = [r.first("tone", t + 1, 15) for r in took[:2]]
        o["then"] = [r.now(0.5) for r in took]
        checks["when the session manager starts again, a program outside and an app with a yes record on, and one with a no does not"] = (
            o["before"] == ["tone", "tone"] and o["then"][:2] == ["tone", "tone"] and is_shut_out(o["then"][2]))
    finally:
        for r in took:
            r.end()


def no_microphone(desk):
    """The computer has none, and the app has no answer yet: it is asked all the same. TWO has a no before and after."""
    own("pw-cli", "destroy", "g39-microphone")

    def is_gone():
        """By the list of sources, which also has the speakers' monitor: else the list itself could not be read."""
        listed = own("pactl", "list", "short", "sources")
        return "g39-speakers.monitor\t" in listed and "\tg39-microphone\t" not in listed
    gone = until(is_gone, 10)
    answers("Forget", app=TWO)
    desk.answers(None)
    n, r = len(desk.all("question")), Recording(TWO)
    try:
        asked = until(lambda: len(desk.all("question")) > n, 10)
        o = seen["no microphone at all"] = {"gone": bool(gone), "hears": r.now(0.5), "states": desk.states(), "asked": bool(asked)}
        checks["where the computer has no microphone, an app without an answer leads to the question too"] = (
            o["gone"] and o["hears"] == "silence" and bool(asked) and (o["states"] or {}).get(TWO) == "waiting")
    finally:
        r.end()
        in_settings(TWO, False)
        time.sleep(0.5)


def one_device_for_both(desk):
    """A computer whose only device plays and records: ONE has a yes, TWO a no, and then no answer."""
    own("pw-cli", "destroy", "g39-speakers")
    device("node.name=g39-headset media.class=Audio/Duplex audio.position=[MONO] priority.session=2000")
    player, took = with_a_tone("g39-headset:playback_MONO"), []
    links = lambda: own("pw-link", "-l")
    try:
        until(lambda: "g39-headset" in own("pactl", "info"), 10)

        def look(app):
            r = Recording(app)
            took.append(r)
            time.sleep(2.5)
            p = subprocess.Popen(AS + ["flatpak", "run", "--command=bash", app, "-c", f"pacat --playback {' '.join(RAW)} < /dev/zero"],
                                 stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            is_played = until(lambda: links().count("-> g39-headset:playback_MONO") == 2, 10)
            hears = r.now()
            p.kill()
            p.wait()
            own("flatpak", "kill", app)
            until(lambda: links().count("-> g39-headset:playback_MONO") == 1, 10)
            return {"hears": hears, "plays": bool(is_played)}
        o = seen["one device for both"] = {"a yes": look(ONE), "a no": look(TWO)}
        answers("Forget", app=TWO)
        time.sleep(0.5)
        desk.answers(None)
        o["no answer"] = look(TWO)
        checks["where one device plays and records, an app plays with every answer, and records with a yes"] = (
            [x["hears"] for x in o.values()] == ["tone", "nothing", "silence"] and all(x["plays"] for x in o.values()))

        # Somebody links the device to the recording of an app that waits.
        r = Recording(TWO).begins()
        took.append(r)
        r.now(0.5)
        to = next(line.split()[0] for line in own("pw-link", "-iI").splitlines() if "pacat:" in line)
        t = time.monotonic()
        said = own("pw-link", "g39-headset:capture_MONO", to)
        time.sleep(1)
        o = seen["a link made by hand"] = {"pw-link": said, "the last tone after ms": r.last("tone", t), "then": r.now(0.5),
                                           "links": takers("g39-headset:capture_MONO")}
        # Mostly no tone at all comes through.
        checks["a link made by hand to an app without a yes is taken down"] = (
            said == "" and o["links"] == [] and o["then"] == "silence" and (o["the last tone after ms"] or 0) <= MOST_AFTER_NO_MS)
        in_settings(TWO, False)
    finally:
        for r in took:
            r.end()
        player.kill()
        player.wait()


def nothing_to_ask():
    """The sound servers start while neither service can, and the folder of the changes is away."""
    player, took = None, []
    try:
        for ctl, units in SERVICES:
            own_or_root(ctl, "mask", "--runtime", "--now", *units)
        os.rename(CHANGES, f"{CHANGES}.g39")
        servers_again()
        player = microphone()
        o = seen["both services masked"] = {"an app with a yes sees": sources(ONE), "plays": plays(ONE)}
        for name, app in (("an app with a yes", ONE), ("outside", None)):
            took.append(Recording(app))
            time.sleep(2)
            o[name] = took[-1].now()
        o["the sound servers"] = own("systemctl", "--user", "is-active", *SERVERS).split()
        checks["with both services masked and their folder away the rule starts: apps play and record nothing, other programs both"] = (
            is_shut_out(o["an app with a yes"]) and o["an app with a yes sees"] == [] and o["plays"] and o["outside"] == "tone"
            and o["the sound servers"] == ["active"] * 3)
    finally:
        if os.path.exists(f"{CHANGES}.g39"):
            os.rename(f"{CHANGES}.g39", CHANGES)
        for ctl, units in SERVICES:
            own_or_root(ctl, "unmask", "--runtime", *units)
            own_or_root(ctl, "start", units[0])
        for r in took:
            r.end()
    try:
        # It looks again after 1 second, then 2, 4 and so on.
        there = until(lambda: sources(ONE) == ["g39-microphone"], 60)
        r = Recording(ONE).begins()
        o["when they are back"] = r.now()
        r.end()
        checks["and when they are back the answers count"] = bool(there) and o["when they are back"] == "tone"
    finally:
        player.kill()
        player.wait()


def own_or_root(ctl, *words):
    if "--user" in ctl:
        return own(*ctl, *words)
    return subprocess.run([*ctl, *words], check=True, capture_output=True)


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


def made_up_events():
    """microphone-orders.lua: the rule in a session manager of its own, with made-up events, and its plugin with a
    service of our own."""
    path = f"{WORK}/made-up-service"
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(path)
    os.chmod(path, 0o666)
    listener.listen()
    with open(RULE_ITSELF) as rule, open(os.path.join(os.path.dirname(ME), "microphone-orders.lua")) as orders:
        script = f'SOCKET = "{path}"\nfunction rule (_ENV)\n{rule.read()}\nend\n{orders.read()}'
    parts = [("libwireplumber-module-lua-scripting", "module", "scripts", ""), ("librouge-local-call", "module", "plugin", ""),
             (f"{WORK}/orders.lua", "script/lua", "orders", "requires = [ scripts plugin ]")]
    config = f"""context.spa-libs = {{ support.* = support/libspa-support }}
context.modules = [ {{ name = libpipewire-module-protocol-native }} ]
wireplumber.profiles = {{ main = {{ orders = required }} }}
wireplumber.components = [ {" ".join(f"{{ name = {n}, type = {t}, provides = {p} {more} }}" for n, t, p, more in parts)} ]
"""
    for name, text in (("orders.lua", script), ("orders.conf", config)):
        with open(f"{WORK}/{name}", "w") as f:
            f.write(text)
        os.chmod(f"{WORK}/{name}", 0o644)
    p = subprocess.Popen(AS + [f"WIREPLUMBER_CONFIG_DIR={WORK}", "timeout", "30", "wireplumber", "-c", f"{WORK}/orders.conf"],
                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

    def serve():
        s, _ = listener.accept()
        s.sendall(b"\0\0one\0\0two\0")
        s.close()
        listener.accept()  # all is done
        p.terminate()
    threading.Thread(target=serve, daemon=True).start()
    out = p.communicate()[0]
    os.unlink(path)
    said = dict(line.split("\t", 1) for line in out.splitlines() if "\t" in line)
    n = said.pop("cases", None)
    seen["made-up events"] = {"cases": n, "not ok": {k: v for k, v in said.items() if v != "ok"}} | ({} if n else {"out": out[-1500:]})
    checks["the rule and its plugin hold with made-up events, and whatever a service says"] = (
        n == str(len(said)) and set(said.values()) == {"ok"})


def rule_says():
    """What the journal has of the script and its plugin, and what the session manager calls critical."""
    said = subprocess.run(["journalctl", f"_UID={me.pw_uid}", "-b", "-o", "short-monotonic", "--no-pager", "-t", "wireplumber"],
                          capture_output=True, text=True).stdout
    return [line for line in said.splitlines() if re.search(r"rouge-microphone|rouge-local-call|rouge_local_call|CRITICAL|traceback", line)]


def main():
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    began, player, desk = time.monotonic(), None, None
    try:
        # The desktop's dialog listens only then. Without it every app would hear silence, and nobody would be asked.
        with open(CEILING) as f:
            checks["the image's ceiling has an ask line, so the desktop puts the question"] = bool(re.search(r"^ask +\S", f.read(), re.M))
        for hz in (TONE, OTHER):
            tone(hz)
        out = own("flatpak", "install", "--user", "-y", "--noninteractive", "rouge-test", TWO, timeout=300)
        if TWO not in own("flatpak", "list", "--user", "--app", "--columns=application"):
            raise RuntimeError(f"the second app is not installed: {out[-600:]}")
        # What an earlier test asked for is over.
        for app in (ONE, TWO):
            answers("Forget", app=app)
        servers_again()
        made_up_events()
        started = rule_says()
        desk = Desktop()
        player = microphone()
        with_the_rule(desk)
        a_new_session_manager()
        player.kill()
        player.wait()
        no_microphone(desk)
        one_device_for_both(desk)
        nothing_to_ask()
        said = [line for line in rule_says() if not started or line not in started]
        # Two of its warnings belong to what was done here, and show that this sees them.
        due = {w: sum(w in line for line in said) for w in ("answers cannot be read", "answers cannot be seen")}
        faults = [line for line in said if not any(w in line for w in due)]
        seen["the rule's warnings"] = {"due": due, "others": faults[:5]}
        checks["the rule has no fault, and warned of what was away"] = not faults and all(due.values())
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
