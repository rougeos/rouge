"""The helper's units family against a stand-in service manager on a private bus (T662).

    python3 tests/units.py TARGET_DIR

TARGET_DIR holds kit-system and kit-system-fake-units (cargo's release folder). Prints one PASS or
FAIL line a case, and exits non-zero on any FAIL. The cases: no manager, one that comes, what runs
already and what failed before; a start, step by step; how it ended, by a fault, a status and a stop
that was asked for; a change that another connection says in the manager's name; the manager reading
its files anew, with an app that runs, that went meanwhile, that is being ended, that cannot be read;
a list that fails; six hundred units that are over; the end of one start: at once, after a kill,
never, refused, of one that is over, of one that only the manager knows to be over, asked for before
the list has come, of a manager that is slow, that does not answer and that goes, and seen through
once the app has gone, or once nobody reads any more; the manager going and coming back; a burst,
told in few lines; the bus going, also before the helper has read that the manager came or went; and the helper at rest: no line and no wakeup of any of its threads in 10 seconds.
"""
import json, os, select, shutil, signal, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
from threads import switches  # noqa: E402

target = sys.argv[1]
HELPER = os.path.join(target, "kit-system")
FAKE = os.path.join(target, "kit-system-fake-units")
PHOTOS, NOTES = "app-org.example.Photos@1.service", "app-org.example.Notes@1.service"
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} units.{name}{': ' + detail if detail else ''}", flush=True)
    failed += not ok


class Process:
    """A program, its lines one at a time, and lines to it."""

    def __init__(self, argv, bus=None):
        self.proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     env=env if bus is None else dict(env, DBUS_SESSION_BUS_ADDRESS=bus))
        self.fd, self.buf = self.proc.stdout.fileno(), b""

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

    def tell(self, line):
        self.proc.stdin.write((json.dumps(line) + "\n").encode())
        self.proc.stdin.flush()


class Manager(Process):
    """The stand-in, and the words it was told about a start."""

    def __init__(self, bus=None):
        super().__init__([FAKE], bus)
        self.called = []
        assert self.next() == "fake-units: ready", "the stand-in did not start"

    def step(self, step):
        self.tell(step)
        while (line := self.next()) != "fake-units: set":
            assert line is not None, "the stand-in ended"
            self.called.append(json.loads(line))

    def is_now(self, unit, active, start, sub="", job=0, result="success", code=0, status=0, since=0, pid=0, type=None):
        self.step(dict(unit=unit, active=active, sub=sub or active, start=start, job=job, result=result, code=code, status=status,
                       since=since, pid=pid, **({} if type is None else {"type": type})))

    def runs(self, unit, start):
        self.is_now(unit, "activating", start, "start", job=7)
        self.is_now(unit, "active", start, "running")

    def word(self, timeout):
        """The next word it is told, and when."""
        if not self.called and (line := self.next(timeout)) is not None:
            self.called.append(json.loads(line))
        return self.called.pop(0) if self.called else None


class Helper(Process):
    """The helper, its last state and its answers."""

    def __init__(self, bus=None):
        super().__init__([HELPER, "units"], bus)
        self.state, self.answers, self.lines = None, {}, 0

    def take(self, timeout):
        line = self.next(timeout)
        if line is None:
            return False
        line = json.loads(line)
        self.lines += 1
        if "write" in line:
            self.answers[line["write"]] = line
        elif "source" in line:
            self.state = line
        return True

    def until(self, is_so, timeout=5.0):
        """Reads on until `is_so`, and says whether it came to be."""
        end = time.monotonic() + timeout
        while not is_so():
            if not self.take(max(0, end - time.monotonic())):
                return is_so()
        return True

    def has(self, runs, ends, timeout=5.0):
        return self.until(lambda: self.now() == (runs, ends), timeout)

    def now(self):
        value = (self.state or {}).get("value")
        if value is None:
            return None
        return ([(r["id"].split(".")[-1], r["start"][0], r["state"]) for r in value["runs"]],
                [(e["id"].split(".")[-1], e["start"][0], e["how"], e["status"]) for e in value["ends"]])

    def end(self, write, start, **more):
        self.tell({"write": "apps.runs", "id": write, "value": {"end": start, **more}})

    def answer(self, write, timeout):
        self.until(lambda: write in self.answers, timeout)
        line = self.answers.get(write) or {}
        return line.get("result"), line.get("detail")


def start(digit):
    return str(digit) * 32


