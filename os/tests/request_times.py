#!/usr/bin/env python3
"""How long a person waits for the account service, judged (task T1117).

The service writes the time of every request to its own log. The accounts
tests (accounts.py) read that log on every machine they start, before it is
lost, and each part fails when its slowest request of a kind passes the
limit of its kind below. What a test did to a request itself (held it,
killed the service under it, cut the power) is left out by name and counted.

    request_times.py table FILE... [--main FILE]    one table of the times in
        the parts' request-times.json, beside those of a run of main; all
        the times go to standard error, as one list, for the next run's table

Beside each time over its limit a part also says what the disk under the
test machines did in the same seconds (task T1947): a thread of the test on
the runner writes 4 KiB and calls fsync every half second, on the file system
of the machines' disks. It changes no limit and no verdict.

A part also says how fast its machine was (task T1679), so that a slow
product is not taken for a slow machine: the seconds a fixed piece of
computing took before and after the part's tests, and the share of the time
between them that the machine's own host took away (steal). It changes no
limit and no verdict.

Tests without a machine: test_request_times.py.
"""
import json
import os
import sys
import threading
import time

# The fixed piece of computing: this many turns of a loop, one thread.
TURNS = 3_000_000
# What it takes on a hosted runner, in seconds: the middle of 70 readings in 35
# parts of two runs, 2026-12-26, all between 0.09 and 0.19.
USUAL = 0.15
# The reading at the start of the part under way.
BEFORE = None

# The disk's probe: the pause between two writes, and the seconds before a
# request whose writes count with it (a disk that stood still just before is
# what a request's first write waits for).
PROBE_EVERY = 0.5
PROBE_BEFORE = 3

# (kind, condition): the limit in seconds, and what was measured: 13 runs,
# 2026-12-20 to 2026-12-24, on GitHub's x86_64 runners. A condition is
# what a test makes happen around a request (accounts-guest.py, `condition`);
# without a row of its own, it has the limit of the plain kind. None is above
# 10 s without its reason.
# The service names a slow request in its journal by the plain rows and `GIVEN`,
# the one condition it can tell: the same numbers are in
# os/accounts/src/slow.rs.
AT_ONCE = "two accounts at once"
SAME = "beside another request of the same account"
STAY = "programs that do not end when asked"
NEVER = "a write that never ends"
GIVEN = "an emptied folder given back"
MANY = "many passwords at once"
LIMITS = {
    ("create", ""): (7, "4.7 s, beside heavy writing; half are under 3.7 s"),
    # The first account, once its recovery key is confirmed (T863).
    ("confirm", ""): (3, "not measured on a runner yet"),
    ("signin", ""): (5, "2.0 s, on a partition of 1 TB; half are under 1.1 s"),
    ("passwd", ""): (8, "6.1 s, beside heavy writing; half are under 5.1 s"),
    ("repair", ""): (10, "3.9 s"),
    ("signout", ""): (5, "1.5 s, of a person who was writing without a pause; half are under 0.2 s"),
    ("signout-all", ""): (10, "3.7 s: it waits for the requests under way"),
    ("update", ""): (3, "0.9 s"),
    # A person's own program asks for what an update does (T1813).
    ("change", ""): (3, "0.3 s"),
    # And for what a password change does.
    ("set-password", ""): (8, "5.3 s"),
    # The same without a derivation: the password was checked before it.
    ("new-recovery-key", ""): (3, "not measured on a runner yet"),
    # The derivation for the password that an administrator gives (T2341).
    ("reset-password", ""): (8, "not measured on a runner yet"),
    # As a new recovery key.
    ("protect", ""): (3, "not measured on a runner yet"),
    # The password's own check is part of it.
    ("unprotect", ""): (5, "not measured on a runner yet"),
    # A sign-out and a wipe in one.
    ("remove-own", ""): (3, "0.24 s"),
    ("remove", ""): (3, "0.31 s"),
    ("set-administrator", ""): (3, "0.08 s"),
    ("set-app-data-changes", ""): (3, "0.04 s"),
    ("set-dev-mode", ""): (3, "not measured on a runner yet"),
    ("wipe", ""): (3, "0.2 s"),
    ("room", ""): (10, "it moves space out of the open folders"),
    ("admin", ""): (2, "0.03 s"),
    ("list", ""): (2, "a few ms"),
    ("status", ""): (2, "a few ms"),
    # Asked by the screen rules (T1757).
    ("computer-state", ""): (2, "not measured on a runner yet"),
    ("space", ""): (2, "0.07 s"),
    ("ping", ""): (2, "under 1 ms"),
    ("reconcile", ""): (2, "0.02 s"),
    # One derivation, as a sign-in makes (T1305).
    ("check", ""): (5, "2.42 s, 1.42 s in the middle of 38"),
    # The programs have 5 s to end, then they are ended.
    ("signout", STAY): (10, "5.5 s"),
    ("wipe", STAY): (10, "5.3 s"),
    # It waits for the first one, which may be a password change.
    ("signout", SAME): (10, "5.3 s"),
    ("update", SAME): (10, "1.0 s"),
    # It waits for its turn for 10 s at most; one that says "busy" then is not
    # in the log.
    ("change", SAME): (12, "10 s and its own time"),
    # Measured with T1135's change (runs 51488384999, 51491865146 and
    # 51491879444). Creations are made one after another, and the second waits
    # for the first. Passwords are checked at the same time, on the same four
    # processors.
    ("create", AT_ONCE): (10, "7.3 s"),
    # Both measured before T1178, with the checks side by side; since then they
    # take turns. To be measured again before either is lowered.
    ("passwd", AT_ONCE): (15, "11.0 s, beside a busy program"),
    ("signin", AT_ONCE): (8, "4.7 s, beside a busy program"),
    # Behind the other account's check (T1178's turns).
    ("check", AT_ONCE): (8, "2.85 s"),
    # A check at a time (T1178): behind one check of each of three other
    # accounts.
    ("signin", MANY): (8, "not measured on a runner yet; four checks of 1.0 to 1.65 s"),
    # Above 10 s: the sign-out waits for the write, twice 5 s, before it takes
    # the key away under it.
    ("signout", NEVER): (15, "10.2 s"),
    # Above 10 s: where the room goes to someone, the sign-out moves the
    # folder's last blocks down for 10 s at most (T617), then closes it.
    ("signout", GIVEN): (15, "3.2 s, of three (run 51506429826)"),
}


