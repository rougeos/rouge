"""The helper's power family against a stand-in power service on a private bus (T570).

    python3 tests/power.py TARGET_DIR

TARGET_DIR holds kit-system and kit-system-fake-power (cargo's release folder). Prints one
PASS or FAIL line a case, and exits non-zero on any FAIL. The cases are the apps side's: no
service, a value, what is not known as null (never 0), no battery as a value of its own, the
service going and coming back (a reconnect), the bus going, no bus at all; and the helper at rest:
no line and no wakeup of any of its threads in 10 seconds.
"""
import json, os, select, signal, subprocess, sys, tempfile, time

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


def wakeups(pid):
    """Each thread's count of switches (voluntary and not), by thread id."""
    return {tid: v + n for tid, (_, v, n) in threads_of(pid).items()}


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
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address=unix:path={bus_path}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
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
    proc = subprocess.Popen([HELPER, "power"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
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
                 "timeToFull": None, "health": 91.0, "chargeCycles": 212.0}, "value", json.dumps(v))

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

    # The same values again: no line.
    tell(fake, fake_out, {"display": {"Percentage": 58}})
    report(out.next(1.0) is None, "no-line-without-a-change")

    # The battery goes: what only a battery says is not known.
    tell(fake, fake_out, {"battery": None})
    v = value(out.json())
    report(v and v["isPresent"] and (v["chargeCycles"], v["health"]) == (None, None), "battery-device-gone", json.dumps(v))

    # The service goes (no service), and comes back (read again, with its new values).
    fake.stdin.write(b"quit\n"); fake.stdin.flush(); fake.wait(5)
    line = out.json()
    report(line == {"source": "power.battery", "state": "noService"}, "service-gone", json.dumps(line))
    fake, fake_out = start_fake()
    v = value(out.json())
    report(v and v["percentage"] == 57.0 and v["chargeCycles"] == 212.0, "service-back", json.dumps(v))

    # A machine with no battery: the service runs, and says so. Not the same as no service.
    tell(fake, fake_out, {"display": {"IsPresent": False, "Percentage": 0}, "battery": None})
    v = value(out.json())
    report(v == {"isPresent": False, "percentage": None, "state": None, "timeToEmpty": None, "timeToFull": None,
                 "health": None, "chargeCycles": None}, "no-battery", json.dumps(v))

    # An app: Node with the package, watching the battery through a helper it starts itself. At
    # rest, neither the app nor its helper wakes in 10 seconds. And an app that watches nothing
    # starts nothing and does not wake either.
    app_js = os.path.join(os.path.dirname(os.path.abspath(__file__)), "app.mjs")
    app_env = dict(env, KIT_SYSTEM_HELPER=HELPER)

    def children(pid):
        kids = []
        for tid in os.listdir(f"/proc/{pid}/task"):
            try:
                with open(f"/proc/{pid}/task/{tid}/children") as f:
                    kids += [int(k) for k in f.read().split()]
            except FileNotFoundError:
                pass
        return kids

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

    idle = subprocess.Popen(["node", app_js, "none"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=app_env)
    report(Lines(idle).next(10.0) == "app: ready", "app-none-ready")
    ready_at = {"an app watching nothing": time.monotonic()}
    app = subprocess.Popen(["node", app_js, "watch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=app_env)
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
    helper.stdin.close(); helper.wait(2)

    # Another family: refused with a usage line, before any line on the output.
    r = subprocess.run([HELPER, "nothing"], capture_output=True, text=True, env=env, timeout=5)
    report(r.returncode == 2 and r.stdout == "", "unknown-family", f"exit {r.returncode}")
finally:
    try:
        os.kill(bus_pid, signal.SIGTERM)
    except ProcessLookupError:
        pass

sys.exit(1 if failed else 0)
