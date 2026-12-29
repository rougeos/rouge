"""The helper's player family against stand-in players on a private session bus (T587, T610).

    python3 tests/player.py TARGET_DIR

TARGET_DIR holds kit-system, kit-system-fake-helper and kit-system-fake-player (cargo's release
folder). Prints one PASS or FAIL line a case, and exits non-zero on any FAIL. A check cannot put a
process in a control group of its choosing, so most cases run the first's stand-in, the same
program told each player's group; each player is an app of the image's in its own unit unless its
case says otherwise. The cases: no bus, one that cannot be followed,
the bus found with no address given, no player, one, two (the last to start playing shown, by its
word and not by its answer), the shown one ending, the writes (done, pressed on another player,
refused in the player's words, one the player cannot do, in order behind a slow one), a player that
does not answer (a write and a read, each bounded, from its first or later), one that speaks while
it is read, text of any length and with control characters, a flood of changes held to ten lines a
second, the cap (a player's place taken when it goes), 32
players on a bus slow to say whose their names are, one player's change among 31 that speak
without end, a start among three at full speed, one that says 20 MB, a start among 31 at full speed, which the helper stops listening to, the rule it keeps
on the bus for each player and none for one that has gone, one that says too much and then falls quiet,
and the helper at rest: no line
and no wakeup of any of its threads in 10 seconds, a player playing.
The track's length and position: read with the track, moving while it plays (and nothing said
while it does), still when paused, a seek, a storm of seeks held to ten lines a second, a new
track never with the last one's position, a stream with no length, lengths, positions and rates
that lie, a position left out, and a seek of a player not shown.
A place in the track (T837): done and read back, said by the player or not, past the end, on a song
or a player that is not the one shown, waiting, not a place, one it cannot do, refused, not answered.
The pause of all (T2489): each that plays, once, whichever is shown, one that is paused or cannot pause not,
a play that waits taken back, one that does not answer holding up no other, and before the players are known.
The app behind a player (T825, D408): a sandboxed app, an app in its own unit, and nobody for a
program that takes another app's name on the bus and in what it says of itself, for a unit that is
not the image's and for a sandbox whose facts name another app; and nobody, by the shipped program,
for a player that is no app.
What a player says in its errors, on the helper's standard error: one line, no control character.
The start (T719): a bus that comes later, one that takes the connection and never answers, one that
lets nobody follow it, each said and then found by itself; the input closed at each of these
moments; a player that says something during every read of it, which holds up no other and is read
a few times a second at most; and one that leaves and comes back on its connection, read afresh.
The bus with something between (`between`): one that goes as it is asked who is there, a list that is
not answered in time, and a bus slow to say whose a connection is.
"""
import json, math, os, queue, select, signal, socket, subprocess, sys, tempfile, threading, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
from threads import threads_of  # noqa: E402

target = sys.argv[1]
SHIPPED = os.path.join(target, "kit-system")
HELPER = os.path.join(target, "kit-system-fake-helper")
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


def anonymous(pid):
    """Its memory of its own, in kB."""
    with open(f"/proc/{pid}/status") as f:
        return next(int(l.split()[1]) for l in f if l.startswith("RssAnon:"))


def peak(pid):
    """The most memory it has had since `forget_peak`, in kB."""
    with open(f"/proc/{pid}/status") as f:
        return next(int(l.split()[1]) for l in f if l.startswith("VmHWM:"))


def forget_peak(pid):
    with open(f"/proc/{pid}/clear_refs", "w") as f:
        f.write("5")
    return peak(pid)


def processor(pid):
    """The processor time it has had, all its threads, in seconds."""
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


state = tempfile.mkdtemp(prefix="t610-player-")
bus_path = os.path.join(state, "bus")
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address=unix:path={bus_path}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
others = []
address = f"unix:path={bus_path}"
# What the stand-in helper is told of the processes and the units there.
groups, units = os.path.join(state, "groups"), os.path.join(state, "units")
open(groups, "w").close()
os.mkdir(units)
SLICE = f"/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice"
env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, XDG_RUNTIME_DIR=state, KIT_FAKE_GROUPS=groups, KIT_FAKE_UNITS=units, MALLOC_ARENA_MAX="2")


def between(path, word, act, sent=None, to=bus_path):
    """The bus (at `to`) at `path`, by way of this process: `act` is told each time a helper sends `word`, with
    how many times that makes, and holds everything until it returns. True ends the connection. All
    that a helper sends is added to `sent`."""
    taker = socket.socket(socket.AF_UNIX)
    taker.bind(path)
    taker.listen(16)
    times = 0

    def serve():
        nonlocal times
        while True:
            its = taker.accept()[0]
            bus = socket.socket(socket.AF_UNIX)
            bus.connect(to)
            is_over = False
            while not is_over:
                for end, other in ((its, bus), (bus, its)):
                    if end not in select.select([its, bus], [], [])[0]:
                        continue
                    try:
                        data, fds, _, _ = socket.recv_fds(end, 65536, 16)
                    except ConnectionResetError:
                        data, fds = b"", []
                    if end is its and sent is not None:
                        sent.append(data)
                    if end is its and word in data:
                        times += 1
                        is_over = act(times) is True
                    is_over = is_over or not data
                    if not is_over:
                        try:
                            socket.send_fds(other, [data], fds)
                        except (BrokenPipeError, ConnectionResetError):
                            is_over = True
                    for fd in fds:
                        os.close(fd)
                    if is_over:
                        break
            its.close()
            bus.close()
    threading.Thread(target=serve, daemon=True).start()


