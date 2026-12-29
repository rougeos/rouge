"""The helper's `sound.levels` against stand-ins for the sound server's tools (T1614), with
sounds made here.

    python3 tests/levels.py TARGET_DIR

Prints one PASS or FAIL line a check; exits non-zero on any FAIL.
"""
import json, os, select, shutil, subprocess, sys, tempfile, time

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, "..", "..", "..", "kit", "tests", "lib"))
from threads import switches  # noqa: E402

HELPER = os.path.join(sys.argv[1], "kit-system")
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} levels.{name}{': ' + str(detail) if detail != '' else ''}", flush=True)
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

    def bands(self, seconds, source="sound.levels.5"):
        """The levels written in the next `seconds`, each with when it came."""
        end, got = time.monotonic() + seconds, []
        while (left := end - time.monotonic()) > 0:
            line = self.next(left)
            if line and line.get("source") == source and line.get("state") == "value":
                got.append((time.monotonic(), line["value"]["bands"]))
        return got


state = tempfile.mkdtemp(prefix="t1614-levels-")
tools = os.path.join(here, "standin")
os.mkfifo(os.path.join(state, "control"))
env = dict(os.environ, FAKE_SOUND=state, KIT_SYSTEM_TOOLS=tools, MALLOC_ARENA_MAX="2")


def mode(text):
    with open(os.path.join(state, "record.new"), "w") as f:
        f.write(text + "\n")
    os.replace(os.path.join(state, "record.new"), os.path.join(state, "record"))


def control(name):
    with open(os.path.join(state, "control"), "w") as f:
        f.write(name + "\n")


def starts():
    path = os.path.join(state, "record.starts")
    return open(path).read().splitlines() if os.path.exists(path) else []


def tool_runs():
    path = os.path.join(state, "record.pid")
    return os.path.exists(path) and os.path.exists(f"/proc/{open(path).read()}")


def wait_for(predicate, seconds):
    end = time.monotonic() + seconds
    while not predicate() and time.monotonic() < end:
        time.sleep(0.01)
    return predicate()


def send(helper, obj):
    helper.stdin.write((json.dumps(obj) + "\n").encode())
    helper.stdin.flush()


def watch(*counts):
    send(helper, {"watch": [f"sound.levels.{n}" for n in counts]})


def last(got):
    return got[-1][1] if got else None


def afresh():
    """Watches again, so that the loudness read as 1 starts over."""
    global held
    watch()
    mode("silence")
    wait_for(lambda: not tool_runs(), 2)
    watch(5)
    held = [0.0] * 5


def sound(text, seconds=1.0):
    """The levels `seconds` after the tool is told to play `text`: the last line, or the one before
    where nothing has changed since."""
    global held
    mode(text)
    held = last(out.bands(seconds)) or held
    return held