def compute(turns=TURNS):
    """The seconds the fixed piece of computing takes now."""
    t0 = time.perf_counter()
    x = 0
    for i in range(turns):
        x = (x * 31 + i) & 0xffffff
    return time.perf_counter() - t0


def ticks(path="/proc/stat"):
    """(taken away, all) of the processors' time since the start, in ticks;
    None where there is none to read."""
    try:
        with open(path) as f:
            n = [int(x) for x in f.readline().split()[1:]]
        # user nice system idle iowait irq softirq steal; guest time is in user.
        return n[7], sum(n[:8])
    except (OSError, ValueError, IndexError):
        return None


def host_begin():
    """A part's tests begin: read the machine."""
    global BEFORE
    BEFORE = (compute(), ticks())


def host_end():
    """A part's tests are over: how fast the machine was, None without a
    reading at their start."""
    if BEFORE is None:
        return None
    (seconds, t0), t1 = BEFORE, ticks()
    steal = None
    if t0 and t1 and t1[1] > t0[1]:
        steal = round(100 * (t1[0] - t0[0]) / (t1[1] - t0[1]), 1)
    return {"before": round(seconds, 3), "after": round(compute(), 3), "steal": steal}


def speed(host):
    """What `host` says of the machine, in words."""
    steal = "" if host["steal"] is None else f", {host['steal']} % of its time taken away"
    return f"the machine's fixed computing took {max(host['before'], host['after']) / USUAL:.1f} times its usual time{steal}"


