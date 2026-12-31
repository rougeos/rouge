"""The helper's power family against a stand-in power service on a private bus (T570).

    python3 tests/power.py TARGET_DIR

TARGET_DIR holds kit-system and kit-system-fake-power (cargo's release folder). Prints one
PASS or FAIL line a case, and exits non-zero on any FAIL. The cases are the apps side's: no
service, a value, what is not known as null (never 0), no battery as a value of its own, a battery
the service says nothing about (unknown, not absent), the service going and coming back (a
reconnect), signals of others among its own, an answer that does not come in time, a helper that
stood still meanwhile, the bus going, no bus at all; a bus that comes, answers or lets the helper
subscribe only later (found with no restart); and the helper at rest: no line and no wakeup of any of its
threads in 10 seconds.
"""
import json, os, select, signal, socket, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
from threads import of_threads, threads_of  # noqa: E402

target = sys.argv[1]
HELPER = os.path.join(target, "kit-system")
FAKE = os.path.join(target, "kit-system-fake-power")
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} power.{name}{': ' + detail if detail else ''}", flush=True)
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


# The JavaScript engine's own threads in an app: its platform's scheduler of delayed tasks and its
# workers. They run work the engine posts for itself (a collector's or a compiler's task, the
# memory reducer), at times of its own choosing: an app with no timer and no helper was seen to
# wake them once, 5 s and more after its start, on a hosted runner (T570). Our code reaches them
# only by running JavaScript on the main thread, whose wakeups are counted. So a resting app is
# judged on its other threads, 0 wakeups; the engine's are told, and held to a stated most.
ENGINE = ("DelayedTaskSche", "node-V8Worker")
ENGINE_MOST = 4

state = tempfile.mkdtemp(prefix="t570-power-")
bus_path = os.path.join(state, "bus")
# What the helpers say on their stderr, in a file of its own: it would cut the lines of this check.
said = open(os.path.join(state, "said"), "a+b")
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address=unix:path={bus_path}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
# The other buses started below, to be ended with it.
others = []
address = f"unix:path={bus_path}"
# MALLOC_ARENA_MAX as the framework's launcher sets it for an app, whose environment the helper has.
env = dict(os.environ, DBUS_SYSTEM_BUS_ADDRESS=address, DBUS_SESSION_BUS_ADDRESS=address, MALLOC_ARENA_MAX="2")


