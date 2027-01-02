#!/usr/bin/env python3
"""Guest side of the accounts tests (specs 23 and 26; the stress test of
spec 04 section 14.1). Runs as root inside the booted TEST image, standard library
only. os/tests/accounts.py copies it to /run/ag/ag.py at every boot and runs
one command at a time:

    ag.py setup USER[:admin] ...      create the users (state: passwords)
    ag.py check [--rk USER]           every user signs in, files checked, signs out
    ag.py op ID KIND USER [NEWPW [INTERRUPT AFTER]]
                                      one request, for Parts B and P (marks on /dev/hvc0)
    ag.py pwcheck USER OLD NEW EXPECT after an interrupted password change: which opens
    ag.py pam USER PASSWORD           sign in through PAM (the service rouge-signin)
    ag.py diskuse USER                what a folder takes on the partition, and gives back
    ag.py largedisk USER              the partition grown to its (larger) disk; sign-in and out timed
    ag.py prep USER in|out            sign USER in or out
    ag.py calibrate                   time each request kind
    ag.py partA ROUNDS | partC [META_ROUNDS] | partD PAIRS | partE N
    ag.py crashscan SINCE             service crashes in this boot's journal
    ag.py first [LAST]                FA1 to FA4, or to LAST: the first account, on a machine with none
    ag.py homed-ran                   whether systemd-homed or its helpers ran this boot
    ag.py empty-records               Part F: empty the machine area's account records
    ag.py requests FROM               the service's own times of the requests since byte FROM of its log

The test state (passwords, recovery keys, the files written and their
hashes, recent requests per user) lives in /run/ag/state.json; the
host pushes it before a command and reads it back after, so it survives a
power cut on the host side. Every command prints one JSON object on its
last line.

Every request goes through the account service's client (rouge-accounts).
The checks read the kernel's view (mounts, device-mapper).
"""
import base64
import collections
import contextlib
import ctypes
import errno
import fcntl
import glob
import hashlib
import json
import os
import pwd
import random
import re
import select
import shutil
import signal
import socket
import stat
import subprocess
import sys
import threading
import time
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402

AG = "/run/ag"
STATE = f"{AG}/state.json"
FE = "/usr/bin/rouge-accounts"
WINDOWS = "/run/rouge/accounts/windows.log"
PAUSE = "/run/rouge/accounts/test-pause"
PAUSED = "/run/rouge/accounts/test-paused"
AREA = "/var/lib/rouge/area/accounts"
# The users' partition: where the images are. Spec 26 section 2 moved them
# off /home (now in memory); an image built before that has them in /home.
IMAGES = "/var/lib/rouge/homes" if os.path.isdir("/var/lib/rouge/homes") else "/home"
FOLDERS = ("apps", "config", "files", "trash")
# homed refused more than 30 authenticating requests (sign-in, password
# check, password change, record change) per user per minute
# (DEFAULT_RATELIMIT_BURST in systemd's user-record.c). Our service has no
# such limit (spec 26 section 11); the tests keep the same pace as before,
# so the counts and timings stay comparable.
PACE_LIMIT, PACE_WINDOW = 25, 60.0
COUNTED = {"signin", "passwd", "update", "admin"}

S = {}
LOCK = threading.RLock()


# --- state, log, console marks ---------------------------------------------

def load():
    global S
    with open(STATE) as f:
        S = json.load(f)
    S.setdefault("users", {})
    S.setdefault("pace", {})
    S.setdefault("events", [])


def save():
    with LOCK:
        tmp = STATE + ".tmp"
        with open(tmp, "w") as f:
            json.dump(S, f)
            f.flush()
            os.fsync(f.fileno())
        os.replace(tmp, STATE)


def log(msg):
    line = f"{time.strftime('%H:%M:%S')} {msg}"
    print(line, file=sys.stderr, flush=True)
    with open(f"{AG}/driver.log", "a") as f:
        f.write(line + "\n")


def mark(text):
    """A line on the second console (/dev/hvc0), which the host logs to a
    file: it is still there after a power cut."""
    try:
        fd = os.open("/dev/hvc0", os.O_WRONLY | os.O_NOCTTY | os.O_APPEND)
        os.write(fd, f"\nAGMARK {time.time_ns()} {text}\n".encode())
        os.close(fd)
    except OSError:
        pass


def event(kind, **kw):
    """Something the host must count: a failed request, a check that failed."""
    with LOCK:
        e = {"t": time.time(), "kind": kind}
        e.update(kw)
        S["events"].append(e)
    log(f"EVENT {kind} {json.dumps(kw)}")


# --- the account service ------------------------------------------------------

def pace(user):
    while True:
        with LOCK:
            now = time.time()
            ts = [t for t in S["pace"].get(user, []) if now - t < PACE_WINDOW]
            S["pace"][user] = ts
            if len(ts) < PACE_LIMIT:
                ts.append(now)
                return
            wait = PACE_WINDOW - (now - ts[0]) + 0.05
        time.sleep(wait)


def fe(*args, env=None, timeout=900):
    """One request through the account service. Returns (ok, reply, seconds)."""
    op = args[0]
    if op in COUNTED and len(args) > 1:
        pace(args[1])
    e = {k: v for k, v in os.environ.items() if k not in ("PASSWORD", "NEWPASSWORD", "RECOVERYKEY")}
    e.update(env or {})
    t0 = time.time()
    try:
        r = subprocess.run([FE, *args], env=e, capture_output=True, text=True, timeout=timeout)
        out, code = r.stdout.strip(), r.returncode
    except subprocess.TimeoutExpired:
        out, code = '{"ok": false, "error": "client timed out"}', -1
    secs = time.time() - t0
    reply = parse_reply(out, code, r.stderr if code != -1 else "")
    ok = code == 0 and reply.get("ok") is True
    return ok, reply, secs


def parse_reply(out, code, stderr=""):
    """The service's answer as the client printed it. `parsed` is set only
    for a whole JSON object with a boolean `ok` (and a text `error` when ok
    is false): anything else is not an answer, whatever it contains."""
    if not out:
        return {"ok": False, "error": f"no reply (exit {code}): {stderr[-300:]}"}
    try:
        reply = json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return {"ok": False, "error": f"unparsable reply: {out[-300:]}"}
    if not isinstance(reply, dict) or not isinstance(reply.get("ok"), bool) \
            or (reply["ok"] is False and not isinstance(reply.get("error"), str)):
        return {"ok": False, "error": f"not an answer: {out[-300:]}"}
    reply["parsed"] = True
    return reply


def wrong_password(reply):
    """The service said the password is wrong, and nothing else: a parsed
    answer whose error is classified BadPassword."""
    return bool(reply.get("parsed")) and reply.get("ok") is False and reply.get("error", "").startswith("BadPassword:")


def landed(interrupt, t_start, t_end, kill, ok):
    """Whether an interruption counts (spec 26 section 12): carried out (the
    kill command succeeded), asked for after the request started and before
    it ended; for a kill, the request also did not succeed. A restart is a
    clean stop that waits for the request, which then usually succeeds."""
    if "done_ns" not in kill or not kill.get("delivered") or "ns" not in kill:
        return False
    if not (t_start <= kill["ns"] < t_end):
        return False
    if interrupt == "restart":
        return True
    # A kill: its signal sent (timed just after) before the request ended,
    # and the request did not succeed.
    return "sent_ns" in kill and kill["sent_ns"] < t_end and not ok


OPS_LOG = "/run/rouge/accounts/ops.log"


def inflight(text, op, user, t_start):
    """Whether the service's own log (ops.log: a "start" line written before
    it acts on a request, an "end" line written before it replies) shows
    request `op` for `user`, started at or after `t_start` (ns), with no
    end: read while the service is frozen, so the request was neither
    answered nor finished when the power was cut."""
    started, ended = [], set()
    for line in text.splitlines():
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if not isinstance(e, dict):
            continue
        if e.get("event") == "start" and e.get("op") == op and e.get("user") == user:
            try:
                if int(e.get("t", "0")) >= t_start:
                    started.append(e["t"])
            except (TypeError, ValueError):
                continue
        elif e.get("event") == "end":
            ended.add(e.get("started"))
    return any(t not in ended for t in started)


# What a test did to requests, for os/tests/request_times.py, which judges the
# time of each one (T1117). A line a time: {"t0", "t1": ns; "op", "user": the
# request it held or killed, "what"} or {"t0", "t1", "condition"}.
NOTES = f"{AG}/request-notes"


def note(t0, **kw):
    """From `t0` (time.time_ns()) until now, this test did `kw`."""
    with LOCK, open(NOTES, "a") as f:
        f.write(json.dumps({"t0": t0, "t1": time.time_ns(), **kw}) + "\n")


@contextlib.contextmanager
def condition(name):
    """The requests made meanwhile have the limits of this condition."""
    t0 = time.time_ns()
    try:
        yield
    finally:
        note(t0, condition=name)


def log_entries(text):
    """The entries of the service's log; what cannot be read, as text. An
    image from before T1117's second stage can have two on a line, with an
    empty one after it."""
    for line in text.splitlines():
        while line:
            try:
                e, end = json.JSONDecoder().raw_decode(line)
            except ValueError:
                e, end = line, len(line)
            yield e
            line = line[end:]


def ops_log(start=0):
    """The service's log from byte `start` on; a line still being written is
    for the next time."""
    try:
        with open(OPS_LOG, "rb") as f:
            f.seek(start)
            text = f.read()
    except FileNotFoundError:
        return b""
    return text[:text.rfind(b"\n") + 1]


def cmd_requests(start):
    """The service's log of requests from byte `start` on: the ends, as
    [started, op, user, ok, seconds, error, steps with the longest first], and the starts with
    no end yet, as [started, op, user]. The host judges the times: the log is
    in memory and goes with the machine."""
    text = ops_log(start)
    ends, begun = [], {}
    for e in log_entries(text.decode("utf-8", "replace")):
        if isinstance(e, str):
            ends.append([0, "a line that cannot be read", "", False, 0, e[:100], []])
        elif e.get("event") == "start":
            begun[e["t"]] = [int(e["t"]), e["op"], e["user"]]
        elif e.get("event") == "end":
            begun.pop(e["started"], None)
            ends.append([int(e["started"]), e["op"], e["user"], e["ok"], round(e["seconds"], 3), (e.get("error") or "")[:80],
                         sorted(e.get("steps", {}).items(), key=lambda s: -s[1])])
    try:
        with open(NOTES) as f:
            notes = [json.loads(line) for line in f]
    except FileNotFoundError:
        notes = []
    return {"next": start + len(text), "ends": ends, "begun": list(begun.values()), "notes": notes,
            "now": time.time_ns()}


def journal_of_slow():
    """The lines in which the service names a slow request (os/accounts/src/slow.rs)."""
    out = subprocess.run(["sh", "-c", "journalctl --sync && journalctl -b -u rouge-accounts -p warning -o cat --no-pager"],
                         capture_output=True, text=True, timeout=10, check=True).stdout
    return [line for line in out.splitlines() if ": slow, " in line]


def unsaid():
    """What is wrong with those lines. Both logs are read again before it
    counts: a request can end between the two readings."""
    for pause in (0, 1, 1, 1):
        time.sleep(pause)
        try:
            wrong = differ(ops_log().decode("utf-8", "replace"), journal_of_slow())
        except subprocess.SubprocessError as e:
            wrong = [f"the journal was not read: {e} {e.stderr or ''}"]
        if not wrong:
            break
    return wrong


def differ(log, journal):
    """Each request of `log` over the limit in its entry has a line in
    `journal`, and no other has."""
    want = collections.Counter(f'"{e["op"]}" "{e["user"]}": slow, {e["seconds"]:.1f} s (limit {e["limit"]} s)' for e in log_entries(log)
                               if isinstance(e, dict) and e.get("limit") and e["seconds"] > e["limit"])
    said = collections.Counter(": ".join(line.split(": ")[:2]) for line in journal)
    return [f"not in the journal: {x}" for x in want - said] + [f"in the journal only: {x}" for x in said - want]


def frozen(cgroup, timeout=2.0):
    """Wait until the kernel reports the cgroup frozen."""
    end = time.time() + timeout
    while time.time() < end:
        try:
            with open(f"/sys/fs/cgroup{cgroup}/cgroup.events") as f:
                if "frozen 1" in f.read().split("\n"):
                    return True
        except OSError:
            return False
        time.sleep(0.001)
    return False


def signin(user, passwords):
    """Sign in with the first password that works; returns (ok, which, reply)."""
    last = None
    for i, pw in enumerate(passwords):
        if not pw:
            continue
        ok, reply, secs = fe("signin", user, env={"PASSWORD": pw})
        last = reply
        if ok:
            return True, i, reply
        if "BadPassword" not in reply.get("error", "") and "incorrect" not in reply.get("error", ""):
            return False, i, reply
    return False, None, last


def signout(user):
    return fe("signout", user)


def passwords_of(user):
    u = S["users"][user]
    return [u["pw"]] + [p for p in u.get("alt", []) if p != u["pw"]]


def new_password(user):
    return f"{user}-{random.getrandbits(48):012x}"


def change_password(user, new):
    """passwd through the service. Before the request both passwords are
    recorded as acceptable; after a reply, only the right one."""
    u = S["users"][user]
    old = u["pw"]
    with LOCK:
        u["alt"] = [old]
        u["pending"] = new
        save()
    # The recovery key is not needed to change a password (spec 26 section 4).
    ok, reply, secs = fe("passwd", user, env={"PASSWORD": old, "NEWPASSWORD": new})
    with LOCK:
        if ok:
            u["pw"], u["alt"] = new, []
        u.pop("pending", None)
        if not ok:
            # Refused or failed: either may now be true; the check finds out.
            u["alt"] = [new]
        save()
    return ok, reply, secs


# --- the kernel's view ----------------------------------------------------------

def mountinfo():
    out = []
    with open("/proc/self/mountinfo") as f:
        for line in f:
            p = line.split()
            point = re.sub(r"\\(\d{3})", lambda m: chr(int(m.group(1), 8)), p[4])
            out.append((point, p[5]))
    return out


def opts_of(path):
    o = [opts for point, opts in mountinfo() if point == path]
    return o[-1].split(",") if o else None


def mapped(user):
    """The user's mappings that still have a crypt target, asked of the
    kernel by name (home-<user>, or home-<user>.<n> when opened while a
    retired one held the first name's UUID; retired mappings, whose table
    is an error target, do not count: spec 26 section 6.6)."""
    names = subprocess.run(["dmsetup", "ls"], capture_output=True, text=True).stdout.split()
    live = [n for n in names if re.fullmatch(rf"home-{re.escape(user)}(\.[0-9]+|\.retired-[0-9]+)?", n)]
    out = []
    for n in live:
        t = subprocess.run(["dmsetup", "table", n], capture_output=True, text=True).stdout.split()
        if len(t) > 2 and t[2] == "crypt":
            out.append(n)
    return out


def is_open(user):
    home = f"/home/{user}"
    return bool(mapped(user)) or any(
        p == home or p.startswith(home + "/") for p, _ in mountinfo())


def is_immutable(path):
    """Whether nothing can be added to a folder, renamed in it or removed from
    it, by root either (FS_IOC_GETFLAGS, FS_IMMUTABLE_FL)."""
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        return bool(int.from_bytes(fcntl.ioctl(fd, 0x80086601, bytes(8))[:4], sys.byteorder) & 0x10)
    finally:
        os.close(fd)


def root_locked(user):
    """One mount at Home, to be written, with nothing mounted below it, and
    Home and the Trash's own folder locked."""
    home = f"/home/{user}"
    o = opts_of(home)
    below = [p for p, _ in mountinfo() if p.startswith(home + "/")]
    if not o or not {"rw", "nosuid", "nodev"} <= set(o) or below or [p for p, _ in mountinfo()].count(home) != 1:
        return False
    return (all(os.path.isdir(f"{home}/{d}") for d in FOLDERS)
            and is_immutable(home) and is_immutable(f"{home}/trash"))


def check_closed(user, ctx):
    """Fail condition 3: a folder still unlocked after a sign-out reported success."""
    if is_open(user):
        event("fail3-open-after-signout", user=user, ctx=ctx,
              dm=mapped(user))
        return False
    return True


def check_locked(user, ctx):
    if not root_locked(user):
        event("root-not-locked", user=user, ctx=ctx)
        return False
    return True


# --- as the user ------------------------------------------------------------

def as_user(user, fn):
    """Run fn() in a child process with the user's uid and gid."""
    uid = S["users"][user]["uid"]
    r, w = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.close(r)
        try:
            os.setgroups([])
            os.setgid(uid)
            os.setuid(uid)
            res = fn()
            os.write(w, json.dumps({"ok": True, "res": res}).encode())
            os._exit(0)
        except BaseException as e:  # noqa: BLE001 - reported to the parent
            os.write(w, json.dumps({"ok": False, "error": repr(e),
                                    "errno": getattr(e, "errno", None)}).encode())
            os._exit(1)
    os.close(w)
    data = b""
    while True:
        chunk = os.read(r, 65536)
        if not chunk:
            break
        data += chunk
    os.close(r)
    os.waitpid(pid, 0)
    try:
        return json.loads(data)
    except ValueError:
        return {"ok": False, "error": "child gave no answer"}


def write_file(user, tag, size=4096):
    """Write and sync a file as the user; record its hash once synced."""
    data = os.urandom(size)
    rel = f"files/ag/{tag}"
    path = f"/home/{user}/{rel}"

    def w():
        os.makedirs(os.path.dirname(path), exist_ok=True)
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        os.write(fd, data)
        os.fsync(fd)
        os.close(fd)
        d = os.open(os.path.dirname(path), os.O_RDONLY)
        os.fsync(d)
        os.close(d)
        return True

    r = as_user(user, w)
    if r["ok"]:
        with LOCK:
            S["users"][user]["files"][rel] = hashlib.sha256(data).hexdigest()
    return r


def verify_files(user, ctx):
    """Fail condition 2: every file recorded as synced is there, unchanged."""
    bad = []
    for rel, sha in list(S["users"][user]["files"].items()):
        try:
            with open(f"/home/{user}/{rel}", "rb") as f:
                got = hashlib.sha256(f.read()).hexdigest()
            if got != sha:
                bad.append(f"{rel}: damaged")
        except OSError as e:
            bad.append(f"{rel}: {e.strerror}")
    if bad:
        event("fail2-file-lost", user=user, ctx=ctx, files=bad[:10], count=len(bad))
    return not bad


def try_root_write(user):
    """As the user and as root: try to add, rename and remove in Home and in
    the Trash's own folder."""
    home = f"/home/{user}"

    def tries():
        res = {}
        for what, f in (("file", lambda: os.close(os.open(f"{home}/ag-x", os.O_CREAT | os.O_WRONLY, 0o600))),
                        ("dir", lambda: os.mkdir(f"{home}/ag-d")),
                        ("rename", lambda: os.rename(f"{home}/files", f"{home}/files2")),
                        ("symlink", lambda: os.symlink("files", f"{home}/ag-l")),
                        ("remove", lambda: os.rmdir(f"{home}/trash")),
                        ("trash add", lambda: os.mkdir(f"{home}/trash/ag-d")),
                        ("trash rename", lambda: os.rename(f"{home}/trash/files", f"{home}/trash/files2")),
                        ("trash remove", lambda: os.rmdir(f"{home}/trash/info"))):
            try:
                f()
                res[what] = "WROTE"
            except OSError as e:
                res[what] = errno.errorcode.get(e.errno, str(e.errno))
        return res

    def t():
        res = tries()
        try:
            with open(f"{home}/files/ag-ok", "w") as fh:
                fh.write("ok")
            res["files/"] = "ok"
        except OSError as e:
            res["files/"] = errno.errorcode.get(e.errno, str(e.errno))
        return res
    r = as_user(user, t)
    if r.get("ok"):
        r["res"]["root"] = tries()
    return r


# --- the probe (fail condition 5) ---------------------------------------------

PROBE = r'''
import os, signal, sys, time
root, logf = sys.argv[1], sys.argv[2]
n = 0
seen = set()
L = open(logf, "a", buffering=1)
def bye(*a):
    L.write(f"ATTEMPTS {n}\n"); L.flush(); os._exit(0)
signal.signal(signal.SIGTERM, bye)
signal.signal(signal.SIGHUP, bye)
while True:
    n += 1
    p = f"{root}/.rt-probe-{os.getpid()}-{n}"
    t0 = time.time_ns()
    try:
        fd = os.open(p, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
        t1 = time.time_ns()
        os.close(fd)
        L.write(f"GOT {t0} {t1} {p}\n")
        try:
            os.unlink(p)
        except OSError as e:
            L.write(f"LEFT {p} {e.errno}\n")
    except OSError as e:
        if e.errno not in seen:
            seen.add(e.errno)
            L.write(f"ERRNO {e.errno} {t0}\n")
    time.sleep(0.002)
'''


def start_probe(user):
    uid = S["users"][user]["uid"]
    logf = f"{AG}/probe-{user}.log"
    if not os.path.exists(logf):
        open(logf, "a").close()
        os.chown(logf, uid, uid)
    with open(f"{AG}/probe.py", "w") as f:
        f.write(PROBE)
    unit = f"ag-probe-{user}-{time.time_ns()}"
    r = subprocess.run(["systemd-run", "--quiet", "--collect", f"--unit={unit}", f"--uid={uid}", f"--gid={uid}",
                        f"--slice=user-{uid}.slice", "-p", "KillMode=control-group",
                        "/usr/bin/python3", f"{AG}/probe.py", f"/home/{user}", logf],
                       capture_output=True, text=True)
    if r.returncode != 0:
        event("harness-probe-start-failed", user=user, error=r.stderr[-300:])


def windows():
    """The service's windows: user -> list of (open_ns, close_ns)."""
    out = {}
    openat = {}
    try:
        lines = open(WINDOWS).read().splitlines()
    except OSError:
        return out
    for line in lines:
        p = line.split()
        if len(p) < 3:
            continue
        t, what, user = int(p[0]), p[1], p[2]
        if what == "open":
            openat.setdefault(user, t)
        elif what == "close" and user in openat:
            out.setdefault(user, []).append((openat.pop(user), t))
    for user, t in openat.items():  # still open now
        out.setdefault(user, []).append((t, time.time_ns()))
    return out


def probe_report():
    """Fail condition 5: a probe write that no window of the service covers."""
    w = windows()
    rep = {}
    for user in S["users"]:
        logf = f"{AG}/probe-{user}.log"
        if not os.path.exists(logf):
            continue
        got, outside, left, attempts = 0, [], 0, 0
        for line in open(logf).read().splitlines():
            p = line.split()
            if p[0] == "GOT":
                got += 1
                t0, t1 = int(p[1]), int(p[2])
                if not any(a <= t1 and t0 <= b for a, b in w.get(user, [])):
                    outside.append(line)
            elif p[0] == "LEFT":
                left += 1
            elif p[0] == "ATTEMPTS":
                attempts += int(p[1])
        wins = w.get(user, [])
        rep[user] = {"attempts": attempts, "got_in_window": got - len(outside), "got_outside": len(outside),
                     "left_behind": left, "windows": len(wins),
                     "window_ms_max": round(max([(b - a) / 1e6 for a, b in wins] or [0]), 1),
                     "window_ms_total": round(sum((b - a) / 1e6 for a, b in wins), 1)}
        if outside:
            event("fail5-probe-wrote-outside-window", user=user, lines=outside[:5], count=len(outside))
    return rep


# --- commands -----------------------------------------------------------------

def cmd_setup(specs):
    res = {}
    for spec in specs:
        user, _, flag = spec.partition(":")
        pw = f"{user}-first-{random.getrandbits(32):08x}"
        # The service makes a recovery key for every account (spec 26 section 4),
        # and a reply without one is a fail.
        # `name:admin`, or `name:SIZE` for a folder of another capacity.
        args = ["create", user, "--size", S.get("size", "1G") if flag in ("", "admin") else flag]
        if flag == "admin":
            args.append("--admin")
        ok, reply, secs = fe(*args, env={"NEWPASSWORD": pw})
        if not ok:
            event("setup-failed", user=user, reply=reply)
            res[user] = reply
            continue
        if not reply.get("recovery_key"):
            event("fail-create-without-recovery-key", user=user, reply=reply)
        S["users"][user] = {"pw": pw, "alt": [], "rk": reply.get("recovery_key"), "uid": reply["uid"],
                            "admin": flag == "admin", "files": {}, "n": 0}
        res[user] = {"uid": reply["uid"], "seconds": round(secs, 2), "root": reply.get("root")}
    return res


def check_user(user, ctx, rk=False, write=True):
    """The recovery check after an interruption: sign in with the password
    (old or new), files intact, root locked, write a new synced file, sign
    out, folder closed. With rk, also sign in with the recovery key."""
    u = S["users"][user]
    out = {"user": user}
    if is_open(user):
        ok, reply, _ = signout(user)
        if not ok:
            event("check-signout-before-failed", user=user, ctx=ctx, reply=reply)
            out["signout_before"] = reply
    ok, which, reply = signin(user, passwords_of(user))
    if not ok:
        event("fail1-cannot-sign-in", user=user, ctx=ctx, reply=reply,
              tried=len(passwords_of(user)))
        out["signin"] = reply
        if rk and u.get("rk"):
            # Whether the recovery key still opens a folder the passwords no
            # longer open is the datum that matters most here.
            ok, reply, _ = fe("signin", user, env={"PASSWORD": u["rk"]})
            out["recovery_key_opens"] = ok
            if not ok:
                out["recovery_key_error"] = reply.get("error")
            fe("signout", user)
            save()
        return out
    if which is not None and which > 0:
        # The other password was the right one: the change did or did not happen.
        u["pw"] = passwords_of(user)[which]
    u["alt"] = []
    out["password"] = "new" if which == 0 else "other"
    check_locked(user, ctx)
    verify_files(user, ctx)
    if write:
        u["n"] += 1
        r = write_file(user, f"c-{u['n']}")
        if not r["ok"]:
            event("check-write-failed", user=user, ctx=ctx, error=r)
    ok, reply, _ = signout(user)
    if not ok:
        event("check-signout-failed", user=user, ctx=ctx, reply=reply)
    else:
        check_closed(user, ctx)
    if rk and u.get("rk"):
        ok, reply, _ = fe("signin", user, env={"PASSWORD": u["rk"]})
        out["recovery_key_opens"] = ok
        if not ok:
            out["recovery_key_error"] = reply.get("error")
        fe("signout", user)
    save()
    return out


def cmd_check(args):
    rk = args[args.index("--rk") + 1] if "--rk" in args else None
    ctx = args[args.index("--ctx") + 1] if "--ctx" in args else "check"
    return {u: check_user(u, ctx, rk=(u == rk)) for u in sorted(S["users"])}


def run_op(kind, user, newpw=None):
    """One request of a kind; returns (ok, reply, seconds)."""
    u = S["users"][user]
    if kind == "signin":
        ok, reply, secs = fe("signin", user, env={"PASSWORD": u["pw"]})
    elif kind == "signout":
        ok, reply, secs = signout(user)
    elif kind == "update":
        ok, reply, secs = fe("update", user, "--real-name", f"{user} {random.getrandbits(24):06x}")
    elif kind == "passwd":
        ok, reply, secs = change_password(user, newpw or new_password(user))
    else:
        raise SystemExit(f"unknown op {kind}")
    return ok, reply, secs


KILLS = {
    # Part B-restart (B-homed with homed): the service stopped and started
    # by systemd, its stop signing everyone out, during a request. A sign-in
    # is refused at its resize by that stop (T178): the later steps of a
    # sign-in are interrupted by B-power and B-frontend.
    "restart": "systemctl restart rouge-accounts.service",
    "frontend": "systemctl kill -s KILL rouge-accounts.service",
    "kill": "systemctl kill -s KILL rouge-accounts.service",
}


def cmd_op(opid, kind, user, newpw=None, interrupt=None, after=None):
    """Parts B and P: one request. For a password change the host chose the
    new password and recorded both before starting it, so it knows both
    after a power cut. With `interrupt`, the machine's power (marked for the
    host to cut), the service (killed or restarted) is interrupted from here,
    so the moment is exact: `after` seconds into the request, or, with
    `after` = "step:N", when the service reaches step N of the operation
    (its test hook, spec 26 section 6.8), or with "step:N+D", D seconds
    after the service is let go on from step N (to land inside step N+1);
    whether it landed during the request is measured."""
    newpw = newpw or None
    kill = {}
    done = threading.Event()
    step = after[5:] if after and after.startswith("step:") else None
    resume_after = None
    if step and "+" in step:
        step, d = step.split("+", 1)
        resume_after = float(d)
    if step:
        for p in (PAUSE, PAUSED):
            if os.path.exists(p):
                os.unlink(p)
        with open(PAUSE, "w") as f:
            f.write(f"{kind} {user} {step}\n")

    def killer(t_start):
        if step:
            # Wait for the service to stop at the step (or the request to end
            # without reaching it).
            while not os.path.exists(PAUSED):
                if done.wait(0.002):
                    return
            kill["reached_ns"] = time.time_ns()
            mark(f"OP REACHED {opid}")
            if resume_after is not None:
                os.unlink(PAUSED)  # the service goes on at once
                time.sleep(resume_after)
        else:
            time.sleep(float(after))
        kill["ns"] = time.time_ns()
        if interrupt == "power":
            # The service is frozen first, so it makes no progress between
            # the chosen moment and the cut: the host takes 5 to 60 ms to
            # carry it out, longer than a whole record change or sign-out.
            # What the kernel already holds still reaches the disk or not, as
            # in a cut at any later moment (spec 26 section 12).
            froze = False
            if cgroup:
                try:
                    with open(f"/sys/fs/cgroup{cgroup}/cgroup.freeze", "w") as f:
                        f.write("1")
                    froze = frozen(cgroup)
                except OSError:
                    froze = False
            # The verdict, from the service's own record of this request,
            # read while it cannot move: it counts only if the request was
            # started and not yet answered (crash re-check, finding 2).
            try:
                with open(OPS_LOG) as f:
                    infl = inflight(f.read(), kind, user, t_start)
            except OSError:
                infl = False
            # The host watches the second console and kills the machine as
            # soon as this line appears (within a few milliseconds). A
            # freeze that failed is reported in it (froze=0).
            mark(f"OP CUT {opid} inflight={int(infl)} froze={int(froze)}")
            time.sleep(3600)
        mark(f"OP KILL {opid} {interrupt}")
        delivered = False
        if interrupt == "kill" and pid:
            # Part P: SIGKILL straight to the service's main process, so the
            # kill lands within microseconds of the chosen moment (systemctl
            # takes milliseconds, longer than steps 7 and 8 together); then
            # systemctl, as before, for anything else in its cgroup.
            try:
                os.kill(pid, signal.SIGKILL)
                delivered = True
                kill["sent_ns"] = time.time_ns()
            except ProcessLookupError:
                pass
        r = subprocess.run(["sh", "-c", KILLS[interrupt]], capture_output=True)
        kill.setdefault("sent_ns", time.time_ns())
        # Carried out: the signal reached the process, or the command
        # succeeded.
        kill["delivered"] = delivered or r.returncode == 0
        kill["done_ns"] = time.time_ns()

    pid, cgroup = 0, ""
    if interrupt == "power":
        r = subprocess.run(["systemctl", "show", "-p", "ControlGroup", "--value", "rouge-accounts.service"],
                           capture_output=True, text=True)
        cgroup = r.stdout.strip()
    if interrupt == "kill":
        r = subprocess.run(["systemctl", "show", "-p", "MainPID", "--value", "rouge-accounts.service"],
                           capture_output=True, text=True)
        pid = int(r.stdout.strip() or 0)
    mark(f"OP START {opid} {kind} {user}")
    t_start = time.time_ns()
    th = None
    if interrupt:
        th = threading.Thread(target=killer, args=(t_start,))
        th.start()
    ok, reply, secs = run_op(kind, user, newpw)
    t_end = time.time_ns()
    mark(f"OP END {opid} {'ok' if ok else 'fail'} {secs:.3f}")
    if step:
        # A request that never reached the step leaves the pause unused:
        # it must not stop a later one.
        done.set()
        if os.path.exists(PAUSE):
            os.unlink(PAUSE)
    if th:
        th.join()
        # The service is started again by systemd (Restart=); wait until it
        # answers.
        for _ in range(150):
            if fe("ping", timeout=30)[0]:
                break
            time.sleep(0.2)
    if step or interrupt in ("kill", "frontend"):
        note(t_start, op=kind, user=user, what=f"held at step {step}" if step else "killed")
    if kind == "signout" and ok:
        check_closed(user, f"op-{opid}")
    save()
    out = {"ok": ok, "reply": reply, "seconds": secs}
    if interrupt:
        # Landed: the interruption was carried out and the request did not
        # succeed. (The time of the kill is taken before the kill command
        # runs, so comparing it with the request's end would count a kill
        # that arrived after a finished request.)
        out["landed"] = landed(interrupt, t_start, t_end, kill, ok)
        out["kill_after_s"] = (kill["ns"] - t_start) / 1e9 if "ns" in kill else None
        out["step"] = step
        out["reached"] = "reached_ns" in kill
    return out


def cmd_pwcheck(user, old, new, expect):
    """Part P, after an interrupted password change: try both passwords on
    the closed folder. One must open it (fail condition 1); exactly one may
    (fail condition X); at an exact step, the one spec 26 section 6.1 says
    (expect old or new; "either" at a random moment). The recovery key must
    still open it."""
    u = S["users"][user]
    if is_open(user):
        ok, reply, _ = signout(user)
        if not ok:
            event("pwcheck-signout-failed", user=user, reply=reply)
    opens, errors = {}, {}
    for label, pw in (("old", old), ("new", new)):
        ok, reply, _ = fe("signin", user, env={"PASSWORD": pw})
        opens[label] = ok
        if ok:
            ok2, reply2, _ = signout(user)
            if not ok2:
                event("pwcheck-signout-failed", user=user, reply=reply2)
        elif not wrong_password(reply):
            errors[label] = reply.get("error", "")[:300]
    ctx = f"pwcheck-{expect}"
    for label, e in errors.items():
        if "ImageMismatch" in e:
            # The image-binding check (spec 26 section 18.1) refused a
            # password after an interruption: never allowed.
            event("failX-image-mismatch", user=user, ctx=ctx, which=label, error=e)
    if errors:
        # A sign-in that failed for any reason other than the password being
        # refused says nothing about that password: the check is
        # inconclusive, a fail of its own, never counted as a rejection.
        event("failX-password-check-inconclusive", user=user, ctx=ctx, errors=errors, opens=opens)
    if not any(opens.values()):
        event("fail1-cannot-sign-in", user=user, ctx=ctx, errors=errors)
    elif all(opens.values()):
        event("failX-both-passwords-open", user=user, ctx=ctx)
    elif expect in ("old", "new") and not opens[expect]:
        event("failX-wrong-password-opens", user=user, ctx=ctx, expected=expect, opens=opens)
    rk_ok, reply, _ = fe("signin", user, env={"PASSWORD": u["rk"]}) if u.get("rk") else (None, {}, 0)
    if u.get("rk"):
        fe("signout", user)
        if not rk_ok:
            event("fail1-recovery-key-does-not-open", user=user, ctx=ctx, reply=reply)
            if "ImageMismatch" in reply.get("error", ""):
                event("failX-image-mismatch", user=user, ctx=ctx, which="recovery key", error=reply.get("error"))
    if opens["new"] and not opens["old"]:
        u["pw"], u["alt"] = new, []
    elif opens["old"] and not opens["new"]:
        u["pw"], u["alt"] = old, []
    else:
        u["pw"], u["alt"] = old, [new]
    save()
    return {"opens": opens, "errors": errors, "recovery_key_opens": rk_ok, "expect": expect}



def _mounted(path):
    return any(p == path for p, _ in mountinfo())


def _account(user):
    """A throwaway non-administrator account; returns its password."""
    pw = f"{user}-{random.getrandbits(32):08x}"
    ok, reply, _ = fe("create", user, "--size", "256M", env={"NEWPASSWORD": pw})
    return pw if ok else None


def _drop(user):
    fe("signout", user)
    fe("wipe", user)


def cmd_hostile():
    """Security review finding 1: what someone with the disk in hand can
    plant on the users' partition (the images directory) does not reach
    the running system. Three cases; each returns what was seen."""
    res = {"images": IMAGES}
    # (a) A link where a folder's mount point would be, to a directory of
    # the system: signing in must not bind the folder there.
    # A throwaway account: the part's own users may have been wiped by now.
    target = "/run/ag-target"
    os.makedirs(target, exist_ok=True)
    pw4 = _account("u4")
    link = f"{IMAGES}/u4"
    if os.path.isdir(link) and not os.path.islink(link):
        os.rmdir(link)
    if not os.path.lexists(link):
        os.symlink(target, link)
    ok, reply, _ = fe("signin", "u4", env={"PASSWORD": pw4 or ""})
    bound = _mounted(target)
    res["a"] = {"created": pw4 is not None, "signin_ok": ok, "error": reply.get("error"), "bound_over_target": bound}
    if bound:
        subprocess.run(["umount", "-R", "-l", target], check=False)
    fe("signout", "u4")
    os.unlink(link)
    if IMAGES == "/home":
        os.mkdir(link, 0o700)
    _drop("u4")
    # (b) A link at the name of an account about to be made, to a directory
    # of the system: creating the account must not change its mode.
    target = "/run/ag-chmod"
    os.makedirs(target, exist_ok=True)
    os.chmod(target, 0o755)
    link = f"{IMAGES}/u9"
    if not os.path.lexists(link):
        os.symlink(target, link)
    pw = _account("u9")
    res["b"] = {"created": pw is not None, "target_mode": oct(os.stat(target).st_mode & 0o7777)}
    _drop("u9")
    if os.path.lexists(link):
        if os.path.islink(link):
            os.unlink(link)
        else:
            os.rmdir(link)
    # (c) One account's image replaced by a link to another's: wiping the
    # first must leave the second's key slots alone.
    pw7, pw8 = _account("u7"), _account("u8")
    res["c"] = {"created": bool(pw7 and pw8)}
    if pw7 and pw8:
        img7 = f"{IMAGES}/u7.home"
        os.rename(img7, f"{IMAGES}/u7.aside")
        os.symlink(f"{IMAGES}/u8.home", img7)
        ok, reply, _ = fe("wipe", "u7")
        res["c"]["wipe_ok"] = ok
        res["c"]["wipe_error"] = reply.get("error")
        ok8, reply8, _ = fe("signin", "u8", env={"PASSWORD": pw8})
        res["c"]["other_still_opens"] = ok8
        res["c"]["other_error"] = reply8.get("error")
        fe("signout", "u8")
        if os.path.lexists(img7):
            os.unlink(img7)
        os.unlink(f"{IMAGES}/u7.aside")
        fe("wipe", "u7")
    _drop("u8")
    # (c2) Security re-review finding 7: the same with a hard link, the
    # other account's image itself at the first one's name. Wiping the
    # first must leave the second signing in.
    pw7, pw8 = _account("u7"), _account("u8")
    res["c2"] = {"created": bool(pw7 and pw8)}
    if pw7 and pw8:
        fe("signout", "u7")
        fe("signout", "u8")
        img7 = f"{IMAGES}/u7.home"
        os.rename(img7, f"{IMAGES}/u7.aside")
        os.link(f"{IMAGES}/u8.home", img7)
        ok, reply, _ = fe("wipe", "u7")
        res["c2"]["wipe_ok"] = ok
        res["c2"]["wipe_error"] = reply.get("error")
        res["c2"]["link_left"] = os.path.lexists(img7)
        ok8, reply8, _ = fe("signin", "u8", env={"PASSWORD": pw8})
        res["c2"]["other_still_opens"] = ok8
        res["c2"]["other_error"] = reply8.get("error")
        fe("signout", "u8")
        if os.path.lexists(img7):
            os.unlink(img7)
        os.unlink(f"{IMAGES}/u7.aside")
        fe("wipe", "u7")
    _drop("u8")
    return res


def _restart_service():
    subprocess.run(["systemctl", "restart", "rouge-accounts.service"], check=False)
    for _ in range(150):
        if fe("ping", timeout=30)[0]:
            return True
        time.sleep(0.2)
    return False


def _luks2_edit(img, change):
    """Change an image's LUKS2 JSON in both header copies and fix their
    checksums, as someone with the disk can."""
    with open(img, "r+b") as f:
        size = int.from_bytes(f.read(16)[8:16], "big")
        for off in (0, size):
            f.seek(off)
            h = bytearray(f.read(size))
            if h[0:6] not in (b"LUKS\xba\xbe", b"SKUL\xba\xbe"):
                raise ValueError(f"no LUKS2 header at {off}")
            d = json.loads(bytes(h[4096:size]).rstrip(b"\0"))
            change(d)
            j = json.dumps(d, separators=(",", ":")).encode()
            h[4096:size] = j + b"\0" * (size - 4096 - len(j))
            h[448:512] = b"\0" * 64
            h[448:480] = hashlib.sha256(h).digest()
            f.seek(off)
            f.write(h)
        f.flush()
        os.fsync(f.fileno())


def cmd_rereview():
    """The security re-review's VM checks: a record naming UID 0 (finding
    1), an image whose data segment was changed (finding 3), another user's
    namespaces holding a folder's mounts (finding 5, recorded only), and
    whether systemd-userdbd runs (finding 6, recorded)."""
    res = {}
    # (1) A record naming UID 0, planted in the area with an image that
    # otherwise passes every check. Control: the same record with the
    # account's own ID signs in.
    pw = _account("u10")
    res["uid0"] = {"created": pw is not None}
    if pw:
        fe("signout", "u10")
        with open(f"{AREA}/users/u10.json") as f:
            rec = json.load(f)
        os.rename(f"{IMAGES}/u10.home", f"{IMAGES}/eve.home")
        os.unlink(f"{AREA}/users/u10.json")

        def plant(uid):
            r = dict(rec, userName="eve", uid=uid, gid=uid)
            with open(f"{AREA}/users/eve.json.tmp", "w") as f:
                json.dump(r, f)
            os.rename(f"{AREA}/users/eve.json.tmp", f"{AREA}/users/eve.json")
            up = _restart_service()
            g = subprocess.run(["getent", "passwd", "eve"], capture_output=True, text=True).stdout.strip()
            # Another account stays known while this record is refused.
            others = subprocess.run(["getent", "passwd", "u1"], capture_output=True, text=True).stdout.strip()
            ok, err = _try("eve", pw)
            mounted = _mounted("/home/eve")
            fe("signout", "eve")
            p = cmd_pam("eve", pw)
            fe("signout", "eve")
            return {"service_up": up, "getent": g, "others_listed": others.startswith("u1:"), "signin": ok, "error": err,
                    "mounted": mounted, "pam": p}

        res["uid0"]["control"] = plant(rec["uid"])
        res["uid0"]["uid0"] = plant(0)
        root = subprocess.run(["getent", "passwd", "0"], capture_output=True, text=True).stdout.strip()
        res["uid0"]["getent_0"] = root
        plant(rec["uid"])
        _drop("eve")
    # (3) The data segment changed to a null cipher at another offset, both
    # header copies rewritten with good checksums. Measured too: whether
    # libcryptsetup itself would activate it with the volume key.
    pw = _account("u11")
    res["segment"] = {"created": pw is not None}
    if pw:
        fe("signout", "u11")
        img = f"{IMAGES}/u11.home"
        with open("/run/ag-pw", "w") as f:
            f.write(pw)
        r = subprocess.run(["cryptsetup", "luksDump", "--dump-volume-key", "--volume-key-file", "/run/ag-vk",
                            "--batch-mode", "--key-file", "/run/ag-pw", img], capture_output=True, text=True)
        os.unlink("/run/ag-pw")
        res["segment"]["vk_dump"] = [r.returncode, r.stderr[-300:]]

        def null(d):
            d["segments"]["0"]["encryption"] = "cipher_null-ecb"
            d["segments"]["0"]["offset"] = str(32 << 20)
        _luks2_edit(img, null)
        r = subprocess.run(["cryptsetup", "luksDump", img], capture_output=True, text=True)
        res["segment"]["dump_after_edit"] = [l.strip() for l in r.stdout.splitlines() if "cipher" in l or "offset" in l][:6]
        r = subprocess.run(["cryptsetup", "open", "--type", "luks2", "--volume-key-file", "/run/ag-vk", img, "ag-null"],
                           capture_output=True, text=True)
        t = subprocess.run(["dmsetup", "table", "ag-null"], capture_output=True, text=True)
        # The key itself is not in the table for a null cipher.
        res["segment"]["libcryptsetup_activates"] = {"code": r.returncode, "stderr": r.stderr[-300:],
                                                     "table": re.sub(r"[0-9a-f]{64,}", "<key>", t.stdout.strip())}
        subprocess.run(["cryptsetup", "close", "ag-null"], capture_output=True)
        if os.path.exists("/run/ag-vk"):
            os.unlink("/run/ag-vk")
        ok, reply, _ = fe("signin", "u11", env={"PASSWORD": pw})
        res["segment"]["signin"] = ok
        res["segment"]["error"] = reply.get("error")
        res["segment"]["mapped"] = bool(mapped("u11"))
        fe("signout", "u11")
        ok, reply, _ = fe("wipe", "u11")
        res["segment"]["wipe"] = [ok, reply.get("error")]
    # (5) Q144 (spec 26 section 6.6): another user's namespaces, one made
    # before u12 signs in (it gets no copy) and one after, which holds
    # copies of u12's mounts. Sign-out
    # still closes the folder: what the holders read fails, no mapping keeps
    # a crypt target (the volume key), the next sign-in and sign-out work,
    # the wipe succeeds, and nothing is left mapped once the holders end.
    pw1, pw2 = _account("u12"), _account("u13")
    KEYS = ("shut_down", "flushed", "data_may_be_lost", "warning", "not_shut_down", "detached", "retired", "holders")
    prop = {"created": bool(pw1 and pw2)}
    res["propagation"] = prop
    if pw1 and pw2:
        fe("signout", "u12")
        uid2 = int(subprocess.run(["getent", "passwd", "u13"], capture_output=True, text=True).stdout.split(":")[2])
        known = "/home/u12/files/q144-known"
        content = f"q144 {random.getrandbits(64):016x}\n"

        def ns(*extra):
            p = subprocess.Popen(["setpriv", f"--reuid={uid2}", f"--regid={uid2}", "--clear-groups",
                                  "unshare", "-Urm", *extra, "sleep", "infinity"], stderr=subprocess.PIPE, text=True)
            time.sleep(1)
            return p

        def maps():
            """u12's mappings (by the kernel's names) and their targets, with
            whether any table line carries a key (--showkeys: a crypt line
            shows its key; an error line has none)."""
            out = {}
            names = subprocess.run(["dmsetup", "ls"], capture_output=True, text=True).stdout.split()
            for n in [x for x in names if x.startswith("home-u12")]:
                t = subprocess.run(["dmsetup", "table", "--showkeys", n], capture_output=True, text=True).stdout
                out[n] = {"targets": [l.split()[2] for l in t.splitlines() if len(l.split()) > 2],
                          "key_shown": bool(re.search(r"\bcrypt\b.*[0-9a-f]{32,}|:[0-9]+:logon:", t))}
            return out

        def read_through(p):
            try:
                with open(f"/proc/{p.pid}/root{known}") as f:
                    return f.read()
            except OSError as e:
                return f"error: {errno.errorcode.get(e.errno, e.errno)}"

        def look(label):
            seen = {"maps": maps()}
            for name, p in sleepers.items():
                seen[f"{name}_read"] = read_through(p)
                try:
                    with open(f"/proc/{p.pid}/mountinfo") as f:
                        seen[f"{name}_mounts"] = [l.split()[4] for l in f if "u12" in l]
                except OSError as e:
                    seen[f"{name}_mounts"] = str(e)
            prop[label] = seen

        # And one made before as a slave of the host's mounts (re-review,
        # section 4): it receives u12's mounts as they are made; the unmounts
        # at sign-out must take them away again, and the stage's mounts must
        # never reach it (the stage is a private mount of its own).
        sleepers = {"before": ns(), "slave": ns("--propagation", "slave")}
        for k in ("before", "slave"):
            if sleepers[k].poll() is not None:
                prop[f"unshare_error_{k}"] = sleepers[k].stderr.read()[-300:]
        prop["signin1"] = _try("u12", pw1)
        try:
            with open(known, "w") as f:
                f.write(content)
            prop["written"] = True
        except OSError as e:
            prop["written"] = str(e)
        sleepers["after"] = ns()
        look("signed_in")
        # The namespace made before the sign-in does not get the folder's
        # mounts (unshare makes its copies private), as run 49717331294
        # showed; it is kept as a control. The one made after holds them.
        prop["held_reads_before"] = prop["signed_in"].get("after_read") == content
        held = f"/proc/{sleepers['after'].pid}/root"
        # Recorded, not judged (spec 26 section 6.6, "What stays"): a mapping
        # of the file made through the holder's copy before the sign-out, read
        # after it, in a process of its own (a SIGBUS ends only that one).
        rel = "/run/ag-q144-mmap-go"
        if os.path.exists(rel):
            os.unlink(rel)
        mapper = subprocess.Popen([sys.executable, os.path.abspath(__file__), "_mmapread", held + known, rel],
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        # Mapped before the sign-out starts (run 49783329405 raced it).
        prop["mmap_ready"] = mapper.stdout.readline().strip()
        # Review N1: a large write just before the sign-out, while held, is
        # flushed before the shutdown and is there at the next sign-in.
        big1 = _bigwrite("/home/u12/files/q144-big1")
        # A descriptor the holder opened before the sign-out: read, sendfile
        # and splice from it after the sign-out all fail.
        rel3 = "/run/ag-q144-fd-go"
        if os.path.exists(rel3):
            os.unlink(rel3)
        fdr = subprocess.Popen([sys.executable, os.path.abspath(__file__), "_fdread", held + known, rel3],
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        prop["fd_ready"] = fdr.stdout.readline().strip()
        prop["keys_signed_in"] = _crypt_keys()
        with condition("programs that do not end when asked"):  # u13's, which hold the folder's mounts
            ok, reply, _ = fe("signout", "u12")
        prop["signout1"] = [ok, reply.get("error")]
        prop["signout1_reply"] = {k: reply.get(k) for k in KEYS}
        look("after_signout")
        a = prop["after_signout"]
        # The namespace that holds the mounts: the read fails with EIO (the
        # file system is shut down), not ENOENT or EACCES.
        prop["unreadable_after_signout"] = a.get("after_read") == "error: EIO" and str(a.get("before_read", "")).startswith("error")
        try:
            with open(f"{held}/home/u12/files/q144-new", "w") as f:
                f.write("x")
            prop["write_after_signout"] = "written"
        except OSError as e:
            prop["write_after_signout"] = f"error: {errno.errorcode.get(e.errno, e.errno)}"
        open(rel3, "w").close()
        try:
            out, err = fdr.communicate(timeout=30)
            prop["fd_after_signout"] = json.loads(out.strip().splitlines()[-1])
        except (subprocess.TimeoutExpired, ValueError, IndexError) as e:
            fdr.kill()
            prop["fd_after_signout"] = f"no result: {e}"
        open(rel, "w").close()
        try:
            out, err = mapper.communicate(timeout=30)
            prop["mmap_after_signout"] = {"code": mapper.returncode, "ready": prop["mmap_ready"], "out": out.strip()[-200:],
                                          "err": err.strip()[-200:]}
        except subprocess.TimeoutExpired:
            mapper.kill()
            prop["mmap_after_signout"] = "timed out"
        prop["no_key_after_signout"] = all(not m["key_shown"] and "crypt" not in m["targets"] for m in a["maps"].values())
        prop["keys_after_signout"] = _crypt_keys()
        prop["loops_after_signout"] = _loops_on("u12.home")
        prop["name_free_after_signout"] = "home-u12" not in a["maps"]
        prop["signin2"] = _try("u12", pw1)
        try:
            with open(known) as f:
                prop["intact"] = f.read() == content
        except OSError as e:
            prop["intact"] = str(e)
        try:
            prop["own_file_system"] = os.stat("/home/u12").st_dev != os.stat(f"{held}/home/u12").st_dev
        except OSError as e:
            prop["own_file_system"] = str(e)
        prop["big1_kept"] = _bigsame("/home/u12/files/q144-big1", big1)
        # Review M1: a write held in progress for ever (its buffer faults into
        # a userfaultfd nobody serves), by a process the sign-out does not
        # end; the sign-out must still end, in bounded time.
        rel2 = "/run/ag-q144-stuck-go"
        if os.path.exists(rel2):
            os.unlink(rel2)
        stuck = subprocess.Popen([sys.executable, os.path.abspath(__file__), "_stuckwrite", "/home/u12/files/q144-stuck", rel2],
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        # The helper says "writing" only once its write has been in progress
        # for a second (re-review T1); then the file's size is still 0.
        prop["stuck_ready"] = stuck.stdout.readline().strip()
        try:
            stuck_size = os.stat("/home/u12/files/q144-stuck").st_size
        except OSError as e:
            stuck_size = str(e)
        prop["stuck_writing"] = prop["stuck_ready"] == "writing" and stuck.poll() is None and stuck_size == 0
        t1 = time.time()
        with condition("a write that never ends"):
            ok, reply, _ = fe("signout", "u12", timeout=300)
        prop["signout2"] = [ok, reply.get("error")]
        prop["signout2_seconds"] = round(time.time() - t1, 1)
        prop["signout2_reply"] = {k: reply.get(k) for k in KEYS}
        open(rel2, "w").close()
        try:
            out, err = stuck.communicate(timeout=30)
            prop["stuck_released"] = {"code": stuck.returncode, "out": out.strip()[-200:], "err": err.strip()[-200:]}
        except subprocess.TimeoutExpired:
            stuck.kill()
            prop["stuck_released"] = "timed out"
        look("after_signout2")
        prop["no_key_after_signout2"] = all(not m["key_shown"] and "crypt" not in m["targets"]
                                            for m in prop["after_signout2"]["maps"].values())
        # Review N1, not held: a large write just before a sign-out nothing
        # else holds is committed by the unmount, never shut down.
        prop["signin3"] = _try("u12", pw1)
        big3 = _bigwrite("/home/u12/files/q144-big3")
        ok, reply, _ = fe("signout", "u12")
        prop["signout3"] = [ok, reply.get("error")]
        prop["signout3_reply"] = {k: reply.get(k) for k in KEYS}
        prop["signin4"] = _try("u12", pw1)
        prop["big3_kept"] = _bigsame("/home/u12/files/q144-big3", big3)
        ok, reply, _ = fe("signout", "u12")
        prop["signout4"] = [ok, reply.get("error")]
        rec = _record("u12") or {}
        vk = rec.get("vkCheck")
        ok, reply, _ = fe("wipe", "u12")
        prop["wipe"] = [ok, reply.get("error")]
        prop["image_gone"] = not os.path.exists(f"{IMAGES}/u12.home")
        prop["revoked"] = bool(vk) and vk in _revoked()
        look("after_wipe")
        for p in sleepers.values():
            p.kill()
            p.wait()
        for _ in range(20):
            if not maps():
                break
            time.sleep(0.5)
        look("sleepers_gone")
        prop["nothing_mapped_at_end"] = not prop["sleepers_gone"]["maps"]
        _drop("u12")
        _drop("u13")
    # (6) Recorded: whether nss-systemd reaches us through systemd-userdbd.
    q = lambda *a: subprocess.run(["systemctl", *a], capture_output=True, text=True).stdout.strip()
    res["userdbd"] = {"socket_enabled": q("is-enabled", "systemd-userdbd.socket"),
                      "socket_active": q("is-active", "systemd-userdbd.socket"),
                      "service_active": q("is-active", "systemd-userdbd.service"),
                      "userdb_dir": sorted(os.listdir("/run/systemd/userdb")) if os.path.isdir("/run/systemd/userdb") else None}
    return res


def _record(user):
    """The account's record in the machine area, or None."""
    try:
        with open(f"{AREA}/users/{user}.json") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def _revoked():
    """The volume-key checks in the revoked list."""
    try:
        with open(f"{AREA}/revoked") as f:
            return {e.get("vkCheck") for e in json.load(f) if isinstance(e, dict)}
    except (OSError, ValueError):
        return set()


def _crypt_keys():
    """Lines of /proc/keys under libcryptsetup's descriptions (a volume key
    left in a kernel keyring: review L-f)."""
    try:
        with open("/proc/keys") as f:
            return [l.strip() for l in f if "cryptsetup:" in l]
    except OSError as e:
        return [f"error: {e}"]


def _loops_on(name):
    """Loop devices whose backing file is `name`."""
    r = subprocess.run(["losetup", "-l", "-n", "-O", "NAME,BACK-FILE"], capture_output=True, text=True)
    return [l.strip() for l in r.stdout.splitlines() if name in l]


def _stuckwrite(path, release):
    """A write into `path` whose source buffer is mapped from a file of a FUSE
    file system this process serves and never answers a read of (review M1:
    what another user can do with an unprivileged FUSE mount; this kernel has
    no userfaultfd). The write stays in progress until `release` exists."""
    import ctypes, mmap, select, struct, threading
    libc = ctypes.CDLL(None, use_errno=True)
    libc.write.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_size_t]
    libc.write.restype = ctypes.c_ssize_t
    mnt = "/run/ag-q144-fuse"
    os.makedirs(mnt, exist_ok=True)
    dev = os.open("/dev/fuse", os.O_RDWR)
    opts = f"fd={dev},rootmode=40000,user_id=0,group_id=0".encode()
    if libc.mount(b"ag-q144", mnt.encode(), b"fuse", 0, opts) != 0:
        print("fuse mount failed", ctypes.get_errno(), flush=True)
        return 2
    stop = threading.Event()

    def attr(ino):
        mode = 0o40755 if ino == 1 else 0o100444
        return struct.pack("QQQQQQIIIIIIIIII", ino, 0 if ino == 1 else 4096, 8, 0, 0, 0, 0, 0, 0, mode, 1, 0, 0, 0, 4096, 0)

    def serve():
        while not stop.is_set():
            if not select.select([dev], [], [], 0.2)[0]:
                continue
            try:
                req = os.read(dev, 1 << 17)
            except OSError:
                return
            ln, op, uniq, node = struct.unpack_from("IIQQ", req)
            body = None
            err = 0
            if op == 26:  # INIT
                body = struct.pack("IIIIHHIIHHII", 7, 31, 0, 0, 1, 1, 4096, 1, 1, 0, 0, 0) + b"\0" * 24
            elif op == 1:  # LOOKUP
                if req[40:].split(b"\0")[0] == b"f":
                    body = struct.pack("QQQQII", 2, 0, 3600, 3600, 0, 0) + attr(2)
                else:
                    err = -errno.ENOENT
            elif op == 3:  # GETATTR
                body = struct.pack("QII", 3600, 0, 0) + attr(node)
            elif op in (14, 27):  # OPEN, OPENDIR
                body = struct.pack("QIi", 0, 0, 0)
            elif op == 15:  # READ: never answered
                continue
            elif op in (2, 42):  # FORGET: no answer
                continue
            elif op in (18, 25, 29):  # RELEASE, FLUSH, RELEASEDIR
                body = b""
            else:
                err = -errno.ENOSYS
            out = body or b""
            try:
                os.write(dev, struct.pack("IiQ", 16 + len(out), err, uniq) + out)
            except OSError:
                pass
    srv = threading.Thread(target=serve, daemon=True)
    srv.start()
    src = os.open(f"{mnt}/f", os.O_RDONLY)
    libc.mmap.restype = ctypes.c_void_p
    libc.mmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_long]
    # A whole page (16 KiB on Apple Silicon kernels, spec 36), not 4096.
    addr = libc.mmap(None, mmap.PAGESIZE, mmap.PROT_READ, mmap.MAP_SHARED, src, 0)
    if addr in (None, ctypes.c_void_p(-1).value):
        print("mmap failed", ctypes.get_errno(), flush=True)
        return 2
    fd = os.open(path, os.O_WRONLY | os.O_CREAT, 0o600)
    res = {}

    def w():
        res["n"] = libc.write(fd, ctypes.c_void_p(addr), mmap.PAGESIZE)
        res["errno"] = ctypes.get_errno()
    t = threading.Thread(target=w, daemon=True)
    t.start()
    time.sleep(1)
    print("writing" if t.is_alive() else f"not stuck: {res}", flush=True)
    while not os.path.exists(release):
        time.sleep(0.1)
    # The connection aborted: the read fails, the write returns.
    stop.set()
    srv.join(5)
    os.close(dev)
    t.join(10)
    print("released", res, "writer alive" if t.is_alive() else "", flush=True)
    os.close(fd)
    libc.umount2(mnt.encode(), 2)
    return 0


def _bigwrite(path, mib=64):
    """Write `mib` MiB of random data to `path` (no sync); returns its hash."""
    import hashlib
    h = hashlib.sha256()
    try:
        with open(path, "wb") as f:
            for _ in range(mib):
                b = os.urandom(1 << 20)
                h.update(b)
                f.write(b)
        return h.hexdigest()
    except OSError as e:
        return f"error: {e}"


def _bigsame(path, digest):
    """Whether `path` hashes to `digest`."""
    import hashlib
    try:
        h = hashlib.sha256()
        with open(path, "rb") as f:
            for b in iter(lambda: f.read(1 << 20), b""):
                h.update(b)
        return h.hexdigest() == digest
    except OSError as e:
        return f"error: {errno.errorcode.get(e.errno, e.errno)}"


def _fdread(path, release):
    """Open `path` now; once `release` exists, read from that descriptor
    with pread, sendfile and splice, and print what each gave (JSON)."""
    fd = os.open(path, os.O_RDONLY)
    os.pread(fd, 16, 0)
    print("open", flush=True)
    while not os.path.exists(release):
        time.sleep(0.1)
    out = {}
    null = os.open("/dev/null", os.O_WRONLY)
    r, w = os.pipe()
    for name, f in (("pread", lambda: os.pread(fd, 64, 0)), ("sendfile", lambda: os.sendfile(null, fd, 0, 64)),
                    ("splice", lambda: os.splice(fd, w, 64, offset_src=0))):
        try:
            v = f()
            out[name] = f"gave {len(v) if isinstance(v, bytes) else v}"
        except OSError as e:
            out[name] = f"error: {errno.errorcode.get(e.errno, e.errno)}"
    print(json.dumps(out), flush=True)
    return 0


def _mmapread(path, release):
    """Map `path` now; once `release` exists, read the mapping (a SIGBUS
    ends this process only)."""
    import mmap
    with open(path, "rb") as f:
        m = mmap.mmap(f.fileno(), 0, prot=mmap.PROT_READ)
    m[:1]
    print("mapped", flush=True)
    while not os.path.exists(release):
        time.sleep(0.1)
    print("read after:", bytes(m[:64]).decode(errors="replace").strip(), flush=True)
    return 0


def _slots(img):
    """The image's active key slots, from its LUKS2 metadata."""
    r = subprocess.run(["cryptsetup", "luksDump", "--dump-json-metadata", img], capture_output=True, text=True)
    try:
        return sorted(int(k) for k in json.loads(r.stdout).get("keyslots", {}))
    except ValueError:
        return None


def cmd_needsrepair():
    """Crash re-check, finding 4 (spec 26 section 6.1): a password change
    held by the test hook after step 2 (the new slot added, not committed),
    the old password slot destroyed from outside meanwhile, the service
    killed. Start-up must keep the account in need of repair (no slot
    destroyed); both passwords are refused as wrong, the recovery key signs
    in, and `repair` with the recovery key sets a new password that then
    works, leaving exactly two slots."""
    u = "u14"
    pw, new, rep = (f"{u}-{x}-{random.getrandbits(32):08x}" for x in ("a", "b", "c"))
    ok, reply, _ = fe("create", u, "--size", "256M", env={"NEWPASSWORD": pw})
    rk = reply.get("recovery_key")
    res = {"created": bool(ok and rk)}
    if not res["created"]:
        return res
    img = f"{IMAGES}/{u}.home"
    with open(f"{AREA}/users/{u}.json") as f:
        m = next(k["slot"] for k in json.load(f)["keys"] if k["kind"] == "password")
    for p in (PAUSE, PAUSED):
        if os.path.exists(p):
            os.unlink(p)
    with open(PAUSE, "w") as f:
        f.write(f"passwd {u} 2\n")
    out = {}
    t0 = time.time_ns()
    th = threading.Thread(target=lambda: out.update(r=fe("passwd", u, env={"PASSWORD": pw, "NEWPASSWORD": new})))
    th.start()
    for _ in range(3000):
        if os.path.exists(PAUSED):
            break
        time.sleep(0.05)
    res["held"] = os.path.exists(PAUSED)
    res["slots_held"] = _slots(img)
    # The old password slot destroyed from outside while the change is held.
    with open("/run/ag-k1", "w") as f:
        f.write(rk)
    k = subprocess.run(["cryptsetup", "luksKillSlot", "--batch-mode", "--key-file", "/run/ag-k1", img, str(m)],
                       capture_output=True, text=True)
    os.unlink("/run/ag-k1")
    res["killslot"] = [k.returncode, k.stderr[-300:]]
    subprocess.run(["systemctl", "kill", "-s", "KILL", "rouge-accounts.service"], check=False)
    th.join()
    note(t0, op="passwd", user=u, what="held at step 2, then killed")
    for p in (PAUSE, PAUSED):
        if os.path.exists(p):
            os.unlink(p)
    for _ in range(150):
        if fe("ping", timeout=30)[0]:
            break
        time.sleep(0.2)
    res["slots_after_start"] = _slots(img)
    res["intent_kept"] = os.path.exists(f"{AREA}/intents/{u}.json")
    r = fe("passwd", u, env={"PASSWORD": pw, "NEWPASSWORD": rep})[1]
    res["passwd_refused"] = r.get("error", "")[:200]
    res["old"] = _try(u, pw)
    res["new"] = _try(u, new)
    res["rk"] = _try(u, rk)
    fe("signout", u)
    r = fe("repair", u, env={"RECOVERYKEY": new, "NEWPASSWORD": rep})[1]
    res["repair_with_a_password"] = [r.get("ok"), r.get("error", "")[:200]]
    r = fe("repair", u, env={"RECOVERYKEY": rk, "NEWPASSWORD": rep})[1]
    res["repair"] = [r.get("ok"), r.get("error", "")[:200]]
    res["repaired"] = _try(u, rep)
    res["mounted"] = _mounted(f"/home/{u}")
    fe("signout", u)
    res["new_after"] = _try(u, new)
    res["rk_after"] = _try(u, rk)
    fe("signout", u)
    res["slots_after"] = _slots(img)
    res["intent_after"] = os.path.exists(f"{AREA}/intents/{u}.json")
    r = fe("repair", u, env={"RECOVERYKEY": rk, "NEWPASSWORD": pw})[1]
    res["repair_again"] = [r.get("ok"), r.get("error", "")[:200]]
    _drop(u)
    return res


def _try(user, pw):
    """A sign-in: (ok, error)."""
    ok, reply, _ = fe("signin", user, env={"PASSWORD": pw})
    return ok, reply.get("error")


def _add_slot(img, cur, new, slot=None):
    """A key slot added with the right volume key (cryptsetup, knowing a
    current secret): what a former holder of a secret can do offline. With
    `slot`, that slot is destroyed first and the new one put at its number."""
    with open("/run/ag-k1", "w") as f:
        f.write(cur)
    with open("/run/ag-k2", "w") as f:
        f.write(new)
    at = []
    if slot is not None:
        subprocess.run(["cryptsetup", "luksKillSlot", "--batch-mode", "--key-file", "/run/ag-k1", img, str(slot)],
                       capture_output=True, text=True)
        at = ["--key-slot", str(slot)]
    r = subprocess.run(["cryptsetup", "luksAddKey", "--batch-mode", "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000",
                        *at, "--key-file", "/run/ag-k1", img, "/run/ag-k2"], capture_output=True, text=True)
    os.unlink("/run/ag-k1")
    os.unlink("/run/ag-k2")
    return r.returncode == 0, r.stderr[-300:]


def _cp(a, b):
    subprocess.run(["cp", "--sparse=always", a, b], check=True)


def cmd_binding():
    """Security review findings 2 and 6 (spec 26 section 18): a secret is
    accepted only for the account's own image and slots. Each case is tried
    on the closed folder and, where it applies, on the folder already open.
    A case passes when the sign-in is refused."""
    res = {}
    pa, pv = _account("u5"), _account("u6")
    if not (pa and pv):
        return {"setup": "could not make u5 and u6"}
    i5, i6 = f"{IMAGES}/u5.home", f"{IMAGES}/u6.home"
    fe("signout", "u5")
    fe("signout", "u6")
    # (1) Another image under the name, opening with its own passphrase.
    os.rename(i6, f"{IMAGES}/u6.aside")
    os.rename(i5, i6)
    res["swapped_closed"] = _try("u6", pa)
    fe("signout", "u6")
    os.rename(i6, i5)
    os.rename(f"{IMAGES}/u6.aside", i6)
    res["swapped_own_password_still_opens"] = _try("u6", pv)
    os.rename(i6, f"{IMAGES}/u6.aside")
    os.rename(i5, i6)
    res["swapped_open"] = _try("u6", pa)
    os.rename(i6, i5)
    os.rename(f"{IMAGES}/u6.aside", i6)
    fe("signout", "u6")
    # (2) An earlier copy of the same image, restored after a password change.
    _cp(i6, f"{IMAGES}/u6.old")
    pv2 = pv + "-2"
    ok, reply, _ = fe("passwd", "u6", env={"PASSWORD": pv, "NEWPASSWORD": pv2})
    res["passwd"] = [ok, reply.get("error")]
    os.rename(i6, f"{IMAGES}/u6.cur")
    os.rename(f"{IMAGES}/u6.old", i6)
    res["restored_closed"] = _try("u6", pv)
    fe("signout", "u6")
    os.rename(i6, f"{IMAGES}/u6.old")
    os.rename(f"{IMAGES}/u6.cur", i6)
    res["new_password_opens"] = _try("u6", pv2)
    os.rename(i6, f"{IMAGES}/u6.cur")
    os.rename(f"{IMAGES}/u6.old", i6)
    res["restored_open"] = _try("u6", pv)
    os.rename(i6, f"{IMAGES}/u6.old")
    os.rename(f"{IMAGES}/u6.cur", i6)
    os.unlink(f"{IMAGES}/u6.old")
    fe("signout", "u6")
    # (3) A slot added with the right volume key.
    res["forge"] = _add_slot(i6, pv2, "forged-secret")
    res["forged_closed"] = _try("u6", "forged-secret")
    fe("signout", "u6")
    _try("u6", pv2)
    res["forged_open"] = _try("u6", "forged-secret")
    fe("signout", "u6")
    # (3b) The same, put at the number of the record's recovery slot (that
    # slot destroyed first): tried, and refused by its fingerprint.
    res["forge_at_1"] = _add_slot(i6, pv2, "forged-at-one", slot=1)
    res["forged1_closed"] = _try("u6", "forged-at-one")
    fe("signout", "u6")
    _try("u6", pv2)
    res["forged1_open"] = _try("u6", "forged-at-one")
    fe("signout", "u6")
    # (4) A wiped account's image put back, and the service restarted.
    _cp(i5, f"{IMAGES}/u5.copy")
    ok, reply, _ = fe("wipe", "u5")
    res["wipe"] = [ok, reply.get("error")]
    os.rename(f"{IMAGES}/u5.copy", i5)
    res["restarted"] = _restart_service()
    ok, reply, _ = fe("status", "u5")
    res["wiped_taken_back"] = ok
    res["wiped_closed"] = _try("u5", pa)
    fe("signout", "u5")
    fe("wipe", "u5")
    if os.path.lexists(i5):
        os.unlink(i5)
    _drop("u6")
    res["refused"] = {k: res[k][0] is False for k in
                      ("swapped_closed", "swapped_open", "restored_closed", "restored_open", "forged_closed", "forged_open",
                       "forged1_closed", "forged1_open", "wiped_closed")}
    res["refused"]["wiped_not_taken_back"] = res["wiped_taken_back"] is False
    res["controls"] = {"own_password": res["swapped_own_password_still_opens"][0] is True,
                       "new_password": res["new_password_opens"][0] is True, "slot_added": res["forge"][0] is True,
                       "slot_replaced": res["forge_at_1"][0] is True}
    return res

PAM_HELPER = r'''
import ctypes, ctypes.util, sys
service, user, pw = sys.argv[1], sys.argv[2], sys.argv[3].encode()
pam = ctypes.CDLL(ctypes.util.find_library("pam") or "libpam.so.0")
libc = ctypes.CDLL(None)
libc.calloc.restype = ctypes.c_void_p
libc.strdup.restype = ctypes.c_void_p
libc.strdup.argtypes = [ctypes.c_char_p]
class Msg(ctypes.Structure):
    _fields_ = [("style", ctypes.c_int), ("msg", ctypes.c_char_p)]
class Resp(ctypes.Structure):
    _fields_ = [("resp", ctypes.c_void_p), ("retcode", ctypes.c_int)]
CONV = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int, ctypes.POINTER(ctypes.POINTER(Msg)),
                        ctypes.POINTER(ctypes.POINTER(Resp)), ctypes.c_void_p)
def conv(n, msgs, resp, data):
    arr = libc.calloc(n, ctypes.sizeof(Resp))
    rs = ctypes.cast(arr, ctypes.POINTER(Resp))
    for i in range(n):
        if msgs[i].contents.style in (1, 2):  # PAM_PROMPT_ECHO_OFF, _ON
            rs[i].resp = libc.strdup(pw)
    resp[0] = rs
    return 0
class Conv(ctypes.Structure):
    _fields_ = [("conv", CONV), ("data", ctypes.c_void_p)]
c = Conv(CONV(conv), None)
h = ctypes.c_void_p()
r = pam.pam_start(service.encode(), user.encode(), ctypes.byref(c), ctypes.byref(h))
out = {"start": r}
if r == 0:
    out["authenticate"] = pam.pam_authenticate(h, 0)
    if out["authenticate"] == 0:
        out["acct_mgmt"] = pam.pam_acct_mgmt(h, 0)
    pam.pam_end(h, out.get("authenticate", r))
print(out)
'''


def cmd_pam(user, pw):
    """Sign in through PAM, as a sign-in screen would (spec 26 section 9)."""
    with open(f"{AG}/pam.py", "w") as f:
        f.write(PAM_HELPER)
    r = subprocess.run(["python3", f"{AG}/pam.py", "rouge-signin", user, pw], capture_output=True, text=True,
                       timeout=120)
    out = r.stdout.strip().splitlines()
    try:
        res = eval(out[-1], {})  # a dict of ints printed by the helper
    except Exception:  # noqa: BLE001
        res = {"error": (r.stdout + r.stderr)[-500:]}
    res["open_after"] = is_open(user)
    return res


def allocated(path):
    return os.stat(path).st_blocks * 512


def cmd_diskuse(user):
    """Spec 26 section 10: what a folder takes on the partition as it fills
    and empties. 256 MiB of random data is written in the folder and
    deleted; the image's allocated size is read after each step, and after
    sign-out (which shrinks the folder and punches the image beyond it)."""
    u = S["users"][user]
    img = f"{IMAGES}/{user}.home"
    res = {"image_apparent": os.stat(img).st_size, "allocated_signed_out": allocated(img)}
    p = cmd_prep(user, "in")
    if not is_open(user):
        event("harness-diskuse-signin-failed", user=user, reply=p.get("reply"))
        return res
    res["allocated_signed_in"] = allocated(img)
    res["space_signed_in"] = (settled_space().get("open") or {}).get(user)
    path = f"/home/{user}/files/ag-diskuse"
    with open(path, "wb") as f:
        for _ in range(256):
            f.write(os.urandom(1 << 20))
        f.flush()
        os.fsync(f.fileno())
    os.sync()
    res["allocated_after_write"] = allocated(img)
    os.unlink(path)
    os.sync()
    t0 = time.time()
    res["allocated_after_delete"] = allocated(img)
    while time.time() - t0 < 30 and allocated(img) > res["allocated_after_write"] - (128 << 20):
        time.sleep(1)
    res["allocated_30s_after_delete"] = allocated(img)
    ok, reply, _ = signout(user)
    res["signout"] = {k: reply.get(k) for k in ("ok", "trimmed_bytes", "shrink", "image_allocated", "error")}
    res["allocated_after_signout"] = allocated(img)
    st = os.statvfs(IMAGES)
    res["home_free"] = st.f_bavail * st.f_frsize
    res["home_size"] = st.f_blocks * st.f_frsize
    res["grew_mib"] = (res["allocated_after_write"] - res["allocated_signed_in"]) >> 20
    res["given_back_mib"] = (res["allocated_after_write"] - res["allocated_after_signout"]) >> 20
    return res


def _grow_root_partition():
    """The users' partition grown to the end of its disk, which the host has
    made larger (a sparse 1 TB overlay): the backup GPT moved to the end,
    the partition's end moved there (sfdisk), the kernel told of its new
    length (BLKPG, the disk being in use), then btrfs grown to it."""
    import ctypes
    import fcntl
    src = subprocess.run(["findmnt", "-rno", "SOURCE", "-T", IMAGES], capture_output=True, text=True).stdout.strip()
    part = re.sub(r"\[.*", "", src)
    name = os.path.basename(part)
    pno = int(open(f"/sys/class/block/{name}/partition").read())
    disk = "/dev/" + os.path.basename(os.path.dirname(os.path.realpath(f"/sys/class/block/{name}")))
    out = {"partition": part, "disk": disk, "number": pno}
    for cmd, inp in ((["sfdisk", "--quiet", "--no-reread", "--no-tell-kernel", "--relocate", "gpt-bak-std", disk], None),
                     (["sfdisk", "--quiet", "--no-reread", "--no-tell-kernel", "-N", str(pno), disk], ", +\n")):
        r = subprocess.run(cmd, input=inp, capture_output=True, text=True)
        if r.returncode != 0:
            out["error"] = f"{' '.join(cmd)}: {r.stderr.strip()[-300:]}"
            return out
    table = json.loads(subprocess.run(["sfdisk", "--json", disk], capture_output=True, text=True, check=True).stdout)
    p = next(x for x in table["partitiontable"]["partitions"] if x["node"].endswith(str(pno)))
    sector = int(table["partitiontable"].get("sectorsize", 512))

    class Part(ctypes.Structure):
        _fields_ = [("start", ctypes.c_longlong), ("length", ctypes.c_longlong), ("pno", ctypes.c_int),
                    ("devname", ctypes.c_char * 64), ("volname", ctypes.c_char * 64)]

    class Arg(ctypes.Structure):
        _fields_ = [("op", ctypes.c_int), ("flags", ctypes.c_int), ("datalen", ctypes.c_int), ("data", ctypes.c_void_p)]

    bp = Part(p["start"] * sector, p["size"] * sector, pno, b"", b"")
    arg = Arg(3, 0, ctypes.sizeof(bp), ctypes.cast(ctypes.pointer(bp), ctypes.c_void_p))  # BLKPG_RESIZE_PARTITION
    fd = os.open(disk, os.O_RDONLY)
    try:
        fcntl.ioctl(fd, 0x1269, bytes(arg))  # BLKPG
    finally:
        os.close(fd)
    r = subprocess.run(["btrfs", "filesystem", "resize", "max", IMAGES], capture_output=True, text=True)
    if r.returncode != 0:
        out["error"] = f"btrfs resize: {r.stderr.strip()[-300:]}"
    st = os.statvfs(IMAGES)
    out["partition_bytes"] = st.f_blocks * st.f_frsize
    return out


def _ops_since(t0, event_kind):
    """The service's operations-log lines of one kind written after `t0`."""
    found = []
    try:
        with open(OPS_LOG) as f:
            for line in f:
                try:
                    e = json.loads(line)
                except ValueError:
                    continue
                if e.get("event") == event_kind and int(e.get("t", "0")) / 1e9 >= t0:
                    found.append(e)
    except OSError:
        pass
    return found


def cmd_largedisk(user):
    """T188: sign-in and sign-out on a large partition. The users' partition
    is grown to its disk (1 TB, sparse), then USER is created there with the
    default size (the whole partition: an image's capacity is fixed when it
    is made) and signs in and out twice: the replies' times, the machine's
    level right after the sign-in, the rebalances of the next 12 s (more
    than two of the service's ticks), what the folder uses before each
    sign-out, and what the image and the partition hold after it."""
    res = {"grow": _grow_root_partition(), "rounds": []}
    if "error" in res["grow"]:
        event("harness-largedisk-grow-failed", **res["grow"])
        return res
    pw = f"{user}-first-{random.getrandbits(32):08x}"
    ok, reply, secs = fe("create", user, env={"NEWPASSWORD": pw})
    res["create"] = {"ok": ok, "error": reply.get("error"), "seconds": reply.get("seconds"), "client_seconds": round(secs, 2)}
    if not ok:
        event("largedisk-create-failed", user=user, reply=res["create"])
        return res
    S["users"][user] = {"pw": pw, "alt": [], "rk": reply.get("recovery_key"), "uid": reply["uid"],
                        "admin": False, "files": {}, "n": 0}
    img = f"{IMAGES}/{user}.home"
    res["image_apparent"] = os.stat(img).st_size
    for i in range(2):
        r = {}
        t0 = time.time()
        ok, _, reply = signin(user, passwords_of(user))
        r["signin"] = {k: reply.get(k) for k in ("ok", "error", "seconds", "activate_seconds", "space_seconds", "fs_found", "fs_size",
                                                  "allocated_bytes")}
        if not ok:
            event("largedisk-signin-failed", user=user, reply=r["signin"])
            res["rounds"].append(r)
            break
        sp = svc_space()
        r["space_after_signin"] = {k: sp.get(k) for k in ("machine_level", "partition_size", "partition_free", "reserve", "free_above_reserve")}
        r["folder_after_signin"] = (sp.get("open") or {}).get(user)
        time.sleep(12)
        r["rebalances"] = [e.get("result") for e in _ops_since(t0, "rebalance")]
        with open(f"/home/{user}/files/ag-large-{i}", "wb") as f:
            f.write(os.urandom(8 << 20))
            os.fsync(f.fileno())
        st = os.statvfs(f"/home/{user}")
        r["used_before_signout"] = (st.f_blocks - st.f_bavail) * st.f_frsize
        ok, reply, secs = signout(user)
        r["signout"] = {k: reply.get(k) for k in ("ok", "error", "seconds", "end_programs_seconds", "space_seconds", "deactivate_seconds",
                                                   "shrink", "outcome")}
        r["signout"]["client_seconds"] = round(secs, 2)
        if not ok:
            event("largedisk-signout-failed", user=user, reply=r["signout"])
            res["rounds"].append(r)
            break
        subprocess.run(["btrfs", "filesystem", "sync", IMAGES], capture_output=True)
        st = os.statvfs(IMAGES)
        r["partition_used"] = (st.f_blocks - st.f_bfree) * st.f_frsize
        r["image_allocated"] = allocated(img)
        res["rounds"].append(r)
    return res


def _churn_free(user, mib=128):
    """Write then delete `mib` MiB in the folder, so its sign-out has free
    space to shrink."""
    path = f"/home/{user}/files/ag-churn"
    with open(path, "wb") as f:
        for _ in range(mib):
            f.write(os.urandom(1 << 20))
        f.flush()
        os.fsync(f.fileno())
    os.unlink(path)
    os.sync()


def cmd_signoutfail(user):
    """Review 2 of D155, finding 2: a sign-out that fails once the folder was
    forgotten and shrunk must not leave it open, unwatched and with
    holes. (a) The close fails (test hook "signout-space 1"): the folder
    stays open, watched, wholly allocated (rule_gap 0). (b) The close fails
    and so does that re-adoption (step 2): the folder is left unwatched, but
    it has no holes (no trim since review 5);
    the next sign-in finds it open, with nothing left to allocate, and
    watches it."""
    res = {}
    cmd_prep(user, "in")
    if not is_open(user):
        event("harness-signoutfail-signin-failed", user=user)
        return res
    try:
        _churn_free(user)
        with open(PAUSE, "w") as f:
            f.write(f"fail signout-space {user} 1\n")
        ok, reply, _ = signout(user)
        res["a_signout"] = {"ok": ok, "error": reply.get("error"), "shrink": reply.get("shrink")}
        res["a_open"] = is_open(user)
        res["a_space"] = (settled_space().get("open") or {}).get(user)
        _churn_free(user)
        with open(PAUSE, "w") as f:
            f.write(f"fail signout-space {user} 1\nfail signout-space {user} 2\n")
        ok, reply, _ = signout(user)
        res["b_signout"] = {"ok": ok, "error": reply.get("error")}
        res["b_open"] = is_open(user)
        res["b_space_before"] = (svc_space().get("open") or {}).get(user)
    finally:
        if os.path.exists(PAUSE):
            os.unlink(PAUSE)
    ok, which, reply = signin(user, passwords_of(user))
    res["b_signin"] = {"ok": ok, "already": reply.get("already"), "adopted_bytes": reply.get("adopted_bytes"),
                       "error": reply.get("error")}
    res["b_space_after"] = (settled_space().get("open") or {}).get(user)
    ok, reply, _ = signout(user)
    res["final_signout"] = {"ok": ok, "error": reply.get("error"), "data_may_be_lost": reply.get("data_may_be_lost")}
    res["final_open"] = is_open(user)
    return res


# T617: what a sign-out gives back, on a users' partition of 20 GiB.

GB_FILES, GB_KEEP, GB_EACH = 64, 8, 64 << 20
GIVES_BACK = "an emptied folder given back"


def _emptied(user):
    """The open folder of USER filled with 4 GiB that do not compress, then
    emptied but for the 512 MiB written last: what is left lies in the last
    chunks of its file system, with little below. What is left is recorded
    (`verify_files`)."""
    files = S["users"][user]["files"]
    d = f"/home/{user}/files/ag-gb"
    shutil.rmtree(d, ignore_errors=True)
    for rel in [r for r in files if r.startswith("files/ag-gb/")]:
        del files[rel]
    os.sync()
    os.makedirs(d)
    # A sign-in beside another person's gives what the folder lacks; its share
    # comes with the space manager's next pass (T1557).
    end = time.time() + 40
    while os.statvfs(d).f_bavail * os.statvfs(d).f_frsize < (GB_FILES + 4) * GB_EACH:
        if time.time() >= end:
            log(f"{d}: still too little free for the files after 40 s")
            break
        time.sleep(0.5)
    for i in range(GB_FILES):
        data = os.urandom(GB_EACH)
        with open(f"{d}/f{i}", "wb") as f:
            f.write(data)
        if i >= GB_FILES - GB_KEEP:
            files[f"files/ag-gb/f{i}"] = hashlib.sha256(data).hexdigest()
    os.sync()
    for i in range(GB_FILES - GB_KEEP):
        os.unlink(f"{d}/f{i}")
    os.sync()
    save()


def _shrinking():
    """Whether a resizer of the service's (`rouge-accounts resize`) is at work."""
    for p in os.listdir("/proc"):
        if p.isdigit():
            try:
                with open(f"/proc/{p}/cmdline", "rb") as f:
                    if f.read().startswith(b"rouge-accounts\0resize\0"):
                        return True
            except OSError:
                continue
    return False


def _in(user, ctx):
    """Sign USER in; every recorded file whole, the rule kept."""
    ok, _, reply = signin(user, passwords_of(user))
    if not ok:
        event("fail1-cannot-sign-in", user=user, ctx=ctx, reply=reply)
        return {"ok": False, "error": reply.get("error")}
    return {"ok": True, "files_whole": verify_files(user, ctx), "rule": rule_holds(ctx),
            **{k: reply.get(k) for k in ("seconds", "space_seconds", "fs_found", "fs_size", "already")}}


def _gb_signout(user):
    ok, reply, secs = signout(user)
    return {"ok": ok, "client_seconds": round(secs, 2), **{k: reply.get(k) for k in ("error", "outcome", "shrink", "image_allocated")}}


def cmd_notes(user, other):
    """What the sign-in screen's list reads of the service (task T1306): the
    last sign-in and the note of what was not saved."""
    def listed():
        return {u["user"]: {k: u.get(k) for k in ("state", "last_signin", "unsaved")} for u in fe("list")[1]["users"]}

    # A second account of its own: those of the run's setup are not all left.
    theirs = _account(other)

    def signin(name=user):
        return fe("signin", name, env={"PASSWORD": theirs if name == other else S["users"][name]["pw"]})[0]

    signin()
    signout(user)
    signin(other)
    signout(other)
    res = {"later_other": listed()}
    signin()
    signout(user)
    res["later_user"] = listed()
    # A sign-out that could not save. The service's own mark of a close cut
    # short after its flush failed (folder.rs) makes it end that way.
    signin()
    before = listed()[user]["last_signin"]
    os.makedirs("/run/rouge/accounts/closing", exist_ok=True)
    with open(f"/run/rouge/accounts/closing/{user}", "w") as f:
        f.write("data_may_be_lost")
    ok, reply, _ = signout(user)
    res["lost_signout"] = reply.get("data_may_be_lost")
    res["unsaved"] = listed()[user]
    res["unsaved_same_place"] = res["unsaved"]["last_signin"] == before
    signin()
    res["after_next_signin"] = listed()[user]
    signout(user)
    fe("wipe", other)
    return res


def _damage_log(dev):
    """The tree block at the log's address, every copy of it, overwritten, as
    the unit test of folder.rs does (task T1621). Returns how many."""
    with open(dev, "r+b", buffering=0) as f:
        sb = os.pread(f.fileno(), 104, 64 << 10)
        fsid, address = sb[32:48], sb[96:104]
        if address == bytes(8):
            return 0
        at, found = 0, 0
        while block := os.pread(f.fileno(), 1 << 20, at):
            for o in range(0, len(block) - 4095, 4096):
                if block[o + 32:o + 48] == fsid and block[o + 48:o + 56] == address:
                    os.pwrite(f.fileno(), b"Z" * 4096, at + o)
                    found += 1
            at += len(block)
        os.fsync(f.fileno())
    return found


def cmd_logcut(user):
    """Task T1621: a closed folder whose log cannot be played back, signed in
    through the root socket; the service killed once the log is set aside."""
    pw = _account(user)
    image, cut = f"{IMAGES}/{user}.home", f"/var/tmp/{user}.cut"
    home = f"/home/{user}/files"

    def signin():
        return fe("signin", user, env={"PASSWORD": pw})[1]

    def must(cmd, timeout=120):
        rc, out = sh(cmd, timeout=timeout)
        if rc:
            raise RuntimeError(f"{cmd}: {rc}: {out[-300:]}")

    if not signin().get("ok"):
        raise RuntimeError(f"{user}: the first sign-in failed")
    with open(f"{home}/old", "w") as f:
        f.write("old")
    must(["sync", "-f", home])
    with open(f"{home}/last", "w") as f:
        f.write("last")
        f.flush()
        os.fsync(f.fileno())
    # The image as a power cut now would leave it, put back once closed.
    must(["cp", "--sparse=always", image, cut])
    if not fe("signout", user)[0]:
        raise RuntimeError(f"{user}: the first sign-out failed")
    must(["dd", f"if={cut}", f"of={image}", "bs=1M", "conv=notrunc"], timeout=300)
    os.unlink(cut)
    name = f"ag-t1621-{os.getpid()}"
    opened = subprocess.run(["cryptsetup", "open", "--type", "luks2", "--key-file=-", image, name],
                            input=pw.encode(), capture_output=True, timeout=300)
    res = {"opened": opened.returncode, "damaged": 0}
    # Only a mapping that this test opened itself is written to.
    if opened.returncode == 0:
        try:
            res["damaged"] = _damage_log(f"/dev/mapper/{name}")
        finally:
            must(["cryptsetup", "close", name])
    since = f"@{int(time.time())}"

    for p in (PAUSE, PAUSED):
        if os.path.exists(p):
            os.unlink(p)
    with open(PAUSE, "w") as f:
        f.write(f"signin {user} 1\n")
    t0 = time.time_ns()
    first = {}
    th = threading.Thread(target=lambda: first.update(reply=signin()))
    th.start()
    for _ in range(3000):
        if os.path.exists(PAUSED):
            break
        time.sleep(0.05)
    res["held"] = os.path.exists(PAUSED)
    sh(["systemctl", "kill", "-s", "KILL", "rouge-accounts.service"])
    th.join()
    note(t0, op="signin", user=user, what="held with the log set aside, then killed")
    for p in (PAUSE, PAUSED):
        if os.path.exists(p):
            os.unlink(p)
    for _ in range(150):
        if fe("ping", timeout=30)[0]:
            break
        time.sleep(0.2)

    reply = signin()
    res["signin"] = reply.get("ok")
    uid = pwd.getpwnam(user).pw_uid
    notice = f"/run/rouge/notices/{uid}.json"

    def told():
        try:
            with open(notice) as f:
                return json.load(f)
        except OSError:
            return None

    def read_as(who):
        return subprocess.run(["cat", notice], user=who, group=who, extra_groups=[], capture_output=True).returncode

    res["files"] = [os.path.exists(f"{home}/old"), os.path.exists(f"{home}/last")]
    res["told"] = told()
    st = os.stat(notice) if res["told"] else None
    res["rights"] = [st.st_uid, st.st_gid == uid, oct(st.st_mode & 0o7777)] if st else None
    res["read_own"], res["read_other"] = read_as(uid), read_as(65534)
    lines = sh(["journalctl", "-u", "rouge-accounts.service", "-o", "cat", "--since", since])[1].splitlines()
    res["journal"] = [sum(l.startswith(f'"{user}": the folder\'s log {what}') for l in lines)
                      for what in ("cannot be played back and is being set aside (log_root ", "was set aside (log_root ")]
    res["signout"] = fe("signout", user)[0]
    res["after_signout"] = told()
    res["next_signin"] = signin().get("ok")
    res["after_next_signin"] = told()
    res["last_signout"] = fe("signout", user)[0]
    fe("wipe", user)
    return res


def cmd_pam_closing(user):
    """The account step of PAM, as pam_exec runs it, before a sign-out of USER,
    while one is held and after it (task T1317: no session begins in a folder
    that is closing)."""
    def account():
        return subprocess.run(["rouge-accounts", "pam"], env={**os.environ, "PAM_USER": user, "PAM_TYPE": "account"},
                              capture_output=True, text=True, timeout=120).returncode
    for p in (PAUSE, PAUSED):
        if os.path.exists(p):
            os.unlink(p)
    res, out = {"open": account()}, {}
    with open(PAUSE, "w") as f:
        f.write(f"signout-space {user} 1")
    t = threading.Thread(target=lambda: out.update(_gb_signout(user)))
    t.start()
    end = time.time() + 60
    while time.time() < end and t.is_alive() and not os.path.exists(PAUSED):
        time.sleep(0.05)
    res["held"] = os.path.exists(PAUSED)
    res["closing"] = account()
    if os.path.exists(PAUSE):
        os.unlink(PAUSE)
    if os.path.exists(PAUSED):
        os.unlink(PAUSED)
    t.join(180)
    res["signout"], res["closed"] = out, account()
    return res


def cmd_gb_ready(user):
    """USER's folder open and emptied. A command of its own before a power
    cut: the host keeps the record of the files, and takes it from the guest
    only when a command ends."""
    if not is_open(user):
        _in(user, "GB-ready")
    _emptied(user)
    return True


def _while_leaving(user, what, stops=False):
    """USER, whose folder is emptied, signed out; WHAT is called at a random
    moment while a resize of the sign-out runs, and STOPS the service or not.
    Returns both results."""
    out, t_start = {}, time.time_ns()
    t = threading.Thread(target=lambda: out.update(_gb_signout(user)))
    t.start()
    end = time.time() + 30
    while time.time() < end and t.is_alive() and not _shrinking():
        time.sleep(0.002)
    time.sleep(random.uniform(0.1, 0.6))
    r = {"running": _shrinking()}
    t0 = time.time()
    r["result"] = what()
    r["seconds"] = round(time.time() - t0, 2)
    t.join(120)
    r["signout"] = out
    if stops:
        note(t_start, op="signout", user=user, what="killed")
    note(t_start, condition=GIVES_BACK)
    return r


def _trash_a_file(user):
    """USER's folder, open, with a file in its Trash (task T783); then signed
    out, and in again."""
    uid = S["users"][user]["uid"]
    data = os.urandom(1 << 20)
    path = f"/home/{user}/trash/files/kept"
    with open(path, "wb") as f:
        f.write(data)
    os.chown(path, uid, uid)
    S["users"][user]["trash"] = hashlib.sha256(data).hexdigest()
    _gb_signout(user)
    save()
    return _in(user, "GB-second")


def _trash_whole(user):
    """Whether the file in USER's Trash, if the folder has one, is as written;
    the folder signed in."""
    want = S["users"][user].get("trash")
    try:
        with open(f"/home/{user}/trash/files/kept", "rb") as f:
            return hashlib.sha256(f.read()).hexdigest() == want
    except OSError:
        return False


def _folder_loop(user):
    """The loop device under USER's open folder: its name, whether it has
    direct I/O, its block size (task T1482)."""
    def read(path):
        with open(path) as f:
            return f.read().strip()
    dm = os.path.basename(os.path.realpath(f"/dev/mapper/{mapped(user)[0]}"))
    loop = os.listdir(f"/sys/block/{dm}/slaves")[0]
    return {"loop": loop, "direct_io": read(f"/sys/block/{loop}/loop/dio") == "1",
            "block": int(read(f"/sys/block/{loop}/queue/logical_block_size"))}


def cmd_gb_told(user, size):
    """SIZE bytes written into USER's folder as a copy that counts its progress
    does (each part handed to the disk and waited for, nothing flushed): how
    long it was told to take, and what the machine's disk had by then. The
    host holds the disk's writes (task T1482)."""
    size = int(size)
    libc = ctypes.CDLL(None, use_errno=True)
    libc.sync_file_range.argtypes = [ctypes.c_int, ctypes.c_int64, ctypes.c_int64, ctypes.c_uint]

    def written():
        with open("/sys/block/vda/stat") as f:
            return int(f.read().split()[6]) * 512
    path, part = f"/home/{user}/files/ag-told", os.urandom(8 << 20)
    os.sync()
    before, t0 = written(), time.monotonic()
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    for at in range(0, size, len(part)):
        n = 0
        while n < len(part):
            n += os.write(fd, part[n:])
        # WAIT_BEFORE | WRITE | WAIT_AFTER.
        if libc.sync_file_range(fd, at, n, 7):
            raise OSError(ctypes.get_errno(), "sync_file_range")
    told, arrived = time.monotonic() - t0, written() - before
    os.fsync(fd)
    durable = time.monotonic() - t0
    os.close(fd)
    os.unlink(path)
    return {"size": size, "told_seconds": round(told, 2), "on_disk_when_told": arrived,
            "durable_seconds": round(durable, 2), **_folder_loop(user)}


def cmd_gb_alone(user):
    """One account on the machine: its sign-out only cuts the empty end."""
    res = {"grow": _grow_root_partition()}
    # The larger disk asks for more metadata room (spec 26 section 10): made
    # here, so that no later start, which is timed, has it to make. By the
    # unit, so that the making is tried inside its limits, its 60 s among them.
    unit = "rouge-metadata-room.service"
    subprocess.run(["systemctl", "restart", unit], timeout=600, check=True)
    subprocess.run(["journalctl", "--sync"], timeout=60, check=True)
    log = subprocess.run(["journalctl", "-b", "-u", unit, "-o", "cat", "--no-pager"], capture_output=True,
                         text=True, timeout=60, check=True).stdout
    said = ([line for line in log.splitlines() if line.startswith("metadata room:")] or [""])[-1]
    made = re.fullmatch(r"metadata room: (\d+) of (\d+) MiB held, \d+ MiB of it now", said)
    if not made or made[1] != made[2]:
        raise RuntimeError(f"the unit did not make the larger disk's room: {said!r}")
    res.update(room=said, created=new_space_user(user), signin=_in(user, "GB-alone"))
    _emptied(user)
    res["accounts"] = sorted(n for n in os.listdir(IMAGES) if n.endswith(".home"))
    res["signout"] = _gb_signout(user)
    check_closed(user, "GB-alone")
    res["again"] = _in(user, "GB-alone-again")
    return res


def _words_of_signout(user):
    """USER signed out; meanwhile the word that `list` gives for the account,
    each change of it once, and the one that `status` gives at the first
    "closing"."""
    res = {"words": []}
    t = threading.Thread(target=lambda: res.update(_gb_signout(user)))
    while True:
        ended = t.ident is not None and not t.is_alive()
        word = next((u["state"] for u in fe("list")[1].get("users", []) if u["user"] == user), None)
        if res["words"][-1:] != [word]:
            res["words"].append(word)
            if word == "closing":
                res["status"] = fe("status", user)[1].get("state")
        if ended:
            return res
        if t.ident is None:
            t.start()


def fill_to(d, free_mib):
    """One file in `d`, preallocated in pieces until its file system has
    `free_mib` free: `fill` with a level goes on past it. What is to be taken
    is reckoned once and counted as it is made: btrfs does not show a
    preallocation in its free space before a commit, so reading it again after
    a piece takes the same piece again (T2875). Begun once the free space,
    committed, has stood still for longer than a tick (the passes that follow
    a request move more than is filled)."""
    os.makedirs(d, exist_ok=True)

    def free():
        os.sync()
        st = os.statvfs(d)
        return st.f_bavail * st.f_frsize

    end = time.time() + 60
    before, last = free(), None
    while last is None or abs(before - last) >= 16 << 20 and time.time() < end:
        time.sleep(6)
        before, last = free(), before
    size, want = 0, max(0, before - (free_mib << 20))
    with open(f"{d}/f", "wb") as f:
        while want - size >= 1 << 20 and time.time() < end:
            piece = min(want - size, 256 << 20)
            try:
                os.posix_fallocate(f.fileno(), size, piece)
                size += piece
            except OSError as e:  # the service has just taken room
                if e.errno != errno.ENOSPC:
                    raise
                time.sleep(1)
    return {"free_before": before, "preallocated": size, "free_after": free()}


def cmd_gb_waits(user, other, third):
    """Task T1557: the space manager's shrink of USER's folder does not end;
    OTHER signs in and out, and THIRD is created and signs in for the first
    time, meanwhile. The first resize after `slow` is made does not end by
    itself. Before each request the partition is brought under
    its reserve again, so that the pass has a shrink to do. The sign-out is
    last: it does not end the sleeping shrink, which runs into its budget and
    leaves its folder marked."""
    res = {"created": new_space_user(other), "signin_user": _in(user, "GB-waits")}
    # The test image's resizer (its test hook): where `slow` is there, it
    # removes it, says `slowing`, and does nothing until it is told to stop.
    slow, slowing = "/run/rouge/accounts/test-slow-resize", "/run/rouge/accounts/test-slowing"

    def arm():
        if os.path.exists(slowing):
            os.unlink(slowing)
        open(slow, "w").close()

    def free_mib():
        st = os.statvfs(f"/home/{third}/files")
        return (st.f_bavail * st.f_frsize) >> 20

    def size_mib():
        st = os.statvfs(f"/home/{third}/files")
        return (st.f_blocks * st.f_frsize) >> 20

    try:
        for what, request in (("signin", lambda: fe("signin", other, env={"PASSWORD": S["users"][other]["pw"]})),
                              ("create", lambda: fe("create", third, env={"NEWPASSWORD": S["users"][other]["pw"]})),
                              # Made at the smallest size: the partition is as full.
                              ("first", lambda: fe("signin", third, env={"PASSWORD": S["users"][other]["pw"]})),
                              ("signout", lambda: signout(other))):
            # Under its reserve by an eighth of it: the pass takes that back.
            filled = fill_to(f"{IMAGES}/.fill-waits/{what}", (svc_space()["reserve"] >> 20) * 7 // 8)
            arm()
            end = time.time() + 40
            while not os.path.exists(slowing) and time.time() < end:
                time.sleep(0.02)
            under_way = os.path.exists(slowing)
            t0 = time.time()
            ok, reply, secs = request()
            res[what] = {"ok": ok, "resize_under_way": under_way, "client_seconds": round(secs, 2), "filled": filled,
                         **{k: (reply or {}).get(k) for k in ("error", "outcome", "shrink")}}
            if what == "first" and ok:
                res[what].update({k: reply.get(k) for k in ("seconds", "space_seconds", "fs_found", "fs_size")},
                                 free_mib=free_mib())
            # The pass's own line: a shrink, and what ended it. One that
            # nothing ends has it after its budget.
            end = time.time() + 15
            while not _ops_since(t0, "rebalance") and time.time() < end:
                time.sleep(0.2)
            res[what]["pass"] = [e.get("result") for e in _ops_since(t0, "rebalance")]
            res[what]["shrink_ended_for_it"] = any("shrink stopped for a request that waits" in line
                                                   for r in res[what]["pass"] for line in r or [])
            if what == "first" and ok:
                # The passes: what they give the new folder. One is had at
                # once, so the size is judged against the sign-in's own. The
                # filling goes first: it may have taken what the service had
                # just made free, and then nobody has anything left to give.
                os.unlink(f"{IMAGES}/.fill-waits/{what}/f")
                end = time.time() + 30
                while size_mib() <= res[what]["fs_size"] >> 20 and time.time() < end:
                    time.sleep(0.5)
                res[what]["size_mib_after_pass"] = size_mib()
        if res["first"]["ok"]:
            res["signout_third"] = _gb_signout(third)
    finally:
        with contextlib.suppress(FileNotFoundError):
            os.unlink(slow)
        shutil.rmtree(f"{IMAGES}/.fill-waits", ignore_errors=True)
    res["signout_user"] = _gb_signout(user)
    return res


def cmd_gb_back(user, other):
    """A second account exists, signed out: the same folder, as it was left,
    is given back at its person's sign-out; the person signs in right after."""
    res = {"created": new_space_user(other)}
    with condition(GIVES_BACK):
        res["signout"] = _words_of_signout(user)
    check_closed(user, "GB-back")
    res["again"] = _in(user, "GB-back-again")
    _gb_signout(user)
    s = res["second"] = {"created": res["created"], "signin": _in(other, "GB-second-first"), "layout": None}
    s["layout"] = _trash_a_file(other)
    _emptied(other)
    with condition(GIVES_BACK):
        s["signout"] = _words_of_signout(other)
    check_closed(other, "GB-second")
    s["again"] = _in(other, "GB-second-again")
    s["trash"] = _trash_whole(other)
    return res


def cmd_gb_during(user, other):
    """While a sign-out gives back: another person signs in; the service is
    restarted; its process is killed. The first person signs in after each."""
    kill = ["systemctl", "kill", "--kill-whom=main", "-s", "KILL", "rouge-accounts.service"]
    res = {}
    for name, stops, what in (("signin", False, lambda: _in(other, "GB-other")),
                              ("restart", True, _restart_service),
                              ("killed", True, lambda: subprocess.run(kill, check=False).returncode == 0
                               and any(time.sleep(0.2) or fe("ping", timeout=30)[0] for _ in range(150)))):
        cmd_gb_ready(user)
        r = _while_leaving(user, what, stops)
        r["again"] = _in(user, f"GB-{name}")
        res[name] = r
    return res


def cmd_gb_cut(user):
    """Tell the host to cut the power while a sign-out gives back (after
    gb-ready)."""
    def cut():
        mark(f"GB CUT running={int(_shrinking())} end")
        time.sleep(60)
    return _while_leaving(user, cut)


def cmd_gb_off(user):
    """Switch the machine off, the ordinary way, while a sign-out gives back
    (after gb-ready)."""
    def off():
        mark(f"GB OFF running={int(_shrinking())} end")
        with open("/dev/console", "w") as f:  # the machine's own: its time is judged from here (person_times.py)
            f.write("\nperson-times: order off\n")
        subprocess.run(["systemctl", "poweroff"], check=False)
        time.sleep(120)
    return _while_leaving(user, off)


def cmd_gb_after(user):
    """After the power cut: the folder opens, every file is whole, the rule
    holds, and the kernel says nothing against either file system."""
    res = {"signin": _in(user, "GB-power")}
    res["trash"] = _trash_whole(user)
    # The cuts are of a folder with direct I/O (task T1482).
    res["loop"] = _folder_loop(user) if res["signin"].get("ok") else None
    res["folder"] = (svc_space().get("open") or {}).get(user)
    r = subprocess.run(["btrfs", "scrub", "start", "-B", "-r", f"/home/{user}/files"], capture_output=True, text=True)
    res["scrub"] = {"code": r.returncode, "out": (r.stdout + r.stderr)[-600:]}
    j = subprocess.run(["journalctl", "-k", "-b", "-o", "cat", "--no-pager"], capture_output=True, text=True).stdout
    res["kernel"] = [l for l in j.splitlines() if re.search(r"BTRFS (error|critical)|I/O error|forced readonly|Transaction aborted", l)][:10]
    return res


def cmd_gb_wipe(user):
    """USER, signed in, wiped with another account on the machine."""
    home = f"/home/{user}"
    res = {"open": is_open(user), "accounts": sorted(n for n in os.listdir(IMAGES) if n.endswith(".home")),
           "mount": [os.path.ismount(home)]}
    ok, reply, secs = fe("wipe", user)
    res["mount"].append(os.path.ismount(home))
    return {**res, "ok": ok, "client_seconds": round(secs, 2), "error": reply.get("error"), "shrink": reply.get("shrink")}


def cmd_imagesize():
    """What one OS image takes on the partition (to size the system reserve,
    spec 26 section 10): the users' partition's use, and the stores that
    hold deployed images."""
    res = {}
    st = os.statvfs(IMAGES)
    res["partition_size"] = st.f_blocks * st.f_frsize
    res["partition_free"] = st.f_bavail * st.f_frsize
    for p in ("/sysroot/composefs", "/sysroot/ostree/repo", "/sysroot/state", "/sysroot/ostree/deploy", "/sysroot"):
        if os.path.exists(p):
            r = subprocess.run(["du", "-sxB1", p], capture_output=True, text=True)
            a = subprocess.run(["du", "-sxB1", "--apparent-size", p], capture_output=True, text=True)
            res[p] = {"disk": r.stdout.split()[0] if r.stdout else r.stderr[:200],
                      "apparent": a.stdout.split()[0] if a.stdout else a.stderr[:200]}
    r = subprocess.run(["btrfs", "filesystem", "usage", "-b", IMAGES], capture_output=True, text=True)
    res["btrfs_usage"] = r.stdout[:1500]
    res["space"] = svc_space()
    return res


def cmd_homed_ran():
    """Whether systemd-homed, its worker or homectl ran in this boot."""
    r = subprocess.run(["systemctl", "show", "-p", "ActiveEnterTimestampMonotonic", "--value",
                        "systemd-homed.service", "systemd-homed-activate.service", "systemd-homed-firstboot.service"],
                       capture_output=True, text=True)
    started = [x for x in r.stdout.split() if x not in ("0", "")]
    procs = subprocess.run(["sh", "-c", "pgrep -l -x 'systemd-homed|systemd-homework|homectl' || true"],
                           capture_output=True, text=True).stdout.split()
    j = subprocess.run(["sh", "-c", "journalctl -b -o cat --no-pager -t systemd-homed -t systemd-homework -t homectl "
                        "| head -5"], capture_output=True, text=True).stdout.strip()
    sock = os.path.exists("/run/systemd/userdb/io.systemd.Home")
    ran = bool(started or procs or j or sock)
    return {"ran": ran, "started": started, "procs": procs, "journal": j[:500], "home_socket": sock}


# D158: one account never reads or writes another account's files, even
# after the owner opens them up (chmod 777, an ACL naming the other user).

def _acl_bytes(entries):
    """A POSIX ACL in the kernel's xattr form (version 2): (tag, perm, id)."""
    import struct
    return struct.pack("<I", 2) + b"".join(struct.pack("<HHI", t, p, i) for t, p, i in entries)


def _open_up(path, other_uid, is_dir):
    """As the owner: mode 777 (666 for a file) and an ACL naming other_uid
    with every right (setfacl if the image has it, else the system call)."""
    out = {}
    try:
        os.chmod(path, 0o777 if is_dir else 0o666)
        out["chmod"] = "ok"
    except OSError as e:
        out["chmod"] = errno.errorcode.get(e.errno, str(e))
    acl = _acl_bytes([(0x01, 7, 0xFFFFFFFF), (0x02, 7, other_uid), (0x04, 7, 0xFFFFFFFF),
                      (0x10, 7, 0xFFFFFFFF), (0x20, 7, 0xFFFFFFFF)])
    names = ["system.posix_acl_access"] + (["system.posix_acl_default"] if is_dir else [])
    for n in names:
        try:
            os.setxattr(path, n, acl)
            out[n] = "ok"
        except OSError as e:
            out[n] = errno.errorcode.get(e.errno, str(e))
    return out


def _as_user_groups(user, fn):
    """as_user, but with the user's own supplementary groups (initgroups),
    as a session of theirs would have."""
    import pwd
    uid = S["users"][user]["uid"]
    r, w = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.close(r)
        try:
            os.initgroups(pwd.getpwuid(uid).pw_name, uid)
            os.setgid(uid)
            os.setuid(uid)
            res = fn()
            os.write(w, json.dumps({"ok": True, "res": res, "groups": os.getgroups()}).encode())
            os._exit(0)
        except BaseException as e:  # noqa: BLE001 - reported to the parent
            os.write(w, json.dumps({"ok": False, "error": repr(e)}).encode())
            os._exit(1)
    os.close(w)
    data = b""
    while True:
        chunk = os.read(r, 65536)
        if not chunk:
            break
        data += chunk
    os.close(r)
    os.waitpid(pid, 0)
    try:
        return json.loads(data)
    except ValueError:
        return {"ok": False, "error": "child gave no answer"}


def _attempts(d):
    """Every way of reading or writing under d: what each gave (ok or the errno)."""
    def t(fn):
        try:
            fn()
            return "ok"
        except OSError as e:
            return errno.errorcode.get(e.errno, str(e))
    f = os.path.join(d, ".d158")
    return {
        "list": t(lambda: os.listdir(d)),
        "stat_file": t(lambda: os.stat(f)),
        "open_read": t(lambda: os.close(os.open(f, os.O_RDONLY))),
        "open_write": t(lambda: os.close(os.open(f, os.O_WRONLY | os.O_APPEND))),
        "create": t(lambda: os.close(os.open(os.path.join(d, ".d158-other"), os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o666))),
        "mkdir": t(lambda: os.mkdir(os.path.join(d, ".d158-dir"))),
        "rename": t(lambda: os.rename(f, f + "-moved")),
        "unlink": t(lambda: os.unlink(f)),
        "chdir": t(lambda: os.chdir(d)),
    }


def cmd_crossuser(owner, other):
    for u in (owner, other):
        cmd_prep(u, "in")
    other_uid = S["users"][other]["uid"]
    home = f"/home/{owner}"
    dirs = [home] + [f"{home}/{x}" for x in ("apps", "config", "files")]
    have_setfacl = shutil.which("setfacl") is not None
    before = {d: os.stat(d).st_mode & 0o7777 for d in dirs}

    def open_up():
        done = {}
        for d in dirs:
            f = os.path.join(d, ".d158")
            try:
                with open(f, "w") as fh:
                    fh.write("owner's\n")
            except OSError as e:
                done[f] = {"create": errno.errorcode.get(e.errno, str(e))}
            else:
                done[f] = _open_up(f, other_uid, False)
            done[d] = _open_up(d, other_uid, True)
        return done

    opened = as_user(owner, open_up)
    seen = _as_user_groups(other, lambda: {d: _attempts(d) for d in dirs})
    # What the owner set is checked to be in place (so the test means something).
    rc_acl = subprocess.run(["getfacl", "-p"] + dirs, capture_output=True, text=True) if have_setfacl else None
    modes = {}
    for d in dirs:
        for p in (d, os.path.join(d, ".d158")):
            try:
                st = os.stat(p)
                modes[p] = oct(st.st_mode & 0o7777)
                modes[p + " acl"] = "yes" if os.getxattr(p, "system.posix_acl_access") else "no"
            except OSError as e:
                modes.setdefault(p, errno.errorcode.get(e.errno, str(e)))
    leaks = {d: {k: v for k, v in r.items() if v == "ok"} for d, r in (seen.get("res") or {}).items()}
    leaks = {d: v for d, v in leaks.items() if v}

    def close_down():
        for d in dirs:
            f = os.path.join(d, ".d158")
            for p, m in ((f, 0o600), (d, before[d])):
                for n in ("system.posix_acl_access", "system.posix_acl_default"):
                    try:
                        os.removexattr(p, n)
                    except OSError:
                        pass
                try:
                    os.chmod(p, m)
                except OSError:
                    pass
            try:
                os.unlink(f)
            except OSError:
                pass
        return True

    as_user(owner, close_down)
    return {"opened_up": opened, "other": seen, "modes_while_open": modes, "leaks": leaks,
            "setfacl_in_image": have_setfacl, "getfacl": rc_acl.stdout[-3000:] if rc_acl else None,
            "judged_ok": bool(seen.get("ok")) and not leaks and bool(seen.get("res"))}


def cmd_sharedwritable():
    """Places on a file system that survives a restart where two unprivileged
    accounts could both write: recorded, not changed (D158 finding)."""
    keep = {"btrfs", "ext4", "xfs", "vfat", "erofs", "composefs", "overlay", "squashfs"}
    mnts = []
    for l in subprocess.run(["findmnt", "-rn", "-o", "TARGET,FSTYPE,SOURCE,OPTIONS"], capture_output=True,
                            text=True).stdout.splitlines():
        f = l.split(" ")
        if len(f) >= 2 and f[1] in keep and not f[0].startswith("/home/"):
            mnts.append(f)
    found = {}
    for f in mnts:
        tgt = f[0].replace("\\x20", " ")
        r = subprocess.run(["find", tgt, "-xdev", "(", "-path", "/home/*", "-prune", ")", "-o", "!", "-type", "l",
                            "(", "-perm", "-0002", "-o", "-perm", "-0020", ")", "-printf", "%M %u:%g %p\\n"],
                           capture_output=True, text=True, timeout=600)
        lines = [x for x in r.stdout.splitlines() if x]
        if lines:
            found[tgt] = lines[:200]
    mem = subprocess.run(["findmnt", "-rn", "-o", "TARGET,FSTYPE", "/etc", "/var", "/tmp", "/var/tmp", "/home"],
                         capture_output=True, text=True).stdout
    return {"persistent_mounts": [" ".join(f[:3]) for f in mnts], "group_or_world_writable": found,
            "etc_var_tmp": mem}


def cmd_prep(user, how):
    if how == "in" and not is_open(user):
        ok, which, reply = signin(user, passwords_of(user))
        if ok and which:
            S["users"][user]["pw"] = passwords_of(user)[which]
        return {"ok": ok, "reply": reply}
    if how == "out" and is_open(user):
        ok, reply, _ = signout(user)
        return {"ok": ok, "reply": reply}
    return {"ok": True, "already": True}


# What GLib answers for the standard folders. Run as a service of the user's
# systemd manager, so with the session's environment.
SPECIAL_DIRS = r'''
import ctypes, json
g = ctypes.CDLL("libglib-2.0.so.0")
g.g_get_user_special_dir.restype = ctypes.c_char_p
names = ["desktop", "documents", "download", "music", "pictures", "public", "templates", "videos"]
dirs = [g.g_get_user_special_dir(i) for i in range(len(names))]
print(json.dumps(dict(zip(names, [d and d.decode() for d in dirs]))))
'''


def _standard_folders(user):
    """Home's entries, user-dirs.dirs and GLib's answers, of a signed-in user."""
    home, uid = f"/home/{user}", S["users"][user]["uid"]
    st = lambda p: "{0.st_mode:o} {0.st_uid} {0.st_gid}".format(os.lstat(p))
    gid = os.lstat(f"{home}/files").st_gid
    res = {"ids": f"{uid} {gid}",
           "home": {n: st(f"{home}/files/{n}") for n in sorted(os.listdir(f"{home}/files"))}}
    conf = f"{home}/config/xdg/config/user-dirs.dirs"
    res["file"] = st(conf) if os.path.lexists(conf) else None
    res["text"] = open(conf).read() if res["file"] else None
    manager = f"user@{uid}.service"
    subprocess.run(["systemctl", "start", manager], timeout=120)
    r = subprocess.run(["setpriv", f"--reuid={uid}", f"--regid={gid}", "--init-groups", "--",
                        "systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect",
                        "python3", "-I", "-c", SPECIAL_DIRS], capture_output=True, text=True, timeout=120,
                       env={"PATH": "/usr/bin:/bin", "HOME": home, "XDG_RUNTIME_DIR": f"/run/user/{uid}",
                            "DBUS_SESSION_BUS_ADDRESS": f"unix:path=/run/user/{uid}/bus"})
    # The rest of the part runs as before, with no manager of the user's.
    subprocess.run(["systemctl", "stop", manager], timeout=120)
    try:
        res["glib"] = json.loads(r.stdout)
    except ValueError:
        res["glib_error"] = (r.stdout + r.stderr)[-1000:]
    return res


def cmd_stopanswers(user):
    """T2027: the service's stop with a request of `user` held by the test hook
    where its lock is dropped and neither its end line nor its answer is
    written. A sign-out held and let go once the stop is under way; then a
    request that is never let go; then a sign-in that waits its turn, and one
    held with its volume open."""
    res = {}

    def held(op, *args, at_step=f"answer {user} 1", env=None):
        for p in (PAUSE, PAUSED):
            if os.path.exists(p):
                os.unlink(p)
        with open(PAUSE, "w") as f:
            f.write(at_step + "\n")
        got = {}
        th = threading.Thread(target=lambda: got.update(r=fe(op, *args, env=env)))
        th.start()
        end = time.time() + 120
        while not os.path.exists(PAUSED) and th.is_alive() and time.time() < end:
            time.sleep(0.05)
        return th, got, os.path.exists(PAUSED)

    def stop():
        took = {}

        def run():
            t = time.monotonic()
            took["rc"] = sh(["systemctl", "stop", "rouge-accounts.service"], timeout=300)[0]
            took["s"] = round(time.monotonic() - t, 2)

        th = threading.Thread(target=run)
        th.start()
        return th, took

    def start():
        sh(["systemctl", "start", "rouge-accounts.service"], timeout=300)
        end = time.time() + 60
        while not fe("ping")[0] and time.time() < end:
            time.sleep(0.2)

    cmd_prep(user, "in")
    at = len(ops_log())
    req, got, res["held"] = held("signout", user)
    stopping, took = stop()
    time.sleep(1)
    res["stop_waits"] = stopping.is_alive()
    if os.path.exists(PAUSED):
        os.unlink(PAUSED)
    req.join(120)
    stopping.join(330)
    ends = [e for e in log_entries(ops_log(at).decode("utf-8", "replace"))
            if isinstance(e, dict) and e.get("event") == "end" and e.get("user") == user]
    res["answered"] = got.get("r", (False, {}, 0))[:2]
    res["end_lines"] = [[e["op"], e["ok"]] for e in ends]
    res["stop"] = took
    start()

    cmd_prep(user, "in")
    t0 = time.time_ns()
    req, got, res["held_for_good"] = held("status", user)
    stopping, took = stop()
    stopping.join(330)
    req.join(120)
    note(t0, op="status", user=user, what="held by the test, then the service stopped")
    for p in (PAUSE, PAUSED):
        if os.path.exists(p):
            os.unlink(p)
    res["unanswered"] = not got.get("r", (True,))[0]
    res["stop_bounded"] = took
    start()

    # A sign-in that waits for the account's lock behind a sign-out held under
    # it, then everyone signed out, then the hold let go.
    def begun(op, at):
        end = time.time() + 60
        while time.time() < end:
            if any(isinstance(e, dict) and e.get("event") == "start" and e.get("op") == op
                   for e in log_entries(ops_log(at).decode("utf-8", "replace"))):
                return True
            time.sleep(0.05)
        return False

    cmd_prep(user, "in")
    at = len(ops_log())
    req, got, res["held_under_lock"] = held("signout", user, at_step=f"signout-space {user} 1")
    queued = {}
    second = threading.Thread(target=lambda: queued.update(r=fe("signin", user, env={"PASSWORD": S["users"][user]["pw"]})))
    second.start()
    res["queued"] = begun("signin", at)
    stopping, took = stop()
    res["all_out"] = begun("signout-all", at)
    time.sleep(0.5)
    if os.path.exists(PAUSED):
        os.unlink(PAUSED)
    req.join(120)
    second.join(120)
    stopping.join(330)
    res["queued_answer"] = queued.get("r", (False, {}, 0))[:2]
    res["open_after_the_stop"] = [_mounted(f"/home/{user}"), sorted(glob.glob(f"/dev/mapper/home-{user}*"))]
    res["stop_queued"] = took
    start()

    # A sign-in held with its volume open and mounted, not yet the person's
    # home: it has the account's lock, for which the stop has to wait. Held for
    # longer than the 2 s that the stop gives any request under way (above): until
    # then it waits without that lock too.
    def left():
        """The folder's mappings, and what is mounted at its places."""
        places = (f"/home/{user}/", f"/run/rouge/accounts/mnt/{user}/")
        return mapped(user), [p for p, _ in mountinfo() if f"{p}/".startswith(places)]

    cmd_prep(user, "out")
    at = len(ops_log())
    t0 = time.time_ns()
    req, got, res["held_opening"] = held("signin", user, at_step=f"signin {user} 1", env={"PASSWORD": S["users"][user]["pw"]})
    res["left_while_held"] = left()
    stopping, took = stop()
    res["all_out_opening"] = begun("signout-all", at)
    stopping.join(5)
    res["stop_waits_for_it"] = stopping.is_alive()
    if os.path.exists(PAUSED):
        os.unlink(PAUSED)
    req.join(120)
    note(t0, op="signin", user=user, what="held by the test")
    stopping.join(330)
    res["opening_answer"] = got.get("r", (False, {}, 0))[:2]
    res["left_after"] = left()
    res["stop_opening"] = took
    start()
    cmd_prep(user, "out")
    return res


def cmd_standardfolders(new, old):
    """T493 (D407). `new` is signed in for the first time. `old` is made to
    look like an account from before the standard folders (none of them, no
    user-dirs.dirs), signed out and in again, and left signed out."""
    res = {"new": _standard_folders(new)}
    cmd_prep(old, "in")

    def strip():
        for d in ("Documents", "Downloads", "Projects"):
            os.rmdir(f"/home/{old}/files/{d}")
        os.unlink(f"/home/{old}/config/xdg/config/user-dirs.dirs")
        os.mkdir(f"/home/{old}/files/documents")
    res["stripped"] = as_user(old, strip)
    res["out"] = cmd_prep(old, "out")
    res["in"] = cmd_prep(old, "in")
    res["old"] = _standard_folders(old)
    as_user(old, lambda: os.rmdir(f"/home/{old}/files/documents"))
    cmd_prep(old, "out")
    return res


def cmd_calibrate():
    """How long each request kind takes here, for Part B's random moments."""
    user = sorted(S["users"])[-1]
    times = {k: [] for k in ("signin", "update", "passwd", "signout")}
    for _ in range(3):
        for k in ("signin", "update", "passwd", "signout"):
            ok, reply, secs = run_op(k, user)
            if not ok:
                event("calibrate-failed", kind=k, reply=reply)
            times[k].append(round(secs, 3))
    save()
    return times


def part_a(rounds):
    """Part A: rounds of sign in, write and sync, record change, (every fifth)
    password change, sign out; two users at a time; probes running."""
    users = sorted(S["users"])
    counter = {"next": 0}
    busy = set()
    cv = threading.Condition(LOCK)
    stats = {"rounds": 0, "ops": 0, "failed_ops": 0, "signin_s": [], "signout_s": [], "passwd_s": [], "update_s": []}

    def take():
        with cv:
            while True:
                if counter["next"] >= rounds:
                    return None, None
                free = [u for u in users if u not in busy]
                if free:
                    # The least used free user, so the three take turns.
                    user = min(free, key=lambda x: S["users"][x]["n"])
                    busy.add(user)
                    counter["next"] += 1
                    return counter["next"], user
                cv.wait()

    def give(user):
        with cv:
            busy.discard(user)
            cv.notify_all()

    def failed(op, user, rnd, reply):
        with LOCK:
            stats["failed_ops"] += 1
        event("fail6-op-failed", part="A", op=op, user=user, round=rnd, reply=reply)

    def worker():
        while True:
            rnd, user = take()
            if rnd is None:
                return
            try:
                u = S["users"][user]
                ok, reply, secs = fe("signin", user, env={"PASSWORD": u["pw"]})
                if not ok and u.get("alt") and "BadPassword" in reply.get("error", ""):
                    # A password change reported as failed (already counted
                    # under limit 6) may have taken effect: the new password
                    # is then the right one, and the user is not locked out.
                    ok2, reply2, secs2 = fe("signin", user, env={"PASSWORD": u["alt"][0]})
                    if ok2:
                        event("A-password-changed-despite-error", user=user, round=rnd)
                        u["pw"], u["alt"] = u["alt"][0], []
                        ok, reply, secs = ok2, reply2, secs2
                stats["ops"] += 1
                if not ok:
                    failed("signin", user, rnd, reply)
                    # Without a sign-in the round cannot go on; find out what works.
                    check_user(user, f"A{rnd}-after-failed-signin")
                    continue
                stats["signin_s"].append(secs)
                check_locked(user, f"A{rnd}")
                start_probe(user)
                if rnd % 50 == 1:
                    verify_files(user, f"A{rnd}")
                u["n"] += 1
                r = write_file(user, f"a-{rnd}")
                if not r["ok"]:
                    failed("write", user, rnd, r)
                ok, reply, secs = fe("update", user, "--real-name", f"{user} round {rnd}")
                stats["ops"] += 1
                if not ok:
                    failed("update", user, rnd, reply)
                else:
                    stats["update_s"].append(secs)
                if rnd % 5 == 0:
                    ok, reply, secs = change_password(user, new_password(user))
                    stats["ops"] += 1
                    if not ok:
                        failed("passwd", user, rnd, reply)
                    else:
                        stats["passwd_s"].append(secs)
                check_locked(user, f"A{rnd}-after-changes")
                ok, reply, secs = signout(user)
                stats["ops"] += 1
                if not ok:
                    failed("signout", user, rnd, reply)
                else:
                    stats["signout_s"].append(secs)
                    check_closed(user, f"A{rnd}")
                with LOCK:
                    stats["rounds"] += 1
                if rnd % 25 == 0:
                    log(f"A: round {rnd}/{rounds}")
                    save()
            except Exception as e:  # noqa: BLE001
                event("harness-error", part="A", round=rnd, error=repr(e))
            finally:
                give(user)

    t0 = time.time()
    ts = [threading.Thread(target=worker) for _ in range(2)]
    with condition("two accounts at once"):
        for t in ts:
            t.start()
        for t in ts:
            t.join()
    # Every user's files, once more at the end.
    for user in users:
        ok, which, reply = signin(user, passwords_of(user))
        if ok:
            verify_files(user, "A-end")
            signout(user)
            check_closed(user, "A-end")
        else:
            event("fail1-cannot-sign-in", user=user, ctx="A-end", reply=reply)
    stats["probe"] = probe_report()
    stats["seconds"] = round(time.time() - t0)
    for k in ("signin_s", "signout_s", "passwd_s", "update_s"):
        v = sorted(stats[k])
        stats[k] = {"n": len(v), "median": round(v[len(v) // 2], 3) if v else None, "max": round(v[-1], 3) if v else None}
    save()
    return stats


def fill(path_dir, user=None, reserve_mib=0):
    """Fill a file system until it refuses: preallocated files, halving the
    size each time one is refused, down to 1 MiB; then 64 KiB files, then
    1-byte files, until ENOSPC (or EDQUOT). With `reserve_mib` only what is
    free above that level now, in preallocated files."""
    top = path_dir

    def f(path_dir=top):
        os.makedirs(path_dir, exist_ok=True)
        st = os.statvfs(path_dir)
        res = {"free_before": st.f_bavail * st.f_frsize, "preallocated": 0, "files": 0, "small": 0, "tiny": 0}
        size = left = max(0, st.f_bavail * st.f_frsize - reserve_mib * 1024 * 1024)
        i = 0
        while size >= 1024 * 1024:
            p = f"{path_dir}/big-{i}"
            fd = os.open(p, os.O_WRONLY | os.O_CREAT, 0o600)
            try:
                os.posix_fallocate(fd, 0, size)
                res["preallocated"] += size
                res["files"] += 1
                i += 1
                # Down to a level, that much is taken once and in all: going
                # on until a file is refused would take the level too.
                if reserve_mib:
                    left -= size
                    size = min(size, left)
            except OSError:
                os.close(fd)
                os.unlink(p)
                size //= 2
                continue
            os.close(fd)
        end = time.time() + 300
        # Filling down to a level (reserve_mib): the preallocated files only;
        # the small files would go on past it.
        for size, key, cap in (((65536, "small", 400000), (1, "tiny", 20000)) if not reserve_mib else ()):
            chunk = b"\0" * size
            for i in range(cap):
                if time.time() > end:
                    res["stopped"] = "time"
                    break
                try:
                    fd = os.open(f"{path_dir}/{key}-{i}", os.O_WRONLY | os.O_CREAT, 0o600)
                    try:
                        os.write(fd, chunk)
                        os.fsync(fd)
                    finally:
                        os.close(fd)
                    res[key] += 1
                except OSError as e:
                    res[f"{key}_stop"] = errno.errorcode.get(e.errno, str(e.errno))
                    break
        os.sync()
        st = os.statvfs(path_dir)
        res["free_after"] = st.f_bavail * st.f_frsize
        return res
    if user:
        r = as_user(user, f)
        res = r.get("res", r)
    else:
        res = f()
        # With folders open, the service answers a partition below its
        # reserve by taking back the folders' unused space (D155): filled
        # again, after its next tick, until the partition stays full.
        passes = 1
        while not reserve_mib and isinstance(res, dict) and res.get("free_after", 0) > 64 * 1024 * 1024 and passes < 6:
            time.sleep(7)
            more = f(f"{top}/pass-{passes}")
            passes += 1
            for k in ("preallocated", "files", "small", "tiny"):
                res[k] = res.get(k, 0) + more.get(k, 0)
            res["free_after"] = more.get("free_after")
            res["small_stop"] = more.get("small_stop", res.get("small_stop"))
        res["passes"] = passes
    # The part means nothing if the file system was not in fact full.
    if reserve_mib:
        pass
    elif not isinstance(res, dict) or res.get("free_after", 1 << 40) > 64 * 1024 * 1024 or "small_stop" not in res:
        event("harness-fill-incomplete", where=path_dir, fill=res)
    return res


def unfill(path_dir):
    subprocess.run(["rm", "-rf", path_dir])
    os.sync()


def part_c():
    """Part C: the folder full, then the partition full; then a password
    change and a record change; then the checks of fail conditions 1 to 3."""
    user = sorted(S["users"])[1]
    out = {}
    for case in ("folder",):
        ctx = f"C-{case}"
        u = S["users"][user]
        ok, which, reply = signin(user, passwords_of(user))
        if not ok:
            event("fail1-cannot-sign-in", user=user, ctx=ctx + "-start", reply=reply)
            out[case] = {"error": "could not sign in"}
            continue
        u["n"] += 1
        write_file(user, f"c-{case}-{u['n']}")
        if case == "folder":
            filled = fill(f"/home/{user}/files/ag-fill", user=user)
            where = f"/home/{user}/files/ag-fill"
        else:
            filled = fill(f"{IMAGES}/.ag-fill")
            where = f"{IMAGES}/.ag-fill"
        res = {"fill": filled}
        old = u["pw"]
        new = new_password(user)
        ok_p, reply_p, _ = change_password(user, new)
        res["passwd"] = "ok" if ok_p else reply_p.get("error", "")[:300]
        ok_u, reply_u, _ = fe("update", user, "--real-name", f"{user} full {case}")
        res["update"] = "ok" if ok_u else reply_u.get("error", "")[:300]
        # Sign out and in with the disk still full: old or new password works.
        ok, reply, _ = signout(user)
        res["signout_full"] = "ok" if ok else reply.get("error", "")[:300]
        if ok:
            check_closed(user, ctx)
        else:
            event("C-signout-refused", user=user, ctx=ctx, reply=reply)
        ok, which, reply = signin(user, passwords_of(user))
        res["signin_full"] = "ok" if ok else reply.get("error", "")[:300]
        if ok:
            pw_now = passwords_of(user)[which]
            res["password_now"] = "new" if pw_now == new else ("old" if pw_now == old else "?")
            u["pw"], u["alt"] = pw_now, []
            verify_files(user, ctx)
            if case == "partition":
                # Signed in on a full partition (possible when the mount
                # needs no new block of the image): a write the image may
                # have no room for, then a sign-out, still full, that must
                # tell the truth. If it says `closed`, the write must be
                # there once space is freed; otherwise it says
                # closed_data_may_be_lost (exit 3). A silent loss is
                # fail condition 2.
                late = f"/home/{user}/files/c-full-late"
                wr = as_user(user, lambda: _bigwrite(late, 16))
                res["late_digest"] = wr.get("res")
                ok_l, reply_l, _ = signout(user)
                res["signout_after_write"] = {"exit_ok": ok_l, "ok": reply_l.get("ok"), "outcome": reply_l.get("outcome"),
                                              "flush_error": reply_l.get("flush_error"), "error": reply_l.get("error")}
                if reply_l.get("ok") is True:
                    check_closed(user, ctx)
        elif "NoDiskSpace" in reply.get("error", ""):
            # Limit 7: "A full disk is a valid reason to refuse", if the same
            # request then succeeds; the sign-in after freeing the space
            # below must succeed, with the old or the new password.
            event("C-signin-refused-disk-full", user=user, ctx=ctx, reply=reply)
        else:
            event("fail1-cannot-sign-in", user=user, ctx=ctx + "-full", reply=reply)
        # Free the space. Then, before anything else, can the user sign in
        # with a password? Then the same requests must succeed.
        if case == "folder" and not is_open(user):
            signin(user, passwords_of(user))
        unfill(where)
        if not is_open(user):
            ok, which, reply = signin(user, [old, new])
            res["signin_after_free"] = (["old", "new"][which] if ok else reply.get("error", "")[:300])
            if not ok:
                event("fail1-cannot-sign-in", user=user, ctx=ctx + "-after-free", reply=reply)
            else:
                u["pw"] = [old, new][which]
        if "late_digest" in res:
            res["late_kept"] = _bigsame(f"/home/{user}/files/c-full-late", res["late_digest"]) if is_open(user) else "not open"
            if res["signout_after_write"]["outcome"] == "closed" and res["late_kept"] is not True:
                event("fail2-silent-loss-on-full-partition", user=user, ctx=ctx, sign_out=res["signout_after_write"],
                      kept=res["late_kept"])
        if not ok_p and u["pw"] == old:
            ok2, reply2, _ = change_password(user, new)
            res["passwd_again"] = "ok" if ok2 else reply2.get("error", "")[:300]
            if not ok2:
                event("fail7-same-request-still-fails", op="passwd", user=user, ctx=ctx, reply=reply2)
        if not ok_u:
            ok2, reply2, _ = fe("update", user, "--real-name", f"{user} full {case}")
            res["update_again"] = "ok" if ok2 else reply2.get("error", "")[:300]
            if not ok2:
                event("fail7-same-request-still-fails", op="update", user=user, ctx=ctx, reply=reply2)
        signout(user)
        check_closed(user, ctx)
        res["check"] = check_user(user, ctx, rk=True)
        out[case] = res
        save()
    # D155 (spec 31 section 5, "What to test"): the partition full while
    # folders are open.
    out.update(part_c_space(META_ROUNDS))
    return out



# --- Part C under D155 (spec 31; spec 26 section 10) -------------------------

META_ROUNDS = 3
KLOG_BAD = re.compile(r"critical space allocation|I/O error|BTRFS:? (error|critical)|forced readonly|"
                      r"Transaction aborted|loop[0-9]+.*(error|fail)|blk_update_request|Buffer I/O", re.I)
KLOG_MARK = "ag-klog-mark"


def kernel_lines(t):
    """The kernel's lines since `t` (a time of day, less a second), from
    /dev/kmsg itself. The journal is no source for them here: it stores
    nothing while the partition is full, which is when these checks look."""
    floor = t - (time.time() - time.monotonic()) - 1
    fd = os.open("/dev/kmsg", os.O_RDONLY | os.O_NONBLOCK)
    out, first = [], True
    try:
        while True:
            try:
                rec = os.read(fd, 8192)
            except BlockingIOError:
                return out
            except BrokenPipeError:
                continue
            head, _, rest = rec.decode("utf-8", "replace").partition(";")
            at = int(head.split(",")[2]) / 1e6
            # The oldest record the buffer holds is already past the floor:
            # what was said before it is gone, and nothing can be told.
            if first and at > floor:
                out.append("BTRFS error: the kernel's log no longer reaches back to the start of this check")
            first = False
            if at >= floor:
                out.append(rest.split("\n", 1)[0])
    finally:
        os.close(fd)


def klog_since(t):
    """Kernel lines since `t` that mean a loop or btrfs error."""
    return [l for l in kernel_lines(t) if KLOG_BAD.search(l) and KLOG_MARK not in l][:20]


def klog_sees(ctx):
    """A line of our own, written to the kernel's log now and read back the
    way the checks read it: without this, "no kernel error" proves nothing."""
    mark = f"{KLOG_MARK} {random.getrandbits(32):08x}"
    t = time.time()
    with open("/dev/kmsg", "w") as f:
        f.write(mark + "\n")
    seen = any(mark in l for l in kernel_lines(t))
    if not seen:
        event("fail-d155-kernel-log-unread", ctx=ctx)
    return seen


def syncfs(path):
    import ctypes
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
    try:
        r = ctypes.CDLL(None, use_errno=True).syncfs(fd)
        return 0 if r == 0 else errno.errorcode.get(ctypes.get_errno(), str(ctypes.get_errno()))
    finally:
        os.close(fd)


def write_until_full(path, max_mib):
    """As the folder's owner would: write 1 MiB pieces of random data until
    write() refuses (or max_mib). Returns the bytes accepted, their hash,
    the errno that stopped it, and fsync's and syncfs's results."""
    def f():
        h = hashlib.sha256()
        n, err = 0, None
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        try:
            for _ in range(max_mib):
                b = os.urandom(1 << 20)
                try:
                    k = os.write(fd, b)
                except OSError as e:
                    err = errno.errorcode.get(e.errno, str(e.errno))
                    break
                h.update(b[:k])
                n += k
                if k < len(b):
                    continue
            try:
                os.fsync(fd)
                fs = 0
            except OSError as e:
                fs = errno.errorcode.get(e.errno, str(e.errno))
        finally:
            os.close(fd)
        return {"bytes": n, "digest": h.hexdigest(), "stopped_by": err, "fsync": fs}
    r = as_user(path.split("/")[2], f)
    res = r.get("res") if r.get("ok") else {"error": r.get("error")}
    res["syncfs"] = syncfs(os.path.dirname(path))
    st = os.statvfs(os.path.dirname(path))
    res["read_only"] = bool(st.f_flag & os.ST_RDONLY)
    return res


def kept(path, w):
    """Whether `path` holds exactly what write_until_full accepted."""
    try:
        h = hashlib.sha256()
        n = 0
        with open(path, "rb") as f:
            for b in iter(lambda: f.read(1 << 20), b""):
                h.update(b)
                n += len(b)
        return n == w.get("bytes") and h.hexdigest() == w.get("digest")
    except OSError as e:
        return f"error: {errno.errorcode.get(e.errno, e.errno)}"


def svc_space(wait=60):
    """The service's space report. An asked-for report does not wait long for
    a folder that a step holds and says it is busy, with no numbers: asked
    again until none is, for `wait` seconds, then an error."""
    end = time.time() + wait
    while True:
        ok, reply, _ = fe("space")
        if not ok:
            return {"error": reply.get("error")}
        busy = [u for u, v in (reply.get("open") or {}).items() if v.get("busy")]
        if not busy:
            return reply
        if time.time() > end:
            raise RuntimeError(f"the folder of {busy} is still busy after {wait} s")
        time.sleep(0.5)


def settled_space(tries=3):
    """The service's space report once nothing is pending: what was written
    through the page cache and not yet written back (rule_pending, T227)
    cannot be judged, so the machine is synced and the report read again,
    at most `tries` times; the last report is returned either way."""
    sp = svc_space()
    for _ in range(tries):
        if not any((v.get("rule_pending") or 0) != 0 for v in (sp.get("open") or {}).values()):
            break
        os.sync()
        sp = svc_space()
    return sp


def rule_holds(ctx):
    """Every open folder's file system is allocated in its image (D155):
    no hole, and nothing pending once settled (T227)."""
    sp = settled_space()
    gaps = {u: [v.get("rule_gap"), v.get("rule_pending")] for u, v in (sp.get("open") or {}).items()}
    bad = {u: g for u, g in gaps.items() if g != [0, 0]}
    if bad or "error" in sp:
        event("fail-d155-rule-broken", ctx=ctx, gaps=gaps, space=sp.get("error"))
    return not bad


def fill_meta(path_dir, limit_s=600):
    """Fill the partition's metadata: small files with large extended
    attributes, then empty files, until ENOSPC or the time limit."""
    os.makedirs(path_dir, exist_ok=True)
    n, t0, stop = 0, time.time(), None
    val = b"x" * 3800
    while time.time() - t0 < limit_s:
        p = f"{path_dir}/m{n}"
        try:
            fd = os.open(p, os.O_WRONLY | os.O_CREAT, 0o600)
            os.close(fd)
            for k in range(4):
                os.setxattr(p, f"user.f{k}", val)
            n += 1
        except OSError as e:
            stop = errno.errorcode.get(e.errno, str(e.errno))
            break
    os.sync()
    return {"files": n, "stopped_by": stop, "seconds": round(time.time() - t0)}


def new_space_user(name):
    """An account made as a user would get it: no size given, so the image
    is as large as the partition, and the folder grows with the free space."""
    pw = f"{name}-first-{random.getrandbits(32):08x}"
    ok, reply, _ = fe("create", name, env={"NEWPASSWORD": pw})
    if not ok:
        event("setup-failed", user=name, reply=reply)
        return False
    S["users"][name] = {"pw": pw, "alt": [], "rk": reply.get("recovery_key"), "uid": reply["uid"],
                        "admin": False, "files": {}, "n": 0}
    return True


def part_c_space(meta_rounds):
    out = {}
    for name in ("c1", "c2"):
        if name not in S["users"] and not new_space_user(name):
            return {"error": f"could not create {name}"}
    fillp = f"{IMAGES}/.ag-fill"

    # 1. One folder open, the partition then filled (data and metadata, as
    #    root, past the reserve). A large write gets ENOSPC from write();
    #    fsync and syncfs succeed; the sign-out says `closed`; nothing is
    #    lost; the next sign-in shows everything; no kernel error.
    t0 = time.time()
    res = {}
    ok, _, reply = signin("c1", passwords_of("c1"))
    res["signin"] = (reply or {}).get("space") if ok else reply
    write_file("c1", "known-1", 1 << 20)
    rule_holds("C-full")
    res["fill"] = fill(fillp)
    res["meta"] = fill_meta(f"{fillp}/meta", 300)
    res["kernel_log_read"] = klog_sees("C-full")
    w = write_until_full("/home/c1/files/c-big", 64 << 10)
    res["write"] = w
    if w.get("stopped_by") != "ENOSPC" or w.get("fsync") != 0 or w.get("syncfs") != 0 or w.get("read_only"):
        event("fail-d155-write-not-refused-cleanly", ctx="C-full", write=w)
    rule_holds("C-full-after")
    res["space_full"] = svc_space()
    ok, reply, _ = signout("c1")
    res["signout"] = {k: reply.get(k) for k in ("ok", "outcome", "flush_error", "data_may_be_lost", "shrink", "error")}
    if reply.get("outcome") != "closed":
        event("fail2-d155-signout-not-clean", ctx="C-full", reply=res["signout"])
    check_closed("c1", "C-full")
    # Sign-in while still full: refused (NoDiskSpace, limit 7) or allowed.
    ok, _, reply = signin("c1", passwords_of("c1"))
    res["signin_full"] = "ok" if ok else (reply or {}).get("error", "")[:300]
    if ok:
        res["kept_while_full"] = kept("/home/c1/files/c-big", w)
        signout("c1")
    elif "NoDiskSpace" not in (reply or {}).get("error", ""):
        event("fail1-cannot-sign-in", user="c1", ctx="C-full-signin", reply=reply)
    unfill(fillp)
    ok, _, reply = signin("c1", passwords_of("c1"))
    res["signin_after_free"] = "ok" if ok else (reply or {}).get("error", "")[:300]
    if not ok:
        event("fail1-cannot-sign-in", user="c1", ctx="C-full-after-free", reply=reply)
    else:
        res["kept"] = kept("/home/c1/files/c-big", w)
        if res["kept"] is not True:
            event("fail2-silent-loss-on-full-partition", user="c1", ctx="C-full", kept=res["kept"])
        verify_files("c1", "C-full")
        os.unlink("/home/c1/files/c-big")
        signout("c1")
    res["kernel"] = klog_since(t0)
    res["check"] = check_user("c1", "C-full-check", rk=True)
    if res["kernel"]:
        event("fail-d155-kernel-errors", ctx="C-full", lines=res["kernel"])
    out["partition"] = res
    save()

    # 2. Two folders: the second signs in while the first holds the free
    #    space; the partition filled down to its reserve; both write to their
    #    limit (ENOSPC); the first signs out; the second can then use the
    #    space it gave back. Then filled completely: still ENOSPC at write.
    t0 = time.time()
    res = {}
    ok1, _, r1 = signin("c1", passwords_of("c1"))
    ok2, _, r2 = signin("c2", passwords_of("c2"))
    res["signin"] = {"c1": (r1 or {}).get("space") if ok1 else r1, "c2": (r2 or {}).get("space") if ok2 else r2,
                     "taken_back": (r2 or {}).get("taken_back")}
    if not (ok1 and ok2):
        event("fail1-cannot-sign-in", ctx="C-two", replies=[r1, r2])
    rule_holds("C-two")
    sp = svc_space()
    res["fill"] = fill(fillp, reserve_mib=(sp.get("reserve", 0) >> 20) + 64)
    w1 = write_until_full("/home/c1/files/c-two", 64 << 10)
    w2 = write_until_full("/home/c2/files/c-two", 64 << 10)
    res["write"] = {"c1": w1, "c2": w2}
    for u, w in (("c1", w1), ("c2", w2)):
        if w.get("stopped_by") != "ENOSPC" or w.get("fsync") != 0 or w.get("syncfs") != 0 or w.get("read_only"):
            event("fail-d155-write-not-refused-cleanly", ctx=f"C-two-{u}", write=w)
    # c1's write is checked, then deleted: what it held is what c1 gives
    # back at its sign-out, for c2.
    res["kept_c1_c-two"] = kept("/home/c1/files/c-two", w1)
    if res["kept_c1_c-two"] is not True:
        event("fail2-silent-loss-on-full-partition", user="c1", ctx="C-two", file="c-two", kept=res["kept_c1_c-two"])
    os.unlink("/home/c1/files/c-two")
    ok, reply, _ = signout("c1")
    res["signout_c1"] = {k: reply.get(k) for k in ("ok", "outcome", "shrink", "image_allocated", "error")}
    if reply.get("outcome") != "closed":
        event("fail2-d155-signout-not-clean", ctx="C-two", reply=res["signout_c1"])
    # The space manager's next pass hands on what c1 gave back.
    end = time.time() + 40
    while os.statvfs("/home/c2/files").f_bavail * os.statvfs("/home/c2/files").f_frsize < (300 << 20):
        if time.time() >= end:
            log("C-two: c2 still has less than 300 MiB free after 40 s")
            break
        time.sleep(0.5)
    res["space_after"] = svc_space()
    w3 = write_until_full("/home/c2/files/c-two-more", 256)
    res["write_after"] = w3
    if w3.get("bytes", 0) < (256 << 20) or w3.get("stopped_by"):
        event("fail-d155-space-not-handed-back", ctx="C-two", write=w3, space=res["space_after"])
    res["fill_all"] = fill(f"{fillp}/rest")
    w4 = write_until_full("/home/c2/files/c-two-last", 64 << 10)
    res["write_full"] = w4
    if w4.get("stopped_by") != "ENOSPC" or w4.get("fsync") != 0 or w4.get("syncfs") != 0:
        event("fail-d155-write-not-refused-cleanly", ctx="C-two-full", write=w4)
    rule_holds("C-two-full")
    ok, reply, _ = signout("c2")
    if reply.get("outcome") != "closed":
        event("fail2-d155-signout-not-clean", ctx="C-two-c2", reply=reply)
    unfill(fillp)
    for u, path, w in (("c2", "c-two", w2), ("c2", "c-two-more", w3), ("c2", "c-two-last", w4)):
        if not is_open(u):
            ok, _, reply = signin(u, passwords_of(u))
            if not ok:
                event("fail1-cannot-sign-in", user=u, ctx="C-two-after", reply=reply)
                continue
        k = kept(f"/home/{u}/files/{path}", w)
        res[f"kept_{u}_{path}"] = k
        if k is not True:
            event("fail2-silent-loss-on-full-partition", user=u, ctx="C-two", file=path, kept=k)
        os.unlink(f"/home/{u}/files/{path}")
    for u in ("c1", "c2"):
        signout(u)
    res["kernel"] = klog_since(t0)
    res["check"] = check_user("c2", "C-two-check", rk=True)
    if res["kernel"]:
        event("fail-d155-kernel-errors", ctx="C-two", lines=res["kernel"])
    out["two"] = res
    save()

    # 3. Snapshots inside the folder: a file kept only by a snapshot; the
    #    partition full; writes still refused at write(), nothing lost.
    t0 = time.time()
    res = {}
    signin("c1", passwords_of("c1"))
    w0 = write_until_full("/home/c1/files/c-snap-base", 256)
    snap = "/home/c1/files/.c-snap"
    # Of the whole of Home: the files are a folder in it.
    r = subprocess.run(["btrfs", "subvolume", "snapshot", "-r", "/home/c1", snap], capture_output=True, text=True)
    res["snapshot"] = r.returncode == 0 or r.stderr.strip()[:200]
    if res["snapshot"] is not True:
        event("fail-no-snapshot", ctx="C-snap", error=res["snapshot"])
    os.unlink("/home/c1/files/c-snap-base")
    res["fill"] = fill(fillp)
    w = write_until_full("/home/c1/files/c-snap", 64 << 10)
    res["write"] = w
    if w.get("stopped_by") != "ENOSPC" or w.get("fsync") != 0 or w.get("syncfs") != 0 or w.get("read_only"):
        event("fail-d155-write-not-refused-cleanly", ctx="C-snap", write=w)
    rule_holds("C-snap")
    ok, reply, _ = signout("c1")
    if reply.get("outcome") != "closed":
        event("fail2-d155-signout-not-clean", ctx="C-snap", reply=reply)
    unfill(fillp)
    signin("c1", passwords_of("c1"))
    res["kept"] = kept("/home/c1/files/c-snap", w)
    res["kept_in_snapshot"] = kept(f"{snap}/files/c-snap-base", w0)
    if res["kept"] is not True or res["kept_in_snapshot"] is not True:
        event("fail2-silent-loss-on-full-partition", user="c1", ctx="C-snap", kept=res["kept"], snap=res["kept_in_snapshot"])
    # The snapshot's top is locked as Home's is, and that keeps it from being
    # removed.
    subprocess.run(["btrfs", "property", "set", "-ts", snap, "ro", "false"], capture_output=True)
    subprocess.run(["chattr", "-i", snap], capture_output=True)
    r = subprocess.run(["btrfs", "subvolume", "delete", snap], capture_output=True, text=True)
    res["snapshot_removed"] = r.returncode == 0 or r.stderr.strip()[:200]
    os.unlink("/home/c1/files/c-snap")
    signout("c1")
    res["kernel"] = klog_since(t0)
    if res["kernel"]:
        event("fail-d155-kernel-errors", ctx="C-snap", lines=res["kernel"])
    out["snapshot"] = res
    save()

    # 4. The partition's metadata full, round after round (spec 31 section
    #    6, E2's open point): each round, data and metadata filled, then the
    #    folder churns (rewrites, small files, deletions) until it is full.
    #    Any write into the space set aside that fails is a fail.
    res = {"rounds": 0, "failed_rounds": 0, "details": []}
    t0 = time.time()
    signin("c1", passwords_of("c1"))
    for i in range(meta_rounds):
        d = {"round": i + 1}
        d["fill"] = fill(fillp)["free_after"]
        d["meta"] = fill_meta(f"{fillp}/meta", 120)
        d["churn"] = churn("c1", i)
        d["syncfs"] = syncfs("/home/c1/files")
        d["read_only"] = bool(os.statvfs("/home/c1/files").f_flag & os.ST_RDONLY)
        d["kernel"] = klog_since(t0)
        bad = d["churn"].get("failed") or d["syncfs"] != 0 or d["read_only"] or d["kernel"]
        res["rounds"] += 1
        if bad:
            # What the kernel said, all of it: the lines above are only the
            # ones that count.
            d["kernel_all"] = kernel_lines(t0)[-80:]
            res["failed_rounds"] += 1
            event("fail-d155-meta-round", ctx=f"C-meta-{i + 1}", detail=d)
        res["details"].append(d)
        unfill(fillp)
        if bad:
            break
    ok, reply, _ = signout("c1")
    res["signout"] = reply.get("outcome")
    if reply.get("outcome") != "closed":
        event("fail2-d155-signout-not-clean", ctx="C-meta", reply=reply)
    res["seconds"] = round(time.time() - t0)
    out["meta"] = res
    save()
    return out


def cmd_shrink_died():
    """Task T178: the service's main process is ended by ABRT while a shrink
    of a signed-in folder moves data. The resizer is told by systemd and
    cancels; the service is back, the folder writable, its files whole.

    The end has to come while the shrink moves data: the signal is sent only
    when both the resizer's process and the file system say that it runs.
    With none under way the test fails. A shrink that had ended before it
    could be cancelled is tried again, and five of those fail too.

    The folder is first brought to the state in which it can give room back:
    `below`, once removed, leaves its chunks partly filled, and btrfs shrinks
    only by what is in no chunk, which the service leaves to a short folder's
    bookkeeping (spec 26 section 10, "Room before the end"). A balance, as
    root and for at most two minutes, empties those chunks.

    The room does not go by the image's size: the users' partition is grown
    to its disk first, which the host has made larger, and the account is
    made after that, as an image's capacity is that of its partition."""
    name, fillp = "sd", f"{IMAGES}/.fill-died"
    grown = _grow_root_partition()
    if "error" in grown:
        return {"error": f"the partition did not grow: {grown['error']}"}
    if not new_space_user(name):
        return {"error": f"could not create {name}"}
    signin(name, passwords_of(name))
    home = f"/home/{name}/files"
    run = lambda cmd: subprocess.run(["sh", "-c", cmd], capture_output=True, text=True, timeout=900).stdout
    resizing = lambda: run("pgrep -f '^rouge-accounts resize '").strip()

    def size_mib():
        st = os.statvfs(home)
        return (st.f_blocks * st.f_frsize) >> 20

    def shrinking():
        """The file system's own word: it is in a resize."""
        dm = os.path.basename(os.path.realpath(f"/dev/mapper/home-{name}"))
        for fsid in os.listdir("/sys/fs/btrfs"):
            if os.path.exists(f"/sys/fs/btrfs/{fsid}/devices/{dm}"):
                with open(f"/sys/fs/btrfs/{fsid}/exclusive_operation") as op:
                    return op.read().strip() == "resize"
        return False

    res = {"partition_mib": grown.get("partition_bytes", 0) >> 20, "tries": [], "cancelled_a_shrink": False}
    begun = time.time()
    for n in range(5):
        if time.time() - begun > 600:
            break
        # Data above a large piece that is then deleted: the shrink has to
        # move it. What the try before left goes first, or it is
        # counted as room that is taken.
        unfill(fillp)
        run(f"cd {home} && rm -f below data && sync -f .")
        time.sleep(8)
        st = os.statvfs(home)
        free = (st.f_bavail * st.f_frsize) >> 20
        # The pass takes some 500 MiB back: what stays has to be free of the
        # data with room to move it, or the file system refuses the shrink.
        # A folder is as large as the partition leaves it, so the data is
        # sized by it.
        data = min(1024, free - 1100)
        if data < 400:
            res["error"] = f"try {n + 1}: only {free} MiB free in the folder"
            break
        below = (free - data - 150) << 20
        run(f"cd {home} && fallocate -l {below} below && head -c {data}M /dev/urandom > data && "
            f"sync -f . && rm below && sync -f .")
        balance = subprocess.run(["timeout", "120", "btrfs", "balance", "start", "-dusage=50", home],
                                 capture_output=True, text=True)
        if balance.returncode != 0:
            res["error"] = f"try {n + 1}: the balance ended {balance.returncode}: {balance.stderr.strip()[-300:]}"
            break
        whole = "".join(run(f"sha256sum {home}/data").split()[:1])
        if not whole:
            return {"error": f"try {n + 1}: the test's own data was not written, with {below} bytes for the piece below it"}
        time.sleep(3)
        t0, before = time.time(), size_mib()
        main = run("systemctl show -p MainPID --value rouge-accounts.service").strip()
        filled = fill_to(fillp, (svc_space()["reserve"] >> 20) * 7 // 8)
        end = time.time() + 60
        pid = ""
        while not pid and time.time() < end:
            if shrinking():
                pid = resizing().split("\n")[0]
            else:
                time.sleep(0.01)
        if not pid or not shrinking():
            # Nothing to interrupt: the service started no shrink, or it was
            # over at once.
            res["error"] = f"try {n + 1}: no shrink was under way to interrupt"
            res["filled"], res["space"] = filled, svc_space()
            break
        d = {"data_mib": data, "below_mib": below >> 20, "size_mib": before, "running_at_kill": True,
             "filled": filled}
        t1 = time.time()
        run("systemctl kill --kill-whom=main -s ABRT rouge-accounts.service")
        while resizing() and time.time() - t1 < 400:
            time.sleep(0.02)
        d["resizer_ended_s"] = round(time.time() - t1, 3)
        # Read before the service is back: its next pass shrinks again.
        d["size_mib_after"] = size_mib()
        # How it ended, from its own line (none: ended by a signal), and any
        # crash in the journal that is not the ABRT of this test's own.
        ended = run(f"grep '^{pid} ' /run/rouge/accounts/test-resize-ended").split() if pid else []
        d["resizer_status"] = int(ended[1]) if ended else None
        d["other_crashes"] = [line for line in run(f"journalctl -b --no-pager -o short-iso --since=@{int(t1)}").splitlines()
                              if re.search(r"dumped core|coredump|panicked", line, re.I)
                              and "rouge-accounts" in line and not re.search(rf"\b{main}\b", line)][:10]
        answers = False
        while not answers and time.time() - t1 < 120:
            answers = fe("space")[0]
            if not answers:
                time.sleep(0.2)
        d["answers_s"] = round(time.time() - t1, 3) if answers else None
        unfill(fillp)
        d["read_only"] = bool(os.statvfs(home).f_flag & os.ST_RDONLY)
        d["writable"] = write_file(name, f"after-{n}", 4 << 20)["ok"]
        run("sync; echo 3 > /proc/sys/vm/drop_caches")
        d["whole"] = run(f"sha256sum {home}/data").split()[:1] == [whole]
        d["kernel"] = klog_since(t0)
        res["tries"].append(d)
        # Again, unless a shrink was cancelled (10).
        if d["resizer_status"] == 10 and d["size_mib_after"] >= d["size_mib"]:
            res["cancelled_a_shrink"] = True
            break
    unfill(fillp)
    res["signout"] = signout(name)[1].get("outcome")
    return res


def churn(user, seed):
    """Inside the folder, as its owner: rewrite a 256 MiB file in place,
    make 2,000 small files, delete half, then write until ENOSPC. Every
    error other than ENOSPC from write() or creat() is a failure."""
    def f():
        base = f"/home/{user}/files/churn"
        os.makedirs(base, exist_ok=True)
        r = {"failed": None, "rewritten": 0, "small": 0, "full_at": None}
        big = f"{base}/big"
        try:
            fd = os.open(big, os.O_RDWR | os.O_CREAT, 0o600)
            for i in range(256):
                os.pwrite(fd, os.urandom(1 << 20), i << 20)
                r["rewritten"] += 1
            os.fsync(fd)
            os.close(fd)
        except OSError as e:
            if e.errno != errno.ENOSPC:
                r["failed"] = f"rewrite: {e}"
                return r
        for i in range(2000):
            try:
                with open(f"{base}/s{seed}-{i}", "wb") as fh:
                    fh.write(os.urandom(2048))
                r["small"] += 1
            except OSError as e:
                if e.errno != errno.ENOSPC:
                    r["failed"] = f"small: {e}"
                    return r
                break
        for i in range(0, r["small"], 2):
            os.unlink(f"{base}/s{seed}-{i}")
        n = 0
        try:
            with open(f"{base}/fill{seed}", "wb") as fh:
                while n < (64 << 30):
                    fh.write(os.urandom(1 << 20))
                    n += 1 << 20
        except OSError as e:
            if e.errno != errno.ENOSPC:
                r["failed"] = f"fill: {e}"
            r["full_at"] = n
        # A folder already full refuses the creation itself (ENOSPC from
        # creat(), allowed above): then there is no file to remove, and that
        # is not a failure (the full run 50307769052 failed its round 12 on
        # this, with nothing wrong in the folder).
        try:
            os.unlink(f"{base}/fill{seed}")
        except FileNotFoundError:
            r["fill_not_created"] = True
        except OSError as e:
            r["failed"] = r["failed"] or f"unlink: {e}"
        os.sync()
        return r
    a = as_user(user, f)
    return a.get("res") if a.get("ok") else {"failed": a.get("error")}


def part_d(pairs):
    """Part D: two requests for the same user at once."""
    users = sorted(S["users"])
    kinds = ["passwd-during-signout", "update-during-signin", "update-update"]
    stats = {k: {"pairs": 0, "both_ok": 0, "refused_or_failed": 0} for k in kinds}
    for i in range(pairs):
        kind = kinds[i % 3]
        user = users[i % len(users)]
        ctx = f"D{i + 1}-{kind}"
        # Preconditions.
        want_in = kind in ("passwd-during-signout", "update-update")
        cmd_prep(user, "in" if want_in else "out")
        if kind == "passwd-during-signout":
            a, b = ("signout",), ("passwd",)
        elif kind == "update-during-signin":
            a, b = ("signin",), ("update",)
        else:
            a, b = ("update",), ("update",)
        results = {}

        def go(key, op):
            time.sleep(random.uniform(0, 0.3))
            results[key] = run_op(op[0], user)

        ta = threading.Thread(target=go, args=("a", a))
        tb = threading.Thread(target=go, args=("b", b))
        with condition("beside another request of the same account"):
            ta.start()
            tb.start()
            ta.join()
            tb.join()
        st = stats[kind]
        st["pairs"] += 1
        oks = [results["a"][0], results["b"][0]]
        if all(oks):
            st["both_ok"] += 1
        else:
            st["refused_or_failed"] += 1
            st.setdefault("examples", [])
            if len(st["examples"]) < 3:
                st["examples"].append([r[1].get("error", "")[:200] for r in results.values() if not r[0]])
        # Consistent afterwards: if open, root locked; then the same
        # request(s) succeed; then the user can sign in.
        if is_open(user):
            check_locked(user, ctx)
        for key, op in (("a", a), ("b", b)):
            if not results[key][0]:
                if op[0] == "signin" and is_open(user):
                    continue
                if op[0] == "signout" and not is_open(user):
                    continue
                ok, reply, _ = run_op(op[0], user)
                if not ok:
                    event("fail7-same-request-still-fails", op=op[0], user=user, ctx=ctx, reply=reply)
        if (i + 1) % 10 == 0:
            check_user(user, ctx)
            log(f"D: pair {i + 1}/{pairs}")
            save()
    for user in users:
        check_user(user, "D-end")
    save()
    return stats


ROOTFS_BINS = ["/usr/bin/sleep", "/usr/bin/sh"]


def busy_setup(user):
    """Files for Part E in the user's folder: a tiny root file system for
    the container and the sandbox, made from the image's own programs."""
    rootfs = f"/home/{user}/apps/ag-rootfs"
    if os.path.isdir(f"{rootfs}/run/user-files"):
        return rootfs
    libs = set()
    for b in ROOTFS_BINS:
        out = subprocess.run(["ldd", b], capture_output=True, text=True).stdout
        for m in re.finditer(r"(/\S+\.so[^\s]*)", out):
            libs.add(m.group(1))
    for f in ROOTFS_BINS + sorted(libs):
        dst = rootfs + f
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        subprocess.run(["cp", "-L", f, dst], check=True)
    for d in ("bin", "lib", "lib64"):
        if not os.path.lexists(f"{rootfs}/{d}") and os.path.isdir(f"/usr/{d}"):
            os.symlink(f"usr/{d}", f"{rootfs}/{d}")
    for d in ("proc", "dev", "tmp", "etc", "run/user-files"):
        os.makedirs(f"{rootfs}/{d}", exist_ok=True)
    uid = S["users"][user]["uid"]
    subprocess.run(["chown", "-R", f"{uid}:{uid}", rootfs], check=True)
    return rootfs


def start_busy(user, rootfs, n):
    """As the user, in the user's slice: a program holding files open in
    the folder (and its working directory there), a sandbox started the way
    Flatpak starts an app (bwrap over the folder), and a container running
    from the folder (podman, rootless)."""
    uid = S["users"][user]["uid"]
    home = f"/home/{user}"
    base = ["systemd-run", "--quiet", "--collect", f"--uid={uid}", f"--gid={uid}", f"--slice=user-{uid}.slice",
            f"--working-directory={home}/files", "-E", f"HOME={home}/files"]
    hold = ("import os,time\nfs=[open(f'%s/files/ag/hold-{i}','a') for i in range(20)]\n"
            "gs=[open('%s/config/xdg/config/git/config')]\nfor f in fs: f.write('x'); f.flush()\ntime.sleep(100000)\n") % (home, home)
    started = {}
    r = subprocess.run(base + [f"--unit=ag-hold-{user}-{n}", "/usr/bin/python3", "-c", hold], capture_output=True, text=True)
    started["files"] = r.returncode == 0 or r.stderr[-200:]
    r = subprocess.run(base + [f"--unit=ag-sandbox-{user}-{n}", "/usr/bin/bwrap", "--unshare-all", "--die-with-parent",
                               "--ro-bind", rootfs, "/", "--bind", f"{home}/files", "/run/user-files",
                               "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp",
                               "/usr/bin/sleep", "100000"], capture_output=True, text=True)
    started["sandbox"] = r.returncode == 0 or r.stderr[-200:]
    xdg = f"{home}/config/xdg"
    run_dir = f"/run/ag/xdg-{uid}"
    os.makedirs(run_dir, exist_ok=True)
    os.chown(run_dir, uid, uid)
    os.chmod(run_dir, 0o700)
    r = subprocess.run(base + [f"--unit=ag-ctr-{user}-{n}", "-E", f"XDG_DATA_HOME={xdg}/data",
                               "-E", f"XDG_CONFIG_HOME={xdg}/config", "-E", f"XDG_RUNTIME_DIR={run_dir}",
                               "/usr/bin/podman", "run", "--rm", "--network=none", "--cgroups=disabled",
                               "--rootfs", rootfs, "/usr/bin/sleep", "100000"], capture_output=True, text=True)
    started["container"] = r.returncode == 0 or r.stderr[-200:]
    # Wait until all three are really running.
    deadline = time.time() + 30
    want = {"files": "python3", "sandbox": "bwrap", "container": "conmon"}
    seen = {}
    while time.time() < deadline:
        procs = subprocess.run(["ps", "-u", str(uid), "-o", "comm="], capture_output=True, text=True).stdout.split()
        seen = {k: (v in procs or (k == "container" and "sleep" in procs and procs.count("sleep") >= 2)) for k, v in want.items()}
        if all(seen.values()):
            break
        time.sleep(0.2)
    return started, seen


def part_e(n):
    """Part E: sign-outs with files held open, a sandboxed app and a
    container running from the folder."""
    users = sorted(S["users"])
    stats = {"signouts": 0, "ok": 0, "failed": 0, "deactivate_s_max": 0.0, "end_programs_s_max": 0.0,
             "total_s_max": 0.0, "running_at_signout": {"files": 0, "sandbox": 0, "container": 0}}
    for i in range(n):
        user = users[i % len(users)]
        ctx = f"E{i + 1}"
        u = S["users"][user]
        ok, reply, _ = fe("signin", user, env={"PASSWORD": u["pw"]})
        if not ok:
            event("fail6-op-failed", part="E", op="signin", user=user, ctx=ctx, reply=reply)
            check_user(user, ctx)
            continue
        rootfs = busy_setup(user)
        started, seen = start_busy(user, rootfs, i)
        for k, v in seen.items():
            if v:
                stats["running_at_signout"][k] += 1
        if i < 3:
            stats.setdefault("first_starts", []).append({"started": started, "seen": seen})
        with condition("programs that do not end when asked"):
            ok, reply, secs = signout(user)
        stats["signouts"] += 1
        if not ok:
            stats["failed"] += 1
            event("fail6-op-failed", part="E", op="signout", user=user, ctx=ctx, reply=reply)
            continue
        stats["ok"] += 1
        check_closed(user, ctx)
        d = float(reply.get("deactivate_seconds", 0))
        stats["deactivate_s_max"] = max(stats["deactivate_s_max"], d)
        stats["end_programs_s_max"] = max(stats["end_programs_s_max"], float(reply.get("end_programs_seconds", 0)))
        stats["total_s_max"] = max(stats["total_s_max"], secs)
        if d > 15:
            event("fail8-signout-slow", user=user, ctx=ctx, deactivate_seconds=d)
        left = subprocess.run(["pgrep", "-u", str(u["uid"])], capture_output=True, text=True).stdout.split()
        if left:
            event("E-programs-left", user=user, ctx=ctx, pids=left[:5])
        if (i + 1) % 10 == 0:
            log(f"E: {i + 1}/{n}")
            save()
    for user in users:
        check_user(user, "E-end")
    save()
    return stats


CRASH = re.compile(r"dumped core|code=dumped|Assertion '.*' failed|status=6/ABRT|status=11/SEGV|"
                   r"status=7/BUS|status=4/ILL|status=8/FPE|panicked at|Worker process .*(crashed|died)")


def space():
    """Where the space on the users' partition goes: free space, each entry
    of the images directory with its allocated and apparent size, and
    btrfs's view."""
    st = os.statvfs(IMAGES)
    res = {"free": st.f_bavail * st.f_frsize, "size": st.f_blocks * st.f_frsize, "entries": {}}
    for e in sorted(os.listdir(IMAGES)):
        p = f"{IMAGES}/{e}"
        try:
            l = os.lstat(p)
            res["entries"][e] = {"allocated": l.st_blocks * 512, "apparent": l.st_size,
                                 "dir": stat.S_ISDIR(l.st_mode)}
        except OSError as x:
            res["entries"][e] = str(x)
    r = subprocess.run(["btrfs", "filesystem", "usage", "-b", IMAGES], capture_output=True, text=True)
    res["btrfs"] = (r.stdout or r.stderr)[:1500]
    r = subprocess.run(["sh", "-c", f"du -sxb {IMAGES} 2>/dev/null | cut -f1; ls /dev/mapper; losetup -l -n -O NAME,BACK-FILE"],
                       capture_output=True, text=True)
    res["other"] = r.stdout[:1500]
    return res


def cmd_crashscan(since):
    """Fail condition 4: the service (or homed, homework, if they ran)
    crashing, in this boot's journal since the given time."""
    out = subprocess.run(["journalctl", "-b", "--no-pager", "-o", "short-iso", f"--since=@{since}"],
                         capture_output=True, text=True).stdout
    hits = [line for line in out.splitlines() if CRASH.search(line)
            and re.search(r"homed|homework|home1|rouge-accounts|coredump", line)]
    return {"hits": hits[:20], "count": len(hits)}


def cmd_empty_records():
    """Part F: every user signed out, then the machine area's account records
    emptied (its signing key is kept: it stands in for the key derived from
    the TPM, as homed's key pair did)."""
    fe("signout-all")
    for u in S["users"]:
        if is_open(u):
            event("F-still-open-before-empty", user=u)
    subprocess.run(["systemctl", "stop", "rouge-accounts.service"], check=False)
    removed = []
    for d in (f"{AREA}/users", f"{AREA}/intents"):
        for name in sorted(os.listdir(d)) if os.path.isdir(d) else []:
            subprocess.run(["rm", "-f", f"{d}/{name}"], check=True)
            removed.append(f"{d}/{name}")
    os.sync()
    return {"removed": removed}


# --- the password check of the lock screen (T1305) ------------------------------------

CHECK = "/run/rouge/accounts-check"

# The stand-in for the compositor (`lead`, told what to do a line at a time on
# its standard input), and the other callers (`probe`, `flood`).
LEADER = r'''
import json, os, signal, socket, subprocess, sys, time
CHECK = "/run/rouge/accounts-check"

class Conn(socket.socket):
    greeted = None

def connect():
    s = Conn(socket.AF_UNIX)
    # A connect that waits for room, as the compositor's has to: one that does
    # not fails while others fill the queue.
    s.connect(CHECK)
    s.settimeout(30)
    return s

def read(s):
    got = b""
    while not got.endswith(b"\n"):
        try:
            b = s.recv(200)
        except socket.timeout:
            return {"answer": "nothing in 30 s"}
        except OSError:
            b = b""
        if not b:
            return {"answer": "closed"}
        got += b
    return json.loads(got)

# The first line of a connection, waited for once: ready where it is admitted.
def greeted(s):
    if s.greeted is None:
        s.greeted = read(s)
    return s.greeted

# `took` is this side's time, from `t0` (before the connect, where it made
# one); `seconds` is the service's own word in a wrong or early answer.
def check(s, password, t0=None):
    data = password.encode()
    t0 = t0 or time.time()
    # Nothing is asked of a connection that was not told it is admitted.
    if greeted(s) != {"answer": "ready"}:
        return {**greeted(s), "took": round(time.time() - t0, 3)}
    try:
        s.sendall(b'{"op":"check","length":%d}\n' % len(data) + data)
    except OSError:
        pass
    r = read(s)
    r["took"] = round(time.time() - t0, 3)
    return r

def probe(password):
    t0 = time.time()
    try:
        s = connect()
    except OSError as e:
        return {"answer": "no connection", "errno": e.errno}
    return check(s, password, t0)

def other(password, *wrap):
    r = subprocess.run([*wrap, sys.executable, __file__, "probe"], input=password.encode(), capture_output=True, timeout=60)
    try:
        return json.loads(r.stdout)
    except ValueError:
        return {"answer": "no result", "stderr": r.stderr.decode(errors="replace")[-300:]}

def lead():
    s = None
    # A sign-out's SIGTERM ends this process at once, but not while it has a
    # request to answer: then only once the answer is printed.
    busy, ending = False, False

    def end(*_):
        nonlocal ending
        ending = True
        if not busy:
            os._exit(0)

    signal.signal(signal.SIGTERM, end)
    for line in sys.stdin.buffer:
        c = json.loads(line)
        do, busy = c["do"], True
        t0 = time.time()
        if do == "check":
            if s is None:
                s = connect()
            r = check(s, c["password"], t0)
        elif do == "close":
            if s is not None:
                s.close()
            s, r = None, {}
        elif do == "ready":
            if s is not None:
                s.close()
            s = connect()
            r = greeted(s)
        elif do == "second":
            t = connect()
            r = read(t)
        elif do == "child":
            r = other(c["password"])
        elif do == "sandbox":
            r = other(c["password"], "bwrap", "--dev-bind", "/", "/", "--tmpfs", "/tmp", "--unshare-all")
        elif do == "flood":
            # From children of this process, so inside its session's scope; a
            # new connection of this one is made and asked meanwhile.
            floods = [subprocess.Popen([sys.executable, __file__, "storm", "8"], stdout=subprocess.PIPE) for _ in range(4)]
            time.sleep(1)
            if s is not None:
                s.close()
            t0 = time.time()
            s = connect()
            r = {"check": check(s, c["password"], t0), "under_way": all(f.poll() is None for f in floods)}
            r["made"] = [json.loads(f.communicate(timeout=60)[0])["made"] for f in floods]
            with open("/proc/self/cgroup") as f:
                r["cgroup"] = f.read().strip()
        elif do == "stall":
            if s is None:
                s = connect()
            greeted(s)
            t0 = time.time()
            s.sendall(b'{"op":"check","length":20}\nhalf')
            r = read(s)
            r["took"], s = round(time.time() - t0, 3), None
        print(json.dumps(r), flush=True)
        busy = False
        if ending:
            os._exit(0)

def flood(count, held):
    open_, made, refused = [], 0, 0
    t0 = time.time()
    while made < count:
        s = connect()
        made += 1
        if len(open_) < held:
            open_.append(s)
        else:
            s.close()
    for s in open_:
        refused += read(s)["answer"] == "closed"
    print(json.dumps({"made": made, "held": len(open_), "closed_by_the_service": refused, "seconds": round(time.time() - t0, 2)}))

def storm(seconds):
    made, end = 0, time.time() + seconds
    while time.time() < end:
        s = socket.socket(socket.AF_UNIX)
        s.connect(CHECK)
        s.close()
        made += 1
    print(json.dumps({"made": made, "seconds": seconds}))

if sys.argv[1] == "lead":
    lead()
elif sys.argv[1] == "probe":
    print(json.dumps(probe(sys.stdin.buffer.read().decode())))
elif sys.argv[1] == "silent":
    print(json.dumps(read(connect())))
elif sys.argv[1] == "storm":
    storm(int(sys.argv[2]))
else:
    flood(int(sys.argv[2]), int(sys.argv[3]))
'''

# Holds memory in place until its standard input ends, so that less is free
# than a check needs, and more than nothing.
HOG = r'''
import ctypes, mmap, sys
libc = ctypes.CDLL(None, use_errno=True)
open("/proc/self/oom_score_adj", "w").write("1000")
def free():
    return next(int(l.split()[1]) // 1024 for l in open("/proc/meminfo") if l.startswith("MemAvailable:"))
held = []
while free() > 460:
    n = min(free() - 420, 64) << 20
    m = mmap.mmap(-1, n)
    at = ctypes.c_char.from_buffer(m)
    if libc.mlock(ctypes.c_void_p(ctypes.addressof(at)), ctypes.c_size_t(n)) != 0:
        sys.exit(f"mlock: errno {ctypes.get_errno()}")
    held.append((m, at))
print(free(), flush=True)
sys.stdin.read()
'''


@contextlib.contextmanager
def closed_folder_allowed(user):
    """A session may begin while `user`'s folder is closed: the image's
    rouge-signin refuses that (T1317; O31 checks it), so where the folder is
    closed its account line is set aside, for this long. Where it is open the
    image's own file is on the way."""
    if is_open(user):
        yield
        return
    path = "/etc/pam.d/rouge-signin"
    with open(path) as f:
        image = f.read()
    with open(path, "w") as f:
        f.write(re.sub(r"(?m)^account\s.*$", "account  required  pam_permit.so", image))
    try:
        yield
    finally:
        with open(path, "w") as f:
            f.write(image)


class Leader:
    """A stand-in for the compositor: the leader of a session of rouge-signin."""

    count = 0

    def __init__(self, user, pam="rouge-signin"):
        Leader.count += 1
        self.unit = f"lk-{Leader.count}-{user}"
        with closed_folder_allowed(user):
            self.p = subprocess.Popen(["systemd-run", "-q", "--pipe", "--wait", "--collect", f"--unit={self.unit}",
                                       f"--property=User={user}", f"--property=PAMName={pam}", "--setenv=XDG_SESSION_CLASS=user",
                                       # As rouge-session@.service has it: the check's socket.
                                       "--property=SupplementaryGroups=rouge-lock",
                                       "--setenv=XDG_SESSION_TYPE=tty", "python3", f"{AG}/leader.py", "lead"],
                                      stdin=subprocess.PIPE, stdout=subprocess.PIPE)
            # PAM has had its say once the login service shows the session.
            end = time.monotonic() + 30
            while not self.session() and self.p.poll() is None and time.monotonic() < end:
                time.sleep(0.1)

    def send(self, do, password=""):
        self.p.stdin.write(json.dumps({"do": do, "password": password}).encode() + b"\n")
        self.p.stdin.flush()

    def answer(self):
        line = self.p.stdout.readline()
        return json.loads(line) if line else {"answer": "the stand-in ended"}

    def do(self, do, password=""):
        self.send(do, password)
        return self.answer()

    def session(self):
        """What the login service says of the session this process leads."""
        pid = sh(["systemctl", "show", "-P", "MainPID", self.unit])[1].strip()
        for sid in sh(["loginctl", "list-sessions", "--no-legend"])[1].split("\n"):
            if not sid.strip():
                continue
            f = dict(l.split("=", 1) for l in sh(["loginctl", "show-session", sid.split()[0], "-p", "Leader", "-p", "Service",
                                                  "-p", "Name"])[1].split("\n") if "=" in l)
            if f.get("Leader") == pid:
                return f
        return {}

    def stop(self):
        with contextlib.suppress(OSError):
            self.p.stdin.close()
        try:
            self.p.wait(30)
        except subprocess.TimeoutExpired:
            sh(["systemctl", "stop", self.unit])


def sh(cmd, timeout=120):
    r = subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return r.returncode, r.stdout + r.stderr


def lock_account(user, password):
    """A new account; returns its recovery key."""
    ok, reply, _ = fe("create", user, "--size", "512M", env={"NEWPASSWORD": password})
    if not ok:
        raise RuntimeError(f"create {user}: {reply}")
    # The kernel lets the image's loop device go a moment after the answer.
    # Waited for here, so that account_state() does not find it once.
    end = time.monotonic() + 10
    while sh(["losetup", "-j", f"{IMAGES}/{user}.home"])[1].strip() and time.monotonic() < end:
        time.sleep(0.1)
    return reply["recovery_key"]


def account_state(user):
    """What a check must leave as it was."""
    image = f"{IMAGES}/{user}.home"
    with open(image, "rb") as f:
        head = hashlib.sha256(f.read(16 << 20)).hexdigest()
    area = {}
    for d, _, files in os.walk(AREA):
        for n in files:
            with open(os.path.join(d, n), "rb") as f:
                area[os.path.join(d, n)] = hashlib.sha256(f.read()).hexdigest()
    return {"header": head, "image_mtime": os.stat(image).st_mtime_ns, "area": area, "open": is_open(user),
            "mapped": mapped(user), "loops": sh(["losetup", "-j", image])[1].strip()}


def events_of(user):
    """How often each thing happened to the keys of `user`, as their row says it."""
    try:
        with open(f"{AREA}/events/{user}.json") as f:
            return {what: c["count"] for what, c in json.load(f)["counts"].items()}
    except FileNotFoundError:
        return {}


def answered(r, want, most=5, **more):
    """Whether `r` is the answer `want`, within the limit of a check."""
    return r.get("answer") == want and all(r.get(k) == v for k, v in more.items()) and r.get("took", 0) <= most


# Where each of a LUKS2 header's two copies has its JSON.
HEADER_COPIES = {"first": 4096, "second": 16384 + 4096}


def damaged(say, lead, pw, which):
    """One copy of the header damaged: read from the other, and not mended."""
    image, at = f"{IMAGES}/lk1.home", HEADER_COPIES[which]
    with open(image, "r+b") as f:
        f.seek(at)
        whole = f.read(8)
        f.seek(at)
        f.write(b"damaged!")
    try:
        before = account_state("lk1")
        got = lead.do("check", pw)
        after = account_state("lk1")
        say(f"the {which} header copy damaged", [got, before == after], answered(got, "right") and before == after)
    finally:
        with open(image, "r+b") as f:
            f.seek(at)
            f.write(whole)


def killed(say, lead, pw):
    """The service killed while it has the image open for a check."""
    image = f"{IMAGES}/lk1.home"
    t0 = time.time_ns()
    lead.send("check", pw)
    loop, deadline = "", time.time() + 20
    while not loop and time.time() < deadline:
        loop = sh(["losetup", "-j", image])[1].split(":")[0]
        time.sleep(0.02)
    read_only = ""
    if loop:
        with open(f"/sys/block/{os.path.basename(loop)}/ro") as f:
            read_only = f.read().strip()
    sh(["systemctl", "kill", "-s", "KILL", "rouge-accounts.service"])
    got = lead.answer()
    note(t0, op="check", user="lk1", what="killed")
    # It comes back by itself, and nothing of the check is left.
    lead.do("close")
    deadline = time.time() + 30
    while not fe("ping")[0] and time.time() < deadline:
        time.sleep(0.2)
    left = sh(["losetup", "-j", image])[1].strip()
    again = lead.do("check", pw)
    say("the service killed during a check", [loop, read_only, got, left, again],
        read_only == "1" and got["answer"] == "closed" and not left and answered(again, "right", most=10))


def lk1(say):
    pw = "lk1-pass word"
    rk = lock_account("lk1", pw)
    lead = Leader("lk1")

    def answers(what, signed_in):
        before, happened_before = account_state("lk1"), events_of("lk1")
        got = {"right": lead.do("check", pw), "wrong": lead.do("check", pw + "x"), "recovery": lead.do("check", rk),
               "right_again": lead.do("check", pw)}
        say(f"{what}: answers", got, answered(got["right"], "right") and answered(got["wrong"], "wrong")
            and answered(got["recovery"], "right") and answered(got["right_again"], "right"))
        after, happened_after = account_state("lk1"), events_of("lk1")
        for state in (before, after):
            state["area"].pop(f"{AREA}/events/lk1.json", None)
        say(f"{what}: the one use of the recovery key is written down, and nothing else", [happened_before, happened_after],
            happened_after == {**happened_before, "recovery_key_used": happened_before.get("recovery_key_used", 0) + 1})
        if signed_in:
            # The open folder writes to its image by itself.
            del before["image_mtime"], after["image_mtime"]
        say(f"{what}: unchanged", [before, after], before == after and after["open"] == signed_in
            and bool(after["loops"]) == signed_in)

    try:
        told = lead.do("ready")
        say("told that it is admitted before it asks", told, told == {"answer": "ready"})
        answers("signed out", False)
        say("session", lead.session(), lead.session().get("Service") == "rouge-signin")
        for which in HEADER_COPIES:
            damaged(say, lead, pw, which)
        killed(say, lead, pw)
        ok, reply, _ = fe("signin", "lk1", env={"PASSWORD": pw})
        say("a sign-in", reply, ok)
        # A session of a signed-in person, begun by the image's own file.
        lead.stop()
        lead = Leader("lk1")
        say("session, folder open", lead.session(), lead.session().get("Service") == "rouge-signin")
        sh(["sync"])
        answers("signed in", True)
    finally:
        lead.stop()
        fe("signout", "lk1")


def lk2(say):
    pw, pw2 = "lk2-first", "lk2-second"
    lock_account("lk2a", pw)
    lock_account("lk2b", pw2)
    lead, other = Leader("lk2a"), Leader("lk2b")
    pam = "systemd-run0" if os.path.exists("/usr/lib/pam.d/systemd-run0") else "login"
    elsewhere = Leader("lk2a", pam)
    try:
        first = lead.do("check", pw)
        say("the leader (the control)", first, answered(first, "right"))
        refused = {
            "a child of the leader": lead.do("child", pw),
            "a sandbox of the leader's": lead.do("sandbox", pw),
            "a second connection of the leader": lead.do("second"),
            "the leader of a session of another PAM service": elsewhere.do("check", pw),
        }
        say("that session", elsewhere.session(), elsewhere.session().get("Service") == pam)
        probe = ["python3", f"{AG}/leader.py", "probe"]
        mine = ["systemd-run", "-q", "--user", "-M", "lk2a@", "--pipe", "--wait", "--collect"]
        r = subprocess.run(["python3", f"{AG}/leader.py", "silent"], capture_output=True, timeout=60)
        refused["root, writing nothing"] = json.loads(r.stdout)
        for who, cmd in [("root", probe),
                         ("a program of the person's in their service manager", mine + probe),
                         ("a system unit of the person's", ["systemd-run", "-q", "--pipe", "--wait", "--collect", "-p", "User=lk2a"] + probe),
                         ("a sandbox in a unit named as a Flatpak app's", mine + ["--unit=app-flatpak-org.example.Lock-1", "bwrap", "--dev-bind",
                                                                       "/", "/", "--unshare-all"] + probe)]:
            r = subprocess.run(cmd, input=pw.encode(), capture_output=True, timeout=60)
            try:
                refused[who] = json.loads(r.stdout)
            except ValueError:
                refused[who] = {"answer": "no result", "stderr": r.stderr.decode(errors="replace")[-300:]}
        for who, r in refused.items():
            # A program of the person's that is in no session of ours cannot
            # connect at all; the others are closed without a word.
            shut = who in ("a program of the person's in their service manager", "a system unit of the person's",
                           "a sandbox in a unit named as a Flatpak app's")
            say(who, r, r == {"answer": "no connection", "errno": errno.EACCES} if shut else r.get("answer") == "closed")
        theirs = other.do("check", pw)
        say("another account's leader, with this password", theirs, answered(theirs, "wrong"))
        own = other.do("check", pw2)
        say("that leader with its own", own, answered(own, "right"))
        again = lead.do("check", pw)
        say("the leader still", again, answered(again, "right"))
    finally:
        for x in (lead, other, elsewhere):
            x.stop()


def service_cost():
    base = "/sys/fs/cgroup/system.slice/rouge-accounts.service"
    with open(f"{base}/cpu.stat") as f:
        cpu = next(int(l.split()[1]) for l in f if l.startswith("usage_usec"))
    with open(f"{base}/memory.current") as f:
        memory = int(f.read())
    with open(f"{base}/pids.current") as f:
        tasks = int(f.read())
    with open(f"{base}/pids.peak") as f:
        return {"cpu_us": cpu, "memory": memory, "tasks": tasks, "peak": int(f.read())}


def lk3(say):
    pw = "lk3-pass"
    lock_account("lk3", pw)
    lead = Leader("lk3")
    # Programs of the person's that may connect and lead no session: what the
    # service then does with them.
    mine = ["systemd-run", "-q", "--pipe", "--wait", "--collect", "-p", "User=lk3", "-p", "SupplementaryGroups=rouge-lock",
            "python3", f"{AG}/leader.py"]
    try:
        first = lead.do("check", pw)
        say("before", first, answered(first, "right"))
        before = service_cost()
        rc, out = sh(mine + ["flood", "1000", "100"])
        after = service_cost()
        r = json.loads(out.strip().splitlines()[-1])
        cost = {"flood": r, "cpu_ms": (after["cpu_us"] - before["cpu_us"]) // 1000,
                "memory_grown_kib": (after["memory"] - before["memory"]) // 1024, "tasks": [before["tasks"], after["tasks"]],
                "tasks_at_most": [before["peak"], after["peak"]]}
        # A connection that is refused is closed, never read and costs no thread.
        say("1,000 connections of another program", cost, r["closed_by_the_service"] == r["held"] == 100
            and after["tasks"] <= before["tasks"] + 1 and after["peak"] <= max(before["peak"], before["tasks"] + 1))
        before = service_cost()
        flood = subprocess.Popen(mine + ["storm", "8"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        time.sleep(1)
        lead.do("close")
        during = lead.do("check", pw)
        under_way = flood.poll() is None
        # The new connection is silent from here.
        quiet = time.time()
        say("the leader connects and checks during a flood", [during, under_way], answered(during, "right") and under_way)
        out = flood.communicate(timeout=120)[0]
        say("that flood", [out.strip()[-300:], {"cpu_ms_with_the_check": (service_cost()["cpu_us"] - before["cpu_us"]) // 1000}],
            flood.returncode == 0)
        inside = lead.do("flood", pw)
        say("a flood from inside the session's scope", inside, answered(inside.get("check", {}), "right") and inside.get("under_way")
            and "/session-" in inside.get("cgroup", ""))
        quiet = time.time()
        time.sleep(max(0, 12 - (time.time() - quiet)))
        later = lead.do("check", pw)
        say("its connection silent for over 10 s", later, answered(later, "right"))
        stalled = lead.do("stall")
        say("half a password, and silence", stalled, stalled["answer"] == "closed" and 8 <= stalled["took"] <= 15)
        again = lead.do("check", pw)
        say("connected again", again, answered(again, "right"))
    finally:
        lead.stop()


def lk4(say):
    # The same text three ways: é composed or not, and another space.
    def ways(word):
        return f"{word}-caf\u00e9 x", f"{word}-cafe\u0301 x", f"{word}-cafe\u0301\u00a0x"

    def both(lead, what, word, want="right"):
        got = [lead.do("check", p) for p in ways(word)]
        say(what, got, all(r.get("answer") == want for r in got))

    rk = lock_account("lk4", ways("one")[2])
    lead = Leader("lk4")
    try:
        both(lead, "after creation", "one")
        ok, reply, _ = fe("signin", "lk4", env={"PASSWORD": ways("one")[1]})
        say("a sign-in", reply, ok)
        ok, reply, _ = fe("passwd", "lk4", env={"PASSWORD": ways("one")[1], "NEWPASSWORD": ways("two")[1]})
        say("a change", reply, ok)
        lead.stop()
        fe("signout", "lk4")
        lead = Leader("lk4")
        both(lead, "after the change", "two")
        both(lead, "the old one", "one", "wrong")
        # Three in a row, so a password would now come too early (T1307): the
        # recovery key is not held, and sets the count back.
        key = lead.do("check", rk)
        say("the recovery key", key, key.get("answer") == "right")
        slot = next(k["slot"] for k in fe("status", "lk4")[1]["keys"] if k["kind"] == "password")
        rc, out = sh(["cryptsetup", "luksKillSlot", "-q", f"{IMAGES}/lk4.home", str(slot)])
        gone = lead.do("check", ways("two")[0])
        say("the password slot gone", [rc, out, gone], rc == 0 and gone.get("reason") == "repair")
        ok, reply, _ = fe("repair", "lk4", env={"RECOVERYKEY": rk, "NEWPASSWORD": ways("three")[2]})
        say("a repair", reply, ok)
        both(lead, "after the repair", "three")
    finally:
        lead.stop()


def memory_now():
    with open("/proc/meminfo") as f:
        free = next(int(l.split()[1]) // 1024 for l in f if l.startswith("MemAvailable:"))
    with open("/proc/vmstat") as f:
        return {"free_mib": free, "ended_for_memory": next(int(l.split()[1]) for l in f if l.startswith("oom_kill "))}


def lk5(say):
    pw = "lk5-pass"
    rk = lock_account("lk5", pw)
    with open(f"{AG}/hog.py", "w") as f:
        f.write(HOG)
    lead = Leader("lk5")
    hog, swaps = None, []
    try:
        first = lead.do("check", pw)
        say("before", first, answered(first, "right"))
        # Without swap, so that only what is free counts.
        swaps = [l.split()[0] for l in sh(["systemctl", "list-units", "--type=swap", "--state=active", "--plain",
                                           "--no-legend"])[1].splitlines() if l.strip()]
        sh(["systemctl", "stop", *swaps] if swaps else ["true"])
        with open("/proc/swaps") as f:
            left = f.read().splitlines()[1:]
        say("swap off", [swaps, left], not left)
        before = memory_now()
        hog = subprocess.Popen(["python3", f"{AG}/hog.py"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        held = hog.stdout.readline().strip()
        during = memory_now()
        got = {"right": lead.do("check", pw), "wrong": lead.do("check", pw + "x"), "recovery": lead.do("check", rk)}
        after = memory_now()
        say("with too little memory", [before, held, during, got, after],
            during["free_mib"] < 576 and answered(got["right"], "unavailable", reason="memory")
            and answered(got["wrong"], "unavailable", reason="memory") and answered(got["recovery"], "right"))
        say("no program ended", [before, after, hog.poll()], after["ended_for_memory"] == before["ended_for_memory"]
            and hog.poll() is None)
        hog.stdin.close()
        hog.wait(60)
        hog = None
        freed = lead.do("check", pw)
        say("the memory free again", freed, answered(freed, "right"))
    finally:
        if hog:
            hog.kill()
            hog.wait(60)
        if swaps:
            sh(["systemctl", "start", *swaps])
        lead.stop()


def lk6(say):
    pw, pw2 = "lk6-first", "lk6-second"
    lock_account("lk6a", pw)
    lock_account("lk6b", pw2)
    ok, reply, _ = fe("signin", "lk6a", env={"PASSWORD": pw})
    say("signed in", reply, ok)
    a, b = Leader("lk6a"), Leader("lk6b")
    try:
        with condition("two accounts at once"):
            warm = [a.do("check", pw), b.do("check", pw2)]
            a.send("check", pw)
            b.send("check", pw2)
            got = [a.answer(), b.answer()]
        say("two accounts at once", warm + got, all(answered(r, "right", most=8) for r in warm + got))
        # Held before its derivation, with the account's lock: the sign-out
        # waits for it and no longer.
        t0 = time.time_ns()
        with open(PAUSE, "w") as f:
            f.write("check lk6a 1")
        sent = time.time()
        a.send("check", pw)
        deadline = time.time() + 20
        while not os.path.exists(PAUSED) and time.time() < deadline:
            time.sleep(0.05)
        out = {}
        with condition("beside another request of the same account"):
            t = threading.Thread(target=lambda: out.update(zip(("ok", "reply", "seconds"), fe("signout", "lk6a"))))
            t.start()
            time.sleep(1)
            waiting = t.is_alive()
            note(t0, op="check", user="lk6a", what="held by the test")
            released = time.time()
            os.unlink(PAUSED)
            check = a.answer()
            t.join(120)
        took = round(time.time() - released, 2)
        held = round(released - sent, 2)
        say("a sign-out during a check", [waiting, check, out, held, took], waiting and answered(check, "right", most=10)
            and held <= 6 and out.get("ok") is True and not is_open("lk6a") and took <= 10)
    finally:
        with contextlib.suppress(OSError):
            os.unlink(PAUSED)
        for x in (a, b):
            x.stop()


def run_checks(parts, only=()):
    """Each part of `parts` ((ID, function of `say`)) run: ID: [passed, evidence]."""
    results = {}
    for tid, part in parts:
        if only and tid not in only:
            continue
        lines, ok = [], []

        def say(what, got, passed):
            ok.append(bool(passed))
            lines.append(f"{'ok  ' if passed else 'FAIL'} {what}: {json.dumps(got, default=str)}")

        t0 = time.time()
        try:
            part(say)
        except Exception:  # noqa: BLE001
            say("harness", traceback.format_exc()[-1500:], False)
        lines.append(f"{time.time() - t0:.0f} s")
        results[tid] = [all(ok) and bool(ok), "\n".join(lines)]
    return results


# --- the waits after wrong passwords (T1307) ------------------------------------------

# A recovery key's form, and no account's key.
NO_KEY = "-".join(["cbdefghi"] * 8)


def waits(r, answer, least=0, most=0):
    """Whether `r` is `answer` with its seconds from `least` to `most`."""
    return r.get("answer") == answer and least <= r.get("seconds", -1) <= most


def looked(user):
    """The lock screen's checks of `user` that the operations log has: an
    answer of "early" makes none."""
    with open("/run/rouge/accounts/ops.log") as f:
        entries = [json.loads(x) for x in f if x.strip()]
    return sum(e.get("op") == "check" and e.get("user") == user and e.get("event") == "start" for e in entries)


def count_of(user):
    try:
        with open(f"{AREA}/tries/{user}.json") as f:
            return json.load(f)["wrong"]
    except FileNotFoundError:
        return 0


def service_again(lead):
    """The service is back, and the stand-in's next check connects anew."""
    lead.do("close")
    deadline = time.time() + 60
    while not fe("ping")[0] and time.time() < deadline:
        time.sleep(0.2)


def wt1(say):
    # Root's sign-ins come after the restart of the service: the stand-in does
    # not stay through a restart with its account signed in.
    pw = "wt1-pass"
    rk = lock_account("wt1", pw)
    lead = Leader("wt1")
    try:
        got = [lead.do("check", pw + "x") for _ in range(3)]
        say("three tries are free, and the third says how long the next waits", got,
            waits(got[0], "wrong") and waits(got[1], "wrong") and waits(got[2], "wrong", 58, 60))
        before = looked("wt1")
        fourth = lead.do("check", pw)
        say("the fourth, with the right password, is too early", fourth, waits(fourth, "early", 1, 60))
        say("and nothing was checked", [before, looked("wt1")], before == looked("wt1") == 3)
        sh(["systemctl", "restart", "rouge-accounts.service"])
        service_again(lead)
        later = lead.do("check", pw)
        say("and is so after a restart of the service, with no more time", later, waits(later, "early", 1, fourth.get("seconds", 0)))
        ok, reply, _ = fe("signin", "wt1", env={"PASSWORD": pw})
        say("root's sign-in does not wait", reply, ok)
        ok, reply, _ = fe("signin", "wt1", env={"PASSWORD": pw + "y"})
        say("and its wrong password is not counted", [reply, count_of("wt1")], not ok and count_of("wt1") == 3)
        ok, reply, _ = fe("passwd", "wt1", env={"PASSWORD": pw, "NEWPASSWORD": NO_KEY.replace("-", " ").upper()})
        say("a change to a password in a key's form, typed any way, is refused", reply,
            not ok and "recovery key" in json.dumps(reply))
        other = lead.do("check", NO_KEY)
        say("a wrong recovery key is looked at during the wait", other, waits(other, "wrong", 1, 60))
        key = lead.do("check", rk.replace("-", " ").upper())
        say("the right one, typed in capitals with spaces, is right during the wait", key, key.get("answer") == "right")
        after = lead.do("check", pw + "x")
        say("and sets the count back", after, waits(after, "wrong"))
        right = lead.do("check", pw)
        say("the right password", right, right.get("answer") == "right")
        kept = os.listdir(f"{AREA}/tries")
        say("a right password leaves no count", kept, "wt1.json" not in kept)
    finally:
        lead.stop()


def wt2(say):
    pw = "wt2-pass"
    lock_account("wt2", pw)
    lead = Leader("wt2")

    def three_counted(what, first_after):
        got = [lead.do("check", pw + "x") for _ in range(3 - first_after)]
        say(what, got, bool(got) and waits(got[-1], "wrong", 1, 60))

    try:
        got = [lead.do("check", pw + "x") for _ in range(2)]
        say("two wrong", got, all(waits(r, "wrong") for r in got))
        sh(["systemctl", "kill", "-s", "KILL", "rouge-accounts.service"])
        service_again(lead)
        three_counted("killed right after its answer: the count is there", 2)
        lead.do("close")
        fe("wipe", "wt2")
        lock_account("wt2", pw)
        lead.stop()
        lead = Leader("wt2")
        got = [lead.do("check", pw + "x") for _ in range(2)]
        say("two wrong again", got, all(waits(r, "wrong") for r in got))
        right = lead.do("check", pw)
        say("set back", right, right.get("answer") == "right")
        with contextlib.suppress(FileNotFoundError):
            os.unlink(PAUSED)
        with open(PAUSE, "w") as f:
            f.write("tries wt2 1")
        lead.send("check", pw + "x")
        deadline = time.time() + 30
        while not os.path.exists(PAUSED) and time.time() < deadline:
            time.sleep(0.02)
        held = os.path.exists(PAUSED)
        sh(["systemctl", "kill", "-s", "KILL", "rouge-accounts.service"])
        got = lead.answer()
        say("the service killed between the count and its answer", [held, got], held and got.get("answer") == "closed")
        service_again(lead)
        three_counted("the count is there", 1)
    finally:
        with contextlib.suppress(FileNotFoundError):
            os.unlink(PAUSE)
        lead.stop()


def wt3(say):
    pw = "wt3-pass"
    lock_account("wt3", pw)
    lead = Leader("wt3")
    try:
        got = [lead.do("check", pw + "x") for _ in range(3)]
        say("three wrong", got, waits(got[-1], "wrong", 58, 60))
        lead.stop()
        ok, reply, _ = fe("wipe", "wt3")
        say("a wipe", reply, ok and "wt3.json" not in os.listdir(f"{AREA}/tries"))
        rk = lock_account("wt3", pw)
        lead = Leader("wt3")
        new = lead.do("check", pw + "x")
        say("a new account of the name starts with no count", new, waits(new, "wrong"))

        def new_password_sets_back(op, env, what, broken=False):
            # One wrong try is counted already: two more reach the wait.
            got = [lead.do("check", "not-it") for _ in range(2)]
            say(f"{what}: wrong until a wait", got, waits(got[-1], "wrong", 58, 60))
            if broken:  # a repair is for a damaged password slot
                slot = next(k["slot"] for k in fe("status", "wt3")[1]["keys"] if k["kind"] == "password")
                rc, out = sh(["cryptsetup", "luksKillSlot", "-q", f"{IMAGES}/wt3.home", str(slot)])
                say("the password slot gone", [rc, out], rc == 0)
            ok, reply, _ = fe(op, "wt3", env=env)
            after = lead.do("check", "not-it")
            say(f"{what} sets the count back", [reply, after], ok and waits(after, "wrong"))

        new_password_sets_back("passwd", {"PASSWORD": pw, "NEWPASSWORD": "wt3-second"}, "a change of password")
        new_password_sets_back("repair", {"RECOVERYKEY": rk, "NEWPASSWORD": "wt3-third"}, "a repair", broken=True)
        ok, reply, _ = fe("create", "wt3k", "--size", "512M", env={"NEWPASSWORD": NO_KEY})
        say("a password in a recovery key's form is refused", reply, not ok and "recovery key" in json.dumps(reply))
    finally:
        lead.stop()


def cmd_lock(*only):
    with open(f"{AG}/leader.py", "w") as f:
        f.write(LEADER)
    os.chmod(f"{AG}/leader.py", 0o644)
    return run_checks([("LK1", lk1), ("LK2", lk2), ("LK3", lk3), ("LK4", lk4), ("LK5", lk5), ("LK6", lk6),
                       ("WT1", wt1), ("WT2", wt2), ("WT3", wt3)], only)


# --- the first account (T863) -------------------------------------------------------

FIRST = "/run/rouge/first-account"
FA, FA_PW = "fa1", "first-password-9c41"
# The keys that were shown, and the user the image may not have yet.
FA_KEYS, SETUP = [], ("rouge-setup", 855)
# A made-up city, so that it is in a log only if the service wrote it there.
FA_CITY = "Testville-7c1d"
FA_PRIVACY = {"location": False, "usage": True, "errors": False,
              "place": {"city": 1000001, "name": FA_CITY, "latitude": 47.3744, "longitude": 8.541}}
FA_KEPT = {**FA_PRIVACY, "place": {**FA_PRIVACY["place"], "latitude": 47.37, "longitude": 8.54}}

# One connection of the setup screen: told a line at a time what to send, it
# prints each line it gets, and "closed" when there is no more.
SETUP_SCREEN = r'''
import json, socket, sys, threading
s = socket.socket(socket.AF_UNIX)
try:
    s.connect("/run/rouge/first-account")
except OSError as e:
    print(json.dumps({"answer": "no connection", "errno": e.errno}), flush=True)
    sys.exit()
def hear():
    for line in s.makefile("rb"):
        sys.stdout.write(line.decode())
        sys.stdout.flush()
    print(json.dumps({"answer": "closed"}), flush=True)
threading.Thread(target=hear).start()
for line in sys.stdin:
    c = json.loads(line)
    s.sendall(json.dumps(c["line"]).encode() + b"\n" + c["then"].encode())
s.shutdown(socket.SHUT_RDWR)
'''


class SetupScreen:
    def __init__(self, uid=None):
        uid = SETUP[1] if uid is None else uid
        self.p = subprocess.Popen(["python3", "-c", SETUP_SCREEN], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                                  user=uid, group=uid, extra_groups=[])
        self.greeting = self.hear()

    def hear(self, seconds=60):
        if not select.select([self.p.stdout], [], [], seconds)[0]:
            return {"answer": f"nothing in {seconds} s"}
        return json.loads(self.p.stdout.readline() or '{"answer": "ended"}')

    def ask(self, line, then=""):
        with contextlib.suppress(OSError):
            self.p.stdin.write(json.dumps({"line": line, "then": then}) + "\n")
            self.p.stdin.flush()
        return self.hear()

    def create(self, password=FA_PW, **more):
        r = self.ask({"op": "create", "user": FA, "name": "First Person", "language": "fr_CH.UTF-8", "layout": "ch",
                      "variant": "fr", "length": len(password), **more}, password)
        if "recovery_key" in r:
            FA_KEYS.append(r["recovery_key"])
        return r

    def close(self):
        with contextlib.suppress(OSError):
            self.p.stdin.close()
        self.p.wait(30)


def first_ask(line, uid=None):
    """One request on a connection of its own."""
    s = SetupScreen(uid)
    r = s.ask(line) if s.greeting == {"answer": "ready"} else s.greeting
    s.close()
    return r


def first_state():
    return first_ask({"op": "state"}).get("answer")


ID_FILES = ("/etc/subuid", "/etc/subgid")


def first_ranges():
    """The lines of the first account in each of the two files."""
    out = []
    for path in ID_FILES:
        with open(path) as f:
            out.append([l.strip() for l in f if l.startswith(f"{FA}:")])
    return out


def first_left():
    """What there is of any account on the disk: nothing, on a new machine. A
    folder that is not there to be looked in is an error. The one file "marker"
    is the test disk's own (os/tools/make-disk-subvol)."""
    names = [f"{d}/{n}" for d in (IMAGES, f"{AREA}/users", f"{AREA}/intents") for n in os.listdir(d)]
    names = [n for n in names if n != f"{IMAGES}/marker"]
    return names + [l for lines in first_ranges() for l in lines]


def first_nothing_left(seconds=20):
    """What is left once the service had the time to undo a creation."""
    end = time.time() + seconds
    while first_left() and time.time() < end:
        time.sleep(0.2)
    return first_left()


def first_setup_user():
    """The user of the setup screen, where the image has none yet; the service
    looks for it when it starts."""
    name, uid = SETUP
    try:
        return pwd.getpwnam(name).pw_uid == uid
    except KeyError:
        pass
    for path, line in (("/etc/group", f"{name}:x:{uid}:"), ("/etc/passwd", f"{name}:x:{uid}:{uid}:Test:/:/usr/bin/nologin")):
        with open(path, "a") as f:
            f.write(line + "\n")
    first_restart()
    return True


def first_restart(how=("restart",)):
    # The socket of the service that ends is not taken for the next one's.
    with contextlib.suppress(FileNotFoundError):
        os.unlink(FIRST)
    rc, out = sh(["systemctl", *how, "rouge-accounts.service"])
    end = time.time() + 60
    while not os.path.exists(FIRST) and time.time() < end:
        time.sleep(0.1)
    if rc != 0 or not os.path.exists(FIRST):
        raise RuntimeError(f"systemctl {' '.join(how)}: {rc} {out[-300:]}; its socket is {'' if os.path.exists(FIRST) else 'not '}there")


def first_reset():
    """The machine as a factory reset leaves it for the service: no folder, no
    record, no wiped identity. Nobody is signed in and no request is under way."""
    for d in (IMAGES, f"{AREA}/users", f"{AREA}/intents"):
        for n in os.listdir(d):
            os.unlink(f"{d}/{n}")
    with contextlib.suppress(FileNotFoundError):
        os.unlink(f"{AREA}/revoked")
    first_restart()


def first_kept():
    """What a stale word may not change: the record, the folder's header and the two
    files, each the same file and not one written anew."""
    out = {}
    for path in (f"{AREA}/users/{FA}.json", f"{IMAGES}/{FA}.home", *ID_FILES):
        st = os.stat(path)
        with open(path, "rb") as f:
            out[path] = [st.st_ino, hashlib.sha256(f.read(16 << 20)).hexdigest()[:16]]
    return out


def fa1(say):
    say("nothing of an account is on the disk", first_left(), not first_left())
    st = os.stat(FIRST)
    say("the socket is that user's alone", [oct(st.st_mode & 0o777), st.st_uid], (st.st_mode & 0o777, st.st_uid) == (0o600, SETUP[1]))
    r = first_state()
    say("the setup screen is told the computer is new", r, r == "new")
    for who, uid in (("a person", 1000), ("a service's user", SETUP[1] + 1)):
        r = first_ask({"op": "state"}, uid)
        say(f"{who} cannot connect", r, r == {"answer": "no connection", "errno": errno.EACCES})
    r = first_ask({"op": "state"}, 0)
    say("root is closed without an answer", r, r == {"answer": "closed"})
    for field, value in (("admin", False), ("size", "1G"), ("uid", 1500)):
        s = SetupScreen()
        r = s.create(**{field: value})
        s.close()
        say(f"a request with {field} is refused", r, r == {"answer": "unavailable", "reason": "request"})
    s = SetupScreen()
    r = s.create(user="root")
    s.close()
    say("a name of the system's is refused", r, r == {"answer": "unavailable", "reason": "user"})
    s = SetupScreen()
    r = s.create("CBDEFGHI JKLNRTUV " * 3 + "CBDEFGHI JKLNRTUV")
    s.close()
    say("a password that a recovery key could be taken for is refused", r, r == {"answer": "unavailable", "reason": "password"})
    say("nothing was made", first_left(), not first_left())


def fa2(say):
    def shown(why):
        s = SetupScreen()
        r = s.create()
        say(f"{why}: the key is shown", sorted(r), r.get("answer") == "key" and len(r.get("recovery_key", "")) == 71)
        ok, reply, secs = fe("list")
        say("there is no account yet", [reply, round(secs, 2)], ok and reply.get("users") == [] and secs < 2)
        # A request that takes the administrators' lock.
        _, reply, secs = fe("admin", "fa9", "on")
        say("another request does not wait", [reply.get("error"), round(secs, 2)], "no such account" in reply.get("error", "") and secs < 2)
        return s

    def undone(what):
        left = first_nothing_left()
        say(f"{what}: nothing is left", left, not left)
        r = first_state()
        say("the computer is still new", r, r == "new")

    s = shown("a connection to be dropped")
    say("a folder waits under its unfinished name", first_left(), f"{IMAGES}/{FA}.home.new" in first_left() and f"{IMAGES}/{FA}.home" not in first_left())
    # `state` waits its turn behind the creation, and has none here.
    r = first_state()
    say("the state is not answered meanwhile", r, r == "closed")
    t = SetupScreen()
    r = t.create()
    t.close()
    say("a second creation meanwhile", r, r == {"answer": "busy"})
    s.close()
    undone("the connection dropped")
    s = shown("another line than confirm")
    r = s.ask({"op": "state"})
    say("it ends the connection", r, r == {"answer": "closed"})
    s.close()
    undone("another line than confirm")
    s = shown("the service killed")
    first_restart(("kill", "-s", "KILL"))
    r = s.hear()
    say("the connection is closed", r, r == {"answer": "closed"})
    s.close()
    undone("the service killed")
    s = shown("another request for the same name")
    ok, reply, _ = fe("signin", FA, env={"PASSWORD": FA_PW})
    say("the person cannot sign in yet", reply.get("error"), not ok)
    r = s.ask({"op": "confirm"})
    say("confirm says to start again", r, r == {"answer": "again"})
    s.close()
    undone("a creation that was disturbed")
    s = shown("root makes an account of the same name")
    ok, reply, _ = fe("create", FA, "--size", "512M", env={"NEWPASSWORD": "another-password"})
    say("that account is made", reply.get("error"), ok)
    before = first_kept()
    r = s.ask({"op": "confirm"})
    say("the stale confirm says to start again", r, r == {"answer": "again"})
    s.close()
    kept = first_kept()
    say("the other account and both files of ID ranges are as they were", kept, kept == before and all(first_ranges()))
    r = first_state()
    say("the computer is not new", r, r == "not-new")
    ok, reply, _ = fe("signin", FA, env={"PASSWORD": "another-password"})
    say("the other account's person signs in", reply.get("error"), ok)
    ok, reply, _ = fe("signout", FA)
    say("and out", reply.get("error"), ok)
    first_reset()
    undone("folders and records emptied, as by a factory reset")


@contextlib.contextmanager
def first_row_at_start():
    """What the list file of the first account says when its session's unit
    starts, before anything of the session runs: a drop-in takes a copy. None:
    the unit did not get that far, or there was no file."""
    drop, copy = f"/run/systemd/system/rouge-session@{FA}.service.d", "/run/ag-first-row.json"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/90-ag.conf", "w") as f:
        f.write(f"[Service]\nExecStartPre=+-/bin/sh -c 'cat /run/rouge/accounts-list/$$(id -u %i).json >{copy}'\n")
    sh(["systemctl", "daemon-reload"])
    got = {}

    def read():
        try:
            with open(copy) as f:
                got["rows"] = {row["name"]: row for row in json.load(f)["accounts"]}
        except (OSError, ValueError) as e:
            got["no copy"] = str(e)
    try:
        yield got
        read()
    finally:
        os.unlink(f"{drop}/90-ag.conf")
        with contextlib.suppress(FileNotFoundError):
            os.unlink(copy)
        sh(["systemctl", "daemon-reload"])


def fa3(say):
    s = SetupScreen()
    r = s.create(privacy=FA_PRIVACY)
    say("the key is shown", sorted(r), r.get("answer") == "key")
    r = s.ask({"op": "confirm"})
    say("confirmed", r, r == {"answer": "done"})
    # The setup's own sign-in, on the same connection (T2946): the desktop covers
    # itself by what the row says when the session starts.
    with first_row_at_start() as at_start:
        r, said = s.ask({"op": "signin", "length": len(FA_PW)}, FA_PW), []
        while "step" in r:
            said.append(r["step"])
            r = s.hear()
    s.close()
    row = at_start.get("rows", {}).get(FA, {})
    say("the row says that the personal setup is due before the session starts", [said, r, at_start],
        row.get("personal_setup") == "due" and row.get("privacy") == FA_KEPT)
    ok, reply, _ = fe("signout", FA)
    say("signs out of the setup's sign-in", reply.get("error"), ok or r.get("answer") != "done")
    users = {u["user"]: u for u in fe("list")[1].get("users", [])}
    say("the one account is an administrator's", users, list(users) == [FA] and users[FA]["admin"] is True)
    with open(f"{AREA}/users/{FA}.json") as f:
        rec = json.load(f)
    kept = [rec.get(k) for k in ("realName", "language", "layout", "variant")]
    say("the record keeps the name, the language and the keyboard", kept, kept == ["First Person", "fr_CH.UTF-8", "ch", "fr"])
    kept = [rec.get("privacy"), rec.get("personalSetup")]
    say("and the privacy answers, with the personal setup due", kept, kept == [FA_KEPT, "due"])
    # The rule of os/accounts/src/subid.rs.
    want = [f"{FA}:{0x70000000 + (rec[k] - 1000) * 0x40000}:65536" for k in ("uid", "gid")]
    say("its ID range is in both files, and is its own", first_ranges(), first_ranges() == [[w] for w in want])
    for what, secret in (("password", FA_PW), ("recovery key", FA_KEYS[-1])):
        ok, reply, secs = fe("signin", FA, env={"PASSWORD": secret})
        say(f"signs in with the {what}", [reply.get("error"), round(secs, 2)], ok)
        ok, reply, _ = fe("signout", FA)
        say("signs out", reply.get("error"), ok)
    ok, reply, _ = fe("signin", FA, env={"PASSWORD": FA_KEYS[0]})
    say("a key of a creation that was undone opens nothing", reply.get("error"), not ok and wrong_password(reply))
    for when in ("now", "after a restart of the service"):
        r = first_state()
        say(f"the computer is not new, {when}", r, r == "not-new")
        s = SetupScreen()
        r = s.create(user="fa2")
        s.close()
        say("a second creation is refused", r, r == {"answer": "not-new"})
        first_restart()
    # But the bookkeeping room of the service's own (task T2629).
    left = sorted(n for n in os.listdir(IMAGES) if n != ".bookkeeping-room")
    say("one folder is on the disk", left, left == [f"{FA}.home"])


def fa4(say):
    rc, journal = sh(["journalctl", "-b", "--no-pager", "-o", "cat"])
    say("the journal is read", [rc, len(journal)], rc == 0 and "rouge-accounts" in journal)
    logs = [journal]
    for path in (OPS_LOG, WINDOWS):
        with contextlib.suppress(FileNotFoundError), open(path, errors="replace") as f:
            logs.append(f.read())
    logs = "\n".join(logs)
    say("the logs tell of the creations", logs.count('"confirm"'), '"confirm"' in logs)
    say("the keys that were shown", len(FA_KEYS), len(FA_KEYS) == 6)
    found = sum(k in logs for k in (*FA_KEYS, FA_PW))
    say("those of them, or the password, that a log has", found, found == 0)
    say("no log names the city", FA_CITY in logs, FA_CITY not in logs)


def cmd_first(last="FA4"):
    """The parts in their order, up to `last`: each goes on from what the one before it
    left (FA3 needs FA2's keys, FA4 the logs of them all), so none runs alone."""
    parts = [("FA1", fa1), ("FA2", fa2), ("FA3", fa3), ("FA4", fa4)]
    if not first_setup_user():
        raise RuntimeError(f"the user {SETUP[0]} has another number than {SETUP[1]}")
    return run_checks(parts[:[p[0] for p in parts].index(last) + 1])


# --- where the disk's space is (T803) -----------------------------------------------

SPACE_DIR = "/run/rouge/space"
SPACE_PARTS = ("used", "free", "shared", "others", "system", "kept")
# Two of them are marked, to be looked for in another's answer.
SPA, SPB, SPC = "spa", "spmarkb", "spmarkc"


def space_file(user):
    return f"{SPACE_DIR}/{S['users'][user]['uid']}.json"


def space_read(user):
    try:
        with open(space_file(user)) as f:
            return json.load(f)
    except (OSError, ValueError) as e:
        return {"no file": str(e)}


def space_until(user, want, seconds=40):
    """The answer of `user`, once `want` holds of it, or as it last was."""
    end = time.time() + seconds
    while True:
        r = space_read(user)
        if ("no file" not in r and want(r)) or time.time() > end:
            return r
        time.sleep(0.5)


def adds_up(r):
    return all(k in r for k in SPACE_PARTS) and sum(r[k] for k in SPACE_PARTS) == r["capacity"]


def as_account(user, cmd):
    """`cmd` as `user`'s own user and group, with no other group."""
    uid = S["users"][user]["uid"]
    r = subprocess.run(["sh", "-c", cmd], user=uid, group=uid, extra_groups=[], stdin=subprocess.DEVNULL,
                       capture_output=True, text=True, timeout=60)
    return r.returncode, (r.stdout + r.stderr)[-600:]


def space_accounts():
    for user in (SPA, SPB, SPC):
        if user not in S["users"] and not new_space_user(user):
            raise RuntimeError(f"create {user}")
    # One administrator beside SPA, so that SPA's role can be taken again.
    ok, reply, _ = fe("admin", SPB, "on")
    if not ok:
        raise RuntimeError(f"admin {SPB}: {reply}")
    return {u: _in(u, "SPC") for u in (SPA, SPC)}


def spc2(say):
    r = space_until(SPA, adds_up)
    text = json.dumps({k: v for k, v in r.items() if k not in ("serial", "taken")})
    others = [str(S["users"][u]["uid"]) for u in (SPB, SPC)]
    say("the ordinary answer", r, adds_up(r) and r["view"] == "own" and r["version"] == 1
        and sorted(r) == sorted((*SPACE_PARTS, "capacity", "serial", "taken", "version", "view")))
    say("no trace of another", [SPB, SPC, others], "spmark" not in text
        and not any(isinstance(v, int) and str(v) in others for k, v in r.items() if k not in ("serial", "taken")))


def spc3(say):
    before = space_until(SPA, lambda r: r["view"] == "own")
    ok, reply, _ = fe("admin", SPA, "on")
    given = space_read(SPA)
    names = [line.get("user") for line in given.get("accounts", [])]
    say("the role given: told before the answer", [reply, given], ok and given.get("view") == "admin" and SPB in names
        and SPC in names and SPA not in names and given["serial"] > before["serial"]
        and len({line["key"] for line in given["accounts"]}) == len(names))
    whole = space_until(SPA, lambda r: "others" in r and "others_partial" not in r)
    lines = whole.get("accounts", [])
    say("the lines add up", whole, "others_partial" not in whole and lines and all("holds" in x for x in lines)
        and sum(x["holds"] for x in lines) == whole.get("others"))
    ok, reply, _ = fe("admin", SPA, "off")
    taken = space_read(SPA)
    say("the role taken: gone before the answer", [reply, taken], ok and taken.get("view") == "own" and "accounts" not in taken
        and taken["serial"] > given["serial"])


def spc4(say):
    space_until(SPA, adds_up)
    f, d = os.stat(space_file(SPA)), os.stat(SPACE_DIR)
    uid = S["users"][SPA]["uid"]
    say("owner and mode", [f.st_uid, f.st_gid, oct(f.st_mode), d.st_uid, oct(d.st_mode)],
        (f.st_uid, f.st_gid, f.st_mode & 0o7777, d.st_uid, d.st_mode & 0o7777) == (0, uid, 0o440, 0, 0o755))
    mine = as_account(SPA, f"cat {space_file(SPA)}")
    say("its own account reads it", mine, mine[0] == 0 and '"version":1' in mine[1])
    theirs = as_account(SPC, f"cat {space_file(SPA)}")
    say("another signed-in account does not", theirs, theirs[0] != 0 and '"version"' not in theirs[1])
    mine = f"/home/{SPA}/files/spc4"
    made = as_account(SPA, f"echo x > {mine}")
    say("a file of its own to put there", made, made[0] == 0)
    for what, cmd in [("write it", f"echo x >> {space_file(SPA)}"), ("put a file beside it", f"echo x > {SPACE_DIR}/x"),
                      ("remove it", f"rm -f {space_file(SPA)}"), ("replace it", f"mv {mine} {space_file(SPA)}"),
                      ("change its mode", f"chmod 666 {space_file(SPA)}")]:
        got = as_account(SPA, cmd)
        say(f"its account cannot {what}", got, got[0] != 0)
    r = space_until(SPA, adds_up)
    say("and it is still the service's", r, adds_up(r))


def spc5(say):
    """A folder in the middle of its sign-out, held there."""
    t0 = time.time_ns()
    with open(PAUSE, "w") as f:
        f.write(f"signout-space {SPC} 1")
    out = {}
    t = threading.Thread(target=lambda: out.update(zip(("ok", "reply", "seconds"), signout(SPC))))
    t.start()
    try:
        deadline = time.time() + 30
        while not os.path.exists(PAUSED) and time.time() < deadline:
            time.sleep(0.05)
        held = os.path.exists(PAUSED)
        r = space_until(SPA, lambda r: r.get("others_partial") == "busy" and r.get("shared_partial") == "busy", 15)
        say("another folder busy: in part, never whole", [held, r], held and r.get("others_partial") == "busy"
            and r.get("shared_partial") == "busy" and "others" in r)
    finally:
        note(t0, op="signout", user=SPC, what="held by the test")
        with contextlib.suppress(OSError):
            os.unlink(PAUSED)
        t.join(120)
    r = space_until(SPA, lambda r: adds_up(r) and "others_partial" not in r)
    say("whole again once it is closed", [out, r], out.get("ok") is True and adds_up(r) and "others_partial" not in r)


def service_pid():
    return sh(["systemctl", "show", "-P", "MainPID", "rouge-accounts.service"])[1].strip()


def spc6(say):
    before = space_until(SPA, adds_up)
    sh(["systemctl", "stop", "rouge-accounts.service"], timeout=300)
    say("stopped: the folder is gone", os.path.exists(SPACE_DIR) and os.listdir(SPACE_DIR), not os.path.exists(SPACE_DIR))
    sh(["systemctl", "start", "rouge-accounts.service"], timeout=300)
    _in(SPA, "SPC6")
    after = space_until(SPA, adds_up)
    say("started: new files, above every old serial", [before, after], adds_up(after) and after["serial"] > before["serial"])
    old = service_pid()
    sh(["systemctl", "kill", "-s", "KILL", "rouge-accounts.service"])
    deadline = time.time() + 90
    while service_pid() in (old, "0", "") and time.time() < deadline:
        time.sleep(0.2)
    new = service_pid()
    again = space_until(SPA, lambda r: adds_up(r) and r["serial"] > after["serial"], 90)
    say("killed: written anew by the next one", [old, new, again], new not in (old, "0", "") and adds_up(again)
        and again["serial"] > after["serial"])
    deadline = time.time() + 60
    while not fe("ping")[0] and time.time() < deadline:
        time.sleep(0.5)


def spc8(say):
    _in(SPA, "SPC8")
    uid = S["users"][SPA]["uid"]
    say("signed in: there", space_until(SPA, adds_up), os.path.exists(space_file(SPA)))
    ok, reply, _ = signout(SPA)
    say("signed out: gone before the answer", [ok, os.listdir(SPACE_DIR)], ok and f"{uid}.json" not in os.listdir(SPACE_DIR))
    _in(SPA, "SPC8")
    ok, reply, _ = fe("wipe", SPA)
    say("wiped: gone", [ok, reply, os.listdir(SPACE_DIR)], ok and f"{uid}.json" not in os.listdir(SPACE_DIR))
    del S["users"][SPA]
    new_space_user(SPA)
    say("a new account of that name, not signed in: none", [S["users"][SPA]["uid"], uid, os.listdir(SPACE_DIR)],
        f"{S['users'][SPA]['uid']}.json" not in os.listdir(SPACE_DIR))
    _in(SPA, "SPC8")
    r = space_until(SPA, adds_up)
    say("signed in: its own", r, adds_up(r) and r["view"] == "own")


def wait_for_share(user, mib):
    """A sign-in beside folders that hold the free space gives what the folder
    lacks; its share comes with the space manager's next pass (T1557)."""
    end = time.time() + 40
    while os.statvfs(f"/home/{user}/files").f_bavail * os.statvfs(f"/home/{user}/files").f_frsize < (mib << 20):
        if time.time() >= end:
            log(f"SPC9: {user} still has less than {mib} MiB free after 40 s")
            break
        time.sleep(0.5)


def spc9(say):
    """The figures against root's own stat and statvfs."""
    _in(SPA, "SPC9")
    _in(SPB, "SPC9")
    for user, mib in ((SPA, 200), (SPB, 300)):
        uid = S["users"][user]["uid"]
        wait_for_share(user, mib + 50)
        rc, out = as_account(user, f"dd if=/dev/urandom of=/home/{user}/files/spc9 bs=1M count={mib} conv=fsync 2>&1")
        say(f"{user} writes {mib} MiB", [uid, out], rc == 0)
    ok, reply, _ = signout(SPB)
    say(f"{SPB} signs out", reply, ok)
    sh(["sync"])
    synced = int(time.clock_gettime(time.CLOCK_BOOTTIME))
    r = space_until(SPA, lambda r: r["taken"] > synced and adds_up(r))
    p = os.statvfs(IMAGES)
    files = {n: os.stat(f"{IMAGES}/{n}").st_blocks * 512 for n in os.listdir(IMAGES) if n.endswith((".home", ".home.new"))}
    free = {n: os.statvfs(f"/home/{n[:-5]}") for n in files if n.endswith(".home") and is_open(n[:-5])}
    free = {n: v.f_bavail * v.f_frsize for n, v in free.items()}
    size, pfree = p.f_blocks * p.f_frsize, p.f_bavail * p.f_frsize
    mine = f"{SPA}.home"
    # The unit's reserve: 4 GiB, at most an eighth of the partition.
    kept = min(min(4 << 30, size // 8) & ~((1 << 20) - 1), pfree)
    root = {"capacity": size, "used": files[mine] - free[mine], "free": free[mine], "kept": kept,
            "shared": pfree - kept + sum(f for n, f in free.items() if n != mine),
            "others": sum(a - free.get(n, 0) for n, a in files.items() if n != mine),
            "system": size - pfree - sum(files.values())}
    off = {k: r.get(k, -1) - v for k, v in root.items()}
    say("the sum, of a reading after the sync", [synced, r], adds_up(r) and r.get("taken", 0) > synced)
    say("against root's own figures (answer less root's)", [root, off, files],
        off["capacity"] == 0 and all(abs(x) <= 128 << 20 for x in off.values()))
    say("what was written is there", r, r.get("used", 0) >= 200 << 20 and r.get("others", 0) >= 300 << 20)
    wiped_is_not_counted(say)


def wiped_is_not_counted(say):
    """After a wipe, with no sync of anyone's in between: no file says the
    system takes what the folder took."""
    gone = "spcgone"
    say(f"create {gone}", gone, new_space_user(gone))
    _in(gone, "SPC9")
    wait_for_share(gone, 450)
    rc, out = as_account(gone, f"dd if=/dev/urandom of=/home/{gone}/files/spc9 bs=1M count=400 conv=fsync 2>&1")
    say(f"{gone} writes 400 MiB", out, rc == 0)
    ok, reply, _ = signout(gone)
    say(f"{gone} signs out", reply, ok)
    sh(["sync"])
    before = space_until(SPA, adds_up)
    wiped = int(time.clock_gettime(time.CLOCK_BOOTTIME))
    ok, reply, _ = fe("wipe", gone, "--yes")
    say(f"wipe {gone}", reply, ok)
    S["users"].pop(gone, None)
    first = space_read(SPA)
    r = space_until(SPA, lambda r: r["taken"] >= wiped and adds_up(r) and r["others"] < before["others"] - (300 << 20))
    # What the system takes does not grow by the folder that went.
    grown = [x["system"] - before["system"] for x in (first, r) if "system" in x]
    say("the file written with the wipe's answer and the first whole one since", [before, first, r, grown],
        adds_up(r) and r["taken"] >= wiped and all(g <= 128 << 20 for g in grown))


def cmd_spc(*only):
    signed = space_accounts()
    got = run_checks([("SPC2", spc2), ("SPC3", spc3), ("SPC4", spc4), ("SPC5", spc5), ("SPC9", spc9), ("SPC6", spc6),
                      ("SPC8", spc8)], only)
    for user in (SPA, SPB, SPC):
        if is_open(user):
            signout(user)
    got["signed-in"] = [all(x.get("ok") for x in signed.values()), json.dumps(signed)]
    return got


# --- what a person's own programs read and ask of the accounts (T1813) -------------

LIST_DIR = "/run/rouge/accounts-list"
# An administrator and two others; Cat's name is looked for in Ben's file.
ACA, ACB, ACC = "acann", "acben", "accat"
CALLS = "com.rougeos.Accounts."
# What an administrator may do with anybody else's account.
OF_ANOTHER = ["remove", "administrator", "app_data_changes"]
# What an administrator may do with their own: who is not the last, and who is.
OF_TWO = ["change", "password", "recovery_key", "remove", "administrator", "app_data_changes", "add", "dev_mode"]
OF_THE_LAST = [w for w in OF_TWO if w not in ("remove", "administrator")]


def own_may(switch=False):
    """What anybody else may do with their own, by their app data switch."""
    return ["change", "password", "recovery_key", "remove"] + ["app_data_changes"] * switch + ["advanced_protection"]


OWN = own_may()

# A program of a person's: one call, then their own file as it is at the moment
# of the reply; the same from a sandbox as Flatpak makes one (its mark is a file
# bound over /.flatpak-info, its control group the app's scope); one that waits
# for a file to be there before it asks; one that is shown a recovery key; and a
# flood.
ACCOUNT_CALLER = r"""
import json, os, socket, sys, threading, time
ME, UID = os.path.realpath(__file__), os.getuid()

def connect():
    s = socket.socket(socket.AF_UNIX)
    # Before the time limit: with one, a connect does not wait for room in a
    # full queue, but fails.
    s.connect("/run/rouge/accounts-ask")
    s.settimeout(30)
    return s

def read(s):
    got = b""
    while not got.endswith(b"\0"):
        try:
            b = s.recv(65536)
        except ConnectionResetError:
            b = b""
        if not b:
            return {"closed": got.decode()}
        got += b
    return json.loads(got[:-1])

def own():
    try:
        with open(f"/run/rouge/accounts-list/{UID}.json") as f:
            return json.load(f)
    except OSError as e:
        return {"no file": e.errno}

def ask(message):
    t0 = time.time()
    s = connect()
    reply = send(s, message)
    return {"reply": reply, "file": own(), "seconds": round(time.time() - t0, 3)}

def send(s, message):
    try:
        s.sendall(message + b"\0")
    except (BrokenPipeError, ConnectionResetError):
        pass
    return read(s)

def key(message, go):
    # The first reply, then what `go` says once it is there: the next message on
    # the same connection, or nothing, which closes it.
    s = connect()
    first = send(s, message)
    print(json.dumps({"reply": first}), flush=True)
    while "recovery_key" in first.get("parameters", {}) and not os.path.exists(go):
        time.sleep(0.05)
    if not os.path.exists(go):
        return
    with open(go, "rb") as f:
        then = f.read()
    t0 = time.time()
    reply = send(s, then) if then else s.close()
    print(json.dumps({"reply": reply, "file": own(), "seconds": round(time.time() - t0, 3)}))

def boxed(message):
    top = f"/sys/fs/cgroup/user.slice/user-{UID}.slice/user@{UID}.service/app.slice/app-flatpak-org.example.Maps-77.scope"
    os.makedirs(top, exist_ok=True)
    with open(f"{top}/cgroup.procs", "w") as f:
        f.write(str(os.getpid()))
    r, w = os.pipe()
    os.write(w, b"[Application]\nname=org.example.Maps\n")
    os.close(w)
    os.set_inheritable(r, True)
    os.execv("/usr/bin/bwrap", ["bwrap", "--tmpfs", "/", "--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc", "--ro-bind",
        "/run", "/run", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64", "--proc",
        "/proc", "--dev", "/dev", "--ro-bind-data", str(r), "/.flatpak-info", "/usr/bin/python3", "-I", ME, "ask", message])

def flood():
    # Its four places are held in silence, a fifth is closed without a word,
    # and more are made without end. Then its places are given back, and it
    # changes its own display name without a pause.
    held = [connect() for _ in range(4)]
    time.sleep(0.5)
    print(json.dumps({"fifth": read(connect())}), flush=True)
    made = 0
    end = time.time() + 6
    while time.time() < end:
        connect().close()
        made += 1
    print(json.dumps({"made": made}), flush=True)
    for s in held:
        s.close()
    done = 0
    while True:
        row = own()["accounts"][0]
        call = {"method": "com.rougeos.Accounts.Change", "parameters": {"revision": row["revision"], "display_name": f"Ben {done}"}}
        # An error has parameters too.
        reply = ask(json.dumps(call).encode())["reply"]
        done += "error" not in reply and "revision" in reply.get("parameters", {})
        if done == 3:
            print(json.dumps({"changing": done}), flush=True)

if sys.argv[1] == "ask":
    print(json.dumps(ask(sys.argv[2].encode())))
elif sys.argv[1] == "boxed":
    boxed(sys.argv[2])
elif sys.argv[1] == "when":
    print("waiting", flush=True)
    while not os.path.exists(sys.argv[2]):
        time.sleep(0.05)
    print(json.dumps(ask(sys.argv[3].encode())))
elif sys.argv[1] == "key":
    key(sys.argv[2].encode(), sys.argv[3])
else:
    flood()
"""


def account_call(method, **parameters):
    return json.dumps({"method": CALLS + method, "parameters": parameters})


def refusal(reason, **more):
    return {"error": CALLS + "Refused", "parameters": {"reason": reason, **more}}


def as_program(user, *args):
    """The command of a program in the session of `user`."""
    return ["systemd-run", "-M", f"{user}@", "--user", "--wait", "-q", "-P", "/usr/bin/python3", "-I", f"{AG}/account-caller.py", *args]


def asks(user, message, how="ask"):
    rc, out = sh(as_program(user, how, message))
    try:
        # What the program printed: where the session ends under it, what
        # started it has a line of its own after that.
        return json.loads([l for l in out.splitlines() if l.startswith("{")][-1])
    except (ValueError, IndexError):
        return {"reply": f"no result: {rc} {out[-500:]}", "file": {}, "seconds": 999}


def list_file(user):
    return f"{LIST_DIR}/{S['users'][user]['uid']}.json"


def list_read(user):
    """The file of `user`: its rows by name, which file it is, and the whole."""
    try:
        with open(list_file(user)) as f:
            v = json.load(f)
            return {"rows": {r["name"]: r for r in v["accounts"]}, "inode": os.fstat(f.fileno()).st_ino, "all": v}
    except (OSError, ValueError) as e:
        return {"rows": {}, "inode": None, "all": {"no file": str(e)}}


def lists():
    return {u: list_read(u) for u in (ACA, ACB, ACC)}


def list_record(user):
    with open(f"{AREA}/users/{user}.json", "rb") as f:
        return f.read()


def list_generation(user):
    return json.loads(list_record(user))["generation"]


def changed(reply):
    """Whether a Change was done: an error has parameters too."""
    return "error" not in reply and "revision" in reply.get("parameters", {})


def changes_logged(start, op="change"):
    """The changes in the service's log from byte `start` on: the starts, and
    how each one ended."""
    of = [e for e in log_entries(ops_log(start).decode("utf-8", "replace")) if isinstance(e, dict) and e.get("op") == op]
    return sum(e["event"] == "start" for e in of), [(e["user"], e["ok"], e.get("error")) for e in of if e["event"] == "end"]


def rewritten(before, after):
    return [u for u in before if before[u]["inode"] != after[u]["inode"]]


def list_until(user, want, seconds=20):
    end = time.time() + seconds
    while True:
        r = list_read(user)
        if want(r) or time.time() > end:
            return r
        time.sleep(0.2)


def account_in(user):
    """Signed in, with the manager that a person's programs run in."""
    _in(user, "AC")
    sh(["systemctl", "start", f"user@{S['users'][user]['uid']}.service"])


def ac1(say):
    """Who reads what."""
    now = lists()
    own, everybody = [ACB], sorted([ACA, ACB, ACC])
    say("an ordinary account has its own row alone", now[ACB]["all"], list(now[ACB]["rows"]) == own and now[ACB]["all"]["complete"] is True
        and now[ACB]["all"]["version"] == 1 and ACC not in json.dumps(now[ACB]["all"]))
    say("an administrator has everybody's", now[ACA]["all"], [r["name"] for r in now[ACA]["all"]["accounts"]] == everybody
        and now[ACA]["all"]["complete"] is True)
    # The one administrator is the last.
    may = {ACA: OF_THE_LAST, ACB: OWN, ACC: OWN}
    say("one row is the reader's own, and each says what they may do with it", now, all(
        [r["name"] for r in v["all"]["accounts"] if r["own"]] == [u] and all(r["may"] == (may[u] if r["own"] else OF_ANOTHER)
        for r in v["all"]["accounts"]) for u, v in now.items()))
    f, d = os.stat(list_file(ACB)), os.stat(LIST_DIR)
    uid = S["users"][ACB]["uid"]
    say("owner and mode", [f.st_uid, f.st_gid, oct(f.st_mode), d.st_uid, oct(d.st_mode)],
        (f.st_uid, f.st_gid, f.st_mode & 0o7777, d.st_uid, d.st_mode & 0o7777) == (0, uid, 0o440, 0, 0o755))
    mine, theirs = (as_account(u, f"cat {list_file(ACB)}") for u in (ACB, ACC))
    say("its own account reads it, and no other", [mine, theirs], mine[0] == 0 and '"version":1' in mine[1] and theirs[0] != 0
        and '"version"' not in theirs[1])
    for what, cmd in [("write", f"echo x >> {list_file(ACB)}"), ("remove", f"rm -f {list_file(ACB)}"),
                      ("open up", f"chmod 666 {list_file(ACB)}"), ("put one beside", f"echo x > {LIST_DIR}/x")]:
        got = as_account(ACB, cmd)
        say(f"its account cannot {what}", got, got[0] != 0)
    ok, reply, _ = signout(ACC)
    out = lists()
    say("a sign-out: the file gone and the administrator told, before the answer", [reply, out], ok and not os.path.exists(list_file(ACC))
        and out[ACA]["rows"][ACC]["signed_in"] is False and out[ACA]["rows"][ACB]["signed_in"] is True)
    say("and nobody else's file written", rewritten(now, out), ACB not in rewritten(now, out))
    account_in(ACC)
    back = lists()
    say("a sign-in: its own again", back, list(back[ACC]["rows"]) == [ACC] and back[ACA]["rows"][ACC]["signed_in"] is True)


def ac2(say):
    """Each person changes their own account."""
    before = lists()
    records = {u: list_record(u) for u in (ACA, ACC)}
    log = len(ops_log())
    revision = before[ACB]["rows"][ACB]["revision"]
    keyboard = {"layout": "ch", "variant": "fr"}
    change = account_call("Change", revision=revision, display_name="Ben M\u00fcller", language="de_CH.UTF-8", keyboard=keyboard)
    r = asks(ACB, change)
    after = lists()
    row = (r["file"].get("accounts") or [{}])[0]
    say("done, and the file says so at the reply", r, r["reply"] == {"parameters": {"revision": revision + 1}} and r["seconds"] < 3
        and [row.get(k) for k in ("revision", "display_name", "language", "keyboard")] == [revision + 1, "Ben M\u00fcller", "de_CH.UTF-8", keyboard])
    say("the administrator's file too, without the language", after[ACA]["rows"].get(ACB), after[ACA]["rows"][ACB]["revision"] == revision + 1
        and after[ACA]["rows"][ACB]["display_name"] == "Ben M\u00fcller" and "language" not in after[ACA]["rows"][ACB])
    say("and nobody else's was written", rewritten(before, after), sorted(rewritten(before, after)) == [ACA, ACB])
    uid = S["users"][ACB]["uid"]
    with open(f"/run/rouge/keyboard/{uid}.json") as f:
        kept = [json.load(f), pwd.getpwnam(ACB).pw_gecos, fe("status", ACB)[1]["real_name"]]
    say("the desktop's keyboard, the system's name and the record", kept, kept == [keyboard, "Ben M\u00fcller", "Ben M\u00fcller"])
    say("the others' records are as they were", list(records), {u: list_record(u) for u in (ACA, ACC)} == records)
    again = asks(ACB, change)
    say("the same press again: changed since", again, again["reply"] == refusal("changed"))
    # The revision says which state was seen, never whose account it is.
    theirs = after[ACC]["rows"][ACC]["revision"]
    named = asks(ACB, account_call("Change", revision=theirs, account=after[ACC]["rows"][ACC]["account"], display_name="X"))
    say("no call names another account", named, named["reply"] == {"error": CALLS + "BadRequest", "parameters": {}})
    bad = asks(ACB, account_call("Change", revision=revision + 1, display_name="a:b"))
    say("a value that cannot be", bad, bad["reply"] == refusal("value", field="display_name"))
    same = asks(ACB, account_call("Change", revision=revision + 1, language="de_CH.UTF-8"))
    say("what is so already", same, same["reply"] == {"parameters": {"revision": revision + 1}})
    end = asks(ACB, account_call("Change", revision=revision + 1, language="", keyboard={"layout": "", "variant": ""}))
    row = (end["file"].get("accounts") or [{}])[0]
    say("the computer's again", end, end["reply"] == {"parameters": {"revision": revision + 2}} and "language" not in row and "keyboard" not in row
        and not os.path.exists(f"/run/rouge/keyboard/{uid}.json"))
    # The longest call, and one byte more.
    room = 8192 - len(account_call("Change", revision=revision + 2).encode())
    fits, over = (asks(ACB, account_call("Change", revision=revision + 2) + " " * n) for n in (room, room + 1))
    say("8192 bytes and no more", [fits["reply"], over["reply"]], fits["reply"] == {"parameters": {"revision": revision + 2}}
        and over["reply"] == {"error": CALLS + "BadRequest", "parameters": {}})
    told = changes_logged(log)
    say("the service's log has the two changes and nothing of the calls that changed nothing", told, told == (2, [(ACB, True, None)] * 2))
    # The privacy answers (T2945): one at a time, in their own row alone.
    revision = revision + 2
    row = own_row(ACB)
    say("an account that root made has no answer and no setup due", row, "privacy" not in row and "personal_setup" not in row)
    place = {"city": 1000001, "name": "Testville", "latitude": 47.3744, "longitude": 8.541}
    r = asks(ACB, account_call("Change", revision=revision, privacy={"usage": True, "place": place}))
    one = asks(ACB, account_call("Change", revision=revision + 1, privacy={"errors": False}))
    row = (one["file"].get("accounts") or [{}])[0]
    say("one answer changes without the others, and the place is kept rounded", [r["reply"], row.get("privacy")],
        row.get("privacy") == {"usage": True, "errors": False, "place": {**place, "latitude": 47.37, "longitude": 8.54}})
    say("and is told among the events", row.get("event_counts"),
        [c["count"] for c in row.get("event_counts", []) if c["what"] == "privacy_changed"] == [2])
    others = [list_read(ACA)["rows"][ACB], list_read(ACC)["rows"]]
    say("nobody else is told them", others, "privacy" not in others[0] and ACB not in others[1])
    on = asks(ACB, account_call("Change", revision=revision + 2, privacy={"location": True}))
    row = (on["file"].get("accounts") or [{}])[0]
    say("location on takes the place away", row.get("privacy"), row.get("privacy") == {"location": True, "usage": True, "errors": False})
    for what, more, field in (("a city with location on", {"privacy": {"place": place}}, "place"),
                              ("asking for the setup", {"personal_setup": "due"}, "personal_setup")):
        r = asks(ACB, account_call("Change", revision=revision + 3, **more))
        say(f"{what} is refused", r["reply"], r["reply"] == refusal("value", field=field))


def ac3(say):
    """A right given and taken, and a record that cannot be read."""
    # Without what the call needs.
    add = account_call("Add")
    first = lists()
    refused = asks(ACC, add)
    ok, reply, _ = fe("admin", ACC, "on")
    given = lists()
    say("the right given: everybody in the file, before the answer", [reply, given[ACC]["all"]], ok and len(given[ACC]["rows"]) == 3
        and given[ACA]["rows"][ACC]["administrator"] is True)
    say("and only the administrators' files written", rewritten(first, given), sorted(rewritten(first, given)) == sorted([ACA, ACC]))
    read = asks(ACC, add)
    say("an administrator's call is read for an administrator, and refused to anybody else", [refused["reply"], read["reply"]],
        refused["reply"] == refusal("not_allowed") and read["reply"] == {"error": CALLS + "BadRequest", "parameters": {}})
    ok, reply, _ = fe("admin", ACC, "off")
    taken = lists()
    say("the right taken: its own row alone, before the answer", [reply, taken[ACC]["all"]], ok and list(taken[ACC]["rows"]) == [ACC])
    say("with the other rows' revisions as they were", taken[ACA]["all"], all(taken[ACA]["rows"][u]["revision"] == first[ACA]["rows"][u]["revision"]
        for u in (ACA, ACB)))
    record, whole = f"{AREA}/users/{ACC}.json", list_record(ACC)
    # Its own programs, running already: while the record cannot be read, the
    # system does not know the name, and starts no new one.
    revision, go, programs = list_generation(ACC), {}, {}
    for when in ("unreadable", "again"):
        go[when] = f"{AG}/account-go-{when}"
        call = account_call("Change", revision=revision, display_name=f"Cat {when}")
        programs[when] = subprocess.Popen(as_program(ACC, "when", go[when], call), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True)
        say(f"a program of its own waits ({when})", when, programs[when].stdout.readline() == "waiting\n")

    def goes(when):
        open(go[when], "w").close()
        out, _ = programs[when].communicate(timeout=60)
        return json.loads(out.strip().splitlines()[-1])
    try:
        with open(record, "w") as f:
            f.write("{")
        partial = list_until(ACA, lambda r: r["all"].get("complete") is False)
        now = lists()
        say("a record that cannot be read: the administrator is told", partial["all"], partial["all"].get("complete") is False
            and ACC not in partial["rows"])
        say("its own account has no file, and nobody else's was written", now, not os.path.exists(list_file(ACC))
            and now[ACB] == taken[ACB] and now[ACB]["all"]["complete"] is True)
        # Another's change: the records are served to the system without it.
        other = asks(ACA, account_call("Change", revision=now[ACA]["rows"][ACA]["revision"], display_name="Ann Meanwhile"))
        refused = goes("unreadable")
        say("its own program is refused, and an administrator's change goes on", [other, refused], changed(other["reply"])
            and refused["reply"] == refusal("not_allowed"))
    finally:
        with open(record, "wb") as f:
            f.write(whole)
    again = list_until(ACA, lambda r: r["all"].get("complete") is True)
    own = list_until(ACC, lambda r: ACC in r["rows"])
    say("readable again", [again["all"], own["all"]], list(again["rows"]) == [ACA, ACB, ACC] and list(own["rows"]) == [ACC]
        and all(again["rows"][u] == taken[ACA]["rows"][u] for u in (ACB, ACC)))
    # With no request in between that would serve the records again.
    done = goes("again")
    say("and its program may change it at once", done, done["reply"] == {"parameters": {"revision": revision + 1}}
        and (done["file"].get("accounts") or [{}])[0].get("display_name") == "Cat again")


def ac4(say):
    """Only a person's own programs, outside a sandbox."""
    def journal(since):
        return [l for l in sh(["sh", "-c", f"journalctl --sync; journalctl -b -u rouge-accounts -o cat --no-pager --since=@{int(since)}"])[1].splitlines()
                if "caller refused" in l]

    revision = list_read(ACB)["rows"][ACB]["revision"]
    change = account_call("Change", revision=revision, display_name="Not This")
    caller = ["/usr/bin/python3", "-I", f"{AG}/account-caller.py", "ask", change]
    t0 = time.time()
    app = asks(ACB, change, "boxed")
    # Refused by the account service itself: to os/peer it is a caller it knows.
    say("an app that was given the socket", [app, journal(t0)], app["reply"] == refusal("not_allowed") and not journal(t0))
    uid = str(S["users"][ACB]["uid"])
    for what, cmd in [("root", caller), ("a service of the system", ["systemd-run", "-q", "--wait", "-P", "-p", "DynamicUser=yes", *caller]),
                      ("a unit of the system that runs as the person", ["systemd-run", "-q", "--wait", "-P", "-p", f"User={uid}", *caller])]:
        rc, out = sh(cmd)
        say(what, [rc, out[-600:]], rc == 0 and json.loads(out.strip().splitlines()[-1])["reply"] == refusal("not_allowed"))
    ok = asks(ACB, account_call("Change", revision=revision))
    say("the person's own program is answered, and nothing had changed", ok, ok["reply"] == {"parameters": {"revision": revision}})


def held_change(say, user, what, step, name):
    """A change of `user`, as `held_call` holds a call. Also the revision that
    it was asked at."""
    revision = list_read(user)["rows"][user]["revision"]
    return revision, held_call(say, user, what, step, account_call("Change", revision=revision, display_name=name))


def held_call(say, user, what, step, call, by=None):
    """`call` of `by`, else of `user`, stopped at `step` of `what` of `user`'s
    account: it goes on, in a thread. Returns what to end it with, which gives its
    result. `call` can be what makes the call, too."""
    with open(PAUSE, "w") as f:
        f.write(f"{what} {user} {step}")
    out = {}
    t = threading.Thread(target=lambda: out.update(call() if callable(call) else asks(by or user, call)))
    t.start()
    end = time.time() + 30
    while not os.path.exists(PAUSED) and time.time() < end:
        time.sleep(0.05)
    say(f"stopped at step {step} of {what}", os.path.exists(PAUSED), os.path.exists(PAUSED))

    def finish():
        with contextlib.suppress(OSError):
            os.unlink(PAUSED)
        t.join(120)
        return out
    return finish


def service_killed():
    old = service_pid()
    sh(["systemctl", "kill", "-s", "KILL", "rouge-accounts.service"])
    end = time.time() + 90
    while (service_pid() in (old, "0", "") or not fe("ping")[0]) and time.time() < end:
        time.sleep(0.2)


def ac5(say):
    """The file comes before the reply, whatever happens between the two."""
    revision, finish = held_change(say, ACB, "change", 1, "Ben Before")
    row = list_read(ACB)["rows"].get(ACB, {})
    say("the file is new before the reply", row, (row.get("revision"), row.get("display_name")) == (revision + 1, "Ben Before"))
    service_killed()
    got = finish()
    say("the service killed between the two: no reply", got, got.get("reply") == {"closed": ""})
    row = list_until(ACB, lambda r: ACB in r["rows"])["rows"].get(ACB, {})
    say("and the next one's file says that it was done", row, (row.get("revision"), row.get("display_name")) == (revision + 1, "Ben Before"))

    # With the intent written and the record not, and with the record written
    # and the file not.
    for step, written, name in ((1, 0, "Ben Half"), (3, 1, "Ben Between")):
        t0 = time.time_ns()
        revision, finish = held_change(say, ACB, "update", step, name)
        row, generation = list_read(ACB)["rows"].get(ACB, {}), list_generation(ACB)
        say(f"at step {step}: the record is {'new' if written else 'old'}, and the file the old one", [generation, row],
            generation == revision + written and row.get("revision") == revision)
        service_killed()
        got = finish()
        note(t0, op="change", user=ACB, what=f"held at step {step} of the update, then killed")
        row = list_until(ACB, lambda r: ACB in r["rows"])["rows"].get(ACB, {})
        say(f"killed at step {step}: no reply, and the next one's file has the change", [got, row], got.get("reply") == {"closed": ""}
            and (row.get("revision"), row.get("display_name")) == (revision + 1, name))

    # Somebody else's turn, for longer than a caller waits.
    t0 = time.time_ns()
    with condition("beside another request of the same account"):
        with open(PAUSE, "w") as f:
            f.write(f"update {ACB} 1")
        t = threading.Thread(target=lambda: fe("update", ACB, "--real-name", "Ben Root"))
        t.start()
        end = time.time() + 30
        while not os.path.exists(PAUSED) and time.time() < end:
            time.sleep(0.05)
        log = len(ops_log())
        busy = asks(ACB, account_call("Change", revision=revision + 1, display_name="Ben Waits"))
        told = changes_logged(log)
        with contextlib.suppress(OSError):
            os.unlink(PAUSED)
        t.join(60)
    note(t0, op="update", user=ACB, what="held by the test")
    row = list_read(ACB)["rows"].get(ACB, {})
    say("busy after 10 s, and nothing of it done or logged", [busy, row, told], busy["reply"] == refusal("busy")
        and 9.5 <= busy["seconds"] <= 13 and row.get("display_name") == "Ben Root" and told == (0, []))

    # A folder where the new file would be made.
    revision, uid = row["revision"], S["users"][ACB]["uid"]
    os.mkdir(f"{LIST_DIR}/{uid}.new")
    try:
        got = asks(ACB, account_call("Change", revision=revision, display_name="Ben Unseen"))
        say("the new file cannot be written: not known, and no old file", got, got["reply"] == {"error": CALLS + "NotKnown", "parameters": {}}
            and got["file"] == {"no file": 2})
        theirs = list_read(ACA)["rows"].get(ACB, {})
        say("the administrator's is written", theirs, theirs.get("display_name") == "Ben Unseen")
    finally:
        os.rmdir(f"{LIST_DIR}/{uid}.new")
    again = asks(ACB, account_call("Change", revision=revision + 1, display_name="Ben Unseen"))
    row = {r["name"]: r for r in again["file"].get("accounts", [])}.get(ACB, {})
    say("written once it can be, before the next reply", again, again["reply"] == {"parameters": {"revision": revision + 1}}
        and (row.get("revision"), row.get("display_name")) == (revision + 1, "Ben Unseen"))

    sh(["systemctl", "stop", "rouge-accounts.service"], timeout=300)
    say("the service stopped: no file at all", os.path.exists(LIST_DIR) and os.listdir(LIST_DIR), not os.path.exists(LIST_DIR))
    sh(["systemctl", "start", "rouge-accounts.service"], timeout=300)
    for user in (ACA, ACB, ACC):
        account_in(user)
    now = lists()
    say("started: everybody's again", now, all(user in now[user]["rows"] for user in now) and len(now[ACA]["rows"]) == 3)


def ac6(say):
    """One person's flood."""
    p = subprocess.Popen(as_program(ACB, "flood"), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True)
    try:
        fifth = json.loads(p.stdout.readline())
        say("a fifth connection of one person is closed without a word", fifth, fifth == {"fifth": {"closed": ""}})
        during = [asks(ACA, account_call("Change", revision=list_read(ACA)["rows"][ACA]["revision"], display_name=f"Ann {n}")) for n in range(4)]
        made = json.loads(p.stdout.readline())
        say("another person is answered meanwhile", [during, made], all(changed(r["reply"]) and r["seconds"] < 3 for r in during)
            and made["made"] > 500)
        changing = json.loads(p.stdout.readline())
        first = list_generation(ACB)
        during = [asks(ACA, account_call("Change", revision=list_read(ACA)["rows"][ACA]["revision"], display_name=f"Ann {n}")) for n in range(4, 8)]
        # Each change is one revision.
        theirs = {"changes made meanwhile": list_generation(ACB) - first}
        say("and while they change their own account without a pause", [changing, theirs, during], all(changed(r["reply"]) and r["seconds"] < 3
            for r in during) and theirs["changes made meanwhile"] >= 4 and p.poll() is None)
        with condition("beside another request of the same account"):
            ok, reply, secs = signout(ACB)
        say("they are signed out like anybody else", [reply, secs], ok and secs < 10 and not os.path.exists(list_file(ACB)))
    finally:
        p.kill()
        p.wait(30)
    account_in(ACB)
    back = asks(ACB, account_call("Change", revision=list_read(ACB)["rows"][ACB]["revision"], display_name="Ben"))
    say("and are answered again after", back, changed(back["reply"]))


def base64_of(text):
    return base64.b64encode(text.encode()).decode()


def tries_asked(user):
    """The wrong passwords counted of what `user`'s own programs asked, and
    those of the two screens."""
    def count(folder):
        try:
            with open(f"{AREA}/{folder}/{user}.json") as f:
                return json.load(f)["wrong"]
        except FileNotFoundError:
            return 0
    return [count("tries-asked"), count("tries")]


def two_wrong_tries(user):
    """Counted on the screens and of what `user`'s own programs asked, as the
    service finds them at its next start."""
    with open("/proc/sys/kernel/random/boot_id") as f:
        count = {"wrong": 2, "boot": f.read().strip(), "at": 1}
    for folder in ("tries-asked", "tries"):
        os.makedirs(f"{AREA}/{folder}", mode=0o700, exist_ok=True)
        with open(f"{AREA}/{folder}/{user}.json", "w") as f:
            json.dump(count, f)


def ac7(say):
    """One's own password."""
    def call(old, new, revision=None):
        revision = list_read(ACB)["rows"][ACB]["revision"] if revision is None else revision
        return account_call("SetPassword", revision=revision, password=base64_of(old), new_password=base64_of(new))

    def opens(password):
        """Whether it signs the account in, which is signed out before."""
        signout(ACB)
        return _try(ACB, password)[0]

    first, second, third = S["users"][ACB]["pw"], new_password(ACB), new_password(ACB)
    before, log, revision = lists(), len(ops_log()), list_generation(ACB)
    records = {u: list_record(u) for u in (ACA, ACC)}
    old = asks(ACB, call("not it", second, revision - 1))
    say("an old press: changed since, and no try of theirs", [old, tries_asked(ACB)], old["reply"] == refusal("changed") and tries_asked(ACB) == [0, 0])
    # Their own does in its place: AC16.
    key = asks(ACB, call(NO_KEY, second))
    say("a recovery key that is not theirs is wrong, and is not counted", [key, tries_asked(ACB)], key["reply"] == refusal("wrong", seconds=0)
        and tries_asked(ACB) == [0, 0])
    got = [asks(ACB, call("not it", second)) for _ in range(3)]
    say("three tries are free, and the third says how long the next waits", got, [r["reply"] for r in got] == [refusal("wrong", seconds=s)
        for s in (0, 0, 60)])
    early = asks(ACB, call(first, second))
    wait = early["reply"].get("parameters", {}).get("seconds", 0)
    say("the right one is then too early", early, 1 <= wait <= 60 and early["reply"] == refusal("early", seconds=wait))
    say("the screens' count is another", tries_asked(ACB), tries_asked(ACB) == [3, 0])
    say("nothing was changed, and none of these is a change in the log", changes_logged(log, "set-password"), list_generation(ACB) == revision
        and changes_logged(log, "set-password") == (0, []))
    # Root's request, which does not wait: the way on for this test too.
    ok, reply, _ = fe("passwd", ACB, env={"PASSWORD": first, "NEWPASSWORD": first})
    say("a new password sets the count back", [reply, tries_asked(ACB)], ok and tries_asked(ACB) == [0, 0])

    before, log, revision = lists(), len(ops_log()), list_generation(ACB)
    one = asks(ACB, call("not it", second))
    # The same text to a parser of JSON: their name's first letters.
    unread = asks(ACB, call(first, second).replace('"YWNi', '"\\u0059WNi'))
    say("a call with a backslash is not read", unread, unread["reply"] == {"error": CALLS + "BadRequest", "parameters": {}})
    form = asks(ACB, call(first, NO_KEY))
    say("a new password in a recovery key's form", form, form["reply"] == refusal("value", field="new_password"))
    r = asks(ACB, call(first, second))
    after = lists()
    row = (r["file"].get("accounts") or [{}])[0]
    say("set, and the file says so at the reply", [one, r], one["reply"] == refusal("wrong", seconds=0)
        and r["reply"] == {"parameters": {"revision": revision + 1}} and row.get("revision") == revision + 1)
    say("the count set back, the administrator's file written, and nobody else's", [tries_asked(ACB), rewritten(before, after)],
        tries_asked(ACB) == [0, 0] and sorted(rewritten(before, after)) == [ACA, ACB] and {u: list_record(u) for u in (ACA, ACC)} == records)
    say("one change in the log", changes_logged(log, "set-password"), changes_logged(log, "set-password") == (1, [(ACB, True, None)]))
    S["users"][ACB].update(pw=second, alt=[])
    got = [opens(first), opens(second)]
    say("the new password signs in, and the old one does not", got, got == [False, True])

    # Before the step that decides (spec 26 section 6.1), and after.
    for step, done in ((3, False), (4, True)):
        account_in(ACB)
        t0, revision = time.time_ns(), list_generation(ACB)
        old, new = S["users"][ACB]["pw"], third if done else new_password(ACB)
        finish = held_call(say, ACB, "passwd", step, call(old, new))
        two_wrong_tries(ACB)
        service_killed()
        got = finish()
        note(t0, op="set-password", user=ACB, what=f"held at step {step}, then killed")
        row = list_until(ACB, lambda r: ACB in r["rows"])["rows"].get(ACB, {})
        say(f"killed at step {step}: no reply, and the next one's file says {'the change' if done else 'no change'}", [got, row],
            got.get("reply") == {"closed": ""} and row.get("revision") == revision + done == list_generation(ACB))
        say(f"and both counts are {'set back' if done else 'as they were'}", tries_asked(ACB), tries_asked(ACB) == ([0, 0] if done else [2, 2]))
        S["users"][ACB].update(pw=new if done else old, alt=[])
        got = [opens(old), opens(new)]
        say(f"and the {'new' if done else 'old'} password alone signs in", got, got == [not done, done])
    account_in(ACB)


def left_of(user, uid):
    """What there is of an account: nothing, once it is removed."""
    paths = [f"{AREA}/{kind}/{user}.json" for kind in ("users", "intents", "tries", "tries-asked", "notes", "events")] + [f"/run/rouge/notices/{uid}.json",
             f"{IMAGES}/{user}.home", f"{LIST_DIR}/{uid}.json", f"/run/rouge-session/{user}.leaving"]
    return [p for p in paths if os.path.exists(p)] + [f"open {user}"] * is_open(user) \
        + [f"named {user}"] * (sh(["getent", "passwd", user])[0] == 0)


def ac8(say):
    """One's own account removed."""
    def call(user, password=None, revision=None):
        return account_call("RemoveOwn", revision=list_generation(user) if revision is None else revision,
                            password=base64_of(password or S["users"][user]["pw"]))

    def screen_runs():
        return int(sh(["sh", "-c", f"journalctl --sync; journalctl -b -u rouge-screen@{ACC} -o cat --no-pager | grep -c ^Starting"])[1].split()[-1])

    def one_left():
        return list_until(ACA, lambda r: ACC not in r["rows"])["rows"]

    begun = {"parameters": {}}
    last = asks(ACA, call(ACA, "not it"))
    say("the last administrator is refused, and it is no try", [last, tries_asked(ACA)], last["reply"] == refusal("last_administrator")
        and tries_asked(ACA) == [0, 0])
    log, uid = len(ops_log()), S["users"][ACC]["uid"]
    old, wrong = asks(ACC, call(ACC, "not it", list_generation(ACC) + 1)), asks(ACC, call(ACC, "not it"))
    say("an old press, and a wrong password", [old, wrong, tries_asked(ACC)], old["reply"] == refusal("changed")
        and wrong["reply"] == refusal("wrong", seconds=0) and tries_asked(ACC) == [1, 0])
    # Asked, and the program gone before its password was looked at.
    t0 = time.time_ns()
    finish = held_call(say, ACC, "check", 1, call(ACC))
    pids = [int(p) for p in sh(["pgrep", "-u", str(uid), "-f", "account-caller.py"])[1].split()]
    for pid in pids:
        os.kill(pid, signal.SIGKILL)
    got = finish()
    note(t0, op="check", user=ACC, what="held by the test")
    time.sleep(2)
    say("nobody there to be told: nothing removed", [pids, got], bool(pids) and is_open(ACC) and list_read(ACC)["rows"].get(ACC) is not None)
    say("and nothing of a removal in the log", changes_logged(log, "remove-own"), changes_logged(log, "remove-own") == (0, []))

    # Asked beside a new password that is being set: before their record has it,
    # and after, while no reader's file does.
    for step in (4, 7):
        t0, revision, new = time.time_ns(), list_generation(ACC), new_password(ACC)
        beside = call(ACC)
        finish = held_call(say, ACC, "passwd", step, account_call("SetPassword", revision=revision,
            password=base64_of(S["users"][ACC]["pw"]), new_password=base64_of(new)))
        got = {}
        t = threading.Thread(target=lambda: got.update(asks(ACC, beside)))
        t.start()
        t.join(3)
        waits = t.is_alive()
        first = finish()
        t.join(60)
        S["users"][ACC].update(pw=new, alt=[])
        for op in ("set-password", "check"):
            note(t0, op=op, user=ACC, what="held by the test")
        row = (got.get("file", {}).get("accounts") or [{}])[0]
        say(f"asked at step {step} of a new password: changed, no try, and by then the file says so", [waits, first, got, tries_asked(ACC)], waits
            and first["reply"] == {"parameters": {"revision": revision + 1}} and got["reply"] == refusal("changed")
            and row.get("revision") == revision + 1 and tries_asked(ACC) == [0, 0])

    # Signed out, and nothing of the account gone yet.
    write_note = as_account(ACC, "echo kept > /home/$(id -un)/files/kept")
    runs, t0 = screen_runs(), time.time_ns()
    finish = held_call(say, ACC, "signout-space", 1, call(ACC))
    held = [os.path.exists(f"/run/rouge-session/{ACC}.leaving"), screen_runs() - runs]
    say("before the folder closes the sign-in screen was asked to come, for a person who leaves", held, held == [True, 1])
    service_killed()
    got = finish()
    note(t0, op="remove-own", user=ACC, what="held in its sign-out, then killed")
    say("they were told as it began", got, got.get("reply") == begun and got["seconds"] < 6)
    signout(ACC)
    account_in(ACC)
    kept = as_account(ACC, "cat /home/$(id -un)/files/kept")
    say("killed before the removal is written down: the account is whole", [write_note, kept, list_read(ACC)["all"]], write_note[0] == 0
        and kept == (0, "kept\n") and list(list_read(ACC)["rows"]) == [ACC])

    t0 = time.time_ns()
    finish = held_call(say, ACC, "wipe", 1, call(ACC))
    two_wrong_tries(ACC)
    os.makedirs(f"{AREA}/notes", mode=0o700, exist_ok=True)
    with open(f"{AREA}/notes/{ACC}.json", "w") as f:
        json.dump({"unsaved": True}, f)
    service_killed()
    got = finish()
    note(t0, op="remove-own", user=ACC, what="held at step 1 of the wipe, then killed")
    rest = one_left()
    say("killed after: the next service has removed it", [got, left_of(ACC, uid), list(rest)], got.get("reply") == begun
        and left_of(ACC, uid) == [] and list(rest) == [ACA, ACB])

    # From start to end, with the recovery key and beside a person who stays.
    # An administrator this time, which leaves one.
    new = new_space_user(ACC) and fe("admin", ACC, "on")[0]
    account_in(ACA)
    account_in(ACB)
    account_in(ACC)
    uid, log, ben, two = S["users"][ACC]["uid"], len(ops_log()), list_read(ACB), list_read(ACA)["rows"][ACA]["may"]
    done = asks(ACC, call(ACC, S["users"][ACC]["rk"]))
    rest = one_left()
    end = time.time() + 30
    while not changes_logged(log, "remove-own")[1] and time.time() < end:
        time.sleep(0.2)
    say("removed", [new, done, left_of(ACC, uid), list(rest)], new and done["reply"] == begun and left_of(ACC, uid) == [] and list(rest) == [ACA, ACB])
    say("of two administrators, the one who stays may not be removed any more", [two, rest[ACA]["may"]],
        [two, rest[ACA]["may"]] == [OF_TWO, OF_THE_LAST])
    say("one removal in the log", changes_logged(log, "remove-own"), changes_logged(log, "remove-own") == (1, [(ACC, True, None)]))
    say("nobody else signed out, or their file written", list_read(ACB), is_open(ACA) and is_open(ACB) and list_read(ACB) == ben)
    S["users"].pop(ACC)


def of_row(method, who, whom, password=None, **more):
    """A call of `who` about the account `whom`, as `who`'s own file has it now."""
    row = list_read(who)["rows"][whom]
    return account_call(method, **{"password": base64_of(password or S["users"][who]["pw"]), "account": row["account"],
                                   "revision": row["revision"], **more})


def third_person():
    """ACC, made again where a removal took it, no administrator, and signed in."""
    if ACC not in S["users"] and not new_space_user(ACC):
        raise RuntimeError(f"create {ACC}")
    fe("admin", ACC, "off")
    account_in(ACC)
    return S["users"][ACC]["uid"]


def beside(user, call):
    """`call` of `user`, asked while something else goes on: what to wait with,
    which gives its result."""
    out = {}
    t = threading.Thread(target=lambda: out.update(asks(user, call)))
    t.start()

    def finish(seconds=120):
        t.join(seconds)
        return dict(out)
    return finish


def ending_told(uid):
    """How often the desktop of `uid` was told that its session ends."""
    return int(sh(["sh", "-c", f"journalctl --sync; journalctl -b -u rouge-accounts-ending@{uid} -o cat --no-pager | grep -c ^Starting"])[1].split()[-1])


def desktop_place(uid):
    """A socket where the desktop of `uid` has its own, which nobody listens on: a
    person without one is not told of a session's end."""
    at = f"/run/user/{uid}/rouge-compositor"
    os.makedirs(at, exist_ok=True)
    with socket.socket(socket.AF_UNIX) as s:
        s.bind(f"{at}/session")


def ac9(say):
    """Another person's account removed by an administrator."""
    done = {"parameters": {}}
    uid = third_person()
    before = lists()

    # What is refused before the password is looked at.
    log = len(ops_log())
    for what, who, call, want in [
        ("their own account", ACA, of_row("Remove", ACA, ACA, "not it", signed_in=True), refusal("value", field="account")),
        ("an old press", ACA, of_row("Remove", ACA, ACC, "not it", signed_in=True, revision=before[ACA]["rows"][ACC]["revision"] + 1), refusal("changed")),
        ("a page that says they are signed out", ACA, of_row("Remove", ACA, ACC, "not it", signed_in=False), refusal("signed_in")),
        ("no administrator", ACB, of_row("Remove", ACA, ACC, "not it", signed_in=True), refusal("not_allowed")),
    ]:
        got = asks(who, call)
        say(f"{what}: refused, and it is no try", [got["reply"], tries_asked(who)], got["reply"] == want and tries_asked(who) == [0, 0])
    wrong = asks(ACA, of_row("Remove", ACA, ACC, "not it", signed_in=True))
    say("a wrong password is counted for who asks", [wrong["reply"], tries_asked(ACA), tries_asked(ACC)],
        wrong["reply"] == refusal("wrong", seconds=0) and tries_asked(ACA) == [1, 0] and tries_asked(ACC) == [0, 0])
    say("nothing removed, and nothing of a removal in the log", [lists(), changes_logged(log, "remove")], lists() == before and is_open(ACC)
        and changes_logged(log, "remove") == (0, []))

    # Signed out when the page was read, and back by the time it is done.
    signout(ACC)
    t0 = time.time_ns()
    finish = held_call(say, ACA, "check", 1, of_row("Remove", ACA, ACC, signed_in=False))
    ok, reply, _ = fe("signin", ACC, env={"PASSWORD": S["users"][ACC]["pw"]})
    got = finish()
    note(t0, op="check", user=ACA, what="held by the test")
    say("somebody who signed in since is not removed", [ok, reply, got["reply"]], ok and got["reply"] == refusal("signed_in") and is_open(ACC))

    def one_left():
        return list_until(ACA, lambda r: ACA in r["rows"] and ACC not in r["rows"])["rows"]

    # Killed once they are signed out, with nothing written down of the removal.
    t0, old = time.time_ns(), of_row("Remove", ACA, ACC, signed_in=True)
    finish = held_call(say, ACC, "wipe", 0, old, by=ACA)
    service_killed()
    got = finish()
    note(t0, op="remove", user=ACC, what="held after the sign-out, then killed")
    row = list_until(ACA, lambda r: ACC in r["rows"])["rows"].get(ACC, {})
    say("killed after the sign-out: no reply, and the account is whole and signed out", [got.get("reply"), row], got.get("reply") == {"closed": ""}
        and row.get("signed_in") is False and row.get("revision") == json.loads(old)["parameters"]["revision"] and not is_open(ACC))

    # Signed out, as the page says; and the name made again: what the page had
    # is another account.
    got = asks(ACA, of_row("Remove", ACA, ACC, signed_in=False))
    say("somebody who is signed out is removed", [got["reply"], left_of(ACC, uid)], got["reply"] == done and left_of(ACC, uid) == [])
    S["users"].pop(ACC)
    uid = third_person()
    got = asks(ACA, old)
    say("a name that was made again is another account", [got["reply"], tries_asked(ACA)], got["reply"] == refusal("changed") and is_open(ACC))

    # Killed with the removal written down.
    t0 = time.time_ns()
    finish = held_call(say, ACC, "wipe", 1, of_row("Remove", ACA, ACC, signed_in=True), by=ACA)
    service_killed()
    got, rest = finish(), one_left()
    note(t0, op="remove", user=ACC, what="held at step 1 of the wipe, then killed")
    say("killed once it is written down: no reply, and the next service has removed it", [got.get("reply"), left_of(ACC, uid), list(rest)],
        got.get("reply") == {"closed": ""} and left_of(ACC, uid) == [] and list(rest) == [ACA, ACB])
    S["users"].pop(ACC)
    uid = third_person()

    # Begun, and then the program that asked is gone.
    desktop_place(uid)
    told, t0, log = ending_told(uid), time.time_ns(), len(ops_log())
    finish = held_call(say, ACC, "signout-space", 1, of_row("Remove", ACA, ACC, signed_in=True), by=ACA)
    held = [os.path.exists(f"/run/rouge-session/{ACC}.leaving"), ending_told(uid) - told, list_read(ACA)["rows"][ACC]["signed_in"]]
    own = asks(ACA, of_row("Remove", ACA, ACA, "not it", signed_in=True))
    say("their own account is refused without waiting for the removal", own, own["reply"] == refusal("value", field="account") and own["seconds"] < 2)
    pids = [int(p) for p in sh(["pgrep", "-u", str(S["users"][ACA]["uid"]), "-f", "account-caller.py"])[1].split()]
    for pid in pids:
        os.kill(pid, signal.SIGKILL)
    finish()
    rest = one_left()
    end = time.time() + 30
    while not changes_logged(log, "remove")[1] and time.time() < end:
        time.sleep(0.2)
    note(t0, op="remove", user=ACC, what="held by the test")
    say("their programs are told of the end first, as at a sign-out", held, held == [True, 1, True])
    say("the program that asked is gone: it is done whole all the same", [pids, left_of(ACC, uid), list(rest), changes_logged(log, "remove")],
        bool(pids) and left_of(ACC, uid) == [] and list(rest) == [ACA, ACB] and changes_logged(log, "remove") == (1, [(ACC, True, None)]))
    S["users"].pop(ACC)

    # From start to end.
    uid = third_person()
    ben, log = list_read(ACB), len(ops_log())
    got = asks(ACA, of_row("Remove", ACA, ACC, S["users"][ACA]["rk"], signed_in=True))
    rows = [r["name"] for r in got["file"].get("accounts", [])]
    say("removed, and the file says so at the reply", [got, left_of(ACC, uid)], got["reply"] == done and rows == [ACA, ACB]
        and left_of(ACC, uid) == [] and changes_logged(log, "remove") == (1, [(ACC, True, None)]))
    say("nobody else signed out, or their file written", list_read(ACB), is_open(ACA) and is_open(ACB) and list_read(ACB) == ben)
    S["users"].pop(ACC)


def sleep_times(user):
    """Whether the groups of `user`'s session have the right, and whether the idle
    guard, which asks for who is an administrator now, lets them set its times."""
    rc, out = sh(["systemd-run", "-M", f"{user}@", "--user", "--wait", "-q", "-P", "/usr/bin/sh", "-c", "id -nG; exec varlinkctl call "
                  "--json=short /run/rouge-idle-guard/socket com.rougeos.Sleep.GetTimes '{}'"])
    try:
        groups, said = out.strip().splitlines()[-2:]
        return ["wheel" in groups.split(), json.loads(said)["may_set"]]
    except (ValueError, KeyError):
        return [rc, out[-400:]]


def sleep_watch(user):
    """A program of `user` that watches the computer's sleep times. Returns what
    changes the time on battery, as root, and gives the message that the program
    then has: the time, and whether they may set it."""
    out = f"{AG}/account-sleep-watch"
    with open(out, "w") as f:
        subprocess.Popen(["systemd-run", "-M", f"{user}@", "--user", "--wait", "-q", "-P", "/usr/bin/varlinkctl", "call", "--more", "--timeout=infinity",
                          "--json=short", "/run/rouge-idle-guard/socket", "com.rougeos.Sleep.Watch", "{}"], stdin=subprocess.DEVNULL, stdout=f, stderr=f)

    def said():
        with open(out) as f:
            of = [json.loads(l) for l in f.read().splitlines() if l.startswith("{") and l.endswith("}")]
        return [[m.get("battery"), m.get("may_set")] for m in of]

    def told(battery=None):
        if battery is not None:
            sh(["varlinkctl", "call", "--json=short", "/run/rouge-idle-guard/socket", "com.rougeos.Sleep.SetTimes", json.dumps({"battery": battery})])
        end = time.time() + 15
        while time.time() < end and not (said() and battery in (None, said()[-1][0])):
            time.sleep(0.1)
        return (said() or [None])[-1]
    return told


def sleep_times_unanswered():
    """What the idle guard tells a program of ACA, an administrator, while the
    account service answers nobody, and root meanwhile: whether they may set its
    times, and the seconds each waited. It does not show that another person is
    answered meanwhile: every person's question needs the service that is stopped.
    That one question holds up nobody else's is a unit test of rouge-peer."""
    go = f"{AG}/account-go-times"
    call = "varlinkctl call --json=short /run/rouge-idle-guard/socket com.rougeos.Sleep.GetTimes '{}'"
    # Running already: nothing new starts for a person whom nobody knows.
    p = subprocess.Popen(["systemd-run", "-M", f"{ACA}@", "--user", "--wait", "-q", "-P", "/usr/bin/sh", "-c",
                          f"echo waiting; until [ -e {go} ]; do sleep 0.1; done; date +%s.%N; {call}; date +%s.%N"],
                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True)
    p.stdout.readline()
    pid = int(service_pid())
    os.kill(pid, signal.SIGSTOP)
    try:
        open(go, "w").close()
        time.sleep(1)
        t0 = time.time()
        root = json.loads(sh(["sh", "-c", call])[1])["may_set"]
        roots = round(time.time() - t0, 2)
        time.sleep(5)
    finally:
        os.kill(pid, signal.SIGCONT)
    out, _ = p.communicate(timeout=60)
    start, said, end = out.strip().splitlines()[-3:]
    return {"may": json.loads(said)["may_set"], "seconds": round(float(end) - float(start), 2), "root": root, "root's seconds": roots}


def ac10(say):
    """The right given and taken by an administrator, and two at once."""
    third_person()

    def right(who, whom, on, password=None):
        return of_row("SetAdministrator", who, whom, password, administrator=on)

    def administrators():
        return [u for u in (ACA, ACB, ACC) if u in S["users"] and json.loads(list_record(u))["admin"]]

    last = asks(ACA, right(ACA, ACA, False, "not it"))
    say("the last administrator keeps it, and it is no try", [last["reply"], tries_asked(ACA)], last["reply"] == refusal("last_administrator")
        and tries_asked(ACA) == [0, 0])
    before, log, times, watch = lists(), len(ops_log()), [sleep_times(ACC)], sleep_watch(ACC)
    told = [watch()]
    battery = (told[0] or [600])[0]
    given = asks(ACA, right(ACA, ACC, True))
    now = lists()
    times.append(sleep_times(ACC))
    revision = before[ACA]["rows"][ACC]["revision"] + 1
    say("given: the reply has the revision, and both files say so by then", [given, now[ACC]["all"]], given["reply"] == {"parameters": {"revision": revision}}
        and list(now[ACC]["rows"]) == [ACA, ACB, ACC] and sorted(rewritten(before, now)) == sorted([ACA, ACC])
        and [r["may"] for r in given["file"]["accounts"]] == [OF_TWO] + [OF_ANOTHER] * 2)
    again = asks(ACA, right(ACA, ACC, True))
    say("so already: nothing is changed", [again["reply"], changes_logged(log, "set-administrator")], again["reply"] == given["reply"]
        and changes_logged(log, "set-administrator") == (1, [(ACC, True, None)]))

    told.append(watch(battery + 1))

    # One of two takes their own.
    own = asks(ACC, right(ACC, ACC, False))
    told.append(watch(battery + 2))
    now = lists()
    times.append(sleep_times(ACC))
    say("one of two takes their own: the reply has the revision, and both files say so by then", [own, now[ACA]["all"]],
        own["reply"] == {"parameters": {"revision": revision + 1}} and [(r["name"], r["administrator"], r["may"]) for r in own["file"]["accounts"]]
        == [(ACC, False, OWN)] and now[ACA]["rows"][ACA]["may"] == OF_THE_LAST
        and now[ACA]["rows"][ACC]["administrator"] is False and administrators() == [ACA])
    say("a program that watches the sleep times all along hears of both, each at its next message", told, [t and t[1] for t in told] == [False, True, False]
        and [t and t[0] for t in told] == [battery, battery + 1, battery + 2])
    watch(battery)

    # Given again, and the service killed with that written down and not done.
    t0 = time.time_ns()
    finish = held_call(say, ACC, "update", 1, right(ACA, ACC, True), by=ACA)
    still = administrators()
    service_killed()
    got = finish()
    note(t0, op="set-administrator", user=ACC, what="held at step 1 of the update, then killed")
    row = list_until(ACA, lambda r: r["rows"].get(ACC, {}).get("administrator"))["rows"].get(ACC, {})
    theirs = list_until(ACC, lambda r: ACA in r["rows"])["rows"]
    times.append(sleep_times(ACC))
    say("killed as it is written down: no reply, and the next service has given it", [still, got.get("reply"), row, list(theirs), administrators()],
        still == [ACA] and got.get("reply") == {"closed": ""} and row.get("administrator") is True and row.get("revision") == revision + 2
        and list(theirs) == [ACA, ACB, ACC] and administrators() == [ACA, ACC])
    revision += 2

    # Both at each other, at once: the second is an administrator still when its
    # password is checked, and none once it is its turn.
    t0 = time.time_ns()
    finish = held_call(say, ACC, "check", 1, right(ACC, ACA, False))
    first = beside(ACA, right(ACA, ACC, False))
    waits = first(3) == {}
    second, first = finish(), first()
    for op, user in (("set-administrator", ACC), ("check", ACC), ("check", ACA)):
        note(t0, op=op, user=user, what="held by the test")
    say("two at each other: one is done, and the other is no administrator any more", [waits, first["reply"], second, administrators()], waits
        and first["reply"] == {"parameters": {"revision": revision + 1}} and second["reply"] == refusal("not_allowed") and administrators() == [ACA]
        and [r["name"] for r in second["file"]["accounts"]] == [ACC])

    # Taken counts from the moment it is written down, since it is finished
    # whatever comes: the second is refused at once. Their own file may lag, and
    # say until the first is done that they are one.
    asks(ACA, right(ACA, ACC, True))
    theirs, t0 = right(ACC, ACA, False), time.time_ns()
    finish = held_call(say, ACC, "update", 1, right(ACA, ACC, False), by=ACA)
    second, first = asks(ACC, theirs), finish()
    note(t0, op="set-administrator", user=ACC, what="held by the test")
    say("taken is taken once it is written down: the other is refused at once", [first["reply"], second["reply"], second["seconds"], administrators()],
        first["reply"] == {"parameters": {"revision": revision + 3}} and second["reply"] == refusal("not_allowed") and second["seconds"] < 2
        and administrators() == [ACA] and list(list_read(ACC)["rows"]) == [ACC])
    times.append(sleep_times(ACC))
    say("another service goes by the right of the moment, in one session", times, times == [[False, False], [False, True], [False, False], [False, True], [False, False]])
    unanswered, after = sleep_times_unanswered(), sleep_times(ACA)
    say("and where the account service does not answer it is no, after 2 s, and nobody else waits", [unanswered, after], unanswered["may"] is False
        and 1.9 <= unanswered["seconds"] < 4 and unanswered["root"] is True and unanswered["root's seconds"] < 1 and after[1] is True)

    # The one who takes a right is removed meanwhile.
    ok = asks(ACA, right(ACA, ACC, True))
    t0, log, uid = time.time_ns(), len(ops_log()), S["users"][ACC]["uid"]
    finish = held_call(say, ACC, "check", 1, right(ACC, ACA, False))
    removal = beside(ACA, of_row("Remove", ACA, ACC, signed_in=True))
    waits = removal(3) == {}
    second, first = finish(), removal()
    for op, user in (("remove", ACC), ("check", ACC), ("check", ACA)):
        note(t0, op=op, user=user, what="held by the test")
    S["users"].pop(ACC)
    # Their program waits for the removal, and ends with their session.
    say("removed by the one whose right they take: that is done, and nothing else", [ok["reply"], waits, first, second, left_of(ACC, uid)], waits
        and first["reply"] == {"parameters": {}} and left_of(ACC, uid) == [] and administrators() == [ACA]
        and str(second.get("reply")).startswith("no result: ") and changes_logged(log, "set-administrator") == (0, []))


def switch(seen_by, whom, on, **more):
    """The call that sets the app data switch of `whom`, as the file of `seen_by`
    has the account now."""
    row = list_read(seen_by)["rows"][whom]
    return account_call("SetAppDataChanges", **{"account": row["account"], "revision": row["revision"], "app_data_changes": on, **more})


def switches(rows):
    """Of each account in `rows`: whether its switch is on."""
    return {u: r.get("app_data_changes") for u, r in rows.items()}


SWITCH = "set-app-data-changes"


def ac11(say):
    """The app data switch, set by an administrator."""
    third_person()
    before, log = lists(), len(ops_log())
    say("off for everybody at first", [v["all"] for v in before.values()], all(on is False for v in before.values() for on in switches(v["rows"]).values()))

    own = asks(ACA, switch(ACA, ACA, True))
    now = lists()
    revision = before[ACA]["rows"][ACA]["revision"] + 1
    say("their own on: the reply has the revision, and their file says so by then", own, own["reply"] == {"parameters": {"revision": revision}}
        and [r["app_data_changes"] for r in own["file"]["accounts"]] == [True, False, False] and rewritten(before, now) == [ACA])

    revision, on = now[ACA]["rows"][ACC]["revision"] + 1, switch(ACA, ACC, True)
    got = asks(ACA, on)
    after = lists()
    theirs = after[ACC]["rows"][ACC]
    say("another's on: both files say so by the reply, and no third one is written", [got, theirs], got["reply"] == {"parameters": {"revision": revision}}
        and [r["app_data_changes"] for r in got["file"]["accounts"]] == [True, False, True] and theirs["app_data_changes"] is True
        and theirs["revision"] == revision and theirs["may"] == own_may(switch=True)
        and sorted(rewritten(now, after)) == sorted([ACA, ACC]))
    again = asks(ACA, on)
    say("on already: nothing is changed, whatever was seen", [again["reply"], changes_logged(log, SWITCH)], again["reply"] == got["reply"]
        and lists() == after and changes_logged(log, SWITCH) == (2, [(ACA, True, None), (ACC, True, None)]))

    # Off with what the page had before, and then the old press for on once more.
    off = asks(ACA, switch(ACA, ACC, False, revision=revision - 1))
    old = asks(ACA, on)
    say("off holds with an old revision, and the old press does not switch it on again", [off["reply"], old["reply"], switches(list_read(ACC)["rows"])],
        off["reply"] == {"parameters": {"revision": revision + 1}} and old["reply"] == refusal("changed") and switches(list_read(ACC)["rows"]) == {ACC: False})

    # Somebody who is signed out.
    signout(ACC)
    got = asks(ACA, switch(ACA, ACC, True))
    row = list_read(ACA)["rows"][ACC]
    account_in(ACC)
    say("somebody who is signed out: on, and their own file says so once they are back", [got["reply"], row, list_read(ACC)["all"]],
        got["reply"] == {"parameters": {"revision": revision + 2}} and [row["signed_in"], row["app_data_changes"]] == [False, True]
        and switches(list_read(ACC)["rows"]) == {ACC: True})

    # Killed with it written down and not done.
    t0 = time.time_ns()
    finish = held_call(say, ACC, "update", 1, switch(ACA, ACC, False), by=ACA)
    still = switches(list_read(ACC)["rows"])
    service_killed()
    got = finish()
    note(t0, op=SWITCH, user=ACC, what="held at step 1 of the update, then killed")
    row = list_until(ACC, lambda r: r["rows"].get(ACC, {}).get("app_data_changes") is False)["rows"].get(ACC, {})
    rest = switches(list_until(ACA, lambda r: len(r["rows"]) == 3)["rows"])
    say("killed as it is written down: no reply, the next service has done it, and the others are as they were", [still, got.get("reply"), row, rest],
        still == {ACC: True} and got.get("reply") == {"closed": ""} and row.get("app_data_changes") is False and row.get("revision") == revision + 3
        and rest == {ACA: True, ACB: False, ACC: False})


def ac12(say):
    """The app data switch, set by anybody else."""
    third_person()
    ok = [asks(ACA, switch(ACA, u, True))["reply"] for u in (ACA, ACB)]
    before, log = lists(), len(ops_log())
    say("on for the administrator and for an ordinary account", [ok, switches(before[ACA]["rows"])], switches(before[ACA]["rows"]) == {ACA: True, ACB: True, ACC: False})
    unknown = "0" * 36
    # Their own on is asked of an administrator at the desktop (T878), and what is so already stays.
    same = asks(ACB, switch(ACB, ACB, True))["reply"]
    say("no administrator: their own on, as it is, is done and stays", same, same == {"parameters": {"revision": before[ACB]["rows"][ACB]["revision"]}})
    for what, call in [("an administrator's off", switch(ACA, ACA, False)),
                       ("another's on", switch(ACA, ACC, True)), ("another's off, as it is", switch(ACA, ACC, False)),
                       ("one that there is not", switch(ACA, ACC, False, account=unknown))]:
        got = asks(ACB, call)
        say(f"no administrator: {what} is refused", got["reply"], got["reply"] == refusal("not_allowed"))
    boxed = asks(ACB, switch(ACB, ACB, False), how="boxed")
    say("their own off from a sandbox is refused", boxed["reply"], boxed["reply"] == refusal("not_allowed"))
    say("nothing changed, and nothing of it in the log", changes_logged(log, SWITCH), lists() == before and changes_logged(log, SWITCH) == (0, []))

    revision = before[ACB]["rows"][ACB]["revision"]
    off = asks(ACB, switch(ACB, ACB, False, revision=revision - 1))
    now = lists()
    rows = [(r["name"], r["app_data_changes"], r["may"]) for r in off["file"]["accounts"]]
    say("their own off is done, with an old revision too: both files say so by the reply", [off, now[ACA]["rows"][ACB]],
        off["reply"] == {"parameters": {"revision": revision + 1}} and rows == [(ACB, False, OWN)]
        and now[ACA]["rows"][ACB]["app_data_changes"] is False and sorted(rewritten(before, now)) == sorted([ACA, ACB]))
    back = asks(ACB, switch(ACB, ACB, True))
    say("and not on again, with no desktop to ask an administrator at", [back["reply"], switches(list_read(ACB)["rows"])], back["reply"] == refusal("not_allowed")
        and switches(list_read(ACB)["rows"]) == {ACB: False})

    # With the right, and from the moment it is written down that it is taken.
    asks(ACA, of_row("SetAdministrator", ACA, ACC, administrator=True))
    done = [asks(ACC, switch(ACC, u, True))["reply"] for u in (ACB, ACC)]
    given = switches(list_read(ACC)["rows"])
    call, t0 = switch(ACC, ACB, False), time.time_ns()
    finish = held_call(say, ACC, "update", 1, of_row("SetAdministrator", ACA, ACC, administrator=False), by=ACA)
    late = asks(ACC, call)
    taken = finish()
    note(t0, op="set-administrator", user=ACC, what="held by the test")
    row = list_read(ACC)["rows"]
    say("a second administrator sets another's and their own; once the right is taken no other's any more, at once",
        [done, given, late["reply"], late["seconds"], taken.get("reply"), row],
        all("error" not in r for r in done) and given == {ACA: True, ACB: True, ACC: True} and late["reply"] == refusal("not_allowed")
        and late["seconds"] < 2 and "error" not in taken.get("reply", {"error": ""}) and switches(list_read(ACB)["rows"]) == {ACB: True}
        and [(u, r["app_data_changes"], r["administrator"]) for u, r in row.items()] == [(ACC, True, False)])
    own = asks(ACC, switch(ACC, ACC, False))
    say("their own stays on without the right, and is theirs to switch off", [own["reply"], switches(list_read(ACC)["rows"])], "error" not in own["reply"]
        and switches(list_read(ACC)["rows"]) == {ACC: False})


@contextlib.contextmanager
def folder_record(user):
    """The copy of the account's record in the folder of `user`, who is signed in:
    its path, while the folder's top level is mounted a second time."""
    top = f"{AG}/account-top"
    os.makedirs(top, exist_ok=True)
    rc, out = sh(["mount", "--make-private", "-o", "subvolid=5", f"/dev/mapper/home-{user}", top])
    if rc:
        raise RuntimeError(f"mount the top level: {out}")
    try:
        yield f"{top}/rouge/record.json"
    finally:
        sh(["umount", top])


# What the area's copy of a record has alone.
IN_THE_AREA = {"appDataChanges", "devMode", "public", "copy", "wayIn", "grant", "privacy", "personalSetup"}


def ac13(say):
    """The app data switch is in none of the record's other copies."""
    third_person()
    asks(ACA, switch(ACA, ACC, True))
    # The copy in the folder is made anew at a sign-in.
    signout(ACC)
    account_in(ACC)
    record = json.loads(list_record(ACC))
    tokens = json.loads(sh(["cryptsetup", "luksDump", "--dump-json-metadata", f"{IMAGES}/{ACC}.home"])[1])["tokens"]
    header = [t["record"] for t in tokens.values() if t["type"] == "rouge-account"]
    with folder_record(ACC) as path:
        with open(path) as f:
            copy = json.load(f)
        say("on, by the record; the folder's copy and the header's are of the same revision and have no such field", [record, copy, header],
            record["appDataChanges"] is True and {k: v for k, v in record.items() if k not in IN_THE_AREA} == copy
            and [h["generation"] for h in header] == [record["generation"]] and not [k for k in IN_THE_AREA if f'"{k}"' in json.dumps(header)])
        # As somebody could who has the disk in another computer.
        with open(path, "w") as f:
            json.dump({**copy, "appDataChanges": True, "realName": "Cat Copy"}, f)

    def lost():
        """Signed out, the record gone, and the account taken back in: its row."""
        signout(ACC)
        os.unlink(f"{AREA}/users/{ACC}.json")
        ok, reply, _ = fe("reconcile")
        return ok, reply, list_until(ACA, lambda r: ACC in r["rows"] and "display_name" not in r["rows"][ACC])["rows"].get(ACC, {})

    ok, reply, row = lost()
    account_in(ACC)
    own = list_read(ACC)["rows"].get(ACC, {})
    say("taken back in from its folder: off, also after the sign-in that reads the copy, where it says on", [reply, row, own], ok
        and row.get("app_data_changes") is False and own.get("display_name") == "Cat Copy" and own.get("app_data_changes") is False
        and json.loads(list_record(ACC))["appDataChanges"] is False)

    ok, reply, row = lost()
    got = asks(ACA, switch(ACA, ACC, True))
    account_in(ACC)
    own = list_read(ACC)["rows"].get(ACC, {})
    say("switched on by an administrator before that sign-in: it stays on", [reply, row, got["reply"], own], ok and row.get("app_data_changes") is False
        and "error" not in got["reply"] and own.get("display_name") == "Cat Copy" and own.get("app_data_changes") is True)

    # A removal has the administrators' lock, for as long as it takes. Only a call
    # about an account that there is not waits for it.
    asks(ACA, switch(ACA, ACB, False))
    revision = list_read(ACA)["rows"][ACB]["revision"]
    old, t0, uid = switch(ACA, ACC, False), time.time_ns(), S["users"][ACC]["uid"]
    finish = held_call(say, ACC, "signout-space", 1, of_row("Remove", ACA, ACC, signed_in=True), by=ACA)
    early = asks(ACA, switch(ACA, ACB, True, revision=revision - 1))
    nobodys = beside(ACA, switch(ACA, ACB, True, account="0" * 36))
    meanwhile = [asks(ACA, switch(ACA, ACB, True)), asks(ACB, switch(ACB, ACB, False))]
    waits = nobodys(3) == {}
    removed, nobodys = finish(), nobodys()
    note(t0, op="remove", user=ACC, what="held by the test")
    say("beside a removal under way: an old press is changed within a second", [early["reply"], early["seconds"]], early["reply"] == refusal("changed")
        and early["seconds"] < 1)
    say("another's on and one's own off are done at once", [[r["reply"], r["seconds"]] for r in meanwhile],
        all("error" not in r["reply"] and r["seconds"] < 2 for r in meanwhile) and switches(list_read(ACB)["rows"]) == {ACB: False})
    say("one that there is not waits for the removal, and is changed", [waits, nobodys], waits and nobodys.get("reply") == refusal("changed"))
    gone = asks(ACA, old)
    say("an account that is gone is changed", [removed.get("reply"), gone["reply"], left_of(ACC, uid)], removed.get("reply") == {"parameters": {}}
        and gone["reply"] == refusal("changed") and left_of(ACC, uid) == [])
    S["users"].pop(ACC)


ACD = "acdan"
KEY_FORM = re.compile("[cbdefghijklnrtuv]{8}(-[cbdefghijklnrtuv]{8}){7}")


def key_waits(user, call):
    """`call` of `user`'s program that shows a recovery key: the key, or the
    program's first reply where there is none; and what ends the wait on the same
    connection, with `Confirm` or, for None, by closing it, which gives the result."""
    go = f"{AG}/account-go-key"
    with contextlib.suppress(OSError):
        os.unlink(go)
    p = subprocess.Popen(as_program(user, "key", call, go), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True)

    def said():
        for line in p.stdout:
            if line.startswith("{"):
                return json.loads(line)
        return {"reply": "no result", "file": {}, "seconds": 999}

    def then(message=account_call("Confirm")):
        with open(f"{go}.new", "w") as f:
            f.write(message or "")
        os.chmod(f"{go}.new", 0o644)
        os.rename(f"{go}.new", go)
        got = said()
        p.communicate(timeout=60)
        return got
    first = said()["reply"]
    key = first.get("parameters", {}).get("recovery_key") if isinstance(first, dict) else None
    return key or first, then


def is_key(key):
    return isinstance(key, str) and KEY_FORM.fullmatch(key) is not None


def key_opens(user, *secrets):
    """Whether each of `secrets` opens the folder's image, whatever the service says."""
    def opens(secret):
        r = subprocess.run(["cryptsetup", "open", "--test-passphrase", "--key-file", "-", f"{IMAGES}/{user}.home"], input=secret.encode(),
                           capture_output=True, timeout=120)
        return {0: True, 2: False}.get(r.returncode, r.stderr.decode("utf-8", "replace")[-300:])
    return [opens(s) for s in secrets]


def in_a_log(*secrets):
    """Which of `secrets`, by their number, the journal or the service's log has."""
    sh(["journalctl", "--sync"])
    text = subprocess.run(["journalctl", "-b", "-a", "-o", "cat", "--no-pager"], capture_output=True).stdout + ops_log()
    return [i for i, s in enumerate(secrets) if s.encode() in text]


def ac14(say):
    """A recovery key of one's own, which counts once it is confirmed."""
    op = "new-recovery-key"

    def call(password=None, revision=None):
        return account_call("NewRecoveryKey", revision=list_generation(ACB) if revision is None else revision,
                            password=base64_of(password or S["users"][ACB]["pw"]))

    def on_disk():
        return [list_record(ACB), _slots(f"{IMAGES}/{ACB}.home")]

    account_in(ACB)
    old, log, before, shown = S["users"][ACB]["rk"], len(ops_log()), on_disk(), []
    got = [asks(ACB, call("not it", list_generation(ACB) + 1)), asks(ACB, call(old)), asks(ACB, call("not it"))]
    say("an old press and the old key are refused, and no try; a wrong password is one", [[r["reply"] for r in got], tries_asked(ACB)],
        [r["reply"] for r in got] == [refusal("changed"), refusal("wrong", seconds=0), refusal("wrong", seconds=0)] and tries_asked(ACB) == [1, 0])

    key, then = key_waits(ACB, call())
    say("the password right: a key is shown, and the count set back", [is_key(key), tries_asked(ACB)], is_key(key) and tries_asked(ACB) == [0, 0])
    shown.append(key)
    say("nothing on the disk is another than before, and the old one alone opens", [_slots(f"{IMAGES}/{ACB}.home"), key_opens(ACB, old, key)],
        on_disk() == before and key_opens(ACB, old, key) == [True, False])
    second = asks(ACB, call())
    say("a second one meanwhile is busy after 10 s", second, second["reply"] == refusal("busy") and 9 < second["seconds"] < 13)
    then(None)
    say("the page closed: nothing has changed", [_slots(f"{IMAGES}/{ACB}.home"), changes_logged(log, op)], on_disk() == before
        and changes_logged(log, op) == (0, []))

    key, then = key_waits(ACB, call())
    shown.append(key)
    between = asks(ACB, account_call("Change", revision=list_generation(ACB), display_name="Ben Between"))
    got, opens = then(), key_opens(ACB, old, key)
    say("the account changed before the word: changed, and the old one stays", [between["reply"], got, opens], changed(between["reply"])
        and got["reply"] == refusal("changed") and opens == [True, False])
    key, then = key_waits(ACB, call())
    shown.append(key)
    before = on_disk()
    service_killed()
    got, opens = then(), key_opens(ACB, old, key)
    say("the service killed while it waits: closed, and nothing has changed", [got["reply"], opens], got["reply"] == {"closed": ""} and on_disk() == before
        and opens == [True, False])

    # From start to end.
    account_in(ACB)
    revision, log, (key, then) = list_generation(ACB), len(ops_log()), key_waits(ACB, call())
    shown.append(key)
    got = then(json.dumps({"method": CALLS + "Confirm"}))
    row = (got["file"].get("accounts") or [{}])[0]
    say("confirmed, with no `parameters`: the reply has the account and its revision, and the file says so by then", got, got["seconds"] < 3
        and got["reply"] == {"parameters": {"account": row.get("account"), "revision": revision + 1}} and row.get("revision") == revision + 1)
    opens = key_opens(ACB, old, key, S["users"][ACB]["pw"])
    say("the new key opens the folder, the old one does not, and the password does", opens, opens == [False, True, True])
    say("one change in the log", changes_logged(log, op), changes_logged(log, op) == (1, [(ACB, True, None)]))
    S["users"][ACB]["rk"] = old = key
    signout(ACB)
    say("and it signs in", None, _try(ACB, key)[0])

    # Before the step that decides (spec 26 section 6.1), and after.
    for step, done in ((3, False), (4, True)):
        account_in(ACB)
        t0, revision, (key, then) = time.time_ns(), list_generation(ACB), key_waits(ACB, call())
        shown.append(key)
        finish = held_call(say, ACB, "recovery-key", step, then)
        service_killed()
        got = finish()
        note(t0, op=op, user=ACB, what=f"held at step {step}, then killed")
        row = list_until(ACB, lambda r: ACB in r["rows"])["rows"].get(ACB, {})
        opens, slots = key_opens(ACB, old, key), _slots(f"{IMAGES}/{ACB}.home")
        say(f"killed at step {step}: no reply, and the {'new' if done else 'old'} key alone opens", [got.get("reply"), row, opens, slots],
            got.get("reply") == {"closed": ""} and row.get("revision") == revision + done == list_generation(ACB) and opens == [not done, done]
            and len(slots) == 2)
        if done:
            S["users"][ACB]["rk"] = old = key
    say("no key that was shown is in a log", len(shown), all(map(is_key, shown)) and in_a_log(*shown) == [])


def ac15(say):
    """An account that an administrator adds, there once its key is confirmed."""
    first = new_password(ACD)

    def add(who, password=None, **more):
        return account_call("Add", **{"password": base64_of(password or S["users"][who]["pw"]), "name": ACD, "display_name": "Dan",
                                      "first_password": base64_of(first), "administrator": False, **more})

    def there():
        """What there is of the account, finished or not."""
        paths = [f"{AREA}/users/{ACD}.json", f"{AREA}/intents/{ACD}.json", f"{IMAGES}/{ACD}.home", f"{IMAGES}/{ACD}.home.new"]
        return [p for p in paths if os.path.exists(p)] + [f"named {ACD}"] * (sh(["getent", "passwd", ACD])[0] == 0)

    def nothing(seconds=20):
        """The same once it is nothing, or the time is over."""
        end = time.time() + seconds
        while there() and time.time() < end:
            time.sleep(0.2)
        return there()

    def is_added(uid):
        S["users"][ACD] = {"pw": first, "alt": [], "rk": key, "uid": uid, "admin": False, "files": {}, "n": 0}

    account_in(ACA)
    account_in(ACB)
    # Whom none of this is about.
    third_person()
    for what, who, call, want in [
        ("no administrator", ACB, add(ACB, "not it"), refusal("not_allowed")),
        ("a name that somebody has", ACA, add(ACA, "not it", name=ACB), refusal("taken", field="name")),
        ("a name that cannot be", ACA, add(ACA, "not it", name="Dan"), refusal("value", field="name")),
        ("a name of the system's", ACA, add(ACA, "not it", name="root"), refusal("value", field="name")),
        ("a display name with a double quote", ACA, add(ACA, "not it", display_name='Dan "D"'), {"error": CALLS + "BadRequest", "parameters": {}}),
        ("a first password in a recovery key's form", ACA, add(ACA, "not it", first_password=base64_of(NO_KEY)), refusal("value", field="first_password")),
    ]:
        got = asks(who, call)
        say(f"{what}: refused, and it is no try", [got["reply"], tries_asked(who)], got["reply"] == want and tries_asked(who) == [0, 0])
    wrong = asks(ACA, add(ACA, "not it"))
    say("a wrong password is counted for who asks", [wrong["reply"], tries_asked(ACA), there()], wrong["reply"] == refusal("wrong", seconds=0)
        and tries_asked(ACA) == [1, 0] and there() == [])

    # Room is made for a new folder out of the open ones first, so the disk is
    # filled until they have none to give.
    full, got, t0 = f"{IMAGES}/.ag-fill", [], time.time_ns()
    try:
        while len(got) < 8 and got[-1:] != [refusal("space")]:
            fill_to(f"{full}/{len(got)}", 16)
            key, then = key_waits(ACA, add(ACA))
            if is_key(key):
                then(None)
                nothing()
            got.append("a key" if is_key(key) else key)
    finally:
        shutil.rmtree(full, ignore_errors=True)
        os.sync()
        note(t0, op="create", user=ACD, what="on a full disk")
    say("no room on the disk: space, and nothing is left of it", [got, there()], got[-1] == refusal("space") and nothing() == [])

    # While the key waits there is no account, and the name is nobody else's.
    log = len(ops_log())
    key, then = key_waits(ACA, add(ACA))
    shown = [key]
    waiting = [sh(["getent", "passwd", ACD])[0], os.path.exists(f"{AREA}/users/{ACD}.json"), sorted(list_read(ACA)["rows"])]
    say("a key is shown, and there is no account yet", [is_key(key), waiting], is_key(key) and waiting[0] != 0
        and waiting[1:] == [False, sorted([ACA, ACB, ACC])])
    fe("admin", ACB, "on")
    got = asks(ACB, add(ACB))
    say("another administrator adds the same name: taken, at once", got, got["reply"] == refusal("taken", field="name") and got["seconds"] < 3)
    then(None)
    say("the page closed: nothing is left", [nothing(), changes_logged(log, "confirm")], nothing() == [] and changes_logged(log, "confirm") == (0, []))

    # The right taken, and the service killed, while it waits.
    key, then = key_waits(ACB, add(ACB))
    shown.append(key)
    fe("admin", ACB, "off")
    got = then()
    say("who is no administrator any more: refused, and nothing is left or logged as begun", [got, nothing(), changes_logged(log, "confirm")],
        got["reply"] == refusal("not_allowed") and nothing() == [] and changes_logged(log, "confirm") == (0, []))
    key, then = key_waits(ACA, add(ACA))
    shown.append(key)
    service_killed()
    got = then()
    say("the service killed while it waits: closed, and nothing is left", [got["reply"], nothing()], got["reply"] == {"closed": ""} and nothing() == [])

    # Before the record that makes it an account, and after.
    for step, done in ((5, False), (6, True)):
        account_in(ACA)
        t0, (key, then) = time.time_ns(), key_waits(ACA, add(ACA))
        shown.append(key)
        finish = held_call(say, ACD, "create", step, then)
        service_killed()
        got = finish()
        note(t0, op="confirm", user=ACD, what=f"held at step {step}, then killed")
        rows = list_until(ACA, lambda r: ACA in r["rows"] and (ACD in r["rows"]) == done)["rows"]
        left = there() if done else nothing()
        opens = key_opens(ACD, first, key) if done else None
        say(f"killed at step {step}: no reply, and the account is {'there, whole' if done else 'not there'}", [got.get("reply"), list(rows), left, opens],
            got.get("reply") == {"closed": ""} and (ACD in rows) == done and (opens == [True, True] and len(left) == 3 if done else left == []))
    ok, reply, _ = fe("wipe", ACD)
    say("and it is removed like any other", [reply, there()], ok and there() == [])

    # From start to end.
    account_in(ACA)
    before, log, (key, then) = lists(), len(ops_log()), key_waits(ACA, add(ACA))
    shown.append(key)
    got = then()
    row = {r["name"]: r for r in got["file"].get("accounts", [])}.get(ACD, {})
    say("confirmed: the reply has the account, and the file says so by then", got, got["seconds"] < 3
        and got["reply"] == {"parameters": {"account": row.get("account"), "revision": 1}} and row.get("revision") == 1
        and [row.get(k) for k in ("own", "display_name", "administrator", "app_data_changes", "signed_in", "may")]
        == [False, "Dan", False, False, False, OF_ANOTHER + ["reset_password"]] and "known_to_administrator" not in row)
    now, missing = rewritten(before, lists()), [u for u in before if before[u]["inode"] is None]
    say("nobody else's file is written", [now, missing], [now, missing] == [[ACA], []])
    say("one creation in the log, and one account confirmed", [changes_logged(log, "create"), changes_logged(log, "confirm")],
        [changes_logged(log, o) for o in ("create", "confirm")] == [(1, [(ACD, True, None)])] * 2)
    is_added(pwd.getpwnam(ACD).pw_uid)

    # What the administrator knows, told to the new person, ends as each is replaced.
    account_in(ACD)

    def known():
        return list_read(ACD)["rows"][ACD].get("known_to_administrator")
    told, own, log = [known()], new_password(ACD), len(ops_log())
    same = asks(ACD, account_call("SetPassword", revision=list_generation(ACD), password=base64_of(first), new_password=base64_of(first)))
    say("the same password again: refused, no try and no change", [same["reply"], tries_asked(ACD), changes_logged(log, "set-password")],
        same["reply"] == refusal("value", field="new_password") and tries_asked(ACD) == [0, 0]
        and changes_logged(log, "set-password") == (0, []) and known() == told[0])
    r = asks(ACD, account_call("SetPassword", revision=list_generation(ACD), password=base64_of(first), new_password=base64_of(own)))
    S["users"][ACD]["pw"] = own
    told.append(known())
    mine, then = key_waits(ACD, account_call("NewRecoveryKey", revision=list_generation(ACD), password=base64_of(own)))
    shown.append(mine)
    done = then()
    told.append(known())
    opens = key_opens(ACD, first, key, own, mine)
    say("the new person is told what an administrator knows, until each is replaced", [r["reply"], done["reply"], told],
        told == [["password", "recovery_key"], ["recovery_key"], None])
    say("and then nothing that the administrator had opens it", opens, opens == [False, False, True, True])
    # Its personal setup is due (T2946), and only its own call ends that.
    rows = [own_row(ACD), list_read(ACA)["rows"].get(ACD, {})]
    say("the new person's row says the setup is due, the administrator's not", rows,
        rows[0].get("personal_setup") == "due" and "personal_setup" not in rows[1])
    done = asks(ACD, account_call("Change", revision=rows[0].get("revision", 0), personal_setup=""))
    row = own_row(ACD)
    say("finished, and it stays so", [done["reply"], row], "personal_setup" not in row and "error" not in done["reply"])
    say("no key that was shown, and not the first password, is in a log", len(shown), all(map(is_key, shown)) and in_a_log(first, *shown) == [])
    ok, reply, _ = fe("wipe", ACD)
    S["users"].pop(ACD)

    # One who is an administrator from the first.
    key, then = key_waits(ACA, add(ACA, administrator=True))
    got = then()
    rows = {r["name"]: r for r in got["file"].get("accounts", [])}
    say("added as an administrator: one from the start, and there are two now", [reply, got], ok and rows.get(ACD, {}).get("administrator") is True
        and rows.get(ACA, {}).get("may") == OF_TWO)
    fe("wipe", ACD)


def added(who, administrator=False):
    """ACD, added by the administrator `who`, who has the key, and signed in."""
    if ACD in S["users"]:
        fe("wipe", ACD)
        S["users"].pop(ACD)
    first = new_password(ACD)
    key, then = key_waits(who, account_call("Add", password=base64_of(S["users"][who]["pw"]), name=ACD, display_name="Dan",
                                            first_password=base64_of(first), administrator=administrator))
    done = then()
    if "error" in done["reply"]:
        raise RuntimeError(f"add {ACD}: {done['reply']}")
    S["users"][ACD] = {"pw": first, "alt": [], "rk": key, "uid": pwd.getpwnam(ACD).pw_uid, "admin": False, "files": {}, "n": 0}
    account_in(ACD)


def own_row(user):
    return list_until(user, lambda r: user in r["rows"])["rows"].get(user, {})


def happened(user):
    """What the row of `user` says happened to their keys: each word, whether it is
    new and who did it; and how often each did."""
    row = own_row(user)
    return ([[e["what"], e["new"], e.get("by", {}).get("name")] for e in row.get("events", [])],
            {c["what"]: c["count"] for c in row.get("event_counts", [])})


def slots_of(user):
    return _slots(f"{IMAGES}/{user}.home")


def reset(who, new, password=None, **more):
    return of_row("ResetPassword", who, ACD, password, new_password=base64_of(new), **more)


def ac16(say):
    """An administrator gives somebody a new password."""
    op = "reset-password"
    account_in(ACA)
    account_in(ACB)
    third_person()
    added(ACA)
    first, key = S["users"][ACD]["pw"], S["users"][ACD]["rk"]
    write_file(ACD, "before-the-reset")
    row = list_read(ACA)["rows"][ACD]
    say("somebody whom an administrator added has a third key, and may be given a new password", [slots_of(ACD), row, own_row(ACD)],
        len(slots_of(ACD)) == 3 and row["may"] == OF_ANOTHER + ["reset_password"] and own_row(ACD)["advanced_protection"] is False
        and "reset_waits_for" not in own_row(ACA))
    log, new, revision = len(ops_log()), new_password(ACD), row["revision"]
    before = [slots_of(ACD), list_record(ACD)]
    whose = {u: list_read(ACA)["rows"][u] for u in (ACA, ACC)}
    for what, who, call, want in [
        ("no administrator", ACB, reset(ACA, new), refusal("not_allowed")),
        ("their own account", ACA, reset(ACA, new, account=whose[ACA]["account"]), refusal("value", field="account")),
        ("somebody without a third key", ACA, reset(ACA, new, account=whose[ACC]["account"], revision=whose[ACC]["revision"]), refusal("protected")),
        ("an old press", ACA, reset(ACA, new, revision=revision + 1), refusal("changed")),
        ("a new password in a recovery key's form", ACA, reset(ACA, NO_KEY), refusal("value", field="new_password")),
        ("their own recovery key for the password", ACA, reset(ACA, new, S["users"][ACA]["rk"]), refusal("wrong", seconds=0)),
    ]:
        got = asks(who, call)
        say(f"{what}: refused, and it is no try", [got["reply"], tries_asked(who)], got["reply"] == want and tries_asked(who) == [0, 0])
    wrong = asks(ACA, reset(ACA, new, "not it"))
    say("a wrong password is counted for who asks", [wrong["reply"], tries_asked(ACA)], wrong["reply"] == refusal("wrong", seconds=0)
        and tries_asked(ACA) == [1, 0])
    say("and nothing has changed", changes_logged(log, op), [slots_of(ACD), list_record(ACD)] == before and changes_logged(log, op) == (0, []))

    # From start to end, while they are signed in and have guessed.
    two_wrong_tries(ACD)
    service_killed()
    list_until(ACA, lambda r: ACD in r["rows"])
    got = asks(ACA, reset(ACA, new))
    row = {r["name"]: r for r in got["file"].get("accounts", [])}.get(ACD, {})
    say("done, and the file says so at the reply", got, got["reply"] == {"parameters": {"revision": revision + 1}} and row.get("revision") == revision + 1)
    opens = key_opens(ACD, first, new, key)
    say("the new password opens the folder and the old one does not, nor is there one slot more", [opens, slots_of(ACD), tries_asked(ACD)],
        opens == [False, True, True] and len(slots_of(ACD)) == 3 and tries_asked(ACD) == [0, 0])
    own = own_row(ACD)
    say("they are told who did it, and that an administrator knows it", own, happened(ACD) == ([["password_by_administrator", True, ACA]],
        {"password_by_administrator": 1}) and own["known_to_administrator"] == ["password", "recovery_key"])
    old = fe("signin", ACD, env={"PASSWORD": first})
    signout(ACD)
    S["users"][ACD]["pw"] = new
    _in(ACD, "AC16")
    account_in(ACD)
    say("the old one signs in no more, the new one does, and every file is whole", [old[:2], S["events"][-1:]], old[0] is False
        and not [e for e in S["events"] if e.get("user") == ACD])

    # Before the step that decides, and after.
    for step, done in ((3, False), (4, True)):
        t0, old, new = time.time_ns(), S["users"][ACD]["pw"], new_password(ACD)
        revision, told = list_generation(ACD), happened(ACD)[1]
        finish = held_call(say, ACD, "reset", step, reset(ACA, new), by=ACA)
        service_killed()
        got = finish()
        note(t0, op=op, user=ACD, what=f"held at step {step}, then killed")
        row = own_row(ACD)
        opens = key_opens(ACD, old, new, key)
        word = "password_by_administrator" + ("" if done else "_begun")
        say(f"killed at step {step}: no reply, the {'new' if done else 'old'} password alone opens, and they are told {'of it' if done else 'that it was begun'}",
            [got.get("reply"), row, opens, slots_of(ACD)], got.get("reply") == {"closed": ""} and opens == [not done, done, True]
            and row.get("revision") == revision + done and len(slots_of(ACD)) == 3 and happened(ACD)[0][0] == [word, True, ACA]
            and happened(ACD)[1] == {**told, word: told.get(word, 0) + 1})
        if done:
            S["users"][ACD]["pw"] = new
        list_until(ACA, lambda r: ACD in r["rows"])

    # The person's own again, first with the password that they were given.
    given, own = S["users"][ACD]["pw"], new_password(ACD)
    r = asks(ACD, account_call("SetPassword", revision=list_generation(ACD), password=base64_of(given), new_password=base64_of(own)))
    known = own_row(ACD)["known_to_administrator"]
    mine = new_password(ACD)
    k = asks(ACD, account_call("SetPassword", revision=list_generation(ACD), password=base64_of(key), new_password=base64_of(mine)))
    S["users"][ACD]["pw"] = mine
    say("a password of their own, and one more by the recovery key, which is told", [r["reply"], k["reply"], known, happened(ACD)],
        "error" not in r["reply"] and "error" not in k["reply"] and known == ["recovery_key"] and key_opens(ACD, own, mine) == [False, True]
        and happened(ACD)[0][:2] == [["password_by_recovery_key", True, None], ["own_password", True, None]])
    signout(ACD)
    ok = fe("signin", ACD, env={"PASSWORD": key})[0]
    account_in(ACD)
    say("a sign-in with the recovery key is told", [ok, happened(ACD)], ok and happened(ACD)[0][0] == ["recovery_key_used", True, None])
    say("no password is in a log", None, in_a_log(first, given, own, mine) == [])


def ac17(say):
    """Advanced protection: no administrator can give them a new password."""
    account_in(ACA)
    added(ACA)
    first, theirs = S["users"][ACD]["pw"], S["users"][ACD]["rk"]

    def call(method, password=None, **more):
        return account_call(method, **{"revision": list_generation(ACD), "password": base64_of(password or S["users"][ACD]["pw"]), **more})

    early, admins = asks(ACD, call("Protect")), asks(ACA, account_call("Protect", revision=list_generation(ACA), password=base64_of(S["users"][ACA]["pw"])))
    say("not while an administrator knows their password, and not for an administrator", [early["reply"], own_row(ACD)["may"], admins["reply"]],
        early["reply"] == refusal("own_password") and "advanced_protection" not in own_row(ACD)["may"] and admins["reply"] == refusal("not_allowed"))
    tried = tries_asked(ACA)
    off = asks(ACA, account_call("Unprotect", revision=list_generation(ACA), password=base64_of(S["users"][ACA]["rk"])))
    say("nor off, which costs an administrator no try", [off["reply"], tried], off["reply"] == refusal("not_allowed") and tries_asked(ACA) == tried)
    own = new_password(ACD)
    asks(ACD, call("SetPassword", new_password=base64_of(own)))
    S["users"][ACD]["pw"] = own
    before = [slots_of(ACD), list_record(ACD)]
    key, then = key_waits(ACD, call("Protect"))
    then(None)
    say("a key is shown, and nothing is another before it is confirmed", [is_key(key), own_row(ACD)["may"]], is_key(key)
        and [slots_of(ACD), list_record(ACD)] == before and "advanced_protection" in own_row(ACD)["may"])

    for step, done in ((3, False), (4, True)):
        t0, revision, (key, then) = time.time_ns(), list_generation(ACD), key_waits(ACD, call("Protect"))
        finish = held_call(say, ACD, "protect", step, then)
        service_killed()
        got = finish()
        note(t0, op="protect", user=ACD, what=f"held at step {step}, then killed")
        row, opens = own_row(ACD), key_opens(ACD, own, theirs, key)
        say(f"killed at step {step}: {'on, and only their own two open it' if done else 'off, as before'}", [got.get("reply"), row, opens, slots_of(ACD)],
            got.get("reply") == {"closed": ""} and row.get("advanced_protection") is done and row.get("revision") == revision + done
            and opens == [True, not done, done] and len(slots_of(ACD)) == (2 if done else 3))
    S["users"][ACD]["rk"] = key
    list_until(ACA, lambda r: ACD in r["rows"])
    refused = asks(ACA, reset(ACA, new_password(ACD)))
    say("no administrator can any more, and is told so; the person knows since when", [refused["reply"], list_read(ACA)["rows"][ACD], happened(ACD)],
        refused["reply"] == refusal("protected") and list_read(ACA)["rows"][ACD]["may"] == OF_ANOTHER and happened(ACD)[0][0] == ["protection_on", True, None]
        and "known_to_administrator" not in own_row(ACD))
    again = asks(ACD, call("Protect"))
    say("on already", again["reply"], again["reply"] == refusal("protected"))

    wrong = [asks(ACD, call("Unprotect", w))["reply"] for w in (key, "not it")]
    say("off by the password alone", [wrong, tries_asked(ACD)], wrong == [refusal("wrong", seconds=0)] * 2 and tries_asked(ACD) == [1, 0]
        and own_row(ACD)["advanced_protection"] is True)
    for step, done in ((3, False), (4, True)):
        t0, revision = time.time_ns(), list_generation(ACD)
        finish = held_call(say, ACD, "unprotect", step, call("Unprotect"))
        service_killed()
        got = finish()
        note(t0, op="unprotect", user=ACD, what=f"held at step {step}, then killed")
        row = own_row(ACD)
        say(f"killed at step {step}: {'off' if done else 'on, as before'}", [got.get("reply"), row, slots_of(ACD)], got.get("reply") == {"closed": ""}
            and row.get("advanced_protection") is not done and row.get("revision") == revision + done and len(slots_of(ACD)) == 2 + done)
    same = asks(ACD, call("Unprotect"))
    say("off already: nothing changes", same["reply"], same["reply"] == {"parameters": {"revision": list_generation(ACD)}})
    # Neither held nor killed.
    revision, (last, then) = list_generation(ACD), key_waits(ACD, call("Protect"))
    on, row = then(), own_row(ACD)
    off = asks(ACD, call("Unprotect"))
    say("on and off again, each to its reply", [on["reply"], row, off["reply"], slots_of(ACD)],
        on["reply"] == {"parameters": {"account": row.get("account"), "revision": revision + 1}}
        and row.get("advanced_protection") is True and off["reply"] == {"parameters": {"revision": revision + 2}}
        and own_row(ACD).get("advanced_protection") is False and len(slots_of(ACD)) == 3)
    S["users"][ACD]["rk"] = last
    list_until(ACA, lambda r: ACD in r["rows"])
    new = new_password(ACD)
    got = asks(ACA, reset(ACA, new))
    say("and an administrator can again", [got["reply"], happened(ACD)], "error" not in got["reply"] and key_opens(ACD, own, new, key, last) == [False, True, False, True])
    S["users"][ACD]["pw"] = new
    say("no key that was shown is in a log", None, in_a_log(key, last, theirs, own, new) == [])


def ac18(say):
    """Who can still give a new password when administrators and folders come and go."""
    account_in(ACA)
    account_in(ACB)
    added(ACA)
    asks(ACA, of_row("SetAdministrator", ACA, ACB, administrator=True))
    both = [own_row(u).get("reset_waits_for") for u in (ACA, ACB)]
    down = asks(ACA, of_row("SetAdministrator", ACA, ACA, administrator=False))
    new = new_password(ACD)
    got = asks(ACB, reset(ACB, new))
    say("one is made an administrator, the other steps down: the new one can", [both, down["reply"], got["reply"]], both == [None, None]
        and "error" not in down["reply"] and "error" not in got["reply"] and key_opens(ACD, new) == [True])
    S["users"][ACD]["pw"] = new
    late = asks(ACA, reset(ACB, new_password(ACD), S["users"][ACA]["pw"]))
    say("and who stepped down cannot", late["reply"], late["reply"] == refusal("not_allowed"))
    asks(ACB, of_row("SetAdministrator", ACB, ACA, administrator=True))
    asks(ACB, of_row("SetAdministrator", ACB, ACB, administrator=False))

    # Given the right by root's own request, there is no copy to give; the first one's
    # password gives it.
    fe("admin", ACB, "on")
    waits = own_row(ACB).get("reset_waits_for")
    refused = asks(ACB, reset(ACB, new))
    asks(ACA, reset(ACA, new))
    then = own_row(ACB).get("reset_waits_for")
    say("an administrator without a copy waits for another's password", [waits, refused["reply"], then],
        [waits, then] == ["another_administrator", None] and refused["reply"] == refusal("another_administrator"))
    asks(ACA, of_row("SetAdministrator", ACA, ACB, administrator=False))

    # Whose first password and key somebody else has. The new account's making hands a
    # copy on as every use of the password does.
    signout(ACD)
    fe("admin", ACB, "on")
    waits = own_row(ACB).get("reset_waits_for")
    added(ACA, administrator=True)
    say("adding somebody gives a copy to who has none", [waits, own_row(ACB)], waits == "another_administrator" and "reset_waits_for" not in own_row(ACB))
    asks(ACA, of_row("SetAdministrator", ACA, ACB, administrator=False))
    row, theirs = own_row(ACD), list_read(ACD)["rows"][ACB]
    refused = [asks(ACD, call)["reply"] for call in (
        of_row("SetAdministrator", ACD, ACB, administrator=True),
        account_call("Add", password=base64_of(S["users"][ACD]["pw"]), name="ac-new", display_name="New", first_password=base64_of(new), administrator=True))]
    say("one who was added as an administrator needs keys of their own first, also to make another one", [row, theirs, refused],
        row.get("reset_waits_for") == "own_keys" and "advanced_protection" not in row and len(slots_of(ACD)) == 2
        and "administrator" not in theirs["may"] and refused == [refusal("own_keys")] * 2)

    # A folder taken back in, whose lock went with the record. The service's start does
    # both: the record from the folder, then the end of the key that nobody can use.
    added(ACA)
    signout(ACD)
    os.unlink(f"{AREA}/users/{ACD}.json")
    rc, out = sh(["systemctl", "restart", "rouge-accounts.service"], timeout=300)
    list_until(ACA, lambda r: ACD in r["rows"] and "display_name" not in r["rows"][ACD])
    for user in (ACA, ACB, ACD):
        account_in(user)
    row = own_row(ACD)
    say("a folder taken back in: nobody has a way in, and there is no slot that says otherwise", [rc, out, slots_of(ACD), row], rc == 0
        and len(slots_of(ACD)) == 2 and row.get("advanced_protection") is True and row.get("known_to_administrator") == ["unknown"]
        and happened(ACD) == ([["protection_by_repair", True, None]], {"protection_by_repair": 1}))

    # The only copy damaged: it is none from the next use of its password on, and the
    # next start makes a new pair.
    added(ACA)
    at = f"{AREA}/users/{ACA}.json"
    with open(at) as f:
        record = json.load(f)
    was = record["copy"]["locked"]
    record["copy"]["locked"] = was[:-1] + ("0" if was[-1] != "0" else "1")
    with open(at, "w") as f:
        json.dump(record, f)
    refused = asks(ACA, reset(ACA, new))
    with open(at) as f:
        copy = json.load(f)["copy"]
    theirs = list_read(ACA)["rows"][ACD]
    say("a copy that does not open is gone, and nothing else is another", [refused["reply"], copy, theirs, own_row(ACD), slots_of(ACD)],
        refused["reply"] == refusal("changed") and copy is None and theirs["may"] == OF_ANOTHER and len(slots_of(ACD)) == 3
        and own_row(ACD)["advanced_protection"] is False and happened(ACD) == ([], {}))
    sh(["systemctl", "restart", "rouge-accounts.service"], timeout=300)
    for user in (ACA, ACB, ACD):
        account_in(user)
    row, refused = own_row(ACD), asks(ACA, reset(ACA, new))
    say("no copy is left: a new pair, and the ways in of the old one end, which is told", [slots_of(ACD), row, refused["reply"], own_row(ACA).get("reset_waits_for")],
        len(slots_of(ACD)) == 2 and row.get("advanced_protection") is True and refused["reply"] == refusal("protected")
        and happened(ACD) == ([["protection_by_repair", True, None]], {"protection_by_repair": 1}) and "reset_waits_for" not in own_row(ACA))
    r = asks(ACD, account_call("Unprotect", revision=list_generation(ACD), password=base64_of(S["users"][ACD]["pw"])))
    got = asks(ACA, reset(ACA, new))
    say("switched off by the person, there is one for the new pair", [r["reply"], got["reply"]], "error" not in r["reply"] and "error" not in got["reply"])
    fe("wipe", ACD)
    S["users"].pop(ACD)


def dev_call(user, on, password=None, **more):
    """The call of `user` that sets their own dev mode, as their file has the account
    now, with their password where it is to go on. With a `password` it has that one,
    also to go off; with a `revision` their file is not read, which can be missing."""
    if on or password:
        more["password"] = base64_of(password or S["users"][user]["pw"])
    if "revision" not in more:
        more["revision"] = list_read(user)["rows"][user]["revision"]
    return account_call("SetDevMode", dev_mode=on, **more)


def dev_said(now):
    """What the file of each reader says of dev mode, and of whom."""
    return {u: {r["name"]: r["dev_mode"] for r in v["all"]["accounts"] if "dev_mode" in r} if "accounts" in v["all"] else "no file"
            for u, v in now.items()}


DEV = "set-dev-mode"


def ac19(say):
    """Dev mode, switched by an administrator for themself."""
    third_person()
    for user in (ACA, ACB):
        account_in(user)
    asks(ACA, of_row("SetAdministrator", ACA, ACC, administrator=True))
    before, log = lists(), len(ops_log())
    say("off at first, on each administrator's own row alone", dev_said(before), dev_said(before) == {ACA: {ACA: False}, ACB: {}, ACC: {ACC: False}})
    revision = before[ACA]["rows"][ACA]["revision"]

    for what, who, call, want in [
        ("on without a password", ACA, account_call("SetDevMode", revision=revision, dev_mode=True), refusal("value", field="password")),
        ("off with one", ACA, dev_call(ACA, False, "not it", revision=revision), {"error": CALLS + "BadRequest", "parameters": {}}),
        ("an old press", ACA, dev_call(ACA, True, "not it", revision=revision + 1), refusal("changed")),
        ("no administrator, on", ACB, dev_call(ACB, True, "not it"), refusal("not_allowed")),
        ("no administrator, off", ACB, dev_call(ACB, False), refusal("not_allowed")),
    ]:
        got = asks(who, call)
        say(f"{what}: refused, and it is no try", [got["reply"], tries_asked(who)], got["reply"] == want and tries_asked(who) == [0, 0])
    boxed = asks(ACA, dev_call(ACA, True), how="boxed")
    say("from a sandbox: refused", boxed["reply"], boxed["reply"] == refusal("not_allowed"))
    wrong = asks(ACA, dev_call(ACA, True, "not it"))
    say("a wrong password is counted", [wrong["reply"], tries_asked(ACA)], wrong["reply"] == refusal("wrong", seconds=0) and tries_asked(ACA) == [1, 0])
    say("nothing has changed, and nothing of it is in the log", changes_logged(log, DEV), lists() == before and changes_logged(log, DEV) == (0, []))

    on = dev_call(ACA, True)
    got, now = asks(ACA, on), lists()
    say("on: the reply has the revision, and their own file alone says it by then", [got, dev_said(now), tries_asked(ACA)],
        got["reply"] == {"parameters": {"revision": revision + 1}} and [r.get("dev_mode") for r in got["file"]["accounts"]] == [True, None, None]
        and dev_said(now) == {ACA: {ACA: True}, ACB: {}, ACC: {ACC: False}} and ACB not in rewritten(before, now) and tries_asked(ACA) == [0, 0])
    again, wrong = asks(ACA, on), asks(ACA, dev_call(ACA, True, "not it"))
    say("on already: nothing is changed, whatever was seen, and a wrong password is wrong", [again["reply"], wrong["reply"], changes_logged(log, DEV)],
        again["reply"] == got["reply"] and wrong["reply"] == refusal("wrong", seconds=0) and lists() == now
        and changes_logged(log, DEV) == (1, [(ACA, True, None)]))
    # The stop signs everybody out, and who is signed out has no file.
    sh(["systemctl", "restart", "rouge-accounts.service"], timeout=300)
    for user in (ACA, ACB, ACC):
        account_in(user)
    after = {u: list_until(u, lambda r, u=u: u in r["rows"]) for u in (ACA, ACB, ACC)}
    kept = after[ACA]["rows"].get(ACA, {}).get("revision")
    say("a restart of the service leaves it as it was", [dev_said(after), kept], dev_said(after) == dev_said(now) and kept == revision + 1)

    off, old = asks(ACA, dev_call(ACA, False, revision=revision - 1)), asks(ACA, on)
    say("off without a password and with an old revision, and the old press does not switch it on again", [off, old["reply"]],
        off["reply"] == {"parameters": {"revision": revision + 2}} and [r.get("dev_mode") for r in off["file"]["accounts"]] == [False, None, None]
        and old["reply"] == refusal("changed") and dev_said(lists())[ACA] == {ACA: False})
    # The disk gives an error for what happened to their keys: they have no file.
    entries, aside = f"{AREA}/events/{ACA}.json", f"{AREA}/aside"
    if os.path.exists(entries):
        os.rename(entries, aside)
    os.mkdir(entries)
    try:
        theirs = asks(ACB, account_call("Change", revision=own_row(ACB)["revision"], display_name="Ben Told"))
        got = [asks(ACA, account_call("SetDevMode", revision=0, dev_mode=False)),
               asks(ACA, account_call("SetAppDataChanges", account=before[ACA]["rows"][ACB]["account"], revision=0, app_data_changes=False))]
    finally:
        os.rmdir(entries)
        if os.path.exists(aside):
            os.rename(aside, entries)
    say("off already, by who has no file: not known, and another person's own change is done", [theirs["reply"], got], changed(theirs["reply"])
        and all(g["reply"] == {"error": CALLS + "NotKnown", "parameters": {}} and g["file"] == {"no file": 2} for g in got))
    again = asks(ACA, dev_call(ACA, False, revision=0))
    say("done once it can be read, and the file is there before the reply", again,
        again["reply"] == {"parameters": {"revision": revision + 2}} and [r.get("dev_mode") for r in again["file"].get("accounts", [])] == [False, None, None])
    key = asks(ACA, dev_call(ACA, True, S["users"][ACA]["rk"]))
    say("their recovery key does as the password", key["reply"], key["reply"] == {"parameters": {"revision": revision + 3}} and dev_said(lists())[ACA] == {ACA: True})
    asks(ACA, dev_call(ACA, False))

    # Killed while the password is looked at, and once the change is written down.
    for held, step, op, done in (("check", 1, "check", False), ("update", 1, DEV, True)):
        t0, seen = time.time_ns(), list_generation(ACA)
        finish = held_call(say, ACA, held, step, dev_call(ACA, True))
        still = dev_said(lists())[ACA]
        service_killed()
        got = finish()
        note(t0, op=op, user=ACA, what=f"held at step {step} of the {held}, then killed")
        row = list_until(ACA, lambda r: ACA in r["rows"])["rows"].get(ACA, {})
        say(f"killed at step {step} of the {held}: no reply, and the next service's file says {'on' if done else 'off'}", [still, got.get("reply"), row],
            still == {ACA: False} and got.get("reply") == {"closed": ""} and row.get("dev_mode") is done and row.get("revision") == seen + done)
        list_until(ACC, lambda r: ACC in r["rows"])

    # The password's slot is gone: every change waits for the repair, but not what goes off.
    me, new, row = S["users"][ACA], "aca-repaired-1", own_row(ACA)
    shared = asks(ACA, account_call("SetAppDataChanges", account=row["account"], revision=row["revision"], app_data_changes=True))["reply"]
    slot = next(k["slot"] for k in fe("status", ACA)[1]["keys"] if k["kind"] == "password")
    with open("/run/ag-k1", "w") as f:
        f.write(me["rk"])
    gone = sh(["cryptsetup", "luksKillSlot", "--batch-mode", "--key-file", "/run/ag-k1", f"{IMAGES}/{ACA}.home", str(slot)])
    os.unlink("/run/ag-k1")
    first = own_row(ACA)
    waits = asks(ACA, account_call("Change", revision=first["revision"], display_name="Ann Waits"))["reply"]
    offs = [asks(ACA, account_call("SetDevMode", revision=0, dev_mode=False))["reply"],
            asks(ACA, account_call("SetAppDataChanges", account=row["account"], revision=0, app_data_changes=False))["reply"]]
    then = own_row(ACA)
    say("the password's slot is gone: a change is refused, and both switches go off", [shared, gone, first, waits, offs, then],
        gone[0] == 0 and [first["dev_mode"], first["app_data_changes"]] == [True, True] and waits == refusal("repair")
        and offs == [{"parameters": {"revision": first["revision"] + n}} for n in (1, 2)] and [then["dev_mode"], then["app_data_changes"]] == [False, False])
    ok, reply, _ = fe("repair", ACA, env={"RECOVERYKEY": me["rk"], "NEWPASSWORD": new})
    if ok:
        me["pw"] = new
    say("and the repair is done after it", reply, ok and asks(ACA, dev_call(ACA, True))["reply"] == {"parameters": {"revision": own_row(ACA)["revision"]}}
        and own_row(ACA)["dev_mode"] is True)
    asks(ACA, dev_call(ACA, False))


def ac20(say):
    """Dev mode goes with the right."""
    third_person()
    account_in(ACA)
    account_in(ACB)

    def right(who, on):
        return asks(who, of_row("SetAdministrator", who, ACC, administrator=on))["reply"]

    def now():
        """The right and dev mode, by the record and by their own file."""
        record, row = json.loads(list_record(ACC)), own_row(ACC)
        return [record["admin"], record["devMode"], row.get("administrator"), row.get("dev_mode"), "dev_mode" in row.get("may", [])]
    none, off, on = [False, False, False, None, False], [True, False, True, False, True], [True, True, True, True, True]
    for who, given, taken in [("another administrator", lambda: right(ACA, True), lambda: right(ACA, False)),
                              ("the person", lambda: right(ACA, True), lambda: right(ACC, False)),
                              ("root's request", lambda: fe("admin", ACC, "on")[1], lambda: fe("admin", ACC, "off")[1])]:
        said = [given(), asks(ACC, dev_call(ACC, True))["reply"]]
        first, said = now(), [*said, taken()]
        then, said = now(), [*said, given()]
        say(f"taken by {who}: dev mode goes with it, and is off when the right is given again", [said, first, then, now()],
            [first, then, now()] == [on, none, off])
        fe("admin", ACC, "off")

    # Killed with it written down that the right goes.
    right(ACA, True)
    asks(ACC, dev_call(ACC, True))
    t0 = time.time_ns()
    finish = held_call(say, ACC, "update", 1, of_row("SetAdministrator", ACA, ACC, administrator=False), by=ACA)
    late = asks(ACC, dev_call(ACC, True))
    # Another's change, so that the files are written anew meanwhile: to a name that
    # they do not have yet, or nothing is changed and none is written.
    theirs = asks(ACB, account_call("Change", revision=own_row(ACB)["revision"], display_name="Ben Beside"))["reply"]
    row = own_row(ACC)
    say("a file written while the right is on its way out has dev mode off, and no word for it", [theirs, row], changed(theirs)
        and [row["administrator"], row["dev_mode"], "dev_mode" in row["may"]] == [True, False, False])
    service_killed()
    got = finish()
    note(t0, op="set-administrator", user=ACC, what="held at step 1 of the update, then killed")
    list_until(ACC, lambda r: r["rows"].get(ACC, {}).get("administrator") is False)
    say("killed as it is written down: refused from then on, and the next service has taken both", [late["reply"], got.get("reply"), now()],
        late["reply"] == refusal("not_allowed") and got.get("reply") == {"closed": ""} and now() == none)

    # A folder taken back in: the header has the right, and nothing has this.
    list_until(ACA, lambda r: ACC in r["rows"])
    right(ACA, True)
    asks(ACC, dev_call(ACC, True))
    signout(ACC)
    account_in(ACC)
    with folder_record(ACC) as path, open(path) as f:
        copy = json.load(f)
    first = now()
    signout(ACC)
    os.unlink(f"{AREA}/users/{ACC}.json")
    ok, reply, _ = fe("reconcile")
    account_in(ACC)
    say("a folder taken back in: an administrator's still, and dev mode is off", [reply, first, copy, now()], ok and first == on and "devMode" not in copy
        and now() == off)
    fe("admin", ACC, "off")


def cmd_calls(*only):
    with open(f"{AG}/account-caller.py", "w") as f:
        f.write(ACCOUNT_CALLER)
    os.chmod(f"{AG}/account-caller.py", 0o644)
    for user in (ACA, ACB, ACC):
        if not new_space_user(user):
            raise RuntimeError(f"create {user}")
    ok, reply, _ = fe("admin", ACA, "on")
    if not ok:
        raise RuntimeError(f"admin {ACA}: {reply}")
    for user in (ACA, ACB, ACC):
        account_in(user)
    # The administrators' pair is made with the first account, where that is an
    # administrator's, and else at a start of the service.
    service_killed()
    list_until(ACA, lambda r: len(r["rows"]) == 3)
    got = run_checks([("AC1", ac1), ("AC2", ac2), ("AC3", ac3), ("AC4", ac4), ("AC5", ac5), ("AC6", ac6), ("AC7", ac7),
                      ("AC8", ac8), ("AC9", ac9), ("AC10", ac10), ("AC11", ac11), ("AC12", ac12), ("AC13", ac13), ("AC14", ac14),
                      ("AC15", ac15), ("AC16", ac16), ("AC17", ac17), ("AC18", ac18), ("AC19", ac19), ("AC20", ac20)], only)
    for user in (ACA, ACB, ACC):
        if is_open(user):
            signout(user)
    return got


def main():
    if sys.argv[1] in ("_stuckwrite", "_mmapread", "_fdread"):
        sys.exit({"_stuckwrite": _stuckwrite, "_mmapread": _mmapread, "_fdread": _fdread}[sys.argv[1]](*sys.argv[2:]))
    os.makedirs(AG, exist_ok=True)
    cmd, args = sys.argv[1], sys.argv[2:]
    if not os.path.exists(STATE):
        with open(STATE, "w") as f:
            json.dump({}, f)
    load()
    seed = S.get("seed")
    random.seed(None if seed is None else f"{seed}-{cmd}-{time.time_ns()}")
    t0 = time.time()
    n_events = len(S["events"])
    if cmd == "setup":
        res = cmd_setup(args)
    elif cmd == "check":
        res = cmd_check(args)
    elif cmd == "op":
        res = cmd_op(*args)  # ID KIND USER [NEWPW [power|restart|frontend|kill AFTER|step:N]]
    elif cmd == "pwcheck":
        res = cmd_pwcheck(*args)
    elif cmd == "pam":
        res = cmd_pam(*args)
    elif cmd == "pam-closing":
        res = cmd_pam_closing(*args)
    elif cmd == "logcut":
        res = cmd_logcut(args[0])
    elif cmd == "notes":
        res = cmd_notes(*args)
    elif cmd == "binding":
        res = cmd_binding()
    elif cmd == "hostile":
        res = cmd_hostile()
    elif cmd == "rereview":
        res = cmd_rereview()
    elif cmd == "needsrepair":
        res = cmd_needsrepair()
    elif cmd == "imagesize":
        res = cmd_imagesize()
    elif cmd == "signoutfail":
        res = cmd_signoutfail(args[0])
    elif cmd == "diskuse":
        res = cmd_diskuse(args[0])
    elif cmd == "grow":
        res = _grow_root_partition()
        if "error" in res:
            raise RuntimeError(f"the partition could not be grown: {res}")
    elif cmd == "largedisk":
        res = cmd_largedisk(args[0])
    elif cmd.startswith("gb-"):
        res = {"gb-alone": cmd_gb_alone, "gb-back": cmd_gb_back, "gb-during": cmd_gb_during, "gb-ready": cmd_gb_ready, "gb-cut": cmd_gb_cut, "gb-off": cmd_gb_off, "gb-after": cmd_gb_after,
               "gb-wipe": cmd_gb_wipe, "gb-told": cmd_gb_told,
               "gb-waits": cmd_gb_waits}[cmd](*args)
    elif cmd == "homed-ran":
        res = cmd_homed_ran()
    elif cmd == "lock":
        res = cmd_lock(*args)
    elif cmd == "first":
        res = cmd_first(*args)
    elif cmd == "spc":
        res = cmd_spc(*args)
    elif cmd == "calls":
        res = cmd_calls(*args)
    elif cmd == "crossuser":
        res = cmd_crossuser(*args)
    elif cmd == "sharedwritable":
        res = cmd_sharedwritable()
    elif cmd == "prep":
        res = cmd_prep(*args)
    elif cmd == "standardfolders":
        res = cmd_standardfolders(*args)
    elif cmd == "stopanswers":
        res = cmd_stopanswers(*args)
    elif cmd == "calibrate":
        res = cmd_calibrate()
    elif cmd == "partA":
        res = part_a(int(args[0]))
    elif cmd == "shrinkDied":
        res = cmd_shrink_died()
    elif cmd == "partC":
        if args:
            globals()["META_ROUNDS"] = int(args[0])
        res = part_c()
    elif cmd == "partD":
        res = part_d(int(args[0]))
    elif cmd == "partE":
        res = part_e(int(args[0]))
    elif cmd == "crashscan":
        res = cmd_crashscan(args[0])
    elif cmd == "empty-records":
        res = cmd_empty_records()
    elif cmd == "requests":
        res = cmd_requests(int(args[0]))
        res["unsaid"] = unsaid()
    elif cmd == "space":
        res = space()
    elif cmd == "probe-report":
        res = probe_report()
    elif cmd == "root-write":
        res = try_root_write(args[0])
    elif cmd == "write":
        S["users"][args[0]]["n"] += 1
        res = write_file(args[0], f"w-{S['users'][args[0]]['n']}")
    elif cmd == "verify":
        res = verify_files(args[0], "verify")
    else:
        raise SystemExit(f"unknown command {cmd}")
    save()
    print(json.dumps({"cmd": cmd, "seconds": round(time.time() - t0, 1), "result": res,
                      "new_events": S["events"][n_events:]}))


if __name__ == "__main__":
    guest_lib.test_machine_only()
    main()
