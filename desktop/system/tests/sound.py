"""The helper's sound family against stand-ins for the sound server's tools (T570).

    python3 tests/sound.py TARGET_DIR

TARGET_DIR holds kit-system (cargo's release folder). The stand-ins (tests/standin/pw-dump and
wpctl) replay the real tools' recorded output (tests/sound-recording.json). Prints one PASS or FAIL
line a case, and exits non-zero on any FAIL. The cases are the apps side's: the default output
read, followed when it changes elsewhere, and set, with a refusal in the tool's words and the value
read back; no output told apart from no service; the session manager going and coming back; the
server going (no service) and the monitor started again; no tool at all; a malformed or oversized
object skipped; and at rest, no line and no wakeup of the helper's threads in 10 seconds.
"""
import json, os, select, shutil, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "standin"))
from curve import figure  # noqa: E402
from threads import switches  # noqa: E402

here = os.path.dirname(os.path.abspath(__file__))
HELPER = os.path.join(sys.argv[1], "kit-system")
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} sound.{name}{': ' + detail if detail else ''}", flush=True)
    failed += not ok


class Lines:
    def __init__(self, proc):
        self.fd, self.buf = proc.stdout.fileno(), b""

    def next(self, timeout=5.0):
        end = time.monotonic() + timeout
        while b"\n" not in self.buf:
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.fd], [], [], left)[0]:
                return None
            chunk = os.read(self.fd, 65536)
            if not chunk:
                return None
            self.buf += chunk
        line, self.buf = self.buf.split(b"\n", 1)
        return json.loads(line)

    def write(self, id, timeout=5.0):
        """A write's answer and the value read back, which come in either order: the stand-in's
        monitor can write the change before the tool's stand-in has exited."""
        answer, value = None, None
        end = time.monotonic() + timeout
        while (answer is None or value is None) and (left := end - time.monotonic()) > 0:
            line = self.next(left)
            if line is None:
                break
            if line.get("write") == id:
                answer = line
            elif line.get("state") == "value":
                value = line["value"]
        return answer, value


state = tempfile.mkdtemp(prefix="t570-sound-")
tools = os.path.join(here, "standin")
os.mkfifo(os.path.join(state, "control"))
env = dict(os.environ, FAKE_SOUND=state, KIT_SYSTEM_TOOLS=tools, MALLOC_ARENA_MAX="2")


def control(name, wait=True):
    """Has the monitor stand-in write a recorded change, and waits until it has."""
    before = open(os.path.join(state, "done")).read().count("\n") if os.path.exists(os.path.join(state, "done")) else 0
    with open(os.path.join(state, "control"), "w") as f:
        f.write(name + "\n")
    end = time.monotonic() + 5
    while wait and time.monotonic() < end:
        if os.path.exists(os.path.join(state, "done")) and open(os.path.join(state, "done")).read().count("\n") > before:
            return
        time.sleep(0.01)


def flag(name, on):
    path = os.path.join(state, name)
    if on:
        open(path, "w").close()
    elif os.path.exists(path):
        os.remove(path)


def starts():
    path = os.path.join(state, "starts")
    return open(path).read().count("\n") if os.path.exists(path) else 0


def output(line):
    return line and line.get("source") == "sound.output" and line.get("state") == "value" and line["value"]


def send(helper, obj):
    helper.stdin.write((json.dumps(obj) + "\n").encode())
    helper.stdin.flush()


