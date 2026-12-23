"""The helper's player family against stand-in players on a private session bus (T587).

    python3 tests/player.py TARGET_DIR

TARGET_DIR holds kit-system and kit-system-fake-player (cargo's release folder). Prints one PASS or
FAIL line a case, and exits non-zero on any FAIL. The cases: no bus, the bus found with no address
given, no player, one, two (the last to start playing shown), the shown one ending, the writes
(done, pressed on another player, refused in the player's words, one the player cannot do, in order
behind a slow one), a player that never answers (a read and a write, each bounded), text of any
length and with control characters, a flood of changes held to ten lines a second, the cap, and the
helper at rest: no line and no wakeup of any of its threads in 10 seconds.
"""
import json, math, os, select, signal, subprocess, sys, tempfile, time

target = sys.argv[1]
HELPER = os.path.join(target, "kit-system")
FAKE = os.path.join(target, "kit-system-fake-player")
SOURCE = "player.current"
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} player.{name}{': ' + detail if detail else ''}", flush=True)
    failed += not ok


class Lines:
    """A process's output, one line at a time, read from the raw descriptor."""

    def __init__(self, proc):
        self.proc, self.fd, self.buf = proc, proc.stdout.fileno(), b""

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
        return line.decode()

    def json(self, timeout=5.0):
        line = self.next(timeout)
        return None if line is None else json.loads(line)

    def drain(self, quiet=0.3):
        """Every line until none comes for `quiet` seconds."""
        out = []
        while (line := self.json(quiet)) is not None:
            out.append(line)
        return out


def threads_of(pid):
    """Each thread's name and its voluntary and other switches, by thread id."""
    out = {}
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{tid}/status") as f:
                fields = dict(l.split(":", 1) for l in f if ":" in l)
            out[tid] = (fields["Name"].strip(), int(fields["voluntary_ctxt_switches"]), int(fields["nonvoluntary_ctxt_switches"]))
        except FileNotFoundError:
            pass
    return out


state = tempfile.mkdtemp(prefix="t587-player-")
bus_path = os.path.join(state, "bus")
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address=unix:path={bus_path}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
address = f"unix:path={bus_path}"
env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, MALLOC_ARENA_MAX="2")


