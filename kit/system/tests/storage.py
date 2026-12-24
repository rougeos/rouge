"""The helper's storage family against files written as the account service writes them (T1379, T803):
a new file, mode 0440, renamed over the old one.

    python3 tests/storage.py TARGET_DIR

TARGET_DIR holds kit-system and kit-system-fake-helper (cargo's release folder). The stand-in helper
takes the folder and the user a file must be of from the check; the shipped program has its own.
Prints one PASS or FAIL line a case, and exits non-zero on any FAIL.
"""
import json, os, select, subprocess, sys, tempfile, time

target = sys.argv[1]
HELPER = os.path.join(target, "kit-system-fake-helper")
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} storage.{name}{': ' + detail if detail and not ok else ''}", flush=True)
    failed += not ok


def boot():
    return time.clock_gettime(time.CLOCK_BOOTTIME)


class Lines:
    """The helper's output, one line at a time, read from the raw descriptor."""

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

    def until(self, wanted, timeout=5.0):
        """The first line that `wanted` takes, and all before it."""
        seen, end = [], time.monotonic() + timeout
        while True:
            line = self.next(max(0, end - time.monotonic()))
            if line is None:
                return None, seen
            seen.append(line)
            if wanted(line):
                return line, seen


root = tempfile.mkdtemp(prefix="t1379-storage-")
# Neither of the two folders is there at first.
folder = os.path.join(root, "rouge", "space")
path = os.path.join(folder, f"{os.getuid()}.json")
NONE = {"source": "storage.report", "state": "noService"}


def reading(**changed):
    """A reading as the service writes it; a field given None is left out."""
    whole = {"version": 1, "serial": 812, "taken": int(boot()), "view": "own", "capacity": 1000, "used": 100,
             "free": 200, "shared": 300, "others": 150, "system": 200, "kept": 50, **changed}
    return {name: value for name, value in whole.items() if value is not None}


def put(what):
    """Replaces the file, as the service does."""
    fresh = path + ".new"
    with open(fresh, "wb") as f:
        f.write(what if isinstance(what, bytes) else json.dumps(what).encode())
    os.chmod(fresh, 0o440)
    os.rename(fresh, path)


def admin(**changed):
    accounts = [{"key": "a", "user": "marked-bob", "holds": 100}, {"key": "b", "holds": 30},
                {"key": "c", "holds": 20}]
    return reading(view="admin", accounts=accounts, **changed)


def whole(n):
    return {"kind": "whole", "bytes": n}


def value(line):
    return line["value"] if line and line.get("state") == "value" else None