helper = subprocess.Popen([HELPER, "sound"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
out = Lines(helper)
try:
    first = out.next()
    report(first == {"protocol": 1, "family": "sound"}, "first-line", json.dumps(first))
    v = output(out.next())
    report(v == {"isPresent": True, "name": "Speakers", "kind": None, "number": None, "volume": 1.0, "isMuted": False}, "value", json.dumps(v))

    # A write: the tool is called with the output's id and the value, and the value shown is the
    # one read back from the monitor.
    send(helper, {"write": "sound.output", "id": 1, "value": {"volume": 0.4}})
    answer, v = out.write(1)
    log = open(os.path.join(state, "wpctl.log")).read().splitlines()
    report(answer == {"result": "done", "source": "sound.output", "write": 1} and log[-1:] == ["set-volume 29 " + figure(0.4)],
           "set-volume", f"{answer}, wpctl {log[-1:]}")
    report(v and v["volume"] == 0.4, "volume-read-back", json.dumps(v))
    send(helper, {"write": "sound.output", "id": 2, "value": {"isMuted": True}})
    answer, v = out.write(2)
    answer = answer or {}
    report(answer.get("result") == "done" and v and v["isMuted"] is True and v["volume"] == 0.4, "set-mute", json.dumps(v))

    # The devices: said when the app says that it watches them, not before.
    def devices(line):
        return line and line.get("source") == "sound.devices" and line.get("state") == "value" and line["value"]

    def listed(value):
        return value and [[(d["id"], d["name"], d["isDefault"]) for d in value[k]] for k in ("outputs", "inputs")]

    def devices_write(id, value, timeout=5.0):
        send(helper, {"write": "sound.devices", "id": id, "value": value})
        answer, lists, end = None, None, time.monotonic() + timeout
        while (answer is None or (answer["result"] == "done" and lists is None)) and (left := end - time.monotonic()) > 0:
            line = out.next(left)
            if line is None:
                break
            if line.get("write") == id:
                answer = line
            lists = devices(line) or lists
        return answer, lists

    send(helper, {"watch": ["sound.devices"]})
    line = out.next()
    report(listed(devices(line)) == [[(29, "Speakers", True), (30, "Headphones", False)], []], "devices-when-watched", json.dumps(line))

    # Devices come, at once; a name from hardware is cleaned and bounded.
    control("mics")
    line = out.next()
    report(listed(devices(line)) and listed(devices(line))[1] == [(60, "Internal Microphone", True), (61, "Headset Microphone", False)],
           "inputs-appear", json.dumps(line))
    control("plug 62")
    v = devices(out.next())
    name = v and len(v["outputs"]) == 3 and v["outputs"][2]["name"]
    report(name == ("Studio Display " + "x" * 300)[:200], "name-cleaned-and-bounded", repr(name)[:80])

    # One is chosen: the tool is given its number, and what is shown is what is read back.
    answer, v = devices_write(60001, {"output": 30})
    log = open(os.path.join(state, "wpctl.log")).read().splitlines()
    report(answer == {"result": "done", "source": "sound.devices", "write": 60001} and log[-1:] == ["set-default 30"]
           and v and [d["isDefault"] for d in v["outputs"]] == [False, True, False], "choose-an-output", f"{answer}, wpctl {log[-1:]}, {listed(v)}")
    answer, v = devices_write(60002, {"input": 61})
    log = open(os.path.join(state, "wpctl.log")).read().splitlines()
    report(answer and answer["result"] == "done" and log[-1:] == ["set-default 61"]
           and v and [d["isDefault"] for d in v["inputs"]] == [False, True], "choose-an-input", f"{answer}, wpctl {log[-1:]}, {listed(v)}")
    while out.next(0.3) is not None:
        pass

    # A device goes, at once; a number that names none of the list's kind reaches no tool.
    control("gone 62")
    v = devices(out.next())
    report(v and [d["id"] for d in v["outputs"]] == [29, 30], "device-goes", json.dumps(listed(v)))
    calls = len(open(os.path.join(state, "wpctl.log")).read().splitlines())
    results = []
    for n, value in enumerate([{"output": 62}, {"output": 61}, {"input": 29}, {"output": "30"}, {"output": "30; true"}], start=60010):
        answer, _ = devices_write(n, value)
        results.append(answer and answer["result"])
    report(results == ["unavailable"] * 3 + ["invalid"] * 2 and len(open(os.path.join(state, "wpctl.log")).read().splitlines()) == calls,
           "a-device-not-there-never-reaches-the-tool", json.dumps(results))

    # Not watched, nothing is said of them; watched again, the list as it is now.
    send(helper, {"watch": []})
    control("gone 61")
    report(out.next(1.0) is None, "unwatched-says-nothing")
    send(helper, {"watch": ["sound.devices"]})
    v = devices(out.next())
    report(v and [d["id"] for d in v["inputs"]] == [60], "watched-again", json.dumps(listed(v)))

    # A screen's output (90), which is in the list while something is connected and among the
    # disconnected while nothing is (T2898): only its card changes as the plug does, and one line
    # moves it, with nothing asked again.
    def screen(change, timeout=5.0):
        control(change)
        end = time.monotonic() + timeout
        while (line := out.next(max(0.0, end - time.monotonic()))) is not None and not devices(line):
            pass
        value = devices(line)
        return value and [[(d["id"], d["isDefault"]) for d in value.get(k, [])] for k in ("outputs", "disconnectedOutputs")]

    empty, plugged = [[(29, False), (30, True)], [(90, False)]], [[(29, False), (30, True), (90, False)], []]
    said = screen("screen-new no", 1.0)
    report(said == empty, "empty-screen-named-apart", str(said))
    answer, _ = devices_write(60020, {"output": 90}, 1.0)
    report(answer and answer["result"] == "unavailable", "empty-screen-cannot-be-chosen", str(answer))
    said = screen("screen yes")
    report(said == plugged, "plugged-screen-listed", str(said))
    said = screen("screen no")
    report(said == empty, "unplugged-screen-named-apart-again", str(said))
    screen("screen yes")
    screen("default 90")
    said = screen("screen no", 1.0)
    report(said is None, "empty-default-stays", str(said))
    said = screen("default 30")
    report(said == empty, "empty-screen-moves-with-the-default", str(said))
    control("gone 90")
    control("gone 50")
    while out.next(0.5) is not None:
        pass

    # The base system's words for a socket (T2492): the kind and the number of each, for the output in
    # use too, and none for what has a name of its own.
    control("kinds")
    v = devices(out.next())
    said = v and {d["id"]: (d["name"], d["kind"], d["number"]) for d in v["outputs"] + v["inputs"] if 70 <= d["id"] < 90}
    report(said == {
        70: ("Headphones", "headphones", None), 71: ("Line Out", "line-out", None), 72: ("Speakers", "speakers", None),
        73: ("Digital Output", "digital-output", None), 74: ("Digital Input", "digital-input", None),
        75: ("Microphone", "microphone", None), 76: ("Headset Microphone", "headset-microphone", None),
        77: ("Line In", "line-in", None), 78: ("Screen", "screen", None), 79: ("Built-in Audio", "built-in", None),
        80: ("Headphones 2", "headphones", 2), 81: ("Speakers", None, None),
        82: ("DELL U2720Q", None, None), 83: ("DELL U2720Q 2", None, 2),
        84: ("Rear Panel", "a-kind-of-later", None), 85: ("Microphone 3", "microphone", 3),
    }, "kinds-and-numbers", json.dumps(said))
    control("default 80")
    v = output(out.next())
    report(v and (v["name"], v["kind"], v["number"]) == ("Headphones 2", "headphones", 2), "output-kind-and-number", json.dumps(v))
    for n in range(70, 86):
        control(f"gone {n}")
    send(helper, {"watch": []})
    # As the checks below have it: the speakers the default, no input.
    control("gone 60")
    control("default 29")
    while out.next(0.5) is not None:
        pass

    # Changed elsewhere: another output made the default; then the first one back, amplified.
    control("default-headphones")
    v = output(out.next())
    report(v == {"isPresent": True, "name": "Headphones", "kind": None, "number": None, "volume": 1.0, "isMuted": False}, "default-changed", json.dumps(v))
    control("default-back")
    v = output(out.next())
    report(v and v["name"] == "Speakers" and v["isMuted"] is True, "default-back", json.dumps(v))
    # The recording's speakers are at 2.0 by then; the stand-in may write that in the same line
    # as the default's change or in a later one.
    lines = [v]
    while (line := out.next(0.5)) is not None:
        lines.append(output(line))
    report(lines[-1] and lines[-1]["volume"] == 2.0, "amplified-above-1", json.dumps(lines[-1:]))

    # A refusal: the tool's own words, without the server's log lines; the value stays the one
    # read back.
    flag("refuse", True)
    send(helper, {"write": "sound.output", "id": 3, "value": {"volume": 0.5}})
    answer = out.next()
    report(answer == {"result": "refused", "detail": "Object '29' not found", "source": "sound.output", "write": 3},
           "refused-in-its-words", json.dumps(answer))
    report(out.next(0.5) is None, "refusal-changes-no-value")
    flag("refuse", False)

    # Values checked before any tool is run.
    calls = len(open(os.path.join(state, "wpctl.log")).read().splitlines())
    for n, value in enumerate([{"volume": 1.5}, {"volume": "0.5; true"}, {"isMuted": "yes"}, {"volume": 0.5, "isMuted": True}], start=10):
        send(helper, {"write": "sound.output", "id": n, "value": value})
    answers = [out.next() for _ in range(4)]
    report(all(a and a["result"] == "invalid" for a in answers)
           and len(open(os.path.join(state, "wpctl.log")).read().splitlines()) == calls, "invalid-never-reaches-the-tool",
           json.dumps([a and a["result"] for a in answers]))

    # Writes while one runs: they wait in the order they came, and a later write replaces only an
    # earlier one of its own kind. A mute between two volume changes is not lost.
    flag("slow", True)
    calls = len(open(os.path.join(state, "wpctl.log")).read().splitlines())
    for n, value in [(40, {"volume": 0.6}), (41, {"isMuted": False}), (42, {"volume": 0.7}), (43, {"volume": 0.8})]:
        send(helper, {"write": "sound.output", "id": n, "value": value})
    results, end = {}, time.monotonic() + 5
    while len(results) < 4 and (line := out.next(max(0.0, end - time.monotonic()))) is not None:
        if "write" in line:
            results[line["write"]] = line["result"]
    ran = open(os.path.join(state, "wpctl.log")).read().splitlines()[calls:]
    report(results == {40: "done", 41: "done", 42: "superseded", 43: "done"}
           and ran == ["set-volume 29 " + figure(0.6), "set-mute 29 0", "set-volume 29 " + figure(0.8)], "writes-wait-by-kind",
           f"{results}, wpctl {ran}")
    flag("slow", False)
    while out.next(0.3) is not None:
        pass

    # A tool that does not answer: ended and reaped past its bound, answered unknown in those
    # words, and the write behind it goes on. Twice: a tool that keeps its error output open, and
    # one that has closed it (only its process then says it has not ended).
    for kind, first_id in (("hang", 50), ("hang-closed", 52)):
        hung_file = os.path.join(state, "hung")
        if os.path.exists(hung_file):
            os.remove(hung_file)
        flag(kind, True)
        t = time.monotonic()
        send(helper, {"write": "sound.output", "id": first_id, "value": {"volume": 0.6}})
        end = time.monotonic() + 3
        while not os.path.exists(hung_file) and time.monotonic() < end:
            time.sleep(0.01)
        flag(kind, False)
        send(helper, {"write": "sound.output", "id": first_id + 1, "value": {"isMuted": False}})
        results, end = {}, time.monotonic() + 6
        while len(results) < 2 and (line := out.next(max(0.0, end - time.monotonic()))) is not None:
            if "write" in line:
                results[line["write"]] = (line, round(time.monotonic() - t, 1))
        hung = int(open(hung_file).read()) if os.path.exists(hung_file) else None
        # Ended and reaped: no such process left, not even a zombie.
        is_gone = hung is not None and not os.path.exists(f"/proc/{hung}")
        first = results.get(first_id, ({}, None))
        report(first[0].get("result") == "unknown" and "did not answer" in first[0].get("detail", "")
               and 1.9 <= (first[1] or 0) <= 3.0 and results.get(first_id + 1, ({},))[0].get("result") == "done" and is_gone,
               f"a-tool-that-does-not-answer{'-with-its-output-closed' if kind == 'hang-closed' else ''}",
               f"{results}, the hung tool gone: {is_gone}")
        while out.next(0.3) is not None:
            pass

    # A malformed object and an oversized one: skipped, and the helper reads on.
    control("garbage")
    report(out.next(1.0) is None and helper.poll() is None, "garbage-skipped")

    # At rest: no line, and not one wakeup of the helper's threads in 10 seconds.
    time.sleep(1.0)
    before = switches(helper.pid)
    line = out.next(10.0)
    after = switches(helper.pid)
    woke = {t: after[t] - before[t] for t in before if t in after and after[t] != before[t]}
    report(line is None and not woke and set(before) == set(after), "rest-0-wakeups",
           f"{len(before)} threads, {sum(woke.values())} wakeups in 10 s" + (f" (by thread {woke})" if woke else ""))
    with open(f"/proc/{helper.pid}/status") as f:
        status = dict(l.split(":", 1) for l in f if ":" in l)
    print(f"INFO sound.helper-memory: resident {status['VmRSS'].strip()}, anonymous {status['RssAnon'].strip()}", flush=True)

    # A server made to hold many objects: 400 clients of 100 KB and 300 more nodes. Only what the
    # source reads is kept, so the helper's memory hardly moves; past the cap, a default output
    # that was not kept is unknown, not absent.
    anon = lambda: int(dict(l.split(":", 1) for l in open(f"/proc/{helper.pid}/status") if ":" in l)["RssAnon"].split()[0])
    before_flood = anon()
    control("flood")
    report(out.next(2.0) is None, "flood-changes-no-value")
    grown = anon() - before_flood
    report(grown < 4096, "flood-kept-small", f"anonymous {before_flood} kB, then {before_flood + grown} kB after 40 MB of objects")
    control("default-flood")
    line = out.next()
    report(line == {"source": "sound.output", "state": "unknown"}, "past-the-cap-unknown", json.dumps(line))
    control("default-back")
    v = output(out.next())
    report(v and v["name"] == "Speakers", "past-the-cap-a-kept-default", json.dumps(v))

    # The session manager goes: no default is known, so no service; it comes back: read again.
    control("wireplumber-gone")
    line = out.next()
    report(line == {"source": "sound.output", "state": "noService"}, "session-manager-gone", json.dumps(line))
    send(helper, {"write": "sound.output", "id": 20, "value": {"volume": 0.4}})
    answer = out.next()
    report(answer and answer["result"] == "unavailable", "write-with-no-output", json.dumps(answer))
    control("wireplumber-back")
    v = output(out.next())
    report(v and v["isPresent"] and v["name"] == "Speakers", "session-manager-back", json.dumps(v))

    # The server goes: no service, and the monitor is started again after a pause.
    flag("no-server", True)
    control("exit", wait=False)
    line = out.next()
    report(line == {"source": "sound.output", "state": "noService"}, "server-gone", json.dumps(line))
    send(helper, {"watch": ["sound.devices"]})
    line = out.next(1.0)
    report(line == {"source": "sound.devices", "state": "noService"}, "devices-with-no-server", json.dumps(line))
    send(helper, {"watch": []})
    time.sleep(1.5)
    report(starts() >= 2 and out.next(0.5) is None, "monitor-started-again", f"{starts()} starts, the server still away")
    flag("no-server", False)
    v = output(out.next(4.0))
    report(v and v["name"] == "Speakers" and v["volume"] == 1.0, "server-back", json.dumps(v))

    # A USB card whose control reaches over 45 dB (standin/cards/card-7.json): the same gain is another
    # position there, and a position written is another figure for the tool.
    control("usb")
    v, end = None, time.monotonic() + 5
    while (not v or v["name"] != "USB Speakers") and time.monotonic() < end and (line := out.next()):
        v = output(line)
    report(v and v["volume"] == 0.22, "a-short-range-is-read", json.dumps(v))
    send(helper, {"write": "sound.output", "id": 21, "value": {"volume": 0.25}})
    while (line := out.next()) and line.get("write") != 21:
        pass
    log = open(os.path.join(state, "wpctl.log")).read().splitlines()
    report(log[-1:] == ["set-volume 91 0.421697"], "a-short-range-is-written", str(log[-1:]))
    while out.next(0.3) is not None:
        pass

    # The input closed: the helper and its monitor end. (Its own: levels.py, beside this one, has a
    # monitor from the same stand-in.)
    monitors = subprocess.run(["pgrep", "-P", str(helper.pid), "-f", os.path.join(tools, "pw-dump")], capture_output=True, text=True).stdout.split()
    helper.stdin.close()
    code = helper.wait(3)
    time.sleep(0.3)
    running = subprocess.run(["pgrep", "-f", os.path.join(tools, "pw-dump")], capture_output=True, text=True).stdout.split()
    left = [pid for pid in monitors if pid in running]
    report(code == 0 and monitors and not left, "ends-with-its-monitor", f"exit {code}, monitors {monitors} then {left}")

    # No tool at all: no service, never started again, and a write is unavailable.
    empty = tempfile.mkdtemp(prefix="t570-notools-")
    h = subprocess.Popen([HELPER, "sound"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=dict(env, KIT_SYSTEM_TOOLS=empty))
    o = Lines(h)
    first, line = o.next(), o.next()
    send(h, {"write": "sound.output", "id": 30, "value": {"volume": 0.4}})
    answer = o.next()
    report(line == {"source": "sound.output", "state": "noService"} and answer and answer["result"] == "unavailable"
           and o.next(1.5) is None, "no-tool", f"{line} {answer}")
    h.stdin.close(); h.wait(3)
    shutil.rmtree(empty, ignore_errors=True)
finally:
    if helper.poll() is None:
        helper.kill()
    subprocess.run(["pkill", "-f", os.path.join(tools, "pw-dump")])
    shutil.rmtree(state, ignore_errors=True)

sys.exit(1 if failed else 0)