errors = open(os.path.join(state, "stderr"), "w+")
mode("silence")
helper = subprocess.Popen([HELPER, "sound"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=errors, env=env)
out = Lines(helper)
held = None
try:
    first, output = out.next(), out.next()
    report(out.next(1.0) is None and not starts(), "no-tool-unwatched", starts())

    watch(5)
    line = out.next()
    report(line == {"source": "sound.levels.5", "state": "value", "value": {"bands": [0.0] * 5}}, "watched-says-zeros", line)
    held = [0.0] * 5
    wait_for(starts, 2)
    wanted = ("--raw --rate 48000 --channels 1 --format f32 --latency 1s -P "
              "{ stream.capture.sink = true node.passive = true node.name = rouge-levels } -")
    report(starts() == [wanted], "starts-the-tool", starts())
    report(out.next(1.0) is None, "silence-says-nothing-more")

    b = sound("tone 80 0.5")
    report(b[0] >= 0.9 and b[4] == 0, "low-tone-moves-the-low-band", b)
    b = sound("tone 6000 0.5", 1.5)
    report(b[4] >= 0.9 and b[0] == 0, "high-tone-moves-the-high-band", b)
    b = sound("silence")
    report(b == [0.0] * 5, "silence-is-none", b)

    # The 6 kHz tone before is still what reads as 1, with its 8 dB of tilt: start over.
    afresh()
    loud = sound("tone 440 0.5", 1.5)
    half = sound("tone 440 0.25", 0.6)
    report(loud[2] >= 0.95 and 0.7 <= half[2] <= 0.9, "half-as-loud-reads-lower", f"{loud[2]} then {half[2]}")

    sound("tone 440 0.5")
    mode("silence")
    t = time.monotonic()
    fall = out.bands(1.0)
    values = [b[2] for _, b in fall]
    took = next((at - t for at, b in fall if b[2] == 0), None)
    # Over 0.4 s of sound: a tenth with each of the 25 lines a second (the next check counts those). By the
    # clock it can only be too long: a tool that stood still for a moment sends what it owes in one go.
    steps = [round(a - b, 2) for a, b in zip([1.0, *values], values)]
    report(len(values) >= 6 and values == sorted(values, reverse=True) and max(steps) <= 0.11 and took and took <= 0.7,
           "falls-over-0.4-s", f"{values}, at nothing after {took and round(took, 2)} s")

    mode("wobble")
    out.bands(0.5)
    n = len(out.bands(2.0))
    report(38 <= n <= 52, "25-a-second", f"{n} lines in 2 s")

    # The data stops, as when nothing plays or the tool hangs: zeros, once, and then rest.
    sound("tone 440 0.5")
    mode("stop")
    got = out.bands(1.0)
    time.sleep(0.5)
    before = switches(helper.pid)
    more = out.bands(3.0)
    after = switches(helper.pid)
    woke = sum(after[t] - before[t] for t in before if t in after)
    report(last(got) == [0.0] * 5 and not more, "no-data-is-zeros-once", f"{last(got)}, then {len(more)} lines")
    report(woke == 0 and set(before) == set(after), "rest-0-wakeups", f"{woke} wakeups in 3 s with the tool silent")

    # Another count beside it, and then alone.
    count = len(starts())
    watch(5, 3)
    mode("tone 80 0.5")
    three = last(out.bands(1.0, "sound.levels.3"))
    watch(3)
    mode("tone 6000 0.5")
    five = out.bands(1.0)
    report(three and len(three) == 3 and three[0] >= 0.9 and len(starts()) == count and len(five) <= 1, "bands-as-asked",
           f"{three}, {len(five)} lines of five after, {len(starts())} starts")

    watch()
    gone = wait_for(lambda: not tool_runs(), 2)
    out.bands(0.2, "sound.levels.3")
    report(gone and out.next(1.5) is None and len(starts()) == count, "unwatched-ends-the-tool", f"gone {gone}, {len(starts())} starts")

    mode("tone 440 0.02")
    watch(5)
    held = [0.0] * 5
    b = last(out.bands(1.5))
    report(b and b[2] >= 0.9, "quiet-music-reads-well", b)

    # The tool ends: zeros, and it is started again after 1 s.
    count = len(starts())
    mode("exit")
    got = out.bands(0.5)
    mode("tone 440 0.5")
    t = time.monotonic()
    back = wait_for(lambda: len(starts()) > count, 3)
    took = time.monotonic() - t
    b = last(out.bands(1.0))
    report(last(got) == [0.0] * 5 and back and 0.3 <= took <= 1.5 and b and b[2] >= 0.9, "a-tool-that-ends-is-started-again",
           f"{last(got)}, started again after {took + 0.5:.1f} s, then {b}")

    # It ends again and again (1 s, 2 s, then 4 s to wait); an output that appears starts it at once.
    out.bands(0.5)
    count = len(starts())
    mode("exit")
    wait_for(lambda: len(starts()) >= count + 2, 6)
    time.sleep(0.5)
    mode("tone 440 0.5")
    count = len(starts())
    control("wireplumber-gone")
    time.sleep(0.3)
    control("wireplumber-back")
    t = time.monotonic()
    report(wait_for(lambda: len(starts()) > count, 1.5), "an-output-that-appears-starts-it", f"after {time.monotonic() - t:.2f} s")
    out.bands(1.0)

    # A flood: the tool is ended, the helper's memory hardly moves, and it goes on.
    anon = lambda: int(dict(l.split(":", 1) for l in open(f"/proc/{helper.pid}/status") if ":" in l)["RssAnon"].split()[0])
    before_flood, count = anon(), len(starts())
    mode("flood")
    ended = wait_for(lambda: not tool_runs(), 3)
    mode("tone 440 0.5")
    grown = anon() - before_flood
    errors.seek(0)
    said = "far faster than sound" in errors.read()
    b = last(out.bands(3.0))
    report(ended and said and grown < 4096 and len(starts()) > count and b and b[2] >= 0.9, "a-flood-ends-the-tool",
           f"ended {ended}, said {said}, {grown} kB more, then {b}")

    helper.stdin.close()
    code = helper.wait(3)
    report(code == 0 and wait_for(lambda: not tool_runs(), 1), "ends-with-its-tool", f"exit {code}")

    # No recording tool: no service.
    only = tempfile.mkdtemp(prefix="t1614-no-record-")
    with open(os.path.join(only, "pw-dump"), "w") as f:
        f.write(f'#!/bin/sh\nexec "{tools}/pw-dump" "$@"\n')
    os.chmod(os.path.join(only, "pw-dump"), 0o755)
    helper = subprocess.Popen([HELPER, "sound"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=dict(env, KIT_SYSTEM_TOOLS=only))
    out = Lines(helper)
    out.next(), out.next()
    watch(5)
    line = out.next()
    report(line == {"source": "sound.levels.5", "state": "noService"} and out.next(1.5) is None, "no-recording-tool", line)
    helper.stdin.close()
    helper.wait(3)
    shutil.rmtree(only, ignore_errors=True)
finally:
    if helper.poll() is None:
        helper.kill()
    subprocess.run(["pkill", "-f", os.path.join(tools, "pw-")])
    shutil.rmtree(state, ignore_errors=True)

sys.exit(1 if failed else 0)