def start_fake():
    fake = subprocess.Popen([FAKE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env, text=False)
    lines = Lines(fake)
    assert lines.next() == "fake-power: ready", "the stand-in did not start"
    return fake, lines


def tell(fake, fake_lines, change):
    fake.stdin.write((json.dumps(change) + "\n").encode())
    fake.stdin.flush()
    assert fake_lines.next() == "fake-power: set"


def start_helper(extra_env=None):
    proc = subprocess.Popen([HELPER, "power"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=said,
                            env=dict(env, **(extra_env or {})))
    return proc, Lines(proc)


def value(line):
    return line and line.get("source") == "power.battery" and line.get("state") == "value" and line["value"]


try:
    # The first line, then no service: the bus is there, the power service is not.
    helper, out = start_helper()
    first = out.json()
    report(first == {"protocol": 1, "family": "power"}, "first-line", json.dumps(first))
    line = out.json()
    report(line == {"source": "power.battery", "state": "noService"}, "no-service", json.dumps(line))

    # The service comes: the helper reads it without being asked.
    fake, fake_out = start_fake()
    v = value(out.json())
    report(v == {"isPresent": True, "percentage": 57.0, "state": "discharging", "timeToEmpty": 5400.0,
                 "timeToFull": None, "health": 91.0, "chargeCycles": 212.0, "warning": "none",
                 "isOnExternalPower": None}, "value", json.dumps(v))

    # A change of the summary; a time of 0 is not known.
    tell(fake, fake_out, {"display": {"Percentage": 58, "State": 1, "TimeToEmpty": 0, "TimeToFull": 1800}})
    v = value(out.json())
    report(v and (v["percentage"], v["state"], v["timeToEmpty"], v["timeToFull"]) == (58.0, "charging", None, 1800.0),
           "change", json.dumps(v))

    # The battery's own health and cycles; -1 cycles and 0 health are not known.
    tell(fake, fake_out, {"battery": {"ChargeCycles": -1, "Capacity": 0}})
    v = value(out.json())
    report(v and (v["chargeCycles"], v["health"]) == (None, None), "not-known-is-null", json.dumps(v))
    tell(fake, fake_out, {"battery": {"ChargeCycles": 300, "Capacity": 88.04}})
    v = value(out.json())
    report(v and (v["chargeCycles"], v["health"]) == (300.0, 88.0), "health-and-cycles", json.dumps(v))

    # The service's own judgement of how low the battery is (UPower's WarningLevel).
    tell(fake, fake_out, {"display": {"WarningLevel": 4}})
    v = value(out.json())
    report(v and v["warning"] == "critical", "warning", json.dumps(v))
    tell(fake, fake_out, {"display": {"WarningLevel": 1}})
    out.json()

    # The same values again: no line.
    tell(fake, fake_out, {"display": {"Percentage": 58}})
    report(out.next(1.0) is None, "no-line-without-a-change")

    # The battery goes: what only a battery says is not known.
    tell(fake, fake_out, {"battery": None})
    v = value(out.json())
    report(v and v["isPresent"] and (v["chargeCycles"], v["health"]) == (None, None), "battery-device-gone", json.dumps(v))

    # The adapters of an M1 laptop (T2846): their word, at their signal, while the battery still says
    # what it said. Two devices of one plug a moment apart change the answer once.
    on_power = lambda line: (value(line) or {}).get("isOnExternalPower")
    tell(fake, fake_out, {"display": {"State": 2}})
    out.json()
    fake.stdin.write((json.dumps({"machine": "m1Laptop"}) + "\n").encode()); fake.stdin.flush()
    assert fake_out.next() == "fake-power: set"
    line = out.json()
    report(on_power(line) is False, "adapters-offline", json.dumps(line))
    start = time.monotonic()
    tell(fake, fake_out, {"line": {"macsmc_ac": True}})
    line = out.json()
    took = (time.monotonic() - start) * 1000
    report(on_power(line) is True and value(line)["state"] == "discharging" and took < 1000, "plugged", f"{took:.0f} ms, {json.dumps(line)}")
    tell(fake, fake_out, {"line": {"tps6598x_source_psy_0": True}})
    tell(fake, fake_out, {"line": {"macsmc_ac": False}})
    report(out.next(1.0) is None, "no-line-while-one-adapter-is-online")
    tell(fake, fake_out, {"line": {"tps6598x_source_psy_0": False}})
    line = out.json()
    report(on_power(line) is False and value(line)["state"] == "discharging", "unplugged", json.dumps(line))
    # Behind a UPS an offline adapter says nothing: the UPS's own state does.
    tell(fake, fake_out, {"display": {"Type": 3}})
    line = out.json()
    report(value(line) and on_power(line) is None, "behind-a-ups", json.dumps(line))
    tell(fake, fake_out, {"display": {"Type": 2}})
    out.json()

    # The service goes (no service), and comes back (read again, with its new values).
    fake.stdin.write(b"quit\n"); fake.stdin.flush(); fake.wait(5)
    line = out.json()
    report(line == {"source": "power.battery", "state": "noService"}, "service-gone", json.dumps(line))
    fake, fake_out = start_fake()
    v = value(out.json())
    report(v and v["percentage"] == 57.0 and v["chargeCycles"] == 212.0, "service-back", json.dumps(v))

    # Many signals of another connection, sent to the helper before each answer.
    tell(fake, fake_out, {"others": 200})
    seen = []
    for percentage in (56, 55, 54):
        tell(fake, fake_out, {"display": {"Percentage": percentage}})
        v = value(out.json())
        seen.append(v and v["percentage"])
    report(seen == [56.0, 55.0, 54.0], "among-the-signals-of-others", json.dumps(seen))
    tell(fake, fake_out, {"others": 0})

    # An answer that does not come within the limit: not known, and read again after a pause.
    tell(fake, fake_out, {"unanswered": 1, "display": {"Percentage": 53}})
    line, then = out.json(8.0), value(out.json(8.0))
    report(line == {"source": "power.battery", "state": "unknown"} and then and then["percentage"] == 53.0,
           "no-answer-then-read-again", f"{json.dumps(line)}, {json.dumps(then)}")

    # The helper stands still while the service says much, while it comes and goes, and while it does
    # both: the state is had at once after it, nothing else is told, and the next change is heard.
    for name, changes, restarts in (("it-changed", 200, 0), ("it-restarted", 0, 12), ("both", 100, 1)):
        os.kill(helper.pid, signal.SIGSTOP)
        for n in range(changes):
            tell(fake, fake_out, {"display": {"Percentage": n / 4}})
        for _ in range(restarts):
            fake.stdin.write(b"quit\n"); fake.stdin.flush(); fake.wait(5)
            fake, fake_out = start_fake()
        os.kill(helper.pid, signal.SIGCONT)
        line, more = out.json(8.0), out.next(3.5)
        tell(fake, fake_out, {"display": {"Percentage": 33}})
        v, after = value(line), value(out.json())
        report(v and v["percentage"] == (57.0 if restarts else 49.75) and more is None and after and after["percentage"] == 33.0,
               f"stood-still-while-{name}", f"{json.dumps(line)}, {more}, then {after and after['percentage']}")

    # A machine with no battery: the service runs, and says so. Not the same as no service.
    tell(fake, fake_out, {"display": {"IsPresent": False, "Percentage": 0}, "battery": None})
    v = value(out.json())
    report(v == {"isPresent": False, "percentage": None, "state": None, "timeToEmpty": None, "timeToFull": None,
                 "health": None, "chargeCycles": None, "warning": None, "isOnExternalPower": None}, "no-battery", json.dumps(v))

    # The service does not say whether there is a battery: not known, which is not "none".
    tell(fake, fake_out, {"display": {"IsPresent": None}})
    line = out.json()
    report(line == {"source": "power.battery", "state": "unknown"}, "battery-not-said-is-unknown", json.dumps(line))

    # An app: Node with the package, watching the battery through a helper it starts itself. At
    # rest, neither the app nor its helper wakes in 10 seconds. And an app that watches nothing
    # starts nothing and does not wake either.
    app_js = os.path.join(os.path.dirname(os.path.abspath(__file__)), "app.mjs")
    app_env = dict(env, KIT_SYSTEM_HELPER=HELPER)

    def children(pid):
        return [int(kid) for said in of_threads(pid, "children").values() for kid in said.split()]

    def at_rest(pids):
        before = {p: threads_of(p) for p in pids}
        time.sleep(10)
        after = {p: threads_of(p) for p in pids}
        woke = {p: {t: sum(after[p][t][1:]) - sum(before[p][t][1:]) for t in before[p] if t in after[p]} for p in pids}
        engine = {p: sum(n for t, n in woke[p].items() if before[p][t][0].startswith(ENGINE)) for p in pids}
        # Each thread that woke: its name, and its voluntary switches before and after (the other
        # switches after the slash).
        detail = {p: [f"{before[p][t][0]} {before[p][t][1]}->{after[p][t][1]}/{before[p][t][2]}->{after[p][t][2]}"
                      for t, n in woke[p].items() if n] for p in pids}
        ours = {p: sum(w.values()) - engine[p] for p, w in woke.items()}
        return ours, engine, {p: (len(before[p]), len(after[p])) for p in pids}, detail

    def settle(pids, deadline):
        """Waits until every thread of each process has been still for 3 s in a row, polled every
        100 ms. Gives None, or the process that would not rest by `deadline` with its threads' last
        moves (name, voluntary switches before and after, the others after the slash)."""
        last = {p: threads_of(p) for p in pids}
        still_since = {p: time.monotonic() for p in pids}
        moved = {p: [] for p in pids}
        while True:
            now = time.monotonic()
            if all(now - still_since[p] >= 3.0 for p in pids):
                return None
            if now >= deadline:
                p = min(pids, key=lambda q: still_since[q])
                return p, moved[p]
            time.sleep(0.1)
            for p in pids:
                cur = threads_of(p)
                changed = [t for t in last[p] if t in cur and cur[t][1:] != last[p][t][1:]]
                if changed:
                    still_since[p] = time.monotonic()
                    moved[p] = [f"{cur[t][0]} {last[p][t][1]}->{cur[t][1]}/{last[p][t][2]}->{cur[t][2]}" for t in changed]
                last[p] = cur

    def memory(pid):
        with open(f"/proc/{pid}/status") as f:
            status = dict(l.split(":", 1) for l in f if ":" in l)
        return f"resident {status['VmRSS'].strip()}, anonymous {status['RssAnon'].strip()}, threads {status['Threads'].strip()}"

    # The battery back, so that the app's first value is one with a level.
    tell(fake, fake_out, {"display": {"IsPresent": True, "Percentage": 57}, "battery": {"Capacity": 91}})
    v = value(out.json())
    report(v and v["isPresent"] and v["percentage"] == 57.0, "battery-back", json.dumps(v))

    idle = subprocess.Popen(["node", app_js, "none"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=said, env=app_env)
    report(Lines(idle).next(10.0) == "app: ready", "app-none-ready")
    ready_at = {"an app watching nothing": time.monotonic()}
    app = subprocess.Popen(["node", app_js, "watch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=said, env=app_env)
    app_out = Lines(app)
    ready, line = app_out.next(10.0), app_out.next(10.0)
    ready_at["app"] = time.monotonic()
    shown = json.loads(line) if line else {}
    report(ready == "app: ready" and shown.get("kind") == "value" and shown["value"].get("percentage") == 57,
           "app-value", f"{ready!r}, {line}")
    tell(fake, fake_out, {"display": {"Percentage": 41}})
    line = app_out.next(5.0)
    report(line is not None and json.loads(line).get("value", {}).get("percentage") == 41, "app-change", str(line))
    v = value(out.json())
    report(v and v["percentage"] == 41.0, "change-seen-by-both", "the helper started by this script: " + json.dumps(v))

    # At rest, all at once for 10 seconds: the app, its helper, the first helper (no app reads
    # it but this script), and the app that watches nothing. Not one wakeup of any thread.
    # Node's runtime posts one worker job about 2 s after start (13 of 13 rounds, T570; not a GC,
    # not ours), and a resting app has no wakeup after it. So the window opens once every process
    # has been still for 3 s, which a fixed sleep could not promise on a loaded runner.
    kids = children(app.pid)
    pids = {"app": app.pid, "its helper": kids[0] if kids else None, "a helper alone": helper.pid, "an app watching nothing": idle.pid}
    names = {p: k for k, p in pids.items() if p}
    restless = settle(list(names), ready_at["app"] + 15.0)
    window_at = time.monotonic()
    report(restless is None, "rest-reached",
           f"{window_at - ready_at['app']:.1f} s after the watching app's first value" if restless is None else
           f"{names[restless[0]]} not still for 3 s within 15 s: {', '.join(restless[1])}")
    woke, engine, threads, detail = at_rest(list(names))
    for p, k in names.items():
        if detail.get(p):
            print(f"INFO power.rest-threads: {k}, the window from {window_at - ready_at.get(k, window_at):.1f} s after its ready line: "
                  f"{', '.join(detail[p])}", flush=True)
    lines_at_rest = [l for l in (app_out.next(0.1), out.next(0.1)) if l]
    def counts(*keys):
        return ", ".join(f"{k} {woke.get(pids[k])} wakeups ({threads.get(pids[k], ('-', '-'))[1]} threads"
                         + (f"; the engine's own {engine[pids[k]]}, at most {ENGINE_MOST}" if engine.get(pids[k]) else "") + ")"
                         for k in keys)
    calm = {k: woke.get(pids[k]) == 0 and engine.get(pids[k], 0) <= ENGINE_MOST for k in pids if pids[k]}
    report(len(kids) == 1 and all(calm.get(k) for k in ("app", "its helper", "a helper alone")) and not lines_at_rest,
           "watching-adds-no-wakeups", (f"a line at rest: {lines_at_rest}; " if lines_at_rest else "") + counts("app", "its helper", "a helper alone"))
    report(calm.get("an app watching nothing"), "a-resting-app-has-0-wakeups", counts("an app watching nothing"))
    if kids:
        print(f"INFO power.helper-memory: {memory(kids[0])}", flush=True)
    idle_kids = children(idle.pid)
    report(not idle_kids, "app-none-starts-nothing", f"{len(idle_kids)} children")
    print(f"INFO power.app-memory: watching {memory(app.pid)}; watching nothing {memory(idle.pid)}", flush=True)
    app.stdin.close(); app.wait(5)
    time.sleep(0.2)
    report(not any(os.path.exists(f"/proc/{k}") and open(f"/proc/{k}/stat").read().split()[2] != "Z" for k in kids),
           "app-ends-its-helper")
    idle.stdin.close(); idle.wait(5)

    # The input closed: the helper ends at once.
    t = time.monotonic()
    helper.stdin.close()
    try:
        code = helper.wait(2)
    except subprocess.TimeoutExpired:
        code = None
    report(code == 0, "ends-with-its-input", f"exit {code} in {time.monotonic() - t:.2f} s")

    # The bus goes: the helper ends (the package starts it again).
    helper, out = start_helper()
    out.json(); out.json()
    os.kill(bus_pid, signal.SIGTERM)
    try:
        code = helper.wait(5)
    except subprocess.TimeoutExpired:
        code = None
    report(code is not None, "ends-with-the-bus", f"exit {code}")
    fake.kill()

    # No bus at all (a sandbox without the system bus): no service, and the helper stays.
    helper, out = start_helper({"DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={state}/none"})
    first, line = out.json(), out.json()
    report(first == {"protocol": 1, "family": "power"} and line == {"source": "power.battery", "state": "noService"},
           "no-bus", json.dumps(line))
    report(helper.poll() is None, "no-bus-stays")
    report(out.next(3.5) is None, "no-bus-is-said-once", "two more tries, no line")
    helper.stdin.close()
    report(helper.wait(2) == 0, "no-bus-ends-with-its-input")

    # The first connection or the subscription fails, and the bus is right later: the helper finds
    # it by itself.

    def bus_at(name, rules=""):
        """A bus of its own at `name`; `rules` go in its policy. Gives its process id."""
        path = os.path.join(state, name)
        with open(path + ".conf", "w") as f:
            f.write(f"""<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig><type>session</type><listen>unix:path={path}</listen><policy context="default">
<allow send_destination="*" eavesdrop="true"/><allow receive_sender="*"/><allow own="*"/>{rules}
</policy></busconfig>""")
        if os.path.exists(path):
            os.unlink(path)
        started = subprocess.run(["dbus-daemon", f"--config-file={path}.conf", "--fork", "--print-pid=1"],
                                 capture_output=True, text=True, check=True)
        others.append(int(started.stdout.split()[0]))
        return others[-1]

    def late(name, spoil, first_state):
        """The helper on a bus that is wrong at first (`spoil` makes it so, and gives the way to end
        that), then right, with the service on it."""
        path = os.path.join(state, name)
        its = {"DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={path}", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={path}"}
        put_right = spoil(path)
        t = time.monotonic()
        helper, out = start_helper(its)
        out.json()
        line = out.json(8.0)
        report(line == {"source": "power.battery", "state": first_state}, f"{name}-is-{first_state}",
               f"{json.dumps(line)} after {time.monotonic() - t:.1f} s")
        put_right()
        bus_at(name)
        service = subprocess.Popen([FAKE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=dict(env, **its))
        assert Lines(service).next() == "fake-power: ready"
        t = time.monotonic()
        # The bus may be found just before the service: then "no service" comes first.
        seen = []
        while not seen or (seen[-1] is not None and not value(seen[-1])):
            seen.append(out.json(12.0))
        v = value(seen[-1])
        report(v and v["percentage"] == 57.0, f"{name}-found-by-itself", f"{len(seen)} line(s), {time.monotonic() - t:.1f} s after it was right")
        tell(service, Lines(service), {"display": {"Percentage": 44}})
        v = value(out.json())
        report(v and v["percentage"] == 44.0, f"{name}-then-followed", json.dumps(v))
        helper.stdin.close()
        report(helper.wait(2) == 0, f"{name}-ends-with-its-input")
        service.kill(); service.wait()

    def silent(path):
        taker = socket.socket(socket.AF_UNIX)
        taker.bind(path)
        taker.listen(16)
        return taker.close

    def refusing(path):
        pid = bus_at(os.path.basename(path), '<deny send_destination="org.freedesktop.DBus" '
                     'send_interface="org.freedesktop.DBus" send_member="AddMatch"/>')

        def end():
            # Gone, not only told to go: a bus that ends removes its socket's file, which would be
            # the next one's by then.
            os.kill(pid, signal.SIGTERM)
            while os.path.exists(f"/proc/{pid}") and open(f"/proc/{pid}/stat").read().split()[2] != "Z":
                time.sleep(0.02)
        return end

    late("bus-later", lambda path: lambda: None, "noService")
    late("bus-that-never-answers", silent, "noService")
    late("subscription-refused", refusing, "unknown")

    # On a bus that never answers, the helper ends at once when its input does.
    path = os.path.join(state, "silent")
    done = silent(path)
    helper, out = start_helper({"DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={path}"})
    out.json()
    t = time.monotonic()
    helper.stdin.close()
    report(helper.wait(2) == 0 and time.monotonic() - t < 1.0, "ends-while-it-connects", f"{time.monotonic() - t:.2f} s")
    done()

    # Another family: refused with a usage line, before any line on the output.
    r = subprocess.run([HELPER, "nothing"], capture_output=True, text=True, env=env, timeout=5)
    report(r.returncode == 2 and r.stdout == "", "unknown-family", f"exit {r.returncode}")
finally:
    for pid in [bus_pid, *others]:
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    said.seek(0)
    for line in said.read().decode(errors="replace").splitlines():
        print(f"INFO power.said: {line}", flush=True)

sys.exit(1 if failed else 0)