def wait_for(process, seconds=3):
    try:
        return process.wait(seconds)
    except subprocess.TimeoutExpired:
        return None


def is_running(pid):
    try:
        with open(f"/proc/{pid}/stat") as stat:
            return stat.read().rpartition(")")[2].split()[0] != "Z"
    except FileNotFoundError:
        return False


def bus_goes_unread(name, has_manager):
    """The manager comes or goes, and the bus goes before the helper has read either: it is held still
    meanwhile. One that comes is then asked about on a bus that has gone, every time. One that goes may
    instead be where it first reads that the bus has ended."""
    other = f"unix:path={os.path.join(state, name)}"
    daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={other}"],
                            capture_output=True, text=True, check=True)
    pid = int(daemon.stdout)
    manager = Manager(other) if has_manager else None
    helper = Helper(other)
    is_there = helper.until(lambda: helper.state and ("value" in helper.state if has_manager else helper.state["state"] == "noService"))
    helper.proc.send_signal(signal.SIGSTOP)
    if has_manager:
        manager.proc.kill()
        manager.proc.wait()
    else:
        manager = Manager(other)
    os.kill(pid, signal.SIGTERM)
    end = time.monotonic() + 5
    while is_running(pid) and time.monotonic() < end:
        time.sleep(0.01)
    helper.proc.send_signal(signal.SIGCONT)
    try:
        ended = helper.proc.wait(5)
    except subprocess.TimeoutExpired:
        ended = None
        helper.proc.kill()
    manager.proc.kill()
    report(is_there and ended == 0, f"the-bus-goes.{name}", f"{is_there}, {ended}")


state = tempfile.mkdtemp(prefix="t662-units-")
address = f"unix:path={os.path.join(state, 'bus')}"
env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, MALLOC_ARENA_MAX="2", KIT_SYSTEM_IMAGE=os.path.join(state, "usr"),
           KIT_SYSTEM_CGROUP=os.path.join(state, "cgroup"))
