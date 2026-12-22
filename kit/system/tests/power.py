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
    out = {}
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{tid}/status") as f:
                fields = dict(l.split(":", 1) for l in f if ":" in l)
            out[tid] = int(fields["voluntary_ctxt_switches"]) + int(fields["nonvoluntary_ctxt_switches"])
        except FileNotFoundError:
            pass
    return out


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

    # At rest: no line, and not one wakeup of any of the helper's threads in 10 seconds.
    time.sleep(1.0)
    before = wakeups(helper.pid)
    line = out.next(10.0)
    after = wakeups(helper.pid)
    woke = {t: after[t] - before[t] for t in before if t in after and after[t] != before[t]}
    report(line is None and not woke and set(before) == set(after), "rest-0-wakeups",
           f"{len(before)} threads, {sum(woke.values())} wakeups in 10 s"
           + (f" (by thread: {woke}, threads before {sorted(before)}, after {sorted(after)})" if woke or set(before) != set(after) else "")
           + (f"; a line: {line}" if line else ""))
    with open(f"/proc/{helper.pid}/status") as f:
        status = dict(l.split(":", 1) for l in f if ":" in l)
    print(f"INFO power.helper-memory: resident {status['VmRSS'].strip()}, anonymous {status['RssAnon'].strip()}, "
          f"threads {status['Threads'].strip()}", flush=True)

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