class Fake:
    """A stand-in player, a process of its own."""

    def __init__(self, name, *args, bus=None, group=None, **change):
        self.name = name
        its = dict(env, DBUS_SESSION_BUS_ADDRESS=f"unix:path={bus}") if bus else env
        if group is None:
            group = f"{SLICE}/app-org.example.{name}.service"
            open(os.path.join(units, f"app-org.example.{name}.service"), "w").close()

        def join():
            # In its group before it is on the bus.
            with open(groups, "a") as f:
                f.write(f"{os.getpid()} {group}\n")
        self.proc = subprocess.Popen([FAKE, name, *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=its, preexec_fn=join)
        self.out = Lines(self.proc)
        assert self.out.next() == "fake-player: ready", f"the stand-in {name} did not start"
        self.calls, self.reads = [], 0
        if change:
            self.tell(change)

    def begin(self, change):
        self.proc.stdin.write((json.dumps(change) + "\n").encode())
        self.proc.stdin.flush()

    def tell(self, change, said="fake-player: set"):
        self.begin(change)
        while (line := self.out.next(15.0)) is not None:
            if line.startswith("fake-player: called "):
                self.calls.append(line.removeprefix("fake-player: called "))
            elif line == "fake-player: read":
                self.reads += 1
            elif line == said:
                return
        raise AssertionError(f"{self.name} did not say {said!r}")

    def called(self, quiet=0.3):
        while (line := self.out.next(quiet)) is not None:
            if line.startswith("fake-player: called "):
                self.calls.append(line.removeprefix("fake-player: called "))
            elif line == "fake-player: read":
                self.reads += 1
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


# What the helpers say on their standard error, but where a case reads it: apart, so that it breaks no
# line of the results.
log = open(os.path.join(state, "log"), "w+b")


def start_helper(extra_env=None, drop=(), stderr=log, program=HELPER):
    e = dict(env, **(extra_env or {}))
    for k in drop:
        e.pop(k, None)
    proc = subprocess.Popen([program, "player"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr, env=e)
    return proc, Lines(proc)


def close(proc):
    """Closes a helper's input: how it ended, and the seconds it took. One that goes on is a failure."""
    t = time.monotonic()
    proc.stdin.close()
    try:
        code = proc.wait(2)
    except subprocess.TimeoutExpired:
        code = None
        proc.kill()
        proc.wait()
    if code != 0:
        report(False, "a-helper-ends-with-its-input", f"exit {code}")
    return code, time.monotonic() - t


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


def write(proc, out, id, action, player, timeout=6.0, **more):
    """A write, and its answer (with the seconds it took); the values seen meanwhile are kept."""
    t = time.monotonic()
    send(proc, {"write": SOURCE, "id": id, "value": {"action": action, "player": player, **more}})
    end = time.monotonic() + timeout
    while (line := out.json(max(0.0, end - time.monotonic()))) is not None:
        if line.get("write") == id:
            return line, round(time.monotonic() - t, 1)
    return None, None


NONE = {"isPresent": False, "player": None, "track": None, "appId": None, "title": None, "artist": None, "state": None,
        "canPlay": False, "canPause": False, "canGoNext": False, "canGoPrevious": False, "canSeek": False, "length": None, "position": None}

try:
    # No bus: no service, and a write has nowhere to go.
    helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={state}/none"})
    first, line = out.json(), out.json()
    report(first == {"family": "player", "protocol": 1} and line == {"source": SOURCE, "state": "noService"},
           "no-bus", json.dumps(line))
    send(helper, {"write": SOURCE, "id": 1, "value": {"action": "play", "player": 1}})
    line = out.json()
    report(line == {"source": SOURCE, "write": 1, "result": "unavailable"}, "no-bus-write", json.dumps(line))
    close(helper)

    # A bus that lets nobody follow it: nothing is known, and a watch of the artwork and a write are
    # answered as with no bus.
    config = os.path.join(state, "deaf.conf")
    with open(config, "w") as f:
        f.write(f"""<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig><type>session</type><listen>unix:path={state}/deaf</listen><policy context="default">
<allow send_destination="*"/><allow receive_sender="*"/><allow own="*"/>
<deny send_destination="org.freedesktop.DBus" send_interface="org.freedesktop.DBus" send_member="AddMatch"/>
</policy></busconfig>""")
    deaf = subprocess.run(["dbus-daemon", f"--config-file={config}", "--fork", "--print-address=1", "--print-pid=1"],
                          capture_output=True, text=True, check=True)
    helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={state}/deaf"})
    first, line = out.json(), out.json()
    send(helper, {"watch": ["player.artwork"]})
    send(helper, {"watch": []})
    send(helper, {"write": SOURCE, "id": 1, "value": {"action": "play", "player": 1}})
    lines = [line, out.json(), out.json()]
    report(lines == [{"source": SOURCE, "state": "unknown"}, {"source": "player.artwork", "state": "noService"},
                     {"source": SOURCE, "write": 1, "result": "unavailable"}], "no-subscription", json.dumps(lines))
    close(helper)
    os.kill(int(deaf.stdout.split()[1]), signal.SIGTERM)

    # No address given: the bus in the session's runtime folder, as zbus finds it, by a player there.
    near = Fake("near", status="Paused", title="Near")
    helper, out = start_helper({"XDG_RUNTIME_DIR": state}, drop=("DBUS_SESSION_BUS_ADDRESS",))
    out.json()
    line = out.json()
    report(value(line) and value(line)["title"] == "Near", "no-address-the-runtime-folders-bus", json.dumps(line))
    close(helper)

    # A bus slow to say whose a connection is: the song is shown, with no app until it is known. The
    # bus is slow until the song was seen. With one player on it, no other's answer is held back too,
    # which would leave that one out, and the song with it (T1074).
    path, was_seen = os.path.join(state, "slow-to-say-whose"), threading.Event()
    between(path, b"GetConnectionCredentials", lambda n: n == 1 and was_seen.wait(30) and None)
    helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
    out.json()
    v = value(out.json())
    was_seen.set()
    near.tell({"artist": ["Its own"]})
    now, _ = until_value(out, lambda v: v["artist"] == "Its own")
    report(v and (v["title"], v["appId"]) == ("Near", None) and now and now["appId"] == "org.example.near", "a-song-does-not-wait-for-its-app",
           f"{json.dumps(v and [v['title'], v['appId']])}, then {json.dumps(now and now['appId'])}")
    close(helper)
    near.quit()

    # The bus, no player.
    helper, out = start_helper()
    first, line = out.json(), out.json()
    report(first == {"family": "player", "protocol": 1} and value(line) == NONE, "no-player", json.dumps(line))

    # One player, read whole when it comes.
    alpha = Fake("alpha", status="Paused", title="Song", artist=["One", "Two"])
    v, _ = until_value(out, lambda v: v["isPresent"] and v["title"] == "Song")
    report(v == {"isPresent": True, "player": v and v["player"], "track": v and v["track"], "appId": "org.example.alpha", "title": "Song", "artist": "One, Two",
                 "state": "paused", "canPlay": True, "canPause": True, "canGoNext": True, "canGoPrevious": True, "canSeek": False,
                 "length": None, "position": {"seconds": 0.0, "rate": 0.0}},
           "one-player", json.dumps(v))
    alpha_id = v and v["player"]

    # A second: shown once it starts playing (the last to start), and the first again when it does.
    beta = Fake("beta", status="Stopped", title="Other")
    out.drain()
    beta.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["appId"] == "org.example.beta")
    report(v and v["state"] == "playing", "the-last-to-start-playing", json.dumps(v))
    beta_id = v and v["player"]
    alpha.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["appId"] == "org.example.alpha")
    report(v and v["state"] == "playing" and v["player"] == alpha_id, "the-last-to-start-playing-again", json.dumps(v))

    # Both start again within one read of the first, whose answer comes last: the last to say that
    # it plays is shown, not the last to answer.
    for f in (alpha, beta):
        f.tell({"status": "Paused"})
    out.drain(0.6)
    alpha.tell({"hold": True, "status": "Playing"})
    beta.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["appId"] == "org.example.beta" and v["state"] == "playing", 1.0)
    alpha.tell({"hold": False})
    after = [value(line)["appId"] for line in out.drain(0.7) if value(line)]
    # The answer did come: with the other gone for a moment, the first is shown playing.
    beta.tell({"leave": True})
    first, _ = until_value(out, lambda v: True, 1.0)
    now, _ = until_value(out, lambda v: v["appId"] == "org.example.beta", 1.0)
    beta_id = now and now["player"]
    is_answered = first and (first["appId"], first["state"]) == ("org.example.alpha", "playing")
    report(v is not None and "org.example.alpha" not in after and is_answered, "the-last-to-start-by-its-word-not-its-answer",
           f"{json.dumps(v and v['appId'])}, then {after}; without it {json.dumps(first and [first['appId'], first['state']])}")
    alpha.tell({"status": "Paused"})
    alpha.tell({"status": "Playing"})
    until_value(out, lambda v: v["appId"] == "org.example.alpha" and v["state"] == "playing")

    # The shown one ends: the one before it is shown.
    alpha.quit()
    v, _ = until_value(out, lambda v: v["appId"] == "org.example.beta")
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
    until_value(out, lambda v: not v["canGoNext"])
    beta.called()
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

    # A player that never answers a call: unknown after the bound, and the next write goes on.
    beta.stop()
    a, took = write(helper, out, 30, "pause", beta_id)
    report(a and a["result"] == "unknown" and "did not answer" in a.get("detail", "") and took and 1.9 <= took <= 3.0,
           "a-call-that-is-not-answered", f"{json.dumps(a)} in {took} s")
    beta.go_on()
    beta.called(); out.drain()
    a, _ = write(helper, out, 31, "play", beta_id)
    report(a and a["result"] == "done", "the-next-write-goes-on", json.dumps(a))
    until_value(out, lambda v: v["state"] == "playing")
    beta.tell({"status": "Paused"})
    out.drain(); beta.called()

    # A player that never answers its read: nothing is hidden until its bound has ended, and then the
    # value is unknown while none plays; read again when it says something.
    t = time.monotonic()
    gamma = Fake("gamma", "--hold")
    time.sleep(1.2)
    beta.stop()
    for id, action in ((32, "next"), (33, "play")):
        send(helper, {"write": SOURCE, "id": id, "value": {"action": action, "player": beta_id}})
    line = out.json(4.0)
    took = time.monotonic() - t
    report(line == {"source": SOURCE, "state": "unknown"} and 1.9 <= took <= 3.0, "a-read-that-is-not-answered-is-unknown", f"{json.dumps(line)} in {took:.1f} s")
    # Nobody is called while nothing is known: not by a write that waited, nor by a new one.
    beta.go_on()
    send(helper, {"write": SOURCE, "id": 34, "value": {"action": "play", "player": beta_id}})
    answers = {line["write"]: line["result"] for line in out.drain(0.8) if "write" in line}
    calls = beta.called()
    report(answers == {32: "done", 33: "superseded", 34: "unavailable"} and calls == ["Next"], "nobody-is-called-while-nothing-is-known",
           f"{answers}, the player called {calls}")
    gamma.tell({"hold": False, "status": "Paused", "title": "Third"})
    v, seen = until_value(out, lambda v: v["isPresent"])
    report(v and v["appId"] == "org.example.beta", "read-again-when-it-speaks", json.dumps(seen[-1:]))
    # And the same for one that has answered before, playing: what it said may be true no more.
    gamma.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["title"] == "Third")
    t = time.monotonic()
    gamma.tell({"hold": True, "title": "Fourth"})
    line = out.json(4.0)
    took = time.monotonic() - t
    report(v and line == {"source": SOURCE, "state": "unknown"} and 1.9 <= took <= 3.0, "one-that-answers-no-more-is-unknown", f"{json.dumps(line)} in {took:.1f} s")
    # What it says while it is read has it read again, once.
    gamma.tell({"hold": False, "sayReads": True})
    until_value(out, lambda v: v["title"] == "Fourth")
    gamma.called(1.0); gamma.reads = 0
    gamma.tell({"hold": True, "title": "Fifth"})
    gamma.called(0.6)
    held = gamma.reads
    gamma.tell({"title": "Sixth"})
    gamma.tell({"hold": False, "isSilent": True})
    v, _ = until_value(out, lambda v: v["title"] == "Sixth")
    gamma.called(1.0)
    report(v is not None and (held, gamma.reads) == (1, 2), "what-it-says-while-it-is-read-has-it-read-again", f"{held} read, then {gamma.reads - held}")
    gamma.quit()
    out.drain()

    # Text of any length, cut; control characters become a space or go; nothing left is null. (No
    # NUL: the bus refuses a string that holds one, and ends the connection that sent it.)
    beta.tell({"title": "x\u0001y\nz\u0085a\u2028!" + "x" * 10_000, "artist": ["\u202e\u2066"]})
    v, _ = until_value(out, lambda v: v["title"] and v["title"].startswith("x"))
    report(v and len(v["title"]) == 256 and v["artist"] is None and v["title"].startswith("x y z a !xx"), "text-cut-and-cleaned",
           json.dumps({k: (v[k][:20] + f"... ({len(v[k])})" if k == "title" else v[k]) for k in ("title", "artist")} if v else None))
    beta.tell({"title": "a\u202eb\u200fc\u2069"})
    v, _ = until_value(out, lambda v: v["title"] and v["title"].startswith("a"))
    report(v and v["title"] == "abc", "bidirectional-controls-go", json.dumps(v and v["title"]))
    out.drain()

    # A change after a quiet time shows at once (the first is never held); one right after a line
    # is held, and shows within the gap. A few in a row, of a player that has said nothing for long.
    time.sleep(5)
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

    # A flood of changes: at most ten lines a second (without the hold a thousand), and the last one
    # shown within the half second between two reads of one that never stops.
    t = time.monotonic()
    beta.tell({"flood": 1000}, said="fake-player: flooded")
    took = time.monotonic() - t
    lines = out.drain(0.8)
    titles = [value(l)["title"] for l in lines if value(l)]
    most = math.ceil((took + 0.2) / 0.1) + 1
    report(0 < len(titles) <= most and titles[-1] == "flood 999", "a-flood-is-held",
           f"1000 changes in {took:.1f} s, {len(titles)} lines (at most {most}), the last {titles[-1:] }")

    # The track's length and position, read with it (beta is paused, so it stays where it is).
    beta.tell({"title": "Timed", "length": 200_000_000, "position": 30_000_000})
    v, _ = until_value(out, lambda v: v["title"] == "Timed")
    report(v and v["length"] == 200.0 and v["position"] == {"seconds": 30.0, "rate": 0.0}, "length-and-position",
           json.dumps(v and {k: v[k] for k in ("length", "position")}))
    out.drain()

    # Playing: it moves at its rate, and nothing is said while it does; paused, it is where the
    # player says, as the app would have advanced it.
    beta.tell({"status": "Playing"})
    v_a, _ = until_value(out, lambda v: v["state"] == "playing")
    t_a = time.monotonic()
    quiet = out.drain(1.0)
    beta.tell({"status": "Paused"})
    t_b = time.monotonic()
    v_b, _ = until_value(out, lambda v: v["state"] == "paused")
    ok = v_a and v_b and v_a["position"] and v_b["position"]
    advanced = ok and v_a["position"]["seconds"] + (t_b - t_a) * v_a["position"]["rate"]
    report(ok and v_a["position"]["rate"] == 1.0 and v_b["position"]["rate"] == 0.0
           and abs(v_b["position"]["seconds"] - advanced) <= 0.05 and not quiet, "playing-moves-and-a-pause-stops",
           f"playing {v_a and v_a['position']}, paused {v_b and v_b['position']}, advanced by the app to "
           + (f"{advanced:.3f}" if ok else "?") + (f"; lines while playing {quiet}" if quiet else ""))

    # A seek: said by the player, which is read again.
    beta.tell({"seek": 90_000_000})
    v, _ = until_value(out, lambda v: v["position"] and v["position"]["seconds"] == 90.0)
    report(v is not None, "a-seek", json.dumps(v and v["position"]))
    out.drain()

    # A storm of seeks, a thousand a second: at most ten lines a second, the last seek winning.
    t = time.monotonic()
    beta.tell({"seeks": 1000}, said="fake-player: seeked")
    took = time.monotonic() - t
    seeks = [value(l)["position"] for l in out.drain(0.8) if value(l)]
    most = math.ceil((took + 0.1) / 0.1) + 1
    report(0 < len(seeks) <= most and seeks[-1] == {"seconds": 1.999, "rate": 0.0}, "a-seek-storm-is-held",
           f"1000 seeks in {took:.1f} s, {len(seeks)} lines (at most {most}), the last {seeks[-1:]}")

    # A new track: its own position from its first line, never the last one's.
    beta.tell({"title": "Next track"})
    v, _ = until_value(out, lambda v: v["title"] == "Next track")
    report(v and v["position"] == {"seconds": 0.0, "rate": 0.0} and v["length"] == 200.0, "a-new-track-has-its-own-position",
           json.dumps(v and {k: v[k] for k in ("length", "position")}))
    out.drain()

    # A stream: no length, a position all the same.
    beta.tell({"title": "Radio", "length": None, "position": 5_000_000})
    v, _ = until_value(out, lambda v: v["title"] == "Radio")
    report(v and v["length"] is None and v["position"] == {"seconds": 5.0, "rate": 0.0}, "a-stream-has-no-length",
           json.dumps(v and {k: v[k] for k in ("length", "position")}))
    out.drain()

    # Lies: a length or position not believed is null, never passed on; a rate not believed is 1.
    wrong = []
    for i, lie in enumerate([-5, 0, 10**15, 2**63 + 5, "abc", "NaN", "Infinity", 1.5e20, True]):
        beta.tell({"title": f"lie {i}", "length": lie})
        v, _ = until_value(out, lambda v: v["title"] == f"lie {i}")
        if not v or v["length"] is not None or v["position"] != {"seconds": 0.0, "rate": 0.0}:
            wrong.append(f"length {lie!r}: {v and {k: v[k] for k in ('length', 'position')}}")
    report(not wrong, "a-length-that-lies-is-null", "; ".join(wrong))
    out.drain()
    wrong = []
    for i, (lie, taken) in enumerate([(-7, None), (106_000_000, None), (10**13, None), (103_000_000, 100.0), (2_000_000, 2.0)]):
        beta.tell({"title": f"position lie {i}", "length": 100_000_000, "position": lie})
        v, _ = until_value(out, lambda v: v["title"] == f"position lie {i}")
        if not v or (v["position"] and v["position"]["seconds"]) != taken:
            wrong.append(f"position {lie!r}: {v and v['position']}")
    report(not wrong, "a-position-that-lies-is-null", "; ".join(wrong))
    out.drain()
    wrong = []
    beta.tell({"status": "Playing"})
    for lie in [0, -1, 1e9, "NaN", "Infinity", 0.01]:
        beta.tell({"rate": 2.0})
        until_value(out, lambda v: v["position"] and v["position"]["rate"] == 2.0)
        beta.tell({"rate": lie})
        v, _ = until_value(out, lambda v: v["position"] and v["position"]["rate"] != 2.0)
        if not v or v["position"]["rate"] != 1.0:
            wrong.append(f"rate {lie!r}: {v and v['position']}")
    report(not wrong, "a-rate-that-lies-is-1", "; ".join(wrong))
    beta.tell({"rate": 1.0, "status": "Paused"})
    out.drain()

    # A player that leaves its position out: null, the rest standing.
    beta.tell({"hasPosition": False, "title": "Somewhere"})
    v, _ = until_value(out, lambda v: v["title"] == "Somewhere")
    report(v and v["position"] is None and v["length"] == 100.0, "a-position-left-out-is-null", json.dumps(v and {k: v[k] for k in ("length", "position")}))
    beta.tell({"hasPosition": True})
    out.drain(0.8)

    # A seek of a player that is not shown: no line.
    zeta = Fake("zeta", status="Paused", title="Hidden")
    out.drain()
    zeta.tell({"seek": 5_000_000})
    lines = out.drain(0.8)
    report(not lines, "a-seek-not-shown-writes-no-line", json.dumps(lines))
    zeta.quit()
    out.drain()

    # The cap: past 32 players a newcomer is not read; while one is not kept and none plays, the
    # value is unknown.
    # With beta, 33: the last to come is not kept.
    many = [Fake(f"p{i:02}") for i in range(32)]
    v, seen = until_value(out, lambda v: False, timeout=3.0)
    report(seen and seen[-1] == {"source": SOURCE, "state": "unknown"}, "past-the-cap-unknown", json.dumps(seen[-1:]))
    many[-1].tell({"status": "Playing"})
    many[3].tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["isPresent"])
    report(v and v["appId"] == "org.example.p03", "past-the-cap-one-that-plays-is-shown", json.dumps(v and v["appId"]))
    # It goes, and the one that was not kept has its place: all are known, and what it says counts.
    many.pop(3).quit()
    v, _ = until_value(out, lambda v: v["appId"] == "org.example.beta", 3.0)
    many[-1].tell({"status": "Stopped"})
    many[-1].tell({"status": "Playing"})
    now, _ = until_value(out, lambda v: v["appId"] == "org.example.p31", 3.0)
    report(v is not None and now is not None, "under-the-cap-again", f"{json.dumps(v and v['appId'])}, then {json.dumps(now and now['appId'])}")

    # The list is read again when one of 33 goes. A bus that does not answer that time: read once more.
    many[-1].tell({"status": "Stopped"})
    path = os.path.join(state, "slow-to-list")
    between(path, b"ListNames", lambda n: time.sleep(3.5) if n == 2 else None)
    extra = Fake("extra")
    other, other_out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
    other_out.json()
    line = other_out.json(4.0)
    extra.quit()
    t = time.monotonic()
    v, _ = until_value(other_out, lambda v: v["isPresent"], 6.0)
    report(line == {"source": SOURCE, "state": "unknown"} and v is not None and time.monotonic() - t > 3.0, "a-list-that-is-not-answered-is-read-again",
           f"{json.dumps(line)}, then {'a player' if v else 'none'} after {time.monotonic() - t:.1f} s")
    close(other)
    out.drain()

    # A bus slow to say who owns a name, as a busy one is to a slow computer: the 32 players are shown
    # all the same, their owners being asked for together. One after another this takes over 6 s.
    path = os.path.join(state, "slow-to-say-who-owns")
    between(path, b"GetNameOwner", lambda n: time.sleep(0.2))
    other, other_out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
    other_out.json()
    line = other_out.json(8.0)
    report(value(line) and value(line)["isPresent"], "a-slow-bus-lists-many-players-in-time", json.dumps(value(line) and value(line)["title"] or line))
    close(other)

    # All the others speak without end, some hundreds of times a second each: what this one says is
    # shown all the same, soon, and the helper grows by nothing that they send.
    beta.tell({"status": "Playing"})
    until_value(out, lambda v: v["appId"] == "org.example.beta" and v["state"] == "playing")
    was = anonymous(helper.pid)

    def shown_after(what):
        """How long each of four changes of beta's takes to be shown, in seconds."""
        times = []
        for i in range(4):
            time.sleep(0.8)
            t = time.monotonic()
            beta.tell({"title": f"{what} {i}"})
            v, _ = until_value(out, lambda v: v["title"] == f"{what} {i}", 10.0)
            times.append(time.monotonic() - t if v else math.inf)
        return times

    def has_flooded(f, timeout):
        """Whether it says within that time that it is at the end of them."""
        while (line := f.out.next(timeout)) is not None:
            if line == "fake-player: flooded":
                return True
        return False
    for f in many:
        f.begin({"flood": 100_000})
    times = shown_after("among")
    grown = anonymous(helper.pid) - was
    are_flooding = [f for f in many if f.proc.poll() is None and not has_flooded(f, 0.01)]
    # Measured on a hosted runner: 1 to 2 ms. The bound is twice the 100 ms that a change can be held by
    # the gap, which is the longest the design allows; twice the measure would be the runner's noise.
    report(max(times) <= 0.2 and len(are_flooding) == len(many), "one-among-31-that-speak-without-end-is-shown",
           f"after {', '.join(f'{t * 1000:.0f}' for t in times)} ms, {len(are_flooding)} of {len(many)} speaking still")
    # The kernel may give it 2 MB at once, as one huge page, which is no growth of its own: with it or
    # without, 90 s of this and of players at full speed added at most 12 kB (measured). Kept, the
    # 60,000 signals or so of these 4 s would be far more.
    report(grown <= 3072, "and-the-helper-does-not-grow", f"{grown} kB more than the {was} before")
    # A helper that starts among them: its first value is as soon there.
    t = time.monotonic()
    other, other_out = start_helper()
    other_out.json()
    line = other_out.json(5.0)
    took = time.monotonic() - t
    report(value(line) and value(line)["isPresent"] and took <= 2.0, "one-that-starts-among-them-too", f"{json.dumps(value(line) and value(line)['title'])} in {took:.2f} s")
    close(other)
    # Three as fast as the bus takes it (some 66,000 changes a second in all, on a hosted runner),
    # beside the 28 others, which go on. A helper that starts then has its queues of signals full
    # before it follows the last kind of them, and each of the bus's answers waits behind them.
    for f in many[:3]:
        f.proc.kill()
        f.proc.wait()
    fast = [Fake(f"fast{i}") for i in range(3)]
    for f in fast:
        f.begin({"flood": 10_000_000, "isPaced": False})
    print(f"INFO player.one-among-three-at-full-speed: after {', '.join(f'{t * 1000:.0f}' for t in shown_after('among the fast'))} ms", flush=True)
    times = []
    for i in range(5):
        t = time.monotonic()
        other, other_out = start_helper()
        other_out.json()
        line = other_out.json(5.0)
        times.append(time.monotonic() - t if value(line) and value(line)["isPresent"] else math.inf)
        close(other)
    are_fast = [f for f in fast if f.proc.poll() is None and not has_flooded(f, 0.01)]
    report(max(times) <= 2.0 and len(are_fast) == 3, "one-that-starts-among-three-at-full-speed", f"in {', '.join(f'{t:.2f}' for t in times)} s, {len(are_fast)} of 3 speaking still")
    for f in many[3:] + fast:
        f.proc.kill()
        f.proc.wait()
    # The helper may still be working through what they said, which on a slow computer takes seconds.
    # What beta says now comes after all that on the bus: the rest begins once it is shown. The time
    # given is only what ends a helper that never gets there.
    beta.tell({"status": "Paused"})
    until_value(out, lambda v: v["appId"] == "org.example.beta" and v["state"] == "paused", 60.0)
    out.drain(1.0)

    # 31 players change without a pause, on a bus of their own. A helper that listened to all of them
    # would have most of a processor's work; this one stops listening to each, so that it has little to
    # do and a player that starts is soon shown.
    path = os.path.join(state, "crowd")
    crowd = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1", f"--address=unix:path={path}"],
                           capture_output=True, text=True, check=True)
    others.append(int(crowd.stdout.split()[1]))
    other, other_out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
    other_out.json(); other_out.json()
    loud = [Fake(f"loud{i:02}", bus=path, status="Paused") for i in range(31)]
    for f in loud:
        f.begin({"flood": 100_000_000, "isPaced": False})
    time.sleep(3)
    used = processor(other.pid)
    time.sleep(5)
    used = processor(other.pid) - used
    other_out.drain(0)
    t = time.monotonic()
    newcomer = Fake("newcomer", bus=path, status="Playing", title="Newcomer")
    v, _ = until_value(other_out, lambda v: v["title"] == "Newcomer", 30.0)
    took = time.monotonic() - t
    are_loud = [f for f in loud if f.proc.poll() is None and not has_flooded(f, 0.01)]
    report(v is not None and took <= 2.0 and len(are_loud) == 31, "one-that-starts-among-31-at-full-speed", f"in {took:.2f} s, {len(are_loud)} of 31 speaking still")
    # Listening to them it has 2.9 s of these 5 on two processors; not listening, about a tenth.
    report(used <= 1.0, "and-they-are-not-listened-to", f"{used:.2f} s of the processor in 5 s")
    for f in loud + [newcomer]:
        f.proc.kill()
        f.proc.wait()
    close(other)

    # A helper's rules on the bus, counted in what it sends: one for the names, and one for each player
    # it follows.
    path, sent = os.path.join(state, "counted"), []
    between(path, b"\0", lambda n: None, sent)

    def rules():
        said = b"".join(sent)
        return said.count(b"AddMatch"), said.count(b"RemoveMatch")

    def rules_are(added, removed):
        end = time.monotonic() + 3
        while rules() != (added, removed) and time.monotonic() < end:
            time.sleep(0.05)
        return rules() == (added, removed)
    other, other_out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
    other_out.json(); other_out.json()
    # The names', and beta's.
    report(rules_are(2, 0), "a-rule-for-each-player", f"{rules()} added and removed")
    steady = Fake("steady", status="Playing", title="Steady", sayReads=True)
    until_value(other_out, lambda v: v["title"] == "Steady")
    for i in range(50):
        time.sleep(0.1)
        steady.tell({"title": f"steady {i}"})
    v, _ = until_value(other_out, lambda v: v["title"] == "steady 49")
    report(v is not None and rules_are(3, 0), "ten-changes-a-second-are-listened-to", f"{rules()} added and removed")
    for i in range(3):
        visitor = Fake("visitor", status="Playing", title=f"Visit {i}")
        until_value(other_out, lambda v: v["title"] == f"Visit {i}")
        visitor.quit()
    steady.tell({"leave": True})
    report(rules_are(7, 4), "one-that-comes-and-goes-leaves-no-rule", f"{rules()} added and removed")
    # It says more than a person sees, and falls quiet: not listened to, its last change shown all the
    # same, and then listened to as before, with nothing read by the clock.
    other_out.drain()
    steady.tell({"status": "Playing"})
    steady.tell({"flood": 3000, "isPaced": False}, said="fake-player: flooded")
    v, _ = until_value(other_out, lambda v: v["title"] == "flood 2999", 3.0)
    report(v is not None and rules()[1] == 5, "one-that-says-too-much-is-muted", f"{json.dumps(v and v['title'])}, {rules()} added and removed")
    followed = rules_are(8, 5)
    steady.called(1.0); steady.reads = 0
    steady.called(1.5)
    reads = steady.reads
    steady.tell({"title": "After"})
    v, _ = until_value(other_out, lambda v: v["title"] == "After", 1.0)
    report(followed and reads == 0 and v is not None, "and-once-quiet-is-listened-to-again",
           f"{rules()} added and removed, {reads} reads in 1.5 s, then {json.dumps(v and v['title'])}")
    steady.quit()
    close(other)
    out.drain()

    # At rest: two players, one of them playing a track; nothing changing. No line, and no wakeup
    # of any of the helper's threads.
    delta = Fake("delta", status="Playing", title="Fourth", length=300_000_000)
    v, _ = until_value(out, lambda v: v["appId"] == "org.example.delta" and v["position"])
    out.drain(1.0)
    before = threads_of(helper.pid)
    time.sleep(10)
    after = threads_of(helper.pid)
    woke = {t: sum(after[t][1:]) - sum(before[t][1:]) for t in before if t in after}
    detail = [f"{before[t][0]} {before[t][1]}->{after[t][1]}" for t, n in woke.items() if n]
    lines_at_rest = out.drain(0.1)
    report(sum(woke.values()) == 0 and before.keys() == after.keys() and not lines_at_rest and v and v["position"]["rate"] == 1.0, "rest-0-wakeups",
           f"{sum(woke.values())} wakeups ({len(after)} threads), a player playing {v and v['position']}"
           f"{': ' + ', '.join(detail) if detail else ''}"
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
    close(fresh)

    # A player's words in the log, from a read it refuses and from a write that it answers as if it
    # had gone: still a line of the helper's own, with no control character, and cut.
    words = "\x1b[31mred\nkit-system: player: a line of its own \u202e" + "x" * 1000
    errors = Fake("errors", "--errors", words)
    delta.tell({"status": "Paused"})
    with open(os.path.join(state, "said"), "w+b") as said:
        other, other_out = start_helper(stderr=said)
        other_out.drain()
        delta.tell({"gone": words, "status": "Playing"})
        v, _ = until_value(other_out, lambda v: v["appId"] == "org.example.delta" and v["state"] == "playing")
        a, _ = write(other, other_out, 1, "next", v and v["player"])
        close(other)
        said.seek(0)
        got = said.read().decode()
    lines = got.splitlines()
    said = [l for l in lines if "[31mred kit-system: player: a line of its own xxx" in l]
    report(a and a["result"] == "unknown" and len(said) == 2 and all(l.startswith("kit-system: player: ") and len(l) < 500 for l in lines)
           and "cannot read a player" in said[0] and "a call to the player failed" in said[1]
           and not any(c in got for c in "\x1b\u202e"), "words-in-the-log", json.dumps([l[:130] for l in lines]))
    errors.quit()
    out.drain()

    # A player that says something during every read of it, there before the helper: the others are
    # shown all the same, at once, and it is read a few times in a row and then twice a second.
    talker = Fake("talker", status="Paused", title="Talk", sayReads=True, speakAtEachRead=True)

    def reads_in(seconds):
        end = time.monotonic() + seconds
        talker.reads = 0
        while time.monotonic() < end:
            talker.called(0.05)
        return talker.reads

    # By the first helper alone, past the few in a row that each has at first.
    reads_in(1.5)
    alone = reads_in(3)
    t = time.monotonic()
    other, other_out = start_helper()
    other_out.json()
    first = value(other_out.json(4.0))
    took = time.monotonic() - t
    # A player there is, and not that there is none.
    report(first and first["appId"] == "org.example.delta" and took < 1.0, "one-that-speaks-at-each-read-holds-nobody", f"the first value in {took:.2f} s: {json.dumps(first)}")
    beta.tell({"status": "Playing"})
    v, _ = until_value(other_out, lambda v: v["appId"] == "org.example.beta" and v["state"] == "playing", 1.0)
    report(v is not None, "and-another-is-shown", json.dumps(v and v["title"]))

    reads_in(1.5)
    both = reads_in(3)
    # 6 by each, and one at an edge.
    report(5 <= alone <= 7 and 5 <= both - alone <= 8, "and-it-is-read-twice-a-second", f"in 3 s {alone} reads by one helper, {both} by two")
    talker.tell({"speakAtEachRead": False, "title": "Quiet", "status": "Playing"})
    v, _ = until_value(other_out, lambda v: v["title"] == "Quiet" and v["state"] == "playing", 1.0)
    talker.called(1.0); talker.reads = 0
    talker.called(1.5)
    report(v is not None and talker.reads == 0, "and-once-quiet-is-not-read-again", f"{talker.reads} reads in 1.5 s")
    talker.quit()

    # A player that leaves and comes back on its connection while it is being read: another player,
    # read afresh, whatever the read begun before still brings.
    back = Fake("back", status="Playing", title="Before", sayReads=True)
    was, _ = until_value(other_out, lambda v: v["title"] == "Before", 1.0)
    back.called(0.5); back.reads = 0
    back.tell({"hold": True, "title": "Back"})
    back.called(0.3)
    held = back.reads
    back.tell({"leave": True})
    back.tell({"hold": False, "isSilent": True})
    v, _ = until_value(other_out, lambda v: v["title"] == "Back", 1.0)
    back.called(0.5)
    # By each of the two helpers: the read begun before it left, and one after it came back.
    report(was and v and v["player"] != was["player"] and v["appId"] == "org.example.back" and (held, back.reads) == (2, 4), "one-that-comes-back-is-another",
           f"{was and was['player']}, then {json.dumps(v)}; {held} reads before, {back.reads - held} after")
    back.quit()
    close(other)

    # One of more names than are kept (16), which gives back all of those: it is there by its last one.
    named = Fake("named", status="Playing", title="Named")
    v, _ = until_value(out, lambda v: v["title"] == "Named")
    more = [f"named.n{i:02}" for i in range(16)]
    named.tell({"take": more, "isSilent": True})
    named.tell({"release": ["named", *more[:-1]], "isSilent": True})
    time.sleep(0.5)
    named.tell({"status": "Paused"})
    named.tell({"status": "Playing", "title": "Still here"})
    now, _ = until_value(out, lambda v: v["title"] == "Still here", 1.5)
    report(v and now and now["player"] != v["player"], "one-of-many-names-is-followed-by-its-last", json.dumps(now))
    named.quit()
    out.drain()

    beta.tell({"status": "Paused"})
    out.drain()

    # One that says more than any player does (20 MB of title): it is not opened, nobody sees it, and it
    # is not asked again. Another is followed beside it, and the helper keeps nothing of it.
    big = Fake("big", sayReads=True)
    big.called(0.5); out.drain(); big.reads = 0
    was = anonymous(helper.pid)
    was_most = forget_peak(helper.pid)
    big.tell({"title": "x" * 20_000_000, "status": "Playing"})
    beta.tell({"title": "beside it", "status": "Playing"})
    v, seen = until_value(out, lambda v: v["title"] == "beside it", 3.0)
    big.called(1.0); asked = big.reads
    big.tell({"title": "small", "status": "Paused"}); big.tell({"status": "Playing"})
    big.called(1.0)
    seen += out.drain()
    is_seen = any(value(line) and value(line)["appId"] == "org.example.big" for line in seen)
    report(v is not None and not is_seen and asked >= 1 and big.reads == asked, "one-that-says-too-much-is-left-out",
           f"{'another shown' if v else 'nobody shown'} beside it, {'seen' if is_seen else 'not seen'}, asked {asked} times and then {big.reads - asked}")
    grown = anonymous(helper.pid) - was
    report(grown <= 3072, "and-nothing-of-it-is-kept", f"{grown} kB more than the {was} before")
    # Its signal and its answer are read past, never held whole.
    most = peak(helper.pid) - was_most
    report(most <= 8192, "and-it-is-never-held-whole", f"{most} kB more at the peak")
    big.quit()
    beta.tell({"status": "Paused"})
    out.drain(0.8)

    # One whose title is an array of numbers: the rest of it is shown, and another beside it.
    odd = Fake("odd")
    out.drain()
    was = forget_peak(helper.pid)
    odd.tell({"bytes": 2_000_000, "artist": ["Somebody"], "status": "Playing"})
    of_odd, _ = until_value(out, lambda v: v["artist"] == "Somebody", 3.0)
    beta.tell({"title": "beside the odd one", "status": "Playing"})
    v, _ = until_value(out, lambda v: v["title"] == "beside the odd one", 3.0)
    grown = peak(helper.pid) - was
    report(bool(of_odd) and of_odd["title"] is None and v is not None, "a-title-that-is-no-text-is-none", f"{json.dumps(of_odd)}, {'another shown' if v else 'nobody shown'} beside it")
    report(grown <= 24576, "and-costs-no-more-than-its-size", f"{grown} kB more at the peak")
    odd.quit()
    beta.tell({"status": "Paused"})
    out.drain(0.8)

    # The app behind a player: never what it says of itself, nor the name it takes on the bus.
    # Two sandboxes' facts, each naming a process of its own scope (this one, the bus): 78's name
    # another app than its scope does.
    def sandbox(instance, app, pid):
        scope = f"{SLICE}/app-flatpak-org.example.Sand\\x2dBox-{instance}.scope"
        facts = os.path.join(state, ".flatpak", str(instance))
        os.makedirs(facts)
        for name, content in (("info", f"[Application]\nname={app}\n"), ("pid", str(pid))):
            with open(os.path.join(facts, name), "w") as f:
                f.write(content)
        with open(groups, "a") as f:
            f.write(f"{pid} {scope}\n")
        return scope

    scope, wrong = sandbox(77, "org.example.Sand-Box", os.getpid()), sandbox(78, "com.rougeos.Files", bus_pid)
    behind = {
        "of-a-unit": (None, "org.example.own"),
        "sandboxed": (scope, "org.example.Sand-Box"),
        "of-a-program-that-claims-another": (f"/user.slice/user-{os.getuid()}.slice/session-2.scope", None),
        "of-a-unit-not-the-images": (f"{SLICE}/app-com.rougeos.Files.service", None),
        "of-a-sandbox-whose-facts-name-another": (wrong, None),
        "of-a-scope-with-another-one's-facts": (f"{SLICE}/app-flatpak-com.rougeos.Files-77.scope", None),
        "of-no-group": ("", None),
    }
    for case, (group, app) in behind.items():
        one = Fake("own" if group is None else "com.rougeos.Files", group=group, status="Playing", title=case, identity="Files")
        v, _ = until_value(out, lambda v: v["title"] == case)
        report(v and v["appId"] == app and "Files" not in json.dumps(v), f"app-{case}", json.dumps(v and v["appId"]))
        one.quit()
    shipped, shipped_out = start_helper(program=SHIPPED)
    one = Fake("com.rougeos.Files", status="Playing", title="shipped", identity="Files")
    v, _ = until_value(shipped_out, lambda v: v["title"] == "shipped")
    report(v and v["appId"] is None, "app-of-no-app-by-the-shipped-program", json.dumps(v))
    one.quit()
    close(shipped)
    out.drain()

    # A place in the track (T837): asked for with the song it was pressed on, and the position read
    # back, from what the player says or, where it says nothing, by asking it.
    seeker = Fake("seeker", status="Paused", title="Long", length=200_000_000)
    seeker.tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["title"] == "Long" and v["position"] and v["state"] == "playing")
    report(v and v["canSeek"] is True, "seek-can", json.dumps(v and v["canSeek"]))
    at, song = (v["player"], v["track"]) if v else (0, 0)
    near = lambda s: lambda v: v["position"] and s <= v["position"]["seconds"] < s + 1
    a, _ = write(helper, out, 40, "seek", at, track=song, seconds=90.5)
    v, _ = until_value(out, near(90.5))
    calls = seeker.called()
    report(a == {"source": SOURCE, "write": 40, "result": "done"} and v and calls == ["SetPosition 90500000"], "seek",
           f"{json.dumps(a)}, {json.dumps(v and v['position'])}, {calls}")
    seeker.tell({"saySeeks": False, "isSilent": True})
    # No read is left from before, which would find the new place by chance.
    out.drain(0.5)
    a, _ = write(helper, out, 41, "seek", at, track=song, seconds=20)
    v, _ = until_value(out, near(20))
    report(a and a["result"] == "done" and v is not None, "seek-that-the-player-does-not-say", json.dumps(v and v["position"]))
    seeker.tell({"saySeeks": True, "status": "Paused"})
    seeker.called(); out.drain()
    a, _ = write(helper, out, 42, "seek", at, track=song, seconds=9999)
    v, _ = until_value(out, near(200))
    calls = seeker.called()
    report(a and a["result"] == "done" and v and calls == ["SetPosition 200000000"], "seek-past-the-end-is-the-end", f"{json.dumps(v and v['position'])}, {calls}")
    a, _ = write(helper, out, 43, "seek", at, track=song + 1, seconds=5)
    b, _ = write(helper, out, 44, "seek", at + 100, track=song, seconds=5)
    report([a and a["result"], b and b["result"]] == ["superseded"] * 2 and seeker.called() == [], "seek-on-another-song-or-player", json.dumps([a, b]))
    results = [(write(helper, out, 45 + i, "seek", at, **more)[0] or {}).get("result") for i, more in enumerate(
        [{"track": song}, {"seconds": 5}, {"track": song, "seconds": -1}, {"track": song, "seconds": "5"}])]
    report(results == ["invalid"] * 4 and seeker.called() == [], "seek-that-is-none", json.dumps(results))
    # Held while the player answers nothing: of the places asked for meanwhile, the last.
    seeker.stop()
    for id, seconds in ((50, 10), (51, 20), (52, 30)):
        send(helper, {"write": SOURCE, "id": id, "value": {"action": "seek", "player": at, "track": song, "seconds": seconds}})
        time.sleep(0.1)
    seeker.go_on()
    answers, end = {}, time.monotonic() + 6
    while len(answers) < 3 and (line := out.json(max(0.0, end - time.monotonic()))) is not None:
        if "write" in line:
            answers[line["write"]] = line["result"]
    calls = seeker.called(0.5)
    report(answers == {50: "done", 51: "superseded", 52: "done"} and calls == ["SetPosition 10000000", "SetPosition 30000000"], "seek-the-last-of-those-waiting",
           f"{answers}, the player called {calls}")
    out.drain()
    # The song goes on while a place waits: nothing moves in the next one.
    seeker.stop()
    send(helper, {"write": SOURCE, "id": 60, "value": {"action": "next", "player": at}})
    time.sleep(0.1)
    send(helper, {"write": SOURCE, "id": 61, "value": {"action": "seek", "player": at, "track": song, "seconds": 60}})
    time.sleep(0.1)
    seeker.go_on()
    answers, end = {}, time.monotonic() + 6
    while len(answers) < 2 and (line := out.json(max(0.0, end - time.monotonic()))) is not None:
        if "write" in line:
            answers[line["write"]] = line["result"]
    v, _ = until_value(out, lambda v: v["title"] == "next 1" and v["position"], 2.0) if len(answers) == 2 else (None, None)
    seconds = [value(line)["position"] for line in out.drain(0.5) if value(line)]
    report(answers.get(60) == "done" and answers.get(61) in ("superseded", "done") and all(p is None or p["seconds"] < 5 for p in seconds),
           "seek-of-a-song-that-has-gone", f"{answers}, then {json.dumps(seconds)}")
    # What it cannot do is refused with no call, and a refusal and a silence are said.
    seeker.tell({"title": "Again", "canSeek": False}); seeker.called()
    v, _ = until_value(out, lambda v: v["title"] == "Again" and not v["canSeek"])
    a, _ = write(helper, out, 70, "seek", at, track=v and v["track"], seconds=5)
    report(v and a and a["result"] == "refused" and "cannot go to a place" in a.get("detail", "") and seeker.called() == [], "seek-it-cannot", json.dumps(a))
    seeker.tell({"canSeek": True, "refuse": "Not here"})
    until_value(out, lambda v: v["canSeek"])
    seeker.called()
    a, _ = write(helper, out, 71, "seek", at, track=v and v["track"], seconds=5)
    report(a and a["result"] == "refused" and a.get("detail") == "Not here", "seek-refused", json.dumps(a))
    seeker.tell({"refuse": None})
    seeker.stop()
    a, took = write(helper, out, 72, "seek", at, track=v and v["track"], seconds=5)
    report(a and a["result"] == "unknown" and took and took <= 3.0, "seek-not-answered", f"{json.dumps(a)} in {took} s")
    seeker.quit()
    out.drain(0.8)

    # The input closed: the helper ends at once.
    code, took = close(helper)
    report(code == 0 and took < 1.0, "ends-with-its-input", f"exit {code} in {took:.2f} s")
    beta.quit(); delta.quit()

    # Every player that plays is paused, on a bus of their own.
    path = os.path.join(state, "all-bus")
    alone = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1", f"--address=unix:path={path}"],
                           capture_output=True, text=True, check=True)
    its = {"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"}
    names = {n: Fake(f"all{n}", bus=path, status=s, title=n, **more) for n, s, more in (
        ("one", "Playing", {}), ("two", "Playing", {}), ("rest", "Paused", {}), ("live", "Playing", {"canPause": False}), ("still", "Playing", {}))}
    helper, out = start_helper(its)
    shown, _ = until_value(out, lambda v: v["state"] == "playing")
    out.drain()
    for p in names.values():
        p.called()
    names["still"].stop()
    a, took = write(helper, out, 60, "pauseAll", None)
    names["still"].go_on()
    out.drain(0.5)
    calls = {n: p.called() for n, p in names.items()}
    report(calls == {"one": ["Pause"], "two": ["Pause"], "rest": [], "live": [], "still": ["Pause"]}, "pause-all-each-that-plays-once", json.dumps(calls))
    report(a and a["result"] == "unknown" and a.get("detail") == "1 of 3 players did not say that they paused" and 1.9 <= took < 4,
           "pause-all-says-who-did-not-answer", f"{json.dumps(a)} after {took} s")
    a, took = write(helper, out, 61, "pauseAll", None)
    calls = {n: p.called() for n, p in names.items()}
    report(a and a["result"] == "done" and not any(calls.values()), "pause-all-of-none", f"{json.dumps(a)}, {json.dumps(calls)}")

    # A slow one holds up neither the others nor what is pressed on another; and a play that waits is taken back.
    names["live"].quit(); names["still"].quit()
    names["one"].tell({"status": "Playing"})
    names["two"].tell({"status": "Playing"})
    v, _ = until_value(out, lambda v: v["title"] == "two" and v["state"] == "playing")
    out.drain()
    names["two"].stop()
    send(helper, {"write": SOURCE, "id": 62, "value": {"action": "next", "player": v["player"]}})
    time.sleep(0.2)
    send(helper, {"write": SOURCE, "id": 63, "value": {"action": "play", "player": v["player"]}})
    t = time.monotonic()
    send(helper, {"write": SOURCE, "id": 64, "value": {"action": "pauseAll"}})
    first = names["one"].out.next(1.5)
    took = time.monotonic() - t
    names["two"].go_on()
    answers, end = {}, time.monotonic() + 6
    while len(answers) < 3 and (line := out.json(max(0.0, end - time.monotonic()))) is not None:
        if "write" in line:
            answers[line["write"]] = line["result"]
    calls = names["two"].called(0.5)
    report(first == "fake-player: called Pause" and took < 1, "pause-all-behind-no-slow-one", f"{first} after {took:.2f} s")
    report(answers.get(63) == "superseded" and answers.get(64) == "done" and calls == ["Next", "Pause"], "pause-all-takes-back-a-waiting-play", f"{answers}, {calls}")

    # Asked while the bus is still being asked who is there: they are read, and then paused.
    for n in ("one", "two"):
        names[n].tell({"status": "Playing"})
        names[n].called()
    close(helper)
    path, asked = os.path.join(state, "all-slow-to-list"), threading.Event()
    between(path, b"ListNames", lambda n: asked.set() or time.sleep(1), to=os.path.join(state, "all-bus"))
    helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
    assert asked.wait(5), "the helper did not ask who is there"
    time.sleep(0.2)
    a, _ = write(helper, out, 65, "pauseAll", None)
    calls = {n: names[n].called() for n in ("one", "two", "rest")}
    report(a and a["result"] == "done" and calls == {"one": ["Pause"], "two": ["Pause"], "rest": []}, "pause-all-before-they-are-known", f"{json.dumps(a)}, {json.dumps(calls)}")
    close(helper)
    for n in ("one", "two", "rest"):
        names[n].quit()
    os.kill(int(alone.stdout.split()[1]), signal.SIGTERM)

    # The first connection or the subscription fails, and the bus is right later: said meanwhile, a
    # write and a watch answered, and the bus found by itself.

    def silent(path):
        """A bus that takes the connection and never answers. Gives the way to end it."""
        taker = socket.socket(socket.AF_UNIX)
        taker.bind(path)
        taker.listen(16)
        return taker.close

    def deaf(path):
        """One that lets nobody follow it."""
        pid = bus_at(path, '<deny send_destination="org.freedesktop.DBus" send_interface="org.freedesktop.DBus" send_member="AddMatch"/>')

        def end():
            # Gone, not only told to go: a bus that ends removes its socket's file, which would be
            # the next one's by then.
            os.kill(pid, signal.SIGTERM)
            while os.path.exists(f"/proc/{pid}") and open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()[0] != "Z":
                time.sleep(0.01)
        return end

    def bus_at(path, rules=""):
        with open(path + ".conf", "w") as f:
            f.write(f"""<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig><type>session</type><listen>unix:path={path}</listen><policy context="default">
<allow send_destination="*" eavesdrop="true"/><allow receive_sender="*"/><allow own="*"/>{rules}
</policy></busconfig>""")
        if os.path.exists(path):
            os.unlink(path)
        started = subprocess.run(["dbus-daemon", f"--config-file={path}.conf", "--fork", "--print-pid=1"], capture_output=True, text=True, check=True)
        others.append(int(started.stdout.split()[0]))
        return others[-1]

    def gone_when_asked(path):
        """One that goes as it is asked who is there, once it is followed."""
        between(path, b"ListNames", lambda n: True)
        # Another bus takes its place.
        return lambda: None

    for name, spoil, said in (("bus-later", lambda path: lambda: None, "noService"), ("bus-that-never-answers", silent, "noService"),
                              ("bus-that-lets-nobody-follow", deaf, "unknown"), ("bus-that-goes-when-asked", gone_when_asked, "unknown")):
        path = os.path.join(state, name)
        put_right = spoil(path)
        # Its input closed while it tries the first time, or waits to try again.
        helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
        out.json()
        time.sleep(0.2)
        code, took = close(helper)
        report(code == 0 and took < 1.0, f"{name}-ends-while-it-starts", f"{took:.2f} s")
        helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
        t = time.monotonic()
        out.json()
        send(helper, {"watch": ["player.artwork"]})
        lines = [out.json(5.0), out.json(1.0)]
        report(lines == [{"source": SOURCE, "state": said}, {"source": "player.artwork", "state": "noService"}] and time.monotonic() - t < 4.5,
               f"{name}-is-{said}", f"{json.dumps(lines)} in {time.monotonic() - t:.1f} s")
        send(helper, {"write": SOURCE, "id": 1, "value": {"action": "play", "player": 1}})
        line = out.json(1.0)
        report(line == {"source": SOURCE, "write": 1, "result": "unavailable"}, f"{name}-write", json.dumps(line))
        put_right()
        bus_at(path)
        t = time.monotonic()
        line = out.json(12.0)
        report(value(line) == NONE, f"{name}-found-by-itself", f"{json.dumps(line and line.get('state'))} {time.monotonic() - t:.1f} s after it was right")
        late = Fake("late", bus=path, status="Playing", title="Late")
        v, _ = until_value(out, lambda v: v["title"] == "Late" and v["state"] == "playing")
        report(v is not None, f"{name}-then-followed", json.dumps(v and v["title"]))
        late.quit()
        code, took = close(helper)
        report(code == 0 and took < 1.0, f"{name}-ends-with-its-input", f"{took:.2f} s")

    # A watch of the artwork that comes during a later try is answered as that one fails.
    path, tries = os.path.join(state, "bus-that-goes-again"), queue.Queue()
    between(path, b"ListNames", lambda n: tries.put(n) or time.sleep(0.5) or True)
    helper, out = start_helper({"DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"})
    out.json()
    first = out.json(3.0)
    while tries.get(timeout=5) < 2:
        pass
    send(helper, {"watch": ["player.artwork"]})
    line = out.json(2.0)
    report(first == {"source": SOURCE, "state": "unknown"} and line == {"source": "player.artwork", "state": "noService"}, "a-watch-during-a-later-try", json.dumps(line))
    # And a pause of all that waits for the players is told that there is nobody to ask (T2489).
    while tries.get(timeout=10) < 3:
        pass
    a, _ = write(helper, out, 67, "pauseAll", None, 4.0)
    report(a == {"source": SOURCE, "write": 67, "result": "unavailable"}, "pause-all-of-a-bus-that-goes", json.dumps(a))
    # Once it has followed one, the bus's end is its own: the package starts another helper.
    send(helper, {"watch": []})
    pid = bus_at(path)
    line = out.json(12.0)
    os.kill(pid, signal.SIGTERM)
    t = time.monotonic()
    while helper.poll() is None and time.monotonic() - t < 2:
        time.sleep(0.01)
    report(value(line) == NONE and helper.returncode == 0, "the-end-of-a-bus-it-followed-ends-it", f"{json.dumps(line and line.get('state'))}, exit {helper.returncode}")
    helper.kill()
finally:
    log.seek(0)
    for line in log.read().decode(errors="replace").splitlines():
        print("LOG", line[:200])
    for pid in [bus_pid, *others]:
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass

sys.exit(1 if failed else 0)