class Disk:
    """Small writes to the file system of `folder`, each with its fsync, while
    a part runs: what the disk did in the seconds of a request. Nothing here
    raises: what could not be read is said."""

    def __init__(self, folder, every=PROBE_EVERY):
        self.path, self.every = os.path.join(folder, "disk-probe"), every
        # (began, seconds): began by the runner's clock, seconds by one that
        # nothing sets back. `busy`: the write under way, as (began, then).
        self.writes, self.busy, self.fault = [], None, None
        self.over = threading.Event()
        self.thread = threading.Thread(target=self.run, daemon=True)

    def start(self):
        try:
            self.thread.start()
        except RuntimeError as e:
            self.fault = str(e)
        return self

    def stop(self):
        """A write that the disk still holds is not waited for."""
        self.over.set()
        if self.thread.ident is not None:
            self.thread.join(2)

    def run(self):
        fd = None
        try:
            fd = os.open(self.path, os.O_WRONLY | os.O_CREAT, 0o600)
            while not self.over.is_set():
                began, then = time.time(), time.monotonic()
                self.busy = (began, then)
                os.pwrite(fd, b"\0" * 4096, 0)
                os.fsync(fd)
                self.writes.append((began, time.monotonic() - then))
                self.busy = None
                self.over.wait(self.every)
        except OSError as e:
            self.fault, self.busy = str(e), None
        finally:
            if fd is not None:
                os.close(fd)

    def seen(self):
        """(began, seconds, still under way) of every write so far."""
        busy = self.busy
        done = [(began, seconds, False) for began, seconds in list(self.writes)]
        if busy and not (done and done[-1][0] == busy[0]):
            done.append((busy[0], time.monotonic() - busy[1], True))
        return done

    def unread(self):
        return f" ({self.fault})" if self.fault else ""

    def beside(self, r):
        """What the disk did beside the request `r`, in words."""
        if r.get("at") is None:
            return "the disk: not known, the request's time is not matched to the runner's clock"
        a, b = r["at"] - PROBE_BEFORE, r["at"] + r["seconds"]
        found = [w for w in self.seen() if w[0] <= b and w[0] + w[1] >= a]
        if not found:
            return f"the disk: not known, no small write was made in those seconds{self.unread()}"
        _, seconds, open_ = max(found, key=lambda w: w[1])
        return (f"the slowest of {len(found)} small writes to the disk in those seconds and {PROBE_BEFORE} s before took "
                f"{'over ' if open_ else ''}{seconds:.3f} s")

    def summary(self):
        """One line for the whole part."""
        s = sorted(w[1] for w in self.seen())
        if not s:
            return f"the disk under the test machines: not known{self.unread()}"
        return (f"the disk under the test machines: {len(s)} small writes, the middle one {s[len(s) // 2]:.3f} s, "
                f"the slowest {s[-1]:.3f} s" + (f"; then the probe stopped{self.unread()}" if self.fault else ""))


class Box:
    """The requests of one machine, over its boots."""

    def __init__(self, name):
        self.name = name
        self.requests, self.faults, self.unsaid = [], [], []
        self.boot = 0
        self.start()

    def start(self):
        """A new boot: the log and the notes start again."""
        self.next, self.begun, self.notes, self.boot = 0, {}, [], self.boot + 1

    def add(self, res, read=None):
        """What the guest read (accounts-guest.py, `cmd_requests`). `read`:
        the runner's time when its answer came, which places each request on
        the runner's clock (`at`), good to the time the answer took."""
        ahead = read - res["now"] / 1e9 if read is not None and "now" in res else None
        self.next = res["next"]
        self.notes = res["notes"]
        self.begun.update({b[0]: b for b in res["begun"]})
        self.unsaid = res["unsaid"]
        for t, op, user, ok, seconds, error, steps in res["ends"]:
            self.begun.pop(t, None)
            self.requests.append({"part": self.name, "boot": self.boot, "t": t, "op": op, "user": user, "ok": ok,
                                  "seconds": seconds, "error": error, "steps": steps})
            if ahead is not None:
                self.requests[-1]["at"] = round(t / 1e9 + ahead, 3)
        for r in self.requests:
            if r["boot"] == self.boot:
                r.update(noted(self.notes, r["t"], r["op"], r["user"], ended=True))

    def end(self, cut=None):
        """The boot is over. `cut`: (op, user) of the request the power was
        cut under, whose line went with the machine."""
        for t, op, user in self.begun.values():
            out = noted(self.notes, t, op, user).get("out")
            if out is None:
                self.faults.append(f"boot {self.boot}: {op} of {user} began and never ended")
            self.left(op, user, out or "never ended")
        if cut:
            self.left(*cut, "the power cut under it")
        self.faults += [f"boot {self.boot}: {x}" for x in self.unsaid]
        self.begun, self.unsaid = {}, []

    def left(self, op, user, why):
        self.requests.append({"part": self.name, "boot": self.boot, "t": 0, "op": op, "user": user, "ok": False,
                              "seconds": None, "error": "", "out": why})


