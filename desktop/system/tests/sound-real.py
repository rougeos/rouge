"""The sound family against the real sound server (sound-real.sh sets it up). Not a stage.

    python3 sound-real.py KIT_SYSTEM
"""
import json, math, os, select, struct, subprocess, sys, tempfile, time, wave

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
from threads import switches  # noqa: E402
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "standin"))
from curve import figure  # noqa: E402

HELPER = sys.argv[1]
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} sound-real.{name}{': ' + detail if detail else ''}", flush=True)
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

    def until(self, predicate, timeout=5.0):
        end = time.monotonic() + timeout
        while (left := end - time.monotonic()) > 0:
            line = self.next(left)
            if line is None:
                return None
            if predicate(line):
                return line
        return None

    def both(self, first, second, timeout=5.0):
        """A write's answer and the value read back come in either order: the server's change can
        reach the monitor before the tool has exited."""
        end, found = time.monotonic() + timeout, [None, None]
        while None in found and (left := end - time.monotonic()) > 0:
            line = self.next(left)
            if line is None:
                break
            for i, predicate in enumerate((first, second)):
                if found[i] is None and predicate(line):
                    found[i] = line
        return found


def children(pid):
    with open(f"/proc/{pid}/task/{pid}/children") as f:
        return [int(k) for k in f.read().split()]


def start(cmd):
    return subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def value(line):
    return line and line.get("state") == "value" and line["value"]


def is_value(pred):
    return lambda l: bool(value(l)) and pred(l["value"])


def no_service(l):
    return l.get("state") == "noService"


def wpctl(*args):
    return subprocess.run(["wpctl", *args], capture_output=True, text=True)


TONE = os.path.join(tempfile.mkdtemp(), "tone.wav")
with wave.open(TONE, "wb") as w:
    w.setnchannels(2); w.setsampwidth(2); w.setframerate(48000)
    w.writeframes(b"".join(struct.pack("<hh", *[int(16000 * math.sin(2 * math.pi * 440 * i / 48000))] * 2)
                           for i in range(48000)) * 60)


def heard(timeout=5.0):
    """The band of 440 Hz (the third of five) reading near the top."""
    return out.until(lambda l: l.get("source") == "sound.levels.5" and bool(value(l)) and l["value"]["bands"][2] >= 0.8, timeout)


def node_id(name):
    for o in json.loads(subprocess.run(["pw-dump", "--no-colors"], capture_output=True, text=True).stdout or "[]"):
        if o.get("info") and (o["info"].get("props") or {}).get("node.name") == name:
            return str(o["id"])


def recorder():
    # A child is listed under the thread that started it.
    for task in os.listdir(f"/proc/{helper.pid}/task"):
        with open(f"/proc/{helper.pid}/task/{task}/children") as f:
            for pid in map(int, f.read().split()):
                with open(f"/proc/{pid}/comm") as c:
                    if c.read().strip() in ("pw-record", "pw-cat"):
                        return pid