bus_pid = None
try:
    # No bus: no service, and tried again.
    helper = Helper()
    report(helper.until(lambda: helper.state) and helper.state["state"] == "noService", "no-bus", json.dumps(helper.state))
    helper.end(1, start(1))
    report(helper.answer(1, 2) == ("unavailable", None), "no-bus.a-write-is-unavailable")
    daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={address}"],
                            capture_output=True, text=True, check=True)
    bus_pid = int(daemon.stdout)
    helper.proc.stdin.close()
    report(helper.proc.wait(5) == 0, "no-bus.ends-with-its-input")

    # A bus, and no manager on it; it comes with an app that runs and one that failed long ago.
    helper = Helper()
    report(helper.until(lambda: helper.state) and helper.state == {"source": "apps.runs", "state": "noService"}, "no-manager",
           json.dumps(helper.state))
    manager = Manager()
    report(helper.has([], []), "a-manager-comes", str(helper.state))
    # (One that is no app's, with a start's id that no other has.)
    manager.runs("dbus.service", "0f" * 16)
    manager.is_now(NOTES, "failed", start(8), result="core-dump", code=3, status=11)
    second = Helper()
    report(second.has([], []), "what-failed-before-is-not-told", str(second.state))
    second.proc.stdin.close()
    helper.has([], [("Notes", "8", "fault", 11)])
    manager.step({"removed": NOTES})

    # A start, step by step, and each way to end.
    manager.is_now(PHOTOS, "inactive", start(1), "dead", job=7)
    manager.is_now(PHOTOS, "activating", start(1), "start", job=7)
    report(helper.has([("Photos", "1", "starting")], [("Notes", "8", "fault", 11)]), "starting", str(helper.now()))
    manager.is_now(PHOTOS, "active", start(1), "running", since=1_700_000_000_123_456, pid=4321)
    report(helper.has([("Photos", "1", "running")], [("Notes", "8", "fault", 11)]), "running", str(helper.now()))

    # What `apps.copies` is made of, of a unit that was heard of and of one that was read.
    def of_the_run(h):
        run = h.state["value"]["runs"][0]
        return run.get("unit"), run.get("since"), run.get("pid")

    wanted = (PHOTOS, 1_700_000_000_123, 4321)
    report(helper.until(lambda: of_the_run(helper) == wanted), "a-run-has-its-unit-time-and-process", str(of_the_run(helper)))
    third = Helper()
    report(third.has([("Photos", "1", "running")], []), "what-runs-already-is-told", str(third.state))
    report(of_the_run(third) == wanted, "what-runs-already-has-its-unit-time-and-process", str(of_the_run(third)))
    third.proc.stdin.close()
    manager.is_now(PHOTOS, "failed", start(1), result="core-dump", code=3, status=11)
    report(helper.has([], [("Notes", "8", "fault", 11), ("Photos", "1", "fault", 11)]), "a-fault", str(helper.now()))
    manager.runs(NOTES, start(2))
    report(helper.has([("Notes", "2", "running")], [("Photos", "1", "fault", 11)]), "an-end-is-told-until-the-next-start", str(helper.now()))
    manager.runs(PHOTOS, start(3))
    manager.is_now(PHOTOS, "failed", start(3), result="exit-code", code=1, status=3)
    report(helper.has([("Notes", "2", "running")], [("Photos", "3", "exited", 3)]), "a-status", str(helper.now()))
    # Of a sandbox's program: the sandbox exits with 128 and the signal.
    manager.runs(PHOTOS, start("c"))
    manager.is_now(PHOTOS, "failed", start("c"), result="exit-code", code=1, status=139)
    report(helper.has([("Notes", "2", "running")], [("Photos", "c", "fault", 11)]), "a-fault-in-a-sandbox", str(helper.now()))
    # Gone the moment it fails, as a unit made for one start does.
    manager.step({"removed": PHOTOS})
    manager.runs(PHOTOS, start(4))
    manager.is_now(PHOTOS, "deactivating", start(4), "stop-sigterm", job=8)
    manager.is_now(PHOTOS, "failed", start(4), result="exit-code", code=1, status=1)
    report(helper.has([("Notes", "2", "running")], []), "a-stop-that-was-asked-for", str(helper.now()))

    # A service of `Type=exec` at `start` has not run its program, whatever its process says (T2649).
    # The first line that tells of it says so: the helper reads the `Type` before it.
    for kind, waits in (("exec", True), ("notify", False)):
        manager.is_now(PHOTOS, "activating", start("d"), "start", job=7, pid=os.getpid(), type=kind)
        helper.until(lambda: "Photos" in str(helper.now()))
        row = next((r for r in helper.state["value"]["runs"] if r["id"].endswith("Photos")), {})
        report(row.get("state") == "starting" and row.get("waits", False) == waits, f"waiting.the-first-line-of-a-{kind}-start", str(row))
        manager.step({"removed": PHOTOS})
        helper.has([("Notes", "2", "running")], [])

    # A Flatpak's start that waits for the person's answer (T2649): its unit is up and its main process
    # is the image's `flatpak run`, here a copy of the shell at its place, which then runs another program.
    flatpak = os.path.join(state, "usr", "bin", "flatpak")
    os.makedirs(os.path.dirname(flatpak))
    shutil.copy("/bin/sh", flatpak)
    with open(os.path.join(state, "run"), "w") as f:
        f.write("read answer; exec sleep 60\n")
    waiting = subprocess.Popen(["/usr/bin/flatpak", "run"], executable=flatpak, cwd=state, stdin=subprocess.PIPE)
    # One that only calls itself so is another file.
    calling = subprocess.Popen(["/usr/bin/flatpak", "run"], executable="/bin/sh", cwd=state, stdin=subprocess.PIPE)
    try:
        def waits():
            return [(r["id"].split(".")[-1], r["state"], r.get("waits", False)) for r in helper.state["value"]["runs"]]

        manager.is_now(PHOTOS, "activating", start("e"), "start", job=7, pid=calling.pid)
        manager.is_now(PHOTOS, "active", start("e"), "running", pid=calling.pid)
        wanted = [("Notes", "running", False), ("Photos", "running", False)]
        report(helper.until(lambda: waits() == wanted), "waiting.what-a-program-calls-itself-says-nothing", str(waits()))
        manager.step({"removed": PHOTOS})
        helper.has([("Notes", "2", "running")], [])
        manager.is_now(PHOTOS, "activating", start("e"), "start", job=7, pid=waiting.pid)
        manager.is_now(PHOTOS, "active", start("e"), "running", pid=waiting.pid)
        wanted = [("Notes", "running", False), ("Photos", "starting", True)]
        report(helper.until(lambda: waits() == wanted), "waiting.a-start-that-waits-is-starting", str(waits()))
        late = Helper()
        report(late.until(lambda: late.state is not None and ("Photos", "2", "starting") not in (late.now() or ([], []))[0]
                          and ("Photos", "e", "starting") in (late.now() or ([], []))[0]),
               "waiting.and-so-to-who-comes-later", str(late.state))
        late.proc.stdin.close()
        waiting.stdin.write(b"yes\n")
        waiting.stdin.flush()
        end = time.monotonic() + 5
        while open(f"/proc/{waiting.pid}/cmdline", "rb").read().split(b"\0")[0] != b"sleep" and time.monotonic() < end:
            time.sleep(0.05)
        # No signal says so of itself: the sandbox's scope does.
        report(not helper.take(0.5) and waits() == wanted, "waiting.nothing-is-read-without-a-signal", str(waits()))
        manager.is_now("app-flatpak-org.example.Photos-7.scope", "active", "ab" * 16, "running")
        wanted = [("Notes", "running", False), ("Photos", "running", False), ("Photos", "running", False)]
        report(helper.until(lambda: waits() == wanted), "waiting.its-scope-ends-the-wait", str(waits()))
    finally:
        for process in (waiting, calling):
            process.kill()
            process.wait()
    manager.step({"removed": "app-flatpak-org.example.Photos-7.scope"})
    manager.step({"removed": PHOTOS})
    helper.has([("Notes", "2", "running")], [])

    # Another connection of the session says that Notes crashed, and that Photos runs.
    manager.step({"forged": dict(unit=NOTES, active="failed", sub="failed", start=start(2), result="core-dump", code=3, status=11)})
    manager.step({"forged": dict(unit=PHOTOS, active="active", sub="running", start=start(5))})
    report(not helper.take(0.5) and helper.now() == ([("Notes", "2", "running")], []), "only-the-manager-is-heard", str(helper.now()))

    # At rest, with an app running.
    time.sleep(1)
    before, lines = switches(helper.proc.pid), helper.lines
    said = helper.take(10)
    after = switches(helper.proc.pid)
    with open(f"/proc/{helper.proc.pid}/status") as f:
        held = {k: int(v.split()[0]) / 1024 for k, v in (line.split(":", 1) for line in f) if k in ("VmRSS", "RssAnon")}
    report(not said and before == after, "at-rest", f"{len(after)} threads, {sum(after.values()) - sum(before.values())} wakeups in 10 s, "
           f"{held['VmRSS']:.1f} MB resident, {held['RssAnon']:.1f} MB anonymous")

    # The manager reads its files anew: it says that every unit has gone, and that each it has again
    # is new. What runs stays as it was told, also while the list that says so is waited for.
    notes = ("Notes", "2", "running")
    manager.runs(PHOTOS, start("a"))
    helper.has([notes, ("Photos", "a", "running")], [])
    manager.step({"holds": True})
    manager.step({"reloads": []})
    said = helper.take(0.5)
    manager.step({"holds": False})
    report(not said and not helper.take(0.5) and helper.now() == ([notes, ("Photos", "a", "running")], []), "reload.what-runs-is-still-there",
           str(helper.now()))
    # One that goes meanwhile: from the list, or over on it. How it ended was not said.
    manager.step({"reloads": [{"removed": PHOTOS}]})
    report(helper.has([notes], []), "reload.one-that-went-meanwhile", str(helper.now()))
    manager.runs(PHOTOS, start("b"))
    helper.has([notes, ("Photos", "b", "running")], [])
    manager.step({"reloads": [dict(unit=PHOTOS, active="failed", sub="failed", start=start("b"), result="core-dump", code=3, status=11)]})
    report(helper.has([notes], []) and not helper.take(0.3), "reload.one-that-is-over-tells-no-end", str(helper.now()))
    # One that is being ended: not said to be over, and killed in its time.
    manager.runs(PHOTOS, start("c"))
    helper.has([notes, ("Photos", "c", "running")], [])
    asked = time.monotonic()
    helper.end(20, start("c"))
    first = manager.word(2)
    manager.is_now(PHOTOS, "deactivating", start("c"), "stop-sigterm", job=8)
    manager.step({"reloads": []})
    is_early = helper.until(lambda: 20 in helper.answers, 1)
    second_word = manager.word(4)
    took = time.monotonic() - asked
    report([first, second_word] == [{"called": "Stop", "start": start("c"), "with": ["replace"]}, {"called": "Kill", "start": start("c"), "with": ["all", 9]}]
           and not is_early and 1.9 < took < 3, "reload.what-does-not-end-is-killed", f"{first}, {second_word}, {took:.2f} s, {helper.answers.get(20)}")
    manager.is_now(PHOTOS, "failed", start("c"), result="signal", code=2, status=9)
    report(helper.answer(20, 2) == ("done", None) and helper.has([notes], []), "reload.and-is-done-once-it-is-over", str(helper.answers.get(20)))
    # A write that comes before the list is there again: judged by what was told.
    manager.runs(PHOTOS, start("d"))
    helper.has([notes, ("Photos", "d", "running")], [])
    manager.step({"holds": True})
    manager.step({"reloads": []})
    helper.end(21, start("d"))
    is_early = helper.until(lambda: 21 in helper.answers, 0.5)
    manager.step({"holds": False})
    word = manager.word(2)
    manager.is_now(PHOTOS, "inactive", start("d"), "dead", code=2, status=15)
    report(not is_early and word == {"called": "Stop", "start": start("d"), "with": ["replace"]} and helper.answer(21, 2) == ("done", None),
           "reload.a-write-before-the-list", f"{word}, {helper.answers.get(21)}")
    helper.has([notes], [])
    # One that the manager will not tell of is not one that has gone.
    photos = ("Photos", "e", "running")
    manager.runs(PHOTOS, start("e"))
    helper.has([notes, photos], [])
    manager.step({"refuses": "GetAll"})
    manager.step({"reloads": []})
    report(not helper.take(0.5) and helper.now() == ([notes, photos], []), "reload.one-that-cannot-be-read-stays", str(helper.now()))
    manager.step({"refuses": None})
    # Six hundred that are over, and come first on the list: what runs is told, and what starts then.
    many = [f"app-org.example.N{i}@1.service" for i in range(600)]
    manager.step({"reloads": [dict(unit=unit, active="failed", sub="failed", start=f"{i + 1:032x}") for i, unit in enumerate(many)]})
    time.sleep(0.5)
    manager.runs("app-org.example.New@1.service", start("f"))
    report(helper.has([notes, photos, ("New", "f", "running")], []), "past-the-most-what-is-over-gives-way", str(helper.now()))
    # Of more than are kept, those that run are read: by one that knew none of them.
    second = Helper()
    second.until(lambda: second.now() is not None)
    report(sorted(second.now()[0]) == [("New", "f", "running"), notes, photos], "what-runs-is-read-first", str(second.now()))
    second.proc.stdin.close()
    manager.step({"reloads": [{"removed": unit} for unit in many + ["app-org.example.New@1.service"]]})
    helper.has([notes, photos], [])
    # One removed while the list is read, and there again as it is read.
    manager.step({"holds": "GetAll"})
    manager.step({"reloads": []})
    held = manager.word(2)
    manager.step({"removed": PHOTOS})
    went = helper.has([notes], [])
    manager.step({"quietly": [dict(unit=PHOTOS, active="active", sub="running", start=start(8))]})
    manager.step({"holds": False})
    report(held == {"held": "GetAll"} and went and helper.has([notes, ("Photos", "8", "running")], []), "reload.the-newer-word-counts", str(helper.now()))
    # A list that fails: what is being ended is, and the list is read again.
    helper.end(22, start(8))
    first = manager.word(2)
    manager.step({"refuses": "ListUnitsByPatterns"})
    manager.step({"reloads": []})
    is_unknown = helper.until(lambda: helper.state["state"] == "unknown")
    second_word = manager.word(4)
    manager.is_now(PHOTOS, "failed", start(8), result="signal", code=2, status=9)
    report(is_unknown and [first, second_word] == [{"called": "Stop", "start": start(8), "with": ["replace"]}, {"called": "Kill", "start": start(8), "with": ["all", 9]}]
           and helper.answer(22, 2) == ("done", None), "list-fails.what-is-being-ended-is", f"{first}, {second_word}, {helper.answers.get(22)}")
    manager.step({"refuses": None})
    report(helper.has([notes], [], 10), "list-fails.it-is-read-again", str(helper.state))
    manager.called.clear()

    # The end of one start: it goes when asked.
    helper.end(2, start(2))
    word = manager.word(2)
    report(word == {"called": "Stop", "start": start(2), "with": ["replace"]}, "end.asks-the-manager-to-stop-it", str(word))
    manager.is_now(NOTES, "deactivating", start(2), "stop-sigterm", job=8)
    report(helper.has([("Notes", "2", "ending")], []) and 2 not in helper.answers, "end.is-not-done-before-it-is-over", str(helper.now()))
    manager.is_now(NOTES, "inactive", start(2), "dead", code=2, status=15)
    report(helper.answer(2, 2) == ("done", None) and helper.has([], []), "end.is-done-once-it-is-over", str(helper.answers.get(2)))
    report(manager.word(2.5) is None, "end.nothing-is-killed-that-went")
    helper.end(3, start(2))
    report(helper.answer(3, 2) == ("done", None) and manager.word(0.3) is None, "end.one-that-is-over", str(helper.answers.get(3)))
    helper.tell({"write": "apps.runs", "id": 4, "value": {"end": "org.example.Notes"}})
    report(helper.answer(4, 2)[0] == "invalid", "end.names-a-start", str(helper.answers.get(4)))

    # Its last state is all that is said of it: it was our word, and no end to tell.
    manager.runs(PHOTOS, start(9))
    helper.has([("Photos", "9", "running")], [])
    helper.end(9, start(9))
    word = manager.word(2)
    manager.is_now(PHOTOS, "failed", start(9), result="exit-code", code=1, status=1)
    report(word is not None and helper.answer(9, 2) == ("done", None) and helper.has([], []), "end.is-no-end-to-tell", str(helper.now()))
    # A slow manager: nothing is killed that it was not told to stop 2 s before.
    manager.runs(PHOTOS, start("b"))
    helper.has([("Photos", "b", "running")], [])
    manager.step({"holds": True})
    helper.end(10, start("b"))
    is_early = helper.until(lambda: 10 in helper.answers, 3)
    manager.step({"holds": False})
    first, at = manager.word(2), time.monotonic()
    second_word, took = manager.word(4), time.monotonic() - at
    report(not is_early and [first, second_word] == [{"called": "Stop", "start": start("b"), "with": ["replace"]}, {"called": "Kill", "start": start("b"), "with": ["all", 9]}]
           and 1.9 < took < 3, "end.a-slow-manager-is-first-told-to-stop-it", f"{first}, {second_word} {took:.2f} s later")
    manager.is_now(PHOTOS, "failed", start("b"), result="signal", code=2, status=9)
    helper.answer(10, 2)
    # One that does not answer: said three times, 2 s each.
    manager.runs(PHOTOS, start("c"))
    helper.has([("Photos", "c", "running")], [])
    manager.step({"holds": True})
    at = time.monotonic()
    helper.end(11, start("c"))
    result, took = helper.answer(11, 9), time.monotonic() - at
    manager.step({"holds": False})
    report(result == ("refused", "the service manager does not answer") and 5.5 < took < 7 and manager.word(0.5) is None
           and helper.now() == ([("Photos", "c", "running")], []), "end.a-manager-that-does-not-answer", f"{result}, {took:.2f} s, {helper.now()}")
    # Over, and nothing said it: the manager knows no such start.
    manager.step({"quietly": [{"removed": PHOTOS}]})
    helper.end(12, start("c"))
    report(helper.answer(12, 1) == ("done", None) and helper.has([], []), "end.one-that-the-manager-says-is-over", f"{helper.answers.get(12)}, {helper.now()}")

    # It does not go when asked: killed after 2 s. Another start under the same name is not touched.
    manager.runs(NOTES, start(5))
    manager.runs(PHOTOS, start(6))
    helper.has([("Notes", "5", "running"), ("Photos", "6", "running")], [])
    asked = time.monotonic()
    helper.end(5, start(5))
    helper.end(6, start(5))
    first = manager.word(2)
    manager.is_now(NOTES, "deactivating", start(5), "stop-sigterm", job=8)
    second_word = manager.word(4)
    took = time.monotonic() - asked
    report([first, second_word] == [{"called": "Stop", "start": start(5), "with": ["replace"]}, {"called": "Kill", "start": start(5), "with": ["all", 9]}]
           and 1.9 < took < 3, "end.kills-what-is-left-after-2-s", f"{first}, {second_word}, {took:.2f} s")
    manager.is_now(NOTES, "failed", start(5), result="signal", code=2, status=9)
    report(helper.answer(5, 2) == helper.answer(6, 2) == ("done", None) and helper.has([("Photos", "6", "running")], []),
           "end.both-that-asked-are-told", str(helper.now()))

    # Not even then: given up, and it is still shown.
    helper.end(7, start(6))
    report(helper.answer(7, 7) == ("refused", "it does not end") and helper.now()[0] == [("Photos", "6", "running")], "end.given-up",
           str(helper.answers.get(7)))
    manager.called.clear()
    while manager.word(0.2):
        pass
    manager.step({"refuses": "Stop"})
    helper.end(8, start(6))
    report(helper.answer(8, 2) == ("refused", "not this one"), "end.the-manager-refuses", str(helper.answers.get(8)))
    manager.step({"refuses": None})

    # Asked gently: its processes are signalled, the sandbox's own not, and nothing is stopped or killed.
    group = os.path.join(state, "cgroup", "chat")
    os.makedirs(group, exist_ok=True)
    named = os.path.join(state, "bwrap")
    shutil.copy(shutil.which("sleep"), named)
    scope = "app-flatpak-org.example.Chat-1.scope"

    def chat(start_of, *commands):
        """A start of a sandboxed app whose group has these processes."""
        processes = [subprocess.Popen(command) for command in commands]
        time.sleep(0.2)
        with open(os.path.join(group, "cgroup.procs"), "w") as f:
            f.writelines(f"{p.pid}\n" for p in processes)
        manager.step(dict(unit=scope, active="active", sub="running", start=start_of, group="/chat"))
        # The helper has heard of it: of one that it has not, a write says that it is over.
        helper.until(lambda: ("Chat", start_of[0], "running") in (helper.now() or ([], []))[0])
        manager.called.clear()
        return processes

    sandbox, app = chat(start("d"), [named, "60"], ["sleep", "60"])
    helper.end(30, start("d"), gently=True)
    ended = wait_for(app)
    report(ended == -signal.SIGTERM and sandbox.poll() is None, "end.gently-signals-the-app-and-not-its-sandbox", f"{ended}, {sandbox.poll()}")
    manager.step({"removed": scope})
    word = manager.word(0.5)
    report(helper.answer(30, 2) == ("done", None) and word is None, "end.gently-is-done-once-it-is-over", f"{helper.answers.get(30)}, {word}")
    sandbox.kill()

    stays = ["sh", "-c", "trap '' TERM; exec sleep 60"]
    (app,) = chat(start("e"), stays)
    at = time.monotonic()
    helper.end(31, start("e"), gently=True)
    result, took, word = helper.answer(31, 14), time.monotonic() - at, manager.word(0.5)
    report(result == ("refused", "it goes on") and 9.5 < took < 12 and app.poll() is None and word is None, "end.one-that-declines-is-left",
           f"{result}, {took:.2f} s, {app.poll()}, {word}")
    helper.end(32, start("e"), gently=True)
    time.sleep(0.3)
    helper.end(33, start("e"))
    first, second_word = manager.word(2), manager.word(4)
    report([first and first["called"], second_word and second_word["called"]] == ["Stop", "Kill"], "end.the-persons-own-word-takes-its-place",
           f"{first}, {second_word}")
    manager.step({"removed": scope})
    report(helper.answer(32, 2) == helper.answer(33, 2) == ("done", None), "end.both-are-told", f"{helper.answers.get(32)}, {helper.answers.get(33)}")
    app.kill()

    # The id of all zeros is no start: the manager takes it for the unit of whoever asks, the app's own.
    manager.step(dict(unit=PHOTOS, active="active", sub="running", start=start(6), caller=True))
    manager.step({"holds": "ListUnitsByPatterns"})
    early = Helper()
    held = manager.word(2)
    early.end(1, start(0))
    result, word = early.answer(1, 2), manager.word(0.5)
    report(held == {"held": "ListUnitsByPatterns"} and result == ("invalid", "it names the start to end") and word is None,
           "end.no-start-is-not-the-apps-own", f"{result}, {word}")
    early.end(2, "0f" * 16)
    result, word = early.answer(2, 2), manager.word(0.5)
    report(result == ("refused", "it is no app's") and word is None, "end.one-that-is-no-apps", f"{result}, {word}")
    manager.step({"holds": False})
    early.proc.stdin.close()
    manager.called.clear()

    # Asked for before the list has come: neither lost nor said to be over.
    manager.step({"holds": True})
    early = Helper()
    early.end(1, start(6))
    report(not early.until(lambda: 1 in early.answers, 0.5), "end.waits-for-the-list", str(early.answers))
    manager.step({"holds": False})
    word = manager.word(2)
    report(word == {"called": "Stop", "start": start(6), "with": ["replace"]}, "end.asked-for-before-the-list", str(word))

    # The app goes meanwhile, with a line that waits its turn: what it asked for is seen through,
    # without turning round and round.
    manager.is_now(PHOTOS, "deactivating", start(6), "stop-sigterm", job=8)
    manager.is_now(NOTES, "activating", start(4), "start", job=7)
    manager.is_now(NOTES, "active", start(4), "running")
    early.proc.stdin.close()
    early.proc.stdout.close()
    time.sleep(0.5)
    before = sum(switches(early.proc.pid).values())
    time.sleep(1)
    turns = sum(switches(early.proc.pid).values()) - before
    word = manager.word(3)
    report(word == {"called": "Kill", "start": start(6), "with": ["all", 9]} and turns < 5, "end.seen-through-once-the-app-has-gone",
           f"{word}, {turns} wakeups in a second of waiting")
    manager.is_now(PHOTOS, "failed", start(6), result="signal", code=2, status=9)
    try:
        report(early.proc.wait(3) == 0, "end.and-then-the-helper-ends")
    except subprocess.TimeoutExpired:
        report(False, "end.and-then-the-helper-ends", "still there")

    # Nobody reads any more, and a line failed before the word was written: it counts all the same.
    manager.runs(PHOTOS, start("d"))
    alone = Helper()
    alone.until(lambda: alone.now() is not None and len(alone.now()[0]) == 2)
    alone.proc.stdout.close()
    manager.is_now(NOTES, "deactivating", start(4), "stop-sigterm", job=8)
    time.sleep(0.5)
    try:
        alone.end(1, start("d"))
        alone.proc.stdin.close()
    except BrokenPipeError:
        pass
    word = manager.word(2)
    manager.is_now(PHOTOS, "inactive", start("d"), "dead", code=2, status=15)
    try:
        ended = alone.proc.wait(3)
    except subprocess.TimeoutExpired:
        ended = None
    report(word == {"called": "Stop", "start": start("d"), "with": ["replace"]} and ended == 0, "end.asked-for-with-nobody-reading", f"{word}, {ended}")

    # A burst: forty starts and ends, few lines, and the last state is right.
    manager.is_now(NOTES, "inactive", start(4), "dead", code=2, status=15)
    helper.has([], [])
    lines, began = helper.lines, time.monotonic()
    for i in range(40):
        manager.runs(NOTES, f"{i % 9 + 1}{i:031x}")
        manager.is_now(NOTES, "inactive", f"{i % 9 + 1}{i:031x}", "dead", code=1)
    manager.runs(NOTES, start(7))
    is_right = helper.has([("Notes", "7", "running")], [])
    took = time.monotonic() - began
    report(is_right and helper.lines - lines <= took * 10 + 2, "a-burst-is-few-lines", f"{helper.lines - lines} lines in {took:.2f} s for 161 changes")

    # The manager goes, and comes back with others.
    manager.step({"leaves": True})
    report(helper.until(lambda: helper.state["state"] == "noService"), "the-manager-goes", json.dumps(helper.state))
    manager.runs(PHOTOS, start(2))
    manager.step({"leaves": False})
    report(helper.has([("Notes", "7", "running"), ("Photos", "2", "running")], []) or helper.now() == ([("Photos", "2", "running"), ("Notes", "7", "running")], []),
           "the-manager-comes-back", str(helper.now()))
    manager.is_now(PHOTOS, "failed", start(2), result="core-dump", code=3, status=6)
    report(helper.has([("Notes", "7", "running")], [("Photos", "2", "fault", 6)]), "and-is-followed-again", str(helper.now()))

    # It goes with a word in its hands.
    manager.called.clear()
    manager.step({"holds": "GetUnitByInvocationID"})
    helper.end(40, start(7))
    held = manager.word(2)
    manager.proc.kill()
    report(held == {"held": "GetUnitByInvocationID"} and helper.answer(40, 2) == ("unknown", None), "end.the-manager-goes", f"{held}, {helper.answers.get(40)}")

    # The bus goes while the helper waits for a manager: so does the helper, and the package starts another.
    # (It has seen the manager go and asked who has its name: the orders where it has not are below.)
    report(helper.until(lambda: helper.state["state"] == "noService"), "the-manager-has-gone", json.dumps(helper.state))
    os.kill(bus_pid, signal.SIGTERM)
    bus_pid = None
    try:
        report(helper.proc.wait(5) == 0, "the-bus-goes")
    except subprocess.TimeoutExpired:
        report(False, "the-bus-goes", "the helper is still there")

    bus_goes_unread("as-a-manager-comes", has_manager=False)
    bus_goes_unread("as-the-manager-goes", has_manager=True)
finally:
    if bus_pid:
        os.kill(bus_pid, signal.SIGTERM)
    shutil.rmtree(state, ignore_errors=True)
sys.exit(1 if failed else 0)