def start(owner=None):
    env = dict(os.environ, KIT_FAKE_UNITS=root, KIT_FAKE_SPACE=folder,
               KIT_FAKE_SPACE_OWNER=str(os.getuid() if owner is None else owner))
    proc = subprocess.Popen([HELPER, "storage"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
    return proc, Lines(proc)


def shows(name, what, check, detail=""):
    """Puts `what`, and judges the next line."""
    put(what)
    line = out.next()
    try:
        ok = line is not None and check(line)
    except (KeyError, TypeError):
        # A line of another shape than the one looked for.
        ok = False
    report(ok, name, detail or json.dumps(line))


def silent(name, what, seconds=1.0):
    put(what)
    line = out.next(seconds)
    report(line is None, name, json.dumps(line))


def switches(pid):
    total = 0
    for tid in os.listdir(f"/proc/{pid}/task"):
        with open(f"/proc/{pid}/task/{tid}/status") as f:
            total += sum(int(line.split(":")[1]) for line in f if "ctxt_switches" in line)
    return total


def at_rest(name, pid):
    """No thread of the helper wakes in 3 s: nothing polls."""
    time.sleep(0.5)
    before = switches(pid)
    time.sleep(3)
    woke = switches(pid) - before
    report(woke == 0, name, f"{woke} wakeups")


helper, out = start()
line = out.next()
report(line == {"protocol": 1, "family": "storage"}, "first-line", json.dumps(line))
line = out.next()
report(line == NONE, "no-folder", json.dumps(line))
at_rest("rest-with-no-folder", helper.pid)

os.makedirs(folder)
shows("folder-comes", reading(), lambda l: value(l) == {
    "view": "own", "capacity": whole(1000), "used": whole(100), "free": whole(200), "shared": whole(300),
    "others": whole(150), "system": whole(200), "kept": whole(50)})
at_rest("rest-with-a-reading", helper.pid)

# The one clock: a timer that counts while the computer sleeps, set to a moment and not a length.
timers = []
for fd in os.listdir(f"/proc/{helper.pid}/fd"):
    if "timerfd" in os.readlink(f"/proc/{helper.pid}/fd/{fd}"):
        with open(f"/proc/{helper.pid}/fdinfo/{fd}") as f:
            timers.append(dict(line.strip().split(":", 1) for line in f if ":" in line))
found = [(t["clockid"].strip(), t["settime flags"].strip()) for t in timers]
report(found == [(str(time.CLOCK_BOOTTIME), "01")], "timer-on-boot-time", str(found))

silent("renewal-says-nothing", reading())
silent("another-serial-with-nothing-new-says-nothing", reading(serial=900))
shows("replaced-at-equal-totals", reading(used=90, free=210), lambda l: value(l)["used"] == whole(90))

shows("states-in-part-and-missing", reading(others=0, others_partial="busy", system=None, system_missing="not-read",
                                            used=0),
      lambda l: value(l)["others"] == {"kind": "partial", "bytes": 0, "reason": "busy"}
      and value(l)["system"] == {"kind": "missing", "reason": "not-read"} and value(l)["used"] == whole(0))
shows("unknown-reason", reading(others_partial="later-word"),
      lambda l: value(l)["others"] == {"kind": "partial", "bytes": 150, "reason": "not-known"})

shows("administrator-with-two-folders-of-no-account", admin(), lambda l: value(l)["accounts"] == [
    {"key": "a", "user": "marked-bob", "holds": whole(100)}, {"key": "b", "holds": whole(30)},
    {"key": "c", "holds": whole(20)}])
# The same totals.
put(reading())
line = out.next()
report(value(line) is not None and "accounts" not in value(line) and "marked" not in json.dumps(line),
       "administrator-rights-lost", json.dumps(line))
put(admin())
out.next()
shows("figure-not-merged", reading(others=None, others_missing="busy"),
      lambda l: value(l)["others"] == {"kind": "missing", "reason": "busy"} and "accounts" not in value(l))


def unreadable(name, what):
    """From a reading with an administrator's lines to `what`: it is dropped at once, and comes
    again with the next good file."""
    put(admin())
    out.until(lambda l: value(l) and "accounts" in value(l), 2)
    what()
    line = out.next()
    report(line == NONE, name, json.dumps(line))
    put(reading())
    line, _ = out.until(value)
    report(line is not None and "accounts" not in value(line), name + "-then-a-good-one", json.dumps(line))


def linked():
    other = os.path.join(root, "elsewhere.json")
    if not os.path.exists(other):
        with open(other, "w") as f:
            json.dump(reading(used=1), f)
    os.symlink(other, path + ".new")
    os.rename(path + ".new", path)


def pipe():
    os.mkfifo(path + ".new")
    os.rename(path + ".new", path)


unreadable("not-json", lambda: put(b"{"))
unreadable("unknown-version", lambda: put(reading(version=2)))
unreadable("figure-with-neither", lambda: put(reading(used=None)))
unreadable("key-twice", lambda: put(reading(view="admin", accounts=[{"key": "a", "holds": 1}] * 2)))
unreadable("too-large", lambda: put(reading(padding="x" * 300_000)))
unreadable("a-symbolic-link", linked)
unreadable("a-pipe", pipe)

put(admin())
out.until(lambda l: value(l) and "accounts" in value(l), 2)
os.unlink(path)
line = out.next()
report(line == NONE, "service-stops-its-file", json.dumps(line))
os.rmdir(folder)
os.rmdir(os.path.dirname(folder))
line = out.next(1)
report(line is None, "folder-goes", json.dumps(line))
os.makedirs(folder)
put(reading())
line = out.next()
report(value(line) is not None and "accounts" not in value(line), "service-returns", json.dumps(line))
put(admin())
out.next()
# The folder goes with the file still in it.
os.rename(folder, folder + ".gone")
line = out.next()
report(line == NONE, "folder-moved-away", json.dumps(line))
os.rename(folder + ".gone", folder)
line = out.next()
report(value(line) is not None, "folder-back", json.dumps(line))

# Replaced over and over while it is read: every line is one of the two readings, whole.
put(reading(used=1, free=299))
out.next()
for i in range(400):
    put(reading(used=2, free=298) if i % 2 == 0 else reading(used=1, free=299))
put(reading(used=3, free=297))
line, seen = out.until(lambda l: value(l) and value(l)["used"] == whole(3))
torn = [l for l in seen if not value(l) or (value(l)["used"]["bytes"] + value(l)["free"]["bytes"]) != 300]
report(line is not None and not torn, "replaced-while-read", f"{len(seen)} lines, {len(torn)} not whole: {torn[:2]}")


def expires(name, taken):
    """The reading taken at `taken` goes when its age is 31, not a second off."""
    line = out.next(taken + 31 - boot() + 3)
    at = boot()
    report(line == NONE and taken + 31 <= at < taken + 31.9, name,
           f"{json.dumps(line)} at an age of {at - taken:.2f} s")


shows("too-old-at-31", reading(taken=int(boot()) - 31), lambda l: l == NONE)
# Just after a second begins, so that an age of 30 has nearly a second left.
while boot() % 1 > 0.1:
    time.sleep(0.01)
taken = int(boot()) - 30
shows("current-at-30", reading(taken=taken), lambda l: value(l) is not None)
expires("gone-at-31", taken)
put(reading())
out.next()
shows("taken-later-than-now", reading(taken=int(boot()) + 5), lambda l: l == NONE)

first = int(boot()) - 25
shows("before-a-renewal", reading(taken=first), lambda l: value(l) is not None)
renewed = int(boot()) - 20
silent("renewal-near-the-end-says-nothing", reading(taken=renewed))
# Past the first one's end, the renewed one is still there, and then goes at its own.
expires("renewal-renews-the-age", renewed)

helper.stdin.close()
report(helper.wait(2) == 0, "ends-with-its-input")

put(reading())
helper, out = start(owner=os.getuid() + 1)
out.next()
line = out.next()
report(line == NONE, "a-file-of-another-owner", json.dumps(line))
helper.stdin.close()
helper.wait(2)

sys.exit(1 if failed else 0)
