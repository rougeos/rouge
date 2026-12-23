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


def wakeups(pid):
    out = {}
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{tid}/status") as f:
                fields = dict(l.split(":", 1) for l in f if ":" in l)
            out[tid] = int(fields["voluntary_ctxt_switches"]) + int(fields["nonvoluntary_ctxt_switches"])
        except FileNotFoundError:
            pass
    return out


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
    report(v == {"isPresent": True, "name": "Speakers", "volume": 1.0, "isMuted": False}, "value", json.dumps(v))

    # A write: the tool is called with the output's id and the value, and the value shown is the
    # one read back from the monitor.
    send(helper, {"write": "sound.output", "id": 1, "value": {"volume": 0.4}})
    answer, v = out.write(1)
    log = open(os.path.join(state, "wpctl.log")).read().splitlines()
    report(answer == {"result": "done", "source": "sound.output", "write": 1} and log[-1:] == ["set-volume 29 0.400"],
           "set-volume", f"{answer}, wpctl {log[-1:]}")
    report(v and v["volume"] == 0.4, "volume-read-back", json.dumps(v))
    send(helper, {"write": "sound.output", "id": 2, "value": {"isMuted": True}})
    answer, v = out.write(2)
    answer = answer or {}
    report(answer.get("result") == "done" and v and v["isMuted"] is True and v["volume"] == 0.4, "set-mute", json.dumps(v))

    # Changed elsewhere: another output made the default; then the first one back, amplified.
    control("default-headphones")
    v = output(out.next())
    report(v == {"isPresent": True, "name": "Headphones", "volume": 1.0, "isMuted": False}, "default-changed", json.dumps(v))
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
           and ran == ["set-volume 29 0.600", "set-mute 29 0", "set-volume 29 0.800"], "writes-wait-by-kind",
           f"{results}, wpctl {ran}")
    flag("slow", False)
    while out.next(0.3) is not None:
        pass

    # A tool that does not answer: ended and reaped past its bound, answered unavailable in those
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
        report(first[0].get("result") == "unavailable" and "did not answer" in first[0].get("detail", "")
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
    before = wakeups(helper.pid)
    line = out.next(10.0)
    after = wakeups(helper.pid)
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
    time.sleep(1.5)
    report(starts() >= 2 and out.next(0.5) is None, "monitor-started-again", f"{starts()} starts, the server still away")
    flag("no-server", False)
    v = output(out.next(4.0))
    report(v and v["name"] == "Speakers" and v["volume"] == 1.0, "server-back", json.dumps(v))

    # The input closed: the helper and its monitor end.
    monitors = subprocess.run(["pgrep", "-f", os.path.join(tools, "pw-dump")], capture_output=True, text=True).stdout.split()
    helper.stdin.close()
    code = helper.wait(3)
    time.sleep(0.3)
    left = subprocess.run(["pgrep", "-f", os.path.join(tools, "pw-dump")], capture_output=True, text=True).stdout.split()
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