class Fake:
    """A stand-in player, a process of its own."""

    def __init__(self, name, *args, **change):
        self.name = name
        self.proc = subprocess.Popen([FAKE, name, *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
        self.out = Lines(self.proc)
        assert self.out.next() == "fake-player: ready", f"the stand-in {name} did not start"
        self.calls = []
        if change:
            self.tell(change)

    def tell(self, change, said="fake-player: set"):
        self.proc.stdin.write((json.dumps(change) + "\n").encode())
        self.proc.stdin.flush()
        while (line := self.out.next(15.0)) is not None:
            if line.startswith("fake-player: called "):
                self.calls.append(line.removeprefix("fake-player: called "))
            elif line == said:
                return
        raise AssertionError(f"{self.name} did not say {said!r}")

    def called(self, quiet=0.3):
        while (line := self.out.next(quiet)) is not None:
            if line.startswith("fake-player: called "):
                self.calls.append(line.removeprefix("fake-player: called "))
        calls, self.calls = self.calls, []
        return calls

    def stop(self):
        os.kill(self.proc.pid, signal.SIGSTOP)

    def go_on(self):
        os.kill(self.proc.pid, signal.SIGCONT)

    def quit(self):
        self.go_on()
        self.proc.stdin.write(b"quit\n")
        self.proc.stdin.flush()
        self.proc.wait(5)


def start_helper(extra_env=None, drop=()):
    e = dict(env, **(extra_env or {}))
    for k in drop:
        e.pop(k, None)
    proc = subprocess.Popen([HELPER, "player"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=e)
    return proc, Lines(proc)


def send(proc, obj):
    proc.stdin.write((json.dumps(obj) + "\n").encode())
    proc.stdin.flush()


def value(line):
    return line and line.get("source") == SOURCE and line.get("state") == "value" and line["value"]


def until_value(out, pred, timeout=5.0):
    """The lines until a value for which `pred` holds: (that value, the lines read)."""
    seen, end = [], time.monotonic() + timeout
    while (line := out.json(max(0.0, end - time.monotonic()))) is not None:
        seen.append(line)
        v = value(line)
        if v and pred(v):
            return v, seen
    return None, seen


def write(proc, out, id, action, player, timeout=6.0):
    """A write, and its answer (with the seconds it took); the values seen meanwhile are kept."""
    t = time.monotonic()
    send(proc, {"write": SOURCE, "id": id, "value": {"action": action, "player": player}})
    end = time.monotonic() + timeout
    while (line := out.json(max(0.0, end - time.monotonic()))) is not None:
        if line.get("write") == id:
            return line, round(time.monotonic() - t, 1)
    return None, None


NONE = {"isPresent": False, "player": None, "name": None, "title": None, "artist": None, "state": None,
        "canPlay": False, "canPause": False, "canGoNext": False, "canGoPrevious": False}

try:
    # No bus: no service, and a write has nowhere to go.
    helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={state}/none"})
    first, line = out.json(), out.json()
    report(first == {"family": "player", "protocol": 1} and line == {"source": SOURCE, "state": "noService"},
           "no-bus", json.dumps(line))
    send(helper, {"write": SOURCE, "id": 1, "value": {"action": "play", "player": 1}})
    line = out.json()
    report(line == {"source": SOURCE, "write": 1, "result": "unavailable"}, "no-bus-write", json.dumps(line))
    helper.stdin.close(); helper.wait(2)

    # No address given: the bus in the session's runtime folder, as zbus finds it.
    helper, out = start_helper({"XDG_RUNTIME_DIR": state}, drop=("DBUS_SESSION_BUS_ADDRESS",))
    out.json()
    line = out.json()
    report(value(line) == NONE, "no-address-the-runtime-folders-bus", json.dumps(line))
    helper.stdin.close(); helper.wait(2)

    # The bus, no player.
    helper, out = start_helper()
    first, line = out.json(), out.json()
    report(first == {"family": "player", "protocol": 1} and value(line) == NONE, "no-player", json.dumps(line))

    # One player, read whole when it comes.
    alpha = Fake("alpha", status="Paused", title="Song", artist=["One", "Two"], identity="Alpha")
    v, _ = until_value(out, lambda v: v["isPresent"] and v["title"] == "Song" and v["name"] == "Alpha")
    report(v == {"isPresent": True, "player": v and v["player"], "name": "Alpha", "title": "Song", "artist": "One, Two",
                 "state": "paused", "canPlay": True, "canPause": True, "canGoNext": True, "canGoPrevious": True},
           "one-player", json.dumps(v))
    alpha_id = v and v["player"]

    # A second: shown once it starts playing (the last to start), and the first again when it does.
    beta = Fake("beta", status="Stopped", title="Other", identity="Beta")
    out.drain()
    beta.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["name"] == "Beta")
    report(v and v["state"] == "playing", "the-last-to-start-playing", json.dumps(v))
    beta_id = v and v["player"]
    alpha.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["name"] == "Alpha")
    report(v and v["state"] == "playing" and v["player"] == alpha_id, "the-last-to-start-playing-again", json.dumps(v))

    # The shown one ends: the one before it is shown.
    alpha.quit()
    v, _ = until_value(out, lambda v: v["name"] == "Beta")
    report(v and v["player"] == beta_id, "the-shown-one-ends", json.dumps(v))
    out.drain()

    # Writes: done, and the value read back.
    a, _ = write(helper, out, 10, "pause", beta_id)
    v, _ = until_value(out, lambda v: v["state"] == "paused")
    report(a == {"source": SOURCE, "write": 10, "result": "done"} and v and beta.called() == ["Pause"], "write-pause",
           json.dumps(a))
    a, _ = write(helper, out, 11, "next", beta_id)
    v, _ = until_value(out, lambda v: v["title"] == "next 1")
    report(a and a["result"] == "done" and v is not None, "write-next", json.dumps(a))
    out.drain(); beta.called()

    # A write pressed on another player: superseded, and nobody is called.
    a, _ = write(helper, out, 12, "play", beta_id + 100)
    report(a == {"source": SOURCE, "write": 12, "result": "superseded"} and beta.called() == [], "pressed-on-another-player",
           json.dumps(a))

    # Refused in the player's words; and one the player says it cannot do, refused with no call.
    beta.tell({"refuse": "Not on this track"})
    a, _ = write(helper, out, 13, "play", beta_id)
    report(a and a["result"] == "refused" and a.get("detail") == "Not on this track", "refused-in-the-players-words",
           json.dumps(a))
    beta.tell({"refuse": None, "canGoNext": False})
    beta.called(); out.drain()
    a, _ = write(helper, out, 14, "next", beta_id)
    report(a and a["result"] == "refused" and "cannot go to the next" in a.get("detail", "") and beta.called() == [],
           "what-the-player-cannot-do", json.dumps(a))
    beta.tell({"canGoNext": True})
    out.drain()

    # In order behind a slow call: a waiting pause is replaced by a play, the skips count.
    beta.stop()
    send(helper, {"write": SOURCE, "id": 20, "value": {"action": "next", "player": beta_id}})
    time.sleep(0.2)
    for id, action in ((21, "pause"), (22, "play"), (23, "next"), (24, "next")):
        send(helper, {"write": SOURCE, "id": id, "value": {"action": action, "player": beta_id}})
    time.sleep(0.5)
    beta.go_on()
    answers, end = {}, time.monotonic() + 6
    while len(answers) < 5 and (line := out.json(max(0.0, end - time.monotonic()))) is not None:
        if "write" in line:
            answers[line["write"]] = line["result"]
    calls = beta.called(0.5)
    report(answers == {20: "done", 21: "superseded", 22: "done", 23: "done", 24: "done"}
           and calls == ["Next", "Play", "Next", "Next"], "writes-wait-in-order", f"{answers}, the player called {calls}")
    out.drain()

    # A player that never answers a call: unavailable after the bound, and the next write goes on.
    beta.stop()
    a, took = write(helper, out, 30, "pause", beta_id)
    report(a and a["result"] == "unavailable" and "did not answer" in a.get("detail", "") and took and 1.9 <= took <= 3.0,
           "a-call-that-is-not-answered", f"{json.dumps(a)} in {took} s")
    beta.go_on()
    beta.called(); out.drain()
    a, _ = write(helper, out, 31, "play", beta_id)
    report(a and a["result"] == "done", "the-next-write-goes-on", json.dumps(a))
    until_value(out, lambda v: v["state"] == "playing")
    beta.tell({"status": "Paused"})
    out.drain(); beta.called()

    # A player that never answers its read: left out, and the value is unknown while none plays;
    # read again when it says something.
    gamma = Fake("gamma", "--hold")
    line = out.json(4.0)
    report(line == {"source": SOURCE, "state": "unknown"}, "a-read-that-is-not-answered-is-unknown", json.dumps(line))
    time.sleep(2.5)
    gamma.tell({"hold": False, "status": "Paused", "title": "Third"})
    v, seen = until_value(out, lambda v: v["isPresent"])
    report(v and v["name"] == "Beta", "read-again-when-it-speaks", json.dumps(seen[-1:]))
    gamma.quit()
    out.drain()

    # Text of any length, cut; control characters become a space or go; nothing left is null. (No
    # NUL: the bus refuses a string that holds one, and ends the connection that sent it.)
    beta.tell({"title": "x" * 10_000, "artist": ["\u202e\u2066"], "identity": "B\u0001e\nt\u0085a\u2028!"})
    v, _ = until_value(out, lambda v: v["title"] and v["title"].startswith("x") and v["name"] != "Beta")
    report(v and len(v["title"]) == 256 and v["artist"] is None and v["name"] == "B e t a !", "text-cut-and-cleaned",
           json.dumps({k: (v[k][:20] + f"... ({len(v[k])})" if k == "title" else v[k]) for k in ("title", "artist", "name")} if v else None))
    beta.tell({"title": "a\u202eb\u200fc\u2069", "identity": "Beta"})
    v, _ = until_value(out, lambda v: v["title"] and v["title"].startswith("a"))
    report(v and v["title"] == "abc", "bidirectional-controls-go", json.dumps(v and v["title"]))
    out.drain()

    # A flood of changes: at most ten lines a second, the last value winning. (The most allows the
    # first line at once and the last held one after the flood's end; without the hold it would be
    # a thousand.)
    t = time.monotonic()
    beta.tell({"flood": 1000}, said="fake-player: flooded")
    took = time.monotonic() - t
    lines = out.drain(0.5)
    titles = [value(l)["title"] for l in lines if value(l)]
    most = math.ceil((took + 0.1) / 0.1) + 1
    report(0 < len(titles) <= most and titles[-1] == "flood 999", "a-flood-is-held",
           f"1000 changes in {took:.1f} s, {len(titles)} lines (at most {most}), the last {titles[-1:] }")

    # A change after a quiet time shows at once (the first is never held); one right after a line
    # is held, and shows within the gap.
    time.sleep(0.5)
    t = time.monotonic()
    beta.tell({"title": "at once"})
    v, _ = until_value(out, lambda v: v["title"] == "at once")
    took = time.monotonic() - t
    report(v and took <= 0.05, "a-change-after-quiet-shows-at-once", f"{took * 1000:.0f} ms")
    beta.tell({"title": "held"})
    until_value(out, lambda v: v["title"] == "held")
    t = time.monotonic()
    beta.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["state"] == "playing")
    took = time.monotonic() - t
    report(v and took <= 0.3, "a-held-change-shows-within-the-gap", f"{took * 1000:.0f} ms")
    beta.tell({"status": "Paused"})
    out.drain()

    # The cap: past 32 players a newcomer is not read; while one is not kept and none plays, the
    # value is unknown.
    # With beta, 33: the last to come is not kept.
    many = [Fake(f"p{i:02}") for i in range(32)]
    v, seen = until_value(out, lambda v: False, timeout=3.0)
    report(seen and seen[-1] == {"source": SOURCE, "state": "unknown"}, "past-the-cap-unknown", json.dumps(seen[-1:]))
    many[-1].quit()
    many = many[:-1]
    line = out.json(3.0)
    report(value(line) and value(line)["name"] == "Beta", "under-the-cap-again", json.dumps(line))
    for f in many:
        f.quit()
    out.drain(1.0)

    # At rest: two players, nothing changing. No line, and no wakeup of any of the helper's threads.
    delta = Fake("delta", status="Paused", title="Fourth")
    out.drain(1.0)
    before = threads_of(helper.pid)
    time.sleep(10)
    after = threads_of(helper.pid)
    woke = {t: sum(after[t][1:]) - sum(before[t][1:]) for t in before if t in after}
    detail = [f"{before[t][0]} {before[t][1]}->{after[t][1]}" for t, n in woke.items() if n]
    lines_at_rest = out.drain(0.1)
    report(sum(woke.values()) == 0 and not lines_at_rest, "rest-0-wakeups",
           f"{sum(woke.values())} wakeups ({len(after)} threads){': ' + ', '.join(detail) if detail else ''}"
           + (f"; lines {lines_at_rest}" if lines_at_rest else ""))
    def memory(pid):
        with open(f"/proc/{pid}/status") as f:
            status = dict(l.split(":", 1) for l in f if ":" in l)
        return f"resident {status['VmRSS'].strip()}, anonymous {status['RssAnon'].strip()}, threads {status['Threads'].strip()}"
    print(f"INFO player.helper-memory: after the cases, {memory(helper.pid)}", flush=True)
    fresh, fresh_out = start_helper()
    fresh_out.json(); fresh_out.json()
    time.sleep(1)
    print(f"INFO player.helper-memory: a helper started with two players there, {memory(fresh.pid)}", flush=True)
    fresh.stdin.close(); fresh.wait(2)

    # The input closed: the helper ends at once.
    t = time.monotonic()
    helper.stdin.close()
    try:
        code = helper.wait(2)
    except subprocess.TimeoutExpired:
        code = None
    report(code == 0, "ends-with-its-input", f"exit {code} in {time.monotonic() - t:.2f} s")
    beta.quit(); delta.quit()
finally:
    try:
        os.kill(bus_pid, signal.SIGTERM)
    except ProcessLookupError:
        pass

sys.exit(1 if failed else 0)