pipewire = start(["pipewire"]); time.sleep(1)
wireplumber = start(["wireplumber"]); time.sleep(3)
helper = subprocess.Popen([HELPER, "sound"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
out = Lines(helper)


def send(obj):
    helper.stdin.write((json.dumps(obj) + "\n").encode()); helper.stdin.flush()


try:
    first = out.next()
    report(first == {"protocol": 1, "family": "sound"}, "first-line", json.dumps(first))
    line = out.until(lambda l: True)
    report(value(line) and line["value"]["name"] == "Speakers" and line["value"]["isPresent"], "value", json.dumps(line))

    # (A null output is no sound card: the positions are macOS's curve, the tool's figures are not them.)
    wpctl("set-volume", "@DEFAULT_AUDIO_SINK@", figure(0.3))
    line = out.until(is_value(lambda v: v["volume"] == 0.3))
    report(line is not None, "changed-elsewhere", json.dumps(line))

    send({"write": "sound.output", "id": 1, "value": {"volume": 0.55}})
    answer, line = out.both(lambda l: "write" in l, is_value(lambda v: v["volume"] == 0.55))
    shown = wpctl("get-volume", "@DEFAULT_AUDIO_SINK@").stdout.strip()
    report(answer and answer["result"] == "done" and line is not None and shown.startswith(f"Volume: {float(figure(0.55)):.2f}"), "set-volume",
           f"{answer}, wpctl says {shown!r}")
    send({"write": "sound.output", "id": 2, "value": {"isMuted": True}})
    answer, line = out.both(lambda l: "write" in l, is_value(lambda v: v["isMuted"] is True))
    report(answer and answer["result"] == "done" and line is not None, "set-mute", json.dumps(line))

    # How long the session manager's tool takes to set a value, run as the helper runs it: what
    # the helper's bound on it (2 s) is measured against.
    times = []
    for i in range(20):
        t = time.monotonic()
        wpctl("set-volume", "@DEFAULT_AUDIO_SINK@", "0.55" if i % 2 else "0.5")
        times.append((time.monotonic() - t) * 1000)
    times.sort()
    print(f"INFO sound-real.tool-time: wpctl set-volume, 20 runs: {times[0]:.0f} ms at least, {times[10]:.0f} ms the median, "
          f"{times[-1]:.0f} ms at most", flush=True)
    wpctl("set-volume", "@DEFAULT_AUDIO_SINK@", "0.55")
    while out.next(0.5) is not None:
        pass
    objects = sum(1 for o in json.loads(subprocess.run(["pw-dump", "--no-colors"], capture_output=True, text=True).stdout or "[]"))
    print(f"INFO sound-real.server-size: {objects} objects", flush=True)

    # At rest: the helper and its monitor, 10 s.
    time.sleep(1.0)
    monitor = children(helper.pid)
    pids = [helper.pid] + monitor
    before = {p: switches(p) for p in pids}
    line = out.next(10.0)
    after = {p: switches(p) for p in pids}
    woke = {p: sum(after[p][t] - before[p][t] for t in before[p] if t in after[p]) for p in pids}
    report(line is None and len(monitor) == 1 and all(n == 0 for n in woke.values()), "rest-0-wakeups",
           f"helper {woke[helper.pid]} ({len(after[helper.pid])} threads), monitor {[woke[m] for m in monitor]}")
    for p, name in zip(pids, ["helper", "monitor"]):
        with open(f"/proc/{p}/status") as f:
            status = dict(l.split(":", 1) for l in f if ":" in l)
        print(f"INFO sound-real.{name}-memory: resident {status['VmRSS'].strip()}, anonymous {status['RssAnon'].strip()}", flush=True)

    # What the output plays (sound.levels), with the real recording tool.
    send({"write": "sound.output", "id": 3, "value": {"isMuted": False}})
    out.until(lambda l: "write" in l)
    send({"watch": ["sound.levels.5"]})
    time.sleep(1.0)
    while out.next(0.5) is not None:
        pass
    record = recorder()
    before = record and switches(record)
    line = out.next(3.0)
    after = record and switches(record)
    woke = sum(after[t] - before[t] for t in before if t in after) if record else None
    report(record is not None and line is None and woke == 0, "levels-rest-with-nothing-playing", f"{woke} wakeups of the tool in 3 s, {line}")
    player = start(["pw-play", TONE])
    line = heard()
    # The start of a tone is a click in every band: what it settles at is what counts. A steady
    # tone writes no further lines.
    while (more := out.next(1.0)) is not None:
        line = more
    bands = line["value"]["bands"] if line else [1] * 5
    report(bands[2] >= 0.9 and bands[0] < 0.5 and bands[4] < 0.5, "levels-heard", json.dumps(line))
    wpctl("set-default", node_id("spare-out-1"))
    player.kill(); player.wait()
    time.sleep(1.0)
    while out.next(0.5) is not None:
        pass
    player = start(["pw-play", "--target", node_id("spare-out-1"), TONE])
    line = heard()
    report(line is not None and recorder() == record, "levels-follow-the-default", json.dumps(line))
    wpctl("set-default", node_id("null-speakers"))
    player.kill(); player.wait()
    # The session manager saves the default a little after it is set; restarted sooner, it comes
    # back with the spare output, and the checks of the output below look for the speakers.
    time.sleep(3.0)

    wireplumber.terminate(); wireplumber.wait(5)
    wireplumber = start(["wireplumber"]); time.sleep(3)
    player = start(["pw-play", TONE])
    line = heard()
    report(line is not None, "levels-after-the-session-manager-restarts", json.dumps(line))
    player.kill(); player.wait()
    time.sleep(1.0)
    while out.next(0.5) is not None:
        pass

    # A choice of output and of input: the devices listed, one of each chosen through the helper,
    # and both still chosen once the server and the session manager have started again.
    def chosen(l):
        v = l.get("source") == "sound.devices" and value(l)
        return v and [[d["name"] for d in v[k] if d["isDefault"]] for k in ("outputs", "inputs")]

    def device(l, kind, name):
        return next((d["id"] for d in l["value"][kind] if d["name"] == name), None)

    # A watch replaces the one before: what the output plays stays watched, for the checks below.
    send({"watch": ["sound.levels.5", "sound.devices"]})
    line = out.until(lambda l: l.get("source") == "sound.devices" and bool(value(l)))
    names = line and [sorted(d["name"] for d in line["value"][k]) for k in ("outputs", "inputs")]
    report(names == [sorted(["Speakers"] + [f"Spare {i}" for i in range(1, 9)]), sorted(f"Spare input {i}" for i in range(1, 9))],
           "devices", json.dumps(names))
    want = [["Spare 3"], ["Spare input 5"]]
    send({"write": "sound.devices", "id": 4, "value": {"output": device(line, "outputs", "Spare 3")}})
    send({"write": "sound.devices", "id": 5, "value": {"input": device(line, "inputs", "Spare input 5")}})
    line = out.until(lambda l: chosen(l) == want)
    report(line is not None, "choose-output-and-input", json.dumps(chosen(line) if line else None))
    # Saved a little after it is set.
    time.sleep(3.0)
    saved = os.path.join(os.environ["XDG_STATE_HOME"], "wireplumber", "default-nodes")
    kept = open(saved).read() if os.path.exists(saved) else ""
    report("spare-out-3" in kept and "spare-in-5" in kept, "choice-saved", repr(kept[:300]))
    wireplumber.terminate(); wireplumber.wait(5)
    pipewire.terminate(); pipewire.wait(5)
    out.until(lambda l: l.get("source") == "sound.devices" and no_service(l))
    pipewire = start(["pipewire"]); time.sleep(1)
    wireplumber = start(["wireplumber"])
    line = out.until(lambda l: chosen(l) == want, 15.0)
    report(line is not None, "choice-holds-over-a-restart", json.dumps(chosen(line) if line else None))
    # Back to the speakers, for the checks below.
    time.sleep(1.0)
    wpctl("set-default", node_id("null-speakers"))
    time.sleep(3.0)
    send({"watch": ["sound.levels.5"]})
    while out.next(0.5) is not None:
        pass

    wireplumber.terminate(); wireplumber.wait(5)
    line = out.until(no_service)
    report(line is not None, "session-manager-gone", json.dumps(line))
    wireplumber = start(["wireplumber"])
    # A session manager that has just started may say for a moment that there is no output.
    line = out.until(is_value(lambda v: v.get("name") == "Speakers"), 8.0)
    report(line is not None, "session-manager-back", json.dumps(line))

    pipewire.terminate(); pipewire.wait(5)
    line = out.until(no_service)
    report(line is not None, "server-gone", json.dumps(line))
    try:
        wireplumber.wait(5)
    except subprocess.TimeoutExpired:
        wireplumber.kill(); wireplumber.wait()
    pipewire = start(["pipewire"]); time.sleep(1)
    wireplumber = start(["wireplumber"])
    line = out.until(is_value(lambda v: v.get("name") == "Speakers"), 12.0)
    report(line is not None, "server-back", json.dumps(line))
    time.sleep(1.0)
    player = start(["pw-play", TONE])
    line = heard(20.0)
    report(line is not None, "levels-after-the-server-restarts", json.dumps(line))
    player.kill(); player.wait()
    send({"watch": []})
    time.sleep(0.5)
    report(recorder() is None, "levels-unwatched-ends-the-tool")

    helper.stdin.close()
    report(helper.wait(3) == 0, "ends-with-its-input")
finally:
    for p in (helper, wireplumber, pipewire):
        if p.poll() is None:
            p.kill()

sys.exit(1 if failed else 0)