def noted(notes, t, op, user, ended=False):
    """What the test's notes say of the request that began at `t`. One that
    ended before the service was killed is judged like any other."""
    out = {}
    for n in notes:
        if not n["t0"] <= t <= n["t1"]:
            continue
        if "condition" in n:
            out["condition"] = n["condition"]
        elif (n["op"], n["user"]) == (op, user) and not (ended and n["what"] == "killed"):
            out["out"] = n["what"]
    return out


def row(r, limits):
    """The row of LIMITS that a request is judged by."""
    k = (r["op"], r.get("condition", ""))
    return k if k in limits else (r["op"], "")


def limit(op, condition=""):
    """The most seconds a request may take."""
    return LIMITS[row({"op": op, "condition": condition}, LIMITS)][0]


def times(requests):
    """The times of `requests`, in order, without what was left out."""
    return sorted(r["seconds"] for r in requests if r.get("out") is None)


def middle_slowest(s):
    return f"{s[len(s) // 2]:>8.2f} {s[-1]:>8.2f}" if s else f"{'-':>8} {'-':>8}"


def split(r):
    """The parts of the request `r` that took 0.05 s or more, and what has no
    name, as the service's journal says it (os/accounts/src/slow.rs, `line`)."""
    other = max(r["seconds"] - sum(t for _, t in r["steps"]), 0)
    return "".join(f"{name} {t:.2f} s, " for name, t in r["steps"] if t >= 0.05) + f"other {other:.2f} s"


def judge(requests, faults=(), limits=None, main=None, host=None, disk=None):
    """(what is wrong, the table's lines). Nothing collected is wrong too.
    `main`: the requests of a run of main, shown beside these, not judged.
    `host`: how fast the machine was (host_end), said once and beside each
    time over its limit. `disk`: the part's Disk, the same way."""
    limits = LIMITS if limits is None else limits
    bad, rows = list(faults), {}
    for r in requests:
        rows.setdefault(row(r, limits), []).append(r)
    if not any(r.get("out") is None for r in requests):
        bad.append("no request's time was collected")
    lines = [f"{'request':<52} {'times':>5} {'middle':>8} {'slowest':>8} {'limit':>6}  "
             + (f"{'main: middle, slowest':>21}  " if main is not None else "") + "left out"]
    for k, rs in sorted(rows.items()):
        name = k[0] + (f", {k[1]}" if k[1] else "")
        most = limits.get(k, (None,))[0]
        s = times(rs)
        out = {}
        for r in rs:
            if r.get("out") is not None:
                out[r["out"]] = out.get(r["out"], 0) + 1
        lines.append(f"{name:<52} {len(s):>5} {middle_slowest(s)} {most if most is not None else 'none':>6}  "
                     + (f"{middle_slowest(times(r for r in main if row(r, limits) == k)):>21}  " if main is not None else "")
                     + ", ".join(f"{n} {w}" for w, n in sorted(out.items())))
        if most is None:
            bad.append(f"{name}: a kind of request with no limit")
            continue
        for r in rs:
            if r.get("out") is None and r["seconds"] > most:
                bad.append(f"{name} of {r['user']}: {r['seconds']:.1f} s, over its limit of {most} s ({r['part']}, boot {r['boot']}"
                           + (f", refused: {r['error']}" if not r["ok"] else "") + ")"
                           + (f": {split(r)}" if r.get("steps") else "")
                           + (f"; {r['beside']}" if r.get("beside") else "")
                           + (f"; {speed(host)}" if host else "")
                           + (f"; {disk.beside(r)}" if disk else ""))
    signins = [r for r in requests if r["op"] == "signin" and r.get("out") is None and r.get("steps")]
    if signins:
        r = max(signins, key=lambda r: r["seconds"])
        lines.append(f"the slowest sign-in, of {r['user']} ({r['part']}, boot {r['boot']}), {r['seconds']:.2f} s: {split(r)}")
    if host:
        lines.append(speed(host))
    if disk:
        lines.append(disk.summary())
    return bad, lines


def main():
    args = sys.argv[1:]
    beside = None
    if "--main" in args:
        i = args.index("--main")
        with open(args[i + 1]) as f:
            beside = json.load(f)
        del args[i:i + 2]
    if len(args) < 2 or args[0] != "table":
        sys.exit(__doc__)
    requests = []
    for p in args[1:]:
        with open(p) as f:
            requests += json.load(f)
    print("\n".join(judge(requests, main=beside)[1]))
    json.dump(requests, sys.stderr)


if __name__ == "__main__":
    main()
