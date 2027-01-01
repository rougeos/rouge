#!/usr/bin/python3
"""The skeleton service's test, inside the guest (os/docs/service.md, "The
test a service brings"; task T213). Run as root by os/tests/accounts.py,
part SV, on the TEST image, which carries rouge-example.

    service-guest.py before USER OTHER OUT NEVER
        SV1 to SV7, SV9, SV10, SV12, SV16, SV17 and SV18. USER and OTHER signed in; OUT signed in
        once and out again; NEVER never signed in.
    service-guest.py after USER SECRET_SHA256 NEXT
        after a reboot: SV8, SV15 (the room of the partition's metadata,
        made at the first start), then SV13 and SV14 (the size limits of the
        machine area's folders, task T916), then SV11 (which stops the
        machine area: last).
    service-guest.py client METHOD       (as any user) one call; prints JSON
    service-guest.py churn SECONDS      (as a user) four processes connect
                                         and close; prints how many
    service-guest.py moved TARGET METHOD (as a user) move into the user's
                                         own cgroup TARGET, then call
    service-guest.py boxed METHOD        (as a user) call from a sandbox made
                                         as Flatpak makes one, with no scope

Prints one JSON object on its last line: {"results": [[id, passed, evidence],
...], "carry": {...}}. A result passes only when every one of its mandatory
checks ran and held (Verdicts, os/tests/guest_lib.py): a check not
reached, a command that failed, or an exception fails it. A result whose
positive control failed fails too.
"""
import fcntl
import glob
import hashlib
import hmac
import json
import os
import pwd
import re
import socket
import struct
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402
from guest_lib import Verdicts, _owner  # noqa: E402

SOCKET = "/run/rouge-example/socket"
UNIT = "rouge-example.service"
UUNIT = "rouge-example-user.service"
AREA = "/var/lib/rouge/area"
STATE = f"{AREA}/services/rouge-example"
ME = os.path.abspath(__file__)
UID = 850
NA = "org.rouge.Example.NotAllowed"
HEX64 = re.compile(r"^[0-9a-f]{64}$")


def call(method, path=SOCKET):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    # A connect that waits (up to 15 s) for room in the socket's queue, as
    # the service's own client does: one that does not wait is refused with
    # EAGAIN whenever the queue is full (seen in SV12: one user can fill it).
    s.setsockopt(socket.SOL_SOCKET, socket.SO_SNDTIMEO, struct.pack("ll", 15, 0))
    s.connect(path)
    s.settimeout(15)
    s.sendall(json.dumps({"method": f"org.rouge.Example.{method}", "parameters": {}}).encode() + b"\0")
    buf = b""
    while not buf.endswith(b"\0"):
        d = s.recv(4096)
        if not d:
            break
        buf += d
    if not buf.endswith(b"\0"):
        return {"closed": True}
    return json.loads(buf[:-1])


def sh(cmd, timeout=60):
    """(status, out, err); a command that does not end in time is a failure
    with status 124, not an exception that loses the whole phase."""
    try:
        r = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return 124, "", f"{cmd}: did not end in {timeout} s"
    return r.returncode, r.stdout.strip(), r.stderr.strip()


# Every stop of a user manager, timed: (uid, seconds, stopped, evidence).
# A manager that takes more than STOP_SLOW seconds is a unit of that
# user's session running into its stop timeout (5 s by default in our image,
# 50-rouge-user-stop.conf, T878): a fault
# of the skeleton or of the session, so the phase's "stops" check fails and
# carries which unit it was (run 50706252622: user@60000 took over 60 s, with
# systemd's own 90 s). It lies under those 5 s and well over what a stop
# takes: 0.5 s at most, mpris-proxy being killed at once (T1518; it held a
# stop for the 3 s it had before, 3.2 s in run 51675902011).
STOPS = []
STOP_SLOW = 2.0


def stop_user(uid):
    """Stop uid's manager and wait for it, up to 150 s; True if it stopped.
    When it takes longer than STOP_SLOW, what was still stopping then and
    the manager's journal of the stop are kept as evidence."""
    unit = f"user@{uid}.service"
    since = time.time()
    t0 = time.monotonic()
    rc, _, err = sh(f"systemctl stop --no-block {unit}", 30)
    ev, state = [], "?"
    if rc != 0:
        ev.append(f"stop --no-block: rc={rc} {err[-200:]}")
    while rc == 0 and time.monotonic() - t0 < 150:
        state = sh(f"systemctl show -P ActiveState {unit}", 10)[1]
        if state in ("inactive", "failed"):
            break
        if not ev and time.monotonic() - t0 > STOP_SLOW:
            # What still has processes in the manager's tree (the user bus
            # may already be gone, so not through systemctl --user).
            ev.append(f"at {time.monotonic() - t0:.1f} s, still running: {live_units(uid)}")
        time.sleep(0.2)
    took = time.monotonic() - t0
    stopped = state in ("inactive", "failed")
    if took > STOP_SLOW or not stopped:
        # The manager's own lines and its units' (a unit's "State
        # 'stop-sigterm' timed out" is logged by the manager).
        r = sh(f"journalctl -b --no-pager -o short-monotonic --since=@{int(since)} _SYSTEMD_UNIT={unit} + _UID={uid} + UNIT={unit}", 30)
        lines = r[1].splitlines()
        hits = [x for x in lines if re.search(r"timed out|Killing|Failed with result|Stopping", x)]
        ev.append(f"journal ({len(lines)} lines), the stop's lines: " + "\n".join(hits)[-2500:])
        ev.append("journal, last lines: " + "\n".join(lines[-15:])[-1500:])
    STOPS.append((uid, round(took, 1), stopped, ev))
    return stopped


def live_units(uid):
    """The units under uid's manager that still have processes."""
    top = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service"
    live = []
    for d, _, _ in os.walk(top):
        try:
            with open(f"{d}/cgroup.procs") as f:
                if f.read().strip():
                    live.append(os.path.relpath(d, top))
        except OSError:
            pass
    return live


def note_stops(V, tid):
    """The phase's "stops" check: every user manager stopped within
    STOP_SLOW seconds; the times are in the verdict."""
    done = STOPS[:]
    del STOPS[:]
    bad = [x for x in done if x[1] > STOP_SLOW or not x[2]]
    V.note(tid, "stops", not bad, f"user manager stops (uid, seconds, stopped): {[x[:3] for x in done]}"
           + "".join(f" | SLOW user@{u}: {' | '.join(ev)}" for u, _, _, ev in bad))


QUICK_PAIRS = 30
QUICK_BUDGET = 100  # seconds of guest time at most


def quick_stops(V):
    """SV10's measure of the slow stop (T213): a test user's manager
    started and stopped at once, QUICK_PAIRS times (fewer if they take
    more than QUICK_BUDGET seconds). A session unit that ignores SIGTERM
    just after its start holds such a stop for its stop timeout (5 s by
    default; mpris-proxy is killed at once, T1518). Prints how many took
    over 2 s and the longest; a stop over STOP_SLOW fails, as in "stops"."""
    name = "svquick"
    rc, _, err = sh(f"getent passwd {name} >/dev/null || useradd -M -d /nonexistent {name}")
    if rc != 0:
        V.note("SV10", "quick-stops", False, f"useradd {name}: rc={rc} {err}")
        return
    uid = pwd.getpwnam(name).pw_uid
    t0, times, bad = time.monotonic(), [], []
    while len(times) < QUICK_PAIRS and time.monotonic() - t0 < QUICK_BUDGET:
        if sh(f"systemctl start user@{uid}.service")[0] != 0:
            bad.append(f"pair {len(times) + 1}: the manager did not start")
            break
        stop_user(uid)
        u, took, stopped, ev = STOPS.pop()
        times.append(took)
        if took > STOP_SLOW or not stopped:
            bad.append(f"pair {len(times)}: {took} s, stopped {stopped}: {' | '.join(ev)}")
    sh(f"userdel {name}")
    over2 = sum(t > 2 for t in times)
    V.note("SV10", "quick-stops", len(times) > 0 and not bad,
           f"{len(times)} start-then-stop pairs of {name}'s manager in {time.monotonic() - t0:.0f} s: "
           f"{over2} took over 2 s, longest {max(times, default=0)} s; times {times}"
           + "".join(f" | SLOW {b}" for b in bad))


def stop_manager(V, tid, key, uid):
    """Stop uid's manager and note whether it stopped (its time goes into
    the phase's "stops" check)."""
    ok = stop_user(uid)
    V.note(tid, key, ok, f"user@{uid}.service stopped: {ok}")


def as_user(user, args, unit=None):
    """Run this script as `user`, in a unit of the user's own manager."""
    u = f"-u {unit}" if unit else ""
    return sh(f"systemd-run -M {user}@ --user --wait -q -P {u} /usr/bin/python3 -I {ME} {args}", 60)


def last_json(out):
    for line in reversed(out.splitlines()):
        i = line.find("{")
        if i >= 0:
            try:
                return json.loads(line[i:])
            except ValueError:
                pass
    return {"unparsed": out[-500:]}


def user_json(user, args):
    """The JSON a run as `user` printed, read only if the run succeeded."""
    rc, out, err = as_user(user, args)
    if rc != 0:
        return {"_rc": rc, "failed": (err or out)[-300:]}
    j = last_json(out)
    j["_rc"] = rc
    return j


def counted(r, uid, count, cls):
    """A whole Count() reply for this caller (its MAC checked apart)."""
    p = r.get("parameters") if isinstance(r, dict) else None
    return (isinstance(p, dict) and set(p) == {"uid", "count", "class", "mac"} and p["uid"] == uid
            and p["count"] == count and p["class"] == cls and HEX64.match(str(p["mac"])) is not None)


def main_pid():
    rc, out, _ = sh(f"systemctl show -P MainPID {UNIT}")
    return int(out) if rc == 0 and out.isdigit() else -1


def journal_mark():
    """Where the journal ends now: its cursor, taken before the action whose
    lines are looked for, or None if it could not be read. A window from a
    cursor cannot start after a line the action wrote; one from a time could
    (--since=@t0 with t0 rounded to the millisecond started up to 0.5 ms
    after t0, and a step of the clock moves it: T311)."""
    rc, out, _ = sh("journalctl -b -n 0 --show-cursor --no-pager", 30)
    c = out.strip().rpartition("-- cursor: ")[2] if rc == 0 else ""
    return c if c and "'" not in c else None


def journal_after(mark, units):
    """The journal of `units` after `mark` (journal_mark), or None if it
    could not be read."""
    if mark is None:
        return None
    rc, out, _ = sh(f"journalctl -b -o cat --no-pager --after-cursor='{mark}' " + " ".join(f"-u {u}" for u in units), 30)
    return out if rc == 0 else None


def logged(mark, line, wait=5, times=1):
    """The service's own log line (its class for the caller), `times` times,
    after `mark` (journal_mark), waited for."""
    end = time.time() + wait
    while True:
        j = journal_after(mark, [UNIT])
        if j is not None and j.splitlines().count(line) == times:
            return True, f"{line} ({times}x)"
        if time.time() > end:
            return False, f"not {times}x in the journal: {line!r}; seen: {('(journal not read)' if j is None else j)[-600:]!r}"
        time.sleep(0.3)


def prop(unit, name, user=None):
    """One property of a unit, or None if systemctl failed."""
    m = f"-M {user}@ --user " if user else ""
    rc, out, _ = sh(f"systemctl {m}show -P {name} {unit}")
    return out if rc == 0 else None


def manager_env(uid):
    """The environment of uid's manager, started fresh; None if it could
    not be started or read."""
    if not stop_user(uid) or sh(f"systemctl start user@{uid}.service")[0] != 0:
        return None
    pid = prop(f"user@{uid}.service", "MainPID")
    if not pid or not pid.isdigit() or pid == "0":
        return None
    try:
        with open(f"/proc/{pid}/environ", "rb") as f:
            return dict(x.split("=", 1) for x in f.read().decode().split("\0") if "=" in x)
    except OSError:
        return None


OPENABLE_LOCKS = """
import json, os, re, sys
uid, found = os.getuid(), []
for top, _, files in os.walk("/run"):
    if not os.access(top, os.X_OK):
        continue
    for name in files:
        path = os.path.join(top, name)
        try:
            st = os.lstat(path)
            if st.st_uid == uid or st.st_mode & 0o170000 != 0o100000:
                continue
            os.close(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK))
        except OSError:
            continue
        found.append([path, st.st_dev, st.st_ino])
print(json.dumps(found))
"""


def openable_locks(user):
    """The lock files under /run that USER can open and does not own: by
    their name, or by a lock that is held on them now."""
    p = pwd.getpwnam(user)
    r = subprocess.run(["python3", "-I", "-c", OPENABLE_LOCKS], user=p.pw_uid, group=p.pw_gid,
                       extra_groups=os.getgrouplist(user, p.pw_gid), cwd="/", capture_output=True, text=True, timeout=60)
    if r.returncode != 0:
        return None, r.stderr[-300:]
    with open("/proc/locks") as f:
        held = {tuple(m.groups()) for m in re.finditer(r" ([0-9a-f]+):([0-9a-f]+):([0-9]+) ", f.read())}
    return [p for p, dev, ino in json.loads(r.stdout)
            if re.search(r"(^|[._-])(lock|lck)$", os.path.basename(p))
            or ("%02x" % os.major(dev), "%02x" % os.minor(dev), str(ino)) in held], ""


def sv16(V, user):
    """SV16: a lock is held by whoever can open its file, for reading too. So
    no lock file under /run that is not a person's own can be opened by them."""
    mine = {"/run/sv16.lock": 0o644, "/run/sv16-root.lock": 0o600, "/run/sv16-held": 0o644}
    fds = []
    for path, mode in mine.items():
        fds.append(os.open(path, os.O_RDWR | os.O_CREAT | os.O_EXCL, mode))
        os.fchmod(fds[-1], mode)
    fcntl.flock(fds[-1], fcntl.LOCK_EX)
    try:
        found, why = openable_locks(user)
    finally:
        for fd, path in zip(fds, mine):
            os.close(fd)
            os.unlink(path)
    V.note("SV16", "ran", found is not None, why or f"{len(found)} found")
    found = found or []
    V.note("SV16", "seen", {p for p in found if p in mine} == {"/run/sv16.lock", "/run/sv16-held"},
           "of the test's own three, the two that a person can open")
    # /run/sv is the test's own too: its programs and the app source they make.
    others = [p for p in found if p not in mine and not p.startswith("/run/sv/")]
    V.note("SV16", "none", others == [], f"others: {others}")


def secret_sha():
    with open(f"{STATE}/secret", "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def before(user, other, out_user, never_user):
    V = Verdicts({
        "SV1": ["count", "status", "uid", "caps", "nnp", "seccomp", "score", "passwd", "folder"],
        "SV2": ["a1", "a2", "other", "root", "reset", "a3", "other2"],
        "SV3": ["system", "system-log", "nobody", "nobody-log", "reset", "reset-log", "fp", "fp-moved", "fp-log", "boxed", "boxed-log"],
        "SV4": ["session", "session-reset", "app", "app-reset", "logs"],
        "SV5": ["start", "modes", "reply", "service-mac", "user-mac", "root", "core", "filter", "after"],
        "SV6": ["c1", "restart", "c2", "pid-restart", "kill", "c3", "pid-kill", "secret"],
        "SV7": ["stop", "inactive", "socket", "cgroup", "credentials", "folder", "processes", "again"],
        "SV9": ["repo", "install", "scope", "default", "granted", "granted-log", "host", "host-log", "removed"],
        "SV12": ["churn", "root", "threads", "limit"],
        "SV16": ["ran", "seen", "none"],
        "SV17": ["control", "broken", "called", "starts", "cost", "mended", "socket"],
        "SV18": ["area"] + [f"{k}-{c}" for k in ("assert", "required") for c in ("broken", "tries", "cost", "mended", "socket")],
        "SV10": [f"{k}-{c}" for k in ("out", "never") for c in ("before", "manager", "fails", "238", "nothing")] + ["stops", "quick-stops"]
                + ["person-env", "root-env", "edge-999", "edge-60000", "edge-60001", "unit-path", "folder-dropin", "runtime-dropin"],
    })
    uid = pwd.getpwnam(user).pw_uid
    ouid = pwd.getpwnam(other).pw_uid
    mgr = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service"
    carry = {}

    # SV1: hardened, as its own user with no capability, score in bound.
    r0 = call("Count")
    V.note("SV1", "count", counted(r0, 0, r0.get("parameters", {}).get("count", -1), "root"), r0)
    pid = main_pid()
    try:
        with open(f"/proc/{pid}/status") as f:
            status = f.read()
        V.note("SV1", "status", True, f"pid {pid}")
    except OSError as e:
        status = ""
        V.note("SV1", "status", False, f"pid {pid}: {e}")
    V.note("SV1", "uid", re.search(rf"^Uid:\s+{UID}\s+{UID}\s+{UID}\s+{UID}$", status, re.M), "Uid line")
    V.note("SV1", "caps", re.search(r"^CapEff:\s+0+$", status, re.M) and re.search(r"^CapBnd:\s+0+$", status, re.M), "CapEff and CapBnd 0")
    V.note("SV1", "nnp", re.search(r"^NoNewPrivs:\s+1$", status, re.M), "NoNewPrivs 1")
    V.note("SV1", "seccomp", re.search(r"^Seccomp:\s+2$", status, re.M), "Seccomp 2")
    rc, sec, err = sh(f"systemd-analyze security {UNIT} --no-pager")
    m = re.search(r"exposure level for \S+: ([0-9.]+)", sec)
    V.note("SV1", "score", rc == 0 and m and float(m.group(1)) <= 1.0, (sec.splitlines() or [err])[-1])
    rc, ident, _ = sh("getent passwd rouge-example")
    V.note("SV1", "passwd", rc == 0 and ident.startswith(f"rouge-example:x:{UID}:{UID}:"), ident)
    st = os.stat(STATE)
    V.note("SV1", "folder", st.st_uid == UID and st.st_mode & 0o7777 == 0o700, f"{STATE} {st.st_uid} {oct(st.st_mode)}")

    # SV2: the positive controls, each reply whole. The user's process counts
    # as "user", once and again; another user counts apart; root counts;
    # Reset empties every counter.
    a1 = user_json(user, "client Count")
    V.note("SV2", "a1", counted(a1, uid, a1.get("parameters", {}).get("count", -1), "user") and a1["parameters"]["count"] >= 1, a1)
    n1 = a1.get("parameters", {}).get("count", -10)
    a2 = user_json(user, "client Count")
    V.note("SV2", "a2", counted(a2, uid, n1 + 1, "user"), a2)
    o = user_json(other, "client Count")
    V.note("SV2", "other", counted(o, ouid, 1, "user"), o)
    rr = call("Count")
    V.note("SV2", "root", counted(rr, 0, r0.get("parameters", {}).get("count", -10) + 1, "root"), rr)
    rz = call("Reset")
    V.note("SV2", "reset", rz == {"parameters": {}}, rz)
    a3 = user_json(user, "client Count")
    V.note("SV2", "a3", counted(a3, uid, 1, "user"), a3)
    o2 = user_json(other, "client Count")
    V.note("SV2", "other2", counted(o2, ouid, 1, "user"), o2)

    # SV3: refusals, each proved by the service's own log line (its class
    # for the caller), not by the shared NotAllowed alone. A system unit with
    # an account of its own, which the service refuses; one as nobody, which
    # the crate refuses, because that ID says of no one who it is (T807); the
    # user asking for root's call; and a caller with one of the two signs of
    # an app and not the other (T807): a process in a Flatpak-named scope but
    # in no sandbox, and one in a sandbox but in no such scope. SV2 is the
    # control.
    mark = journal_mark()
    account = next(p for p in pwd.getpwall() if 0 < p.pw_uid < 1000 and p.pw_uid != UID)
    for key, name, line in (("system", account.pw_name, f"rouge-example: uid {account.pw_uid} (system): Count refused"),
                            ("nobody", "nobody", "caller refused: the peer has no user ID (1 refused so far)")):
        rc, n, _ = sh(f"systemd-run --wait -q -P -p User={name} /usr/bin/python3 -I {ME} client Count", 60)
        answer = last_json(n)
        V.note("SV3", key, rc == 0 and answer == {"error": NA, "parameters": {}}, f"{name}: {answer}")
        V.note("SV3", f"{key}-log", *logged(mark, line))
    mark = journal_mark()
    ur = user_json(user, "client Reset")
    V.note("SV3", "reset", ur.get("_rc") == 0 and ur.get("error") == NA, ur)
    V.note("SV3", "reset-log", *logged(mark, f"rouge-example: uid {uid} (user): Reset refused"))
    mark = journal_mark()
    fp = user_json(user, f"moved {mgr}/app.slice/app-flatpak-org.example.Fake-1.scope Count")
    V.note("SV3", "fp", fp.get("error") == NA, fp)
    V.note("SV3", "fp-moved", fp.get("moved_to", "").endswith("/app-flatpak-org.example.Fake-1.scope"), fp.get("moved_to"))
    V.note("SV3", "fp-log", *logged(mark, f"uid {uid}: caller refused: in an app's scope and in no app's sandbox (1 refused so far)"))
    main0, mark = main_pid(), journal_mark()
    # The crate logs the first of its refusals and one in a hundred: a fresh
    # start of the service makes this one the first.
    rc, _, err = sh(f"systemctl restart {UNIT}")
    bx = user_json(user, "boxed Count")
    V.note("SV3", "boxed", rc == 0 and main_pid() != main0 and bx.get("info") is True and bx.get("error") == NA, f"{bx} {err}")
    V.note("SV3", "boxed-log", *logged(mark, f"uid {uid}: caller refused: in an app's sandbox and in no app's scope (1 refused so far)"))

    # SV4: the forged control group of T213. The user's process moves itself
    # into session.slice and into a scope named after a system app; the move
    # must succeed (else this proves nothing), and the service must see the
    # user and nothing more: Count as "user", Reset refused.
    mark = journal_mark()
    for key, tgt in (("session", f"{mgr}/session.slice/fake-shell.scope"), ("app", f"{mgr}/app.slice/app-org.rouge.Settings-9.scope")):
        rel = tgt[len("/sys/fs/cgroup"):]
        c = user_json(user, f"moved {tgt} Count")
        V.note("SV4", key, c.get("moved_to") == rel and c.get("parameters", {}).get("class") == "user"
               and c.get("parameters", {}).get("uid") == uid, c)
        r = user_json(user, f"moved {tgt} Reset")
        V.note("SV4", f"{key}-reset", r.get("moved_to") == rel and r.get("error") == NA, r)
    V.note("SV4", "logs", *logged(mark, f"rouge-example: uid {uid} (user): Reset refused", times=2))

    # SV5: the per-user half: its state and secret in the user's folder, its
    # reply whole and both MACs right, the unit's lines as the guide says.
    home = pwd.getpwnam(user).pw_dir
    d = f"{home}/config/xdg/state/rouge-example"
    rc, o5, e5 = sh(f"systemctl -M {user}@ --user start {UUNIT}", 60)
    V.note("SV5", "start", rc == 0, f"rc={rc} {e5}")
    modes = {p: os.stat(p) for p in (d, f"{d}/secret", f"{d}/last.json") if os.path.exists(p)}
    V.note("SV5", "modes", len(modes) == 3 and all(s.st_uid == uid for s in modes.values())
           and modes[d].st_mode & 0o7777 == 0o700 and all(modes[p].st_mode & 0o7777 == 0o600 for p in (f"{d}/secret", f"{d}/last.json")),
           {p: (s.st_uid, oct(s.st_mode)) for p, s in modes.items()})
    try:
        last = json.load(open(f"{d}/last.json"))
        rep = last["reply"]
    except (OSError, ValueError, KeyError, TypeError) as e:
        last, rep = {}, {}
        V.note("SV5", "reply", False, e)
    else:
        V.note("SV5", "reply", set(last) == {"reply", "user_mac"} and counted({"parameters": rep}, uid, rep.get("count"), "user")
               and rep.get("count") == 4, last)  # after SV2's reset: a3, SV4's two, this one
    text = f"{rep.get('uid')}:{rep.get('count')}".encode()
    with open(f"{STATE}/secret", "rb") as f:
        smac = hmac.new(f.read(), text, hashlib.sha256).hexdigest()
    V.note("SV5", "service-mac", rep.get("mac") == smac, f"{rep.get('mac')} == {smac}")
    with open(f"{d}/secret", "rb") as f:
        umac = hmac.new(f.read(), text, hashlib.sha256).hexdigest()
    V.note("SV5", "user-mac", last.get("user_mac") == umac, f"{last.get('user_mac')} == {umac}")
    top = sorted(os.listdir(home))
    V.note("SV5", "root", top == ["apps", "config", "files", "trash"], f"the folder's root: {top}")
    rc, props, _ = sh(f"systemctl -M {user}@ --user show -p LimitCORE -p SystemCallFilter -p After {UUNIT}")
    p5 = dict(line.split("=", 1) for line in props.splitlines() if "=" in line)
    V.note("SV5", "core", rc == 0 and p5.get("LimitCORE") == "0", f"LimitCORE={p5.get('LimitCORE')}")
    # The resulting allow list (@system-service less @privileged and
    # @resources): none of their calls in it.
    filt = p5.get("SystemCallFilter", "").split()
    V.note("SV5", "filter", rc == 0 and len(filt) > 50 and not filt[0].startswith("~")
           and not {"setuid", "mount", "setrlimit", "sched_setscheduler"} & set(filt), " ".join(filt)[:200])
    V.note("SV5", "after", rc == 0 and "rouge-example.socket" not in p5.get("After", ""), f"After={p5.get('After')}")

    # SV6: a restart and a kill keep the count and the secret; each is a new
    # process (its main PID changed). Killed six times in a row, more often
    # than systemd's own start limit lets a service come back.
    h1 = secret_sha()
    c1 = call("Count")
    n1 = 1  # root's first since SV2's Reset
    V.note("SV6", "c1", counted(c1, 0, n1, "root"), c1)
    p1 = main_pid()
    rc, _, e = sh(f"systemctl restart {UNIT}")
    V.note("SV6", "restart", rc == 0, f"rc={rc} {e}")
    c2 = call("Count")
    p2 = main_pid()
    V.note("SV6", "c2", counted(c2, 0, n1 + 1, "root"), c2)
    V.note("SV6", "pid-restart", p1 > 0 and p2 > 0 and p2 != p1, f"{p1} then {p2}")
    kills, start = [], time.time()
    for _ in range(6):
        kills.append(sh(f"systemctl kill -s KILL {UNIT}")[0])
        for _ in range(50):
            if sh(f"systemctl is-active {UNIT}")[1] != "active":
                break
            time.sleep(0.1)
        c3 = call("Count")
    p3 = main_pid()
    V.note("SV6", "kill", kills == [0] * 6, f"rc={kills}, in {time.time() - start:.1f} s")
    V.note("SV6", "c3", counted(c3, 0, n1 + 7, "root"), c3)
    V.note("SV6", "pid-kill", p3 > 0 and p3 not in (p1, p2), f"{p2} then {p3}")
    h2 = secret_sha()
    V.note("SV6", "secret", HEX64.match(h1) and h1 == h2, f"{h1[:16]} then {h2[:16]}")

    # SV7: stopped, it leaves nothing but its socket; each checked on its own.
    rc, _, e = sh(f"systemctl stop {UNIT}")
    V.note("SV7", "stop", rc == 0, f"rc={rc} {e}")
    V.note("SV7", "inactive", prop(UNIT, "ActiveState") == "inactive", "ActiveState")
    V.note("SV7", "socket", prop("rouge-example.socket", "ActiveState") == "active", "the socket's ActiveState")
    V.note("SV7", "cgroup", not os.path.exists(f"/sys/fs/cgroup/system.slice/{UNIT}"), "no control group")
    V.note("SV7", "credentials", not os.path.exists(f"/run/credentials/{UNIT}"), "no credentials folder")
    V.note("SV7", "folder", sorted(os.listdir("/run/rouge-example")) == ["socket"], sorted(os.listdir("/run/rouge-example")))
    procs = [p for p in os.listdir("/proc") if p.isdigit() and os.path.exists(f"/proc/{p}") and _owner(p) == UID]
    V.note("SV7", "processes", procs == [], f"processes of {UID}: {procs}")
    c4 = call("Count")
    V.note("SV7", "again", counted(c4, 0, n1 + 8, "root"), f"next Count (activated again): {c4}")
    sv9(V, user, uid)
    sv10(V, user, out_user, never_user)
    sv17(V)
    sv18(V)
    # Last: its flood of connections must not hide the others' log lines.
    last_root = sv12(V, user)
    sv16(V, user)
    carry["secret"] = secret_sha()
    carry["next"] = (last_root or 0) + 1
    res = V.results(["SV1", "SV2", "SV3", "SV4", "SV5", "SV6", "SV7", "SV9", "SV10", "SV12", "SV16", "SV17", "SV18"],
                    needs={"SV3": ["SV2"], "SV4": ["SV2"], "SV10": ["SV5"], "SV12": ["SV2"]})
    return res, carry


# SV17: how long the caller goes on, and what is allowed in that time: the
# starts that waits of 1 to 5 s give are about 15, one a second 60.
SV17_SECONDS = 60
SV17_STARTS = 30
SV17_COST = 10.0  # seconds of processor time over an idle machine's
SV17_DROPIN = f"/run/systemd/system/{UNIT}.d/sv17.conf"
SV17_MENDED = "/run/sv17-mended"


def busy_seconds():
    """The processor time all of the machine has spent, but for idling."""
    with open("/proc/stat") as f:
        t = [int(x) for x in f.readline().split()[1:9]]
    return (sum(t) - t[3] - t[4]) / os.sysconf("SC_CLK_TCK")


def sv17(V):
    """SV17 (T2574): a service whose start fails each time is called without
    pause, then its reason is taken away. A drop-in makes the start fail while
    a file is absent. Only the service is touched, never its socket."""
    def starts(mark):
        rc, out, _ = sh(f"journalctl -b -o cat --no-pager --after-cursor='{mark}' UNIT={UNIT} "
                        "MESSAGE_ID=7d4958e842da4a758f6c1cdc7b36dcc5", 30)
        return len(out.splitlines()) if rc == 0 else -1

    def once():
        try:
            r = call("Count")
        except OSError as e:
            return type(e).__name__, None
        return ("closed" if r == {"closed": True} else "answered"), r

    since = prop("rouge-example.socket", "ActiveEnterTimestampMonotonic")
    how, r = once()
    V.note("SV17", "control", how == "answered", f"before: {how} {r}")
    try:
        os.makedirs(os.path.dirname(SV17_DROPIN), exist_ok=True)
        with open(SV17_DROPIN, "w") as f:
            f.write(f"[Service]\nExecStartPre=/usr/bin/test -e {SV17_MENDED}\n")
        rc1 = sh("systemctl daemon-reload")[0]
        rc2 = sh(f"systemctl stop {UNIT}")[0]
        V.note("SV17", "broken", rc1 == 0 and rc2 == 0, f"drop-in loaded rc={rc1}, stopped rc={rc2}")
        idle0 = busy_seconds()
        time.sleep(5)
        idle = (busy_seconds() - idle0) / 5
        mark = journal_mark()
        got, busy0, own0, t0 = {}, busy_seconds(), time.process_time(), time.monotonic()
        while time.monotonic() - t0 < SV17_SECONDS:
            how, _ = once()
            got[how] = got.get(how, 0) + 1
        took = time.monotonic() - t0
        busy, own = busy_seconds() - busy0, time.process_time() - own0
        n = starts(mark) if mark else -1
        cost = busy - own - idle * took
        V.note("SV17", "called", sum(got.values()) > 0 and "answered" not in got, f"in {took:.0f} s the caller got {got}")
        V.note("SV17", "starts", 2 <= n <= SV17_STARTS, f"{n} starts in {took:.0f} s (at most {SV17_STARTS})")
        V.note("SV17", "cost", cost <= SV17_COST,
               f"{cost:.1f} s of processor time (at most {SV17_COST}): the machine {busy:.1f} s, the caller itself "
               f"{own:.1f} s, idle before {idle:.3f} s a second")
        open(SV17_MENDED, "w").close()
        t0 = time.monotonic()
        how, r = once()
        count = (r or {}).get("parameters", {}).get("count")
        V.note("SV17", "mended", how == "answered" and counted(r, 0, count, "root"),
               f"one call after the reason was gone: {how} after {time.monotonic() - t0:.1f} s {r}")
        now = prop("rouge-example.socket", "ActiveEnterTimestampMonotonic")
        V.note("SV17", "socket", since not in (None, "", "0") and now == since and prop("rouge-example.socket", "ActiveState") == "active",
               f"the socket never stopped: active since {since} then {now}")
    finally:
        for path in (SV17_DROPIN, SV17_MENDED):
            if os.path.exists(path):
                os.unlink(path)
        sh("systemctl daemon-reload")


# SV18: a start that fails before the program runs. The waits of
# rouge-start-gate@ give about one try a second.
SV18_SECONDS = 20
SV18_TRIES = 40
SV18_COST = 5.0  # seconds of processor time over an idle machine's
SV18_NEEDED = "sv18-needed.service"


def sv18(V):
    """SV18 (T2574): the service's start is stopped before its program, by an
    assert and then by a required unit that fails, while the socket is called
    without pause. The required unit is made here and paced as
    rouge-machine-area.service is, which is looked at too: the area itself is
    not broken under the other parts."""
    gate = "rouge-start-gate@rouge-machine-area.service"
    after = sh("systemctl show -p After --value rouge-machine-area.service")[1]
    V.note("SV18", "area", gate in after.split(), f"the machine area's unit waits for {gate}: After={after.strip()}")
    needed = f"/run/systemd/system/{SV18_NEEDED}"
    for kind, lines in (("assert", f"AssertPathExists={SV17_MENDED}"),
                        ("required", f"Requires={SV18_NEEDED}\nAfter={SV18_NEEDED}")):
        since = prop("rouge-example.socket", "ActiveEnterTimestampMonotonic")
        try:
            os.makedirs(os.path.dirname(SV17_DROPIN), exist_ok=True)
            with open(SV17_DROPIN, "w") as f:
                f.write(f"[Unit]\n{lines}\n")
            with open(needed, "w") as f:
                f.write("[Unit]\nWants=rouge-start-gate@sv18-needed.service\nAfter=rouge-start-gate@sv18-needed.service\n"
                        f"[Service]\nType=oneshot\nExecStart=/usr/bin/test -e {SV17_MENDED}\n")
            rc1 = sh("systemctl daemon-reload")[0]
            rc2 = sh(f"systemctl stop {UNIT} {SV18_NEEDED}")[0]
            V.note("SV18", f"{kind}-broken", rc1 == 0 and rc2 == 0, f"drop-in loaded rc={rc1}, stopped rc={rc2}")
            idle0 = busy_seconds()
            time.sleep(5)
            idle = (busy_seconds() - idle0) / 5
            mark = journal_mark()
            got, busy0, own0, t0 = {}, busy_seconds(), time.process_time(), time.monotonic()
            while time.monotonic() - t0 < SV18_SECONDS:
                try:
                    how = "closed" if call("Count") == {"closed": True} else "answered"
                except OSError as e:
                    how = type(e).__name__
                got[how] = got.get(how, 0) + 1
            took = time.monotonic() - t0
            cost = busy_seconds() - busy0 - (time.process_time() - own0) - idle * took
            rc, out, _ = sh(f"journalctl -b -o cat --no-pager --after-cursor='{mark}' UNIT={UNIT}", 120)
            n = sum(1 for line in out.splitlines() if line.startswith(("Assertion failed", "Dependency failed")))
            n = n if mark and rc == 0 else -1
            V.note("SV18", f"{kind}-tries", 2 <= n <= SV18_TRIES and "answered" not in got,
                   f"{n} failed starts in {took:.0f} s (at most {SV18_TRIES}), the caller got {got}")
            V.note("SV18", f"{kind}-cost", cost <= SV18_COST,
                   f"{cost:.1f} s of processor time (at most {SV18_COST}), idle before {idle:.3f} s a second")
            open(SV17_MENDED, "w").close()
            how, r = "", None
            t0 = time.monotonic()
            # A try that was under way when the reason went can still close one call.
            while how != "answered" and time.monotonic() - t0 < 10:
                try:
                    r = call("Count")
                    how = "closed" if r == {"closed": True} else "answered"
                except OSError as e:
                    how = type(e).__name__
            V.note("SV18", f"{kind}-mended", how == "answered",
                   f"after the reason was gone: {how} after {time.monotonic() - t0:.1f} s {r}")
            now = prop("rouge-example.socket", "ActiveEnterTimestampMonotonic")
            V.note("SV18", f"{kind}-socket", since not in (None, "", "0") and now == since,
                   f"the socket never stopped: active since {since} then {now}")
        finally:
            for path in (SV17_DROPIN, SV17_MENDED, needed):
                if os.path.exists(path):
                    os.unlink(path)
            sh("systemctl daemon-reload")


# The service's threads: the accepting one and PER_UID + TOTAL that serve
# (os/services/example/src/main.rs).
THREADS = 1 + 4 + 32


def sv12(V, user):
    """SV12: one user opens and closes connections as fast as four processes
    can, for twenty seconds; meanwhile root calls Count() again and again,
    and gets in every time. The service's task count never passes its fixed
    number of threads, and never meets TasksMax= (pids.events). Returns
    root's last count."""
    cg = f"/sys/fs/cgroup/system.slice/{UNIT}"
    first = call("Count")
    n = first.get("parameters", {}).get("count") if counted(first, 0, first.get("parameters", {}).get("count"), "root") else None
    rc, tmax, _ = sh(f"systemctl show -P TasksMax {UNIT}")

    def events():
        try:
            with open(f"{cg}/pids.events") as f:
                return int(dict(line.split() for line in f.read().splitlines()).get("max", -1))
        except (OSError, ValueError):
            return -1

    ev0 = events()
    churner = subprocess.Popen(f"systemd-run -M {user}@ --user --wait -q -P /usr/bin/python3 -I {ME} churn 20",
                               shell=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    calls, bad, peak = 0, [], 0
    while churner.poll() is None:
        try:
            with open(f"{cg}/pids.current") as f:
                peak = max(peak, int(f.read()))
        except (OSError, ValueError):
            pass
        try:
            r = call("Count")
        except OSError as e:
            r = {"oserror": str(e)}
        calls += 1
        if n is not None and counted(r, 0, n + 1, "root"):
            n += 1
        else:
            bad.append(r)
        time.sleep(0.05)
    out, err = churner.communicate()
    made = last_json(out).get("connections", 0)
    V.note("SV12", "churn", churner.returncode == 0 and made >= 2000, f"rc={churner.returncode} {made} connections opened and closed {err[-200:]}")
    V.note("SV12", "root", n is not None and calls >= 50 and bad == [], f"{calls} calls by root, {len(bad)} not served: {bad[:3]}")
    V.note("SV12", "threads", 0 < peak <= THREADS, f"the service's tasks at most {peak} (its threads: {THREADS}; TasksMax={tmax})")
    ev1 = events()
    V.note("SV12", "limit", rc == 0 and ev0 >= 0 and ev1 == ev0, f"pids.events max: {ev0} then {ev1}")
    return n


def churn(seconds):
    """As a user: four processes connect and close, as fast as they can."""
    end = time.time() + float(seconds)
    rd, wr = os.pipe()
    kids = []
    for _ in range(4):
        pid = os.fork()
        if pid == 0:
            os.close(rd)
            k = 0
            while time.time() < end:
                s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                try:
                    s.connect(SOCKET)
                    k += 1
                except OSError:
                    pass
                s.close()
            os.write(wr, f"{k}\n".encode())
            os._exit(0)
        kids.append(pid)
    os.close(wr)
    for pid in kids:
        os.waitpid(pid, 0)
    with os.fdopen(rd) as f:
        total = sum(int(x) for x in f.read().split())
    print(json.dumps({"connections": total}))


APP = "org.rouge.Test.Hy-Phen"


def sv9(V, user, uid):
    """SV9: a real Flatpak sandbox, of an app whose id holds a '-' (Flatpak
    writes it \\x2d in the scope's name). By default it cannot see the
    socket. Given the socket's folder (asked for on the command line and
    allowed by a grant file of that app's: since the Flatpak ceiling, T277,
    a command-line flag alone widens nothing), it makes a real Count() call (the
    service's own per-user client, shipped in the app) and is refused as a
    sandbox of that app: the reply and the service's log line. Given the
    whole host, it reaches the socket under /run/host/root and is seen as a
    sandbox of that app (its log line; there the call is D-Bus's first
    bytes, so the service logs a bad request). Made from the small signed
    repository of os/tests/flatpak-repo.sh, with no network; the app and the
    remote are removed after."""
    rc, out, err = sh("bash /run/sv/flatpak-repo.sh /run/sv/fr", 300)
    fpr = out.splitlines()[-1] if out else ""
    if not V.note("SV9", "repo", rc == 0 and re.match(r"^[0-9A-F]{40}$", fpr), f"rc={rc} {fpr} {err[-300:]}"):
        return
    # The app: the per-user client and what it loads, and the loader, in
    # /app; run through that loader, so the runtime's libraries do not
    # matter.
    rc, out, err = sh(f"""set -e; export GNUPGHOME=/run/sv/fr/gnupg; arch=$(flatpak --default-arch); a=/run/sv/fr/hy
mkdir -p $a/files/bin $a/files/lib $a/export
bin=/usr/libexec/rouge-example/rouge-example-user
for loader in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do [ -e "$loader" ] && break; done
cp -L $bin $a/files/bin/
for l in $("$loader" --list $bin | grep -o '/[^ ]*') "$loader"; do cp -L "$l" $a/files/lib/; done
ln -sf "$(basename "$loader")" $a/files/lib/ld.so
printf '[Application]\\nname={APP}\\nruntime=org.rouge.Test.Platform/%s/1\\nsdk=org.rouge.Test.Platform/%s/1\\ncommand=bash\\n' $arch $arch > $a/metadata
flatpak build-export --gpg-sign={fpr} --gpg-homedir=$GNUPGHOME /run/sv/fr/repo $a stable >/dev/null
flatpak build-update-repo --gpg-sign={fpr} --gpg-homedir=$GNUPGHOME /run/sv/fr/repo >/dev/null
gpgconf --kill all || true; chmod -R a+rX /run/sv/fr/repo /run/sv/fr/key.gpg
U="systemd-run -M {user}@ --user --wait -q -P"
$U flatpak --user remote-delete --force sv 2>/dev/null || true
$U flatpak --user remote-add --gpg-import=/run/sv/fr/key.gpg sv file:///run/sv/fr/repo
$U flatpak --user install -y --noninteractive sv {APP}""", 300)
    if not V.note("SV9", "install", rc == 0, f"rc={rc} {out[-200:]} {err[-300:]}"):
        return
    run = f"systemd-run -M {user}@ --user --wait -q -P flatpak run"
    rc, out, err = sh(f"""{run} {APP} -c 'while read -r l; do printf "%s\\n" "$l"; done < /proc/self/cgroup'""")
    V.note("SV9", "scope", rc == 0 and re.search(r"/app-flatpak-org\.rouge\.Test\.Hy\\x2dPhen-[0-9]+\.scope$", out), out or err)
    rc, out, err = sh(f"{run} {APP} -c 'for p in /run/rouge-example /run/host/root/run/rouge-example; do [ -e $p ] && echo seen: $p; done; echo looked'")
    V.note("SV9", "default", rc == 0 and out == "looked", out or err)
    # The real call, from inside the sandbox granted the socket's folder.
    # The grant is what lets the flag through (os/docs/flatpak-ceiling.md):
    # root's file for this one app id, removed after.
    grant = f"/var/lib/rouge/flatpak/grants/{APP}"
    with open(grant, "w") as f:
        f.write("rouge-flatpak-grant 1\nfilesystem /run/rouge-example\nfilesystem host\n")
    os.chmod(grant, 0o644)
    mark = journal_mark()
    client = "STATE_DIRECTORY=/tmp /app/lib/ld.so --library-path /app/lib /app/bin/rouge-example-user"
    rc, out, err = sh(f"{run} --filesystem=/run/rouge-example {APP} -c '[ -S {SOCKET} ] && echo seen; {client}; echo rc=$?' 2>&1")
    V.note("SV9", "granted", rc == 0 and out.splitlines() == ["seen", f"rouge-example-user: refused: {NA}", "rc=1"], out or err)
    V.note("SV9", "granted-log", *logged(mark, f"rouge-example: uid {uid} (sandbox {APP}): Count refused"))
    mark = journal_mark()
    path = f"/run/host/root{SOCKET}"
    # busctl opens the socket and sends D-Bus's first bytes (a NUL, then
    # AUTH): the service checks the caller, then reads an empty message.
    rc, out, err = sh(f"{run} --filesystem=host {APP} -c '[ -S {path} ] && echo seen; busctl --address=unix:path={path} status >/dev/null 2>&1; echo rc=$?'")
    V.note("SV9", "host", rc == 0 and out.splitlines() == ["seen", "rc=1"], out or err)
    V.note("SV9", "host-log", *logged(mark, f"rouge-example: uid {uid} (sandbox {APP}): bad request"))
    os.unlink(grant)
    U = f"systemd-run -M {user}@ --user --wait -q -P"
    rc, _, err = sh(f"{U} flatpak --user uninstall -y --noninteractive {APP} && {U} flatpak --user remote-delete --force sv", 120)
    V.note("SV9", "removed", rc == 0, f"the app and the remote removed: rc={rc} {err[-200:]}")


def sv10(V, user, out_user, never_user):
    """SV10: the PAM line that gives the user's manager the folder's XDG
    paths. A person whose folder is not mounted (signed out: the empty mount
    point; never signed in: no folder): the manager, started by root, runs
    the per-user half, which fails with 238 (STATE_DIRECTORY) and writes
    nothing (the folder as it was, hidden names included; absent stays
    absent). A person's manager gets XDG_STATE_HOME and XDG_CACHE_HOME and
    nothing else of the session; root's, 999's and 60001's none, 60000's the
    two (the edges of the PAM line's range); the
    manager reads no unit from the folder (its unit path there holds only
    places that cannot exist, and a drop-in planted under ~/config/xdg has
    no effect, while the same in the runtime folder does)."""
    def look(home):
        """The folder as it is: absent, or its owner, all twelve mode bits
        and every name in it, hidden ones too."""
        try:
            st = os.lstat(home)
        except FileNotFoundError:
            return "absent"
        except OSError as e:
            return f"unreadable: {e}"
        try:
            names = sorted(os.listdir(home))
        except OSError as e:
            names = f"unreadable: {e}"
        return (st.st_uid, oct(st.st_mode & 0o7777), names)

    for key, u, want in (("out", out_user, (0, "0o700", [])), ("never", never_user, "absent")):
        uid = pwd.getpwnam(u).pw_uid
        home = pwd.getpwnam(u).pw_dir
        was = look(home)
        V.note("SV10", f"{key}-before", was == want, f"{home}: {was}")
        rc, _, err = sh(f"systemctl start user@{uid}.service", 60)
        V.note("SV10", f"{key}-manager", rc == 0, f"the manager started: rc={rc} {err[-200:]}")
        inv0 = prop(UUNIT, "InvocationID", u)
        rc, _, err = sh(f"systemctl -M {u}@ --user start {UUNIT}", 60)
        inv1, st238 = prop(UUNIT, "InvocationID", u), prop(UUNIT, "ExecMainStatus", u)
        V.note("SV10", f"{key}-fails", rc != 0 and inv1 not in (None, "", inv0), f"rc={rc} invocation {inv0!r} then {inv1!r} {err[-200:]}")
        V.note("SV10", f"{key}-238", st238 == "238", f"ExecMainStatus={st238}")
        now = look(home)
        V.note("SV10", f"{key}-nothing", now == was, f"{home}: {was} then {now}")
        stop_manager(V, "SV10", f"{key}-stopped", uid)
    xdg = {"XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME"}
    others = {"FLATPAK_USER_DIR", "FLATPAK_APP_DATA_DIR", "GNUPGHOME", "HISTFILE", "PYTHON_HISTORY", "SQLITE_HISTORY"}
    pw = pwd.getpwnam(user)
    env = manager_env(pw.pw_uid) or {}
    # Only the state and cache folders: with XDG_CONFIG_HOME or XDG_DATA_HOME
    # the manager would read units, drop-ins, user.conf.d and environment.d
    # from the person's folder (T255).
    V.note("SV10", "person-env", {k: env.get(k) for k in xdg} == {
        "XDG_CONFIG_HOME": None, "XDG_DATA_HOME": None,
        "XDG_STATE_HOME": f"{pw.pw_dir}/config/xdg/state", "XDG_CACHE_HOME": f"{pw.pw_dir}/config/cache"} and not (others & set(env)),
        {k: v for k, v in env.items() if k in xdg | others})
    env0 = manager_env(0)
    V.note("SV10", "root-env", env0 is not None and not ((xdg | others) & set(env0)), {k: v for k, v in (env0 or {}).items() if k.startswith("XDG")})
    stop_manager(V, "SV10", "root-stopped", 0)
    # The range's edges (the PAM line's two conditions): 999 and 60001 get
    # nothing, 60000 gets the two. Users made for this, removed after.
    for n, gets in ((999, False), (60000, True), (60001, False)):
        name = f"svedge{n}"
        rc, _, err = sh(f"getent passwd {n} >/dev/null || useradd -u {n} -M -d /home/{name} {name}")
        e = manager_env(n) if rc == 0 else None
        have = {k: e.get(k) for k in xdg if k in e} if e is not None else None
        home = (pwd.getpwuid(n).pw_dir if rc == 0 else "")
        want = {"XDG_STATE_HOME": f"{home}/config/xdg/state", "XDG_CACHE_HOME": f"{home}/config/cache"} if gets else {}
        V.note("SV10", f"edge-{n}", e is not None and have == want and not (others & set(e)), f"rc={rc} {err} {have}")
        stop_manager(V, "SV10", f"edge-{n}-stopped", n)
        if sh(f"getent passwd {name}")[0] == 0:
            sh(f"userdel {name}")
    # The manager reads no unit from the person's folder: every place of its
    # unit path under the folder is one that cannot exist (the folder's root
    # holds only apps, config and user, and cannot be written).
    rc, up, _ = sh(f"systemctl -M {user}@ --user show -P UnitPath")
    inside = [p for p in up.split() if p.startswith(pw.pw_dir + "/")]
    V.note("SV10", "unit-path", rc == 0 and up != "" and all(
        p[len(pw.pw_dir) + 1:].split("/")[0] not in ("apps", "config", "user") and not os.path.exists(p) for p in inside), up[:400])
    # A drop-in planted in the folder has no effect after the manager
    # restarts; the same drop-in in the runtime folder does (the control).
    uid = pw.pw_uid
    planted = {"folder": f"{pw.pw_dir}/config/xdg/config/systemd/user/{UUNIT}.d",
               "runtime": f"/run/user/{uid}/systemd/user/{UUNIT}.d"}

    def env_after_restart():
        stopped = stop_user(uid)
        rc, _, _ = sh(f"systemctl start user@{uid}.service && timeout 60 systemctl -M {user}@ --user is-system-running --wait", 90)
        rc = rc if stopped else 1
        e = prop(UUNIT, "Environment", user)
        return rc == 0 and e is not None, e or ""

    def plant(where):
        d = planted[where]
        rc, _, _ = sh(f"install -d -o {uid} -g {pw.pw_gid} -m 0755 '{d}' && printf '[Service]\\nEnvironment=SV10_MARK={where}\\n' > '{d}/sv10.conf' && chown {uid}:{pw.pw_gid} '{d}/sv10.conf'")
        return rc == 0 and os.path.exists(f"{d}/sv10.conf")

    ok = plant("folder")
    good, e = env_after_restart()
    V.note("SV10", "folder-dropin", ok and good and "SV10_MARK" not in e, f"planted={ok} restart and read: {good} Environment={e!r}")
    ok = plant("runtime")
    good, e = env_after_restart()
    V.note("SV10", "runtime-dropin", ok and good and "SV10_MARK=runtime" in e.split(), f"planted={ok} restart and read: {good} Environment={e!r}")
    for d in planted.values():
        sh(f"rm -rf '{d}'")
    stop_user(uid)
    sh(f"systemctl start user@{uid}.service")
    note_stops(V, "SV10")
    quick_stops(V)


def after(user, want_secret, want_next):
    V = Verdicts({
        "SV8": ["count", "secret", "modes", "socket"],
        "SV15": ["made", "time", "order", "nothing", "total", "filler", "reclaim"],
        "SV13": ["limits", "own-limit", "service-at-limit", "account-made", "account-renamed", "account-password",
                 "room-again", "service-after", "account-wiped", "inside", "inside-removed", "full-again"] + [f"full-{n}" for n in LIMITS],
        "SV14": ["bluetooth-stopped", "stopped", "old-layout", "holds-state", "closed", "killed-copying", "nothing-lost-1", "stop-1",
                 "killed-exchanged", "nothing-lost-2", "stop-2", "started", "nothing-lost", "limits", "service"],
        "SV11": ["control", "stopped", "stops"] + [f"{k}-{c}" for k in "abc" for c in ("socket", "job", "refused", "nothing")]
                + ["a-unmounted", "b-failed", "c-masked"],
    })
    r = call("Count")
    V.note("SV8", "count", counted(r, 0, int(want_next), "root"), f"after the reboot: Count {r} (expected {want_next})")
    V.note("SV8", "secret", secret_sha() == want_secret, f"{secret_sha()[:16]} (expected {want_secret[:16]})")
    st = {p: os.stat(p) for p in (STATE, f"{STATE}/secret", f"{STATE}/counts.json")}
    V.note("SV8", "modes", all(s.st_uid == UID for s in st.values()) and st[STATE].st_mode & 0o7777 == 0o700
           and all(st[p].st_mode & 0o7777 == 0o600 for p in (f"{STATE}/secret", f"{STATE}/counts.json")),
           {p: (s.st_uid, oct(s.st_mode)) for p, s in st.items()})
    V.note("SV8", "socket", prop("rouge-example.socket", "ActiveState") == "active", "socket active")
    # One that cannot run leaves the others theirs: a fault is its result.
    for tid, part in (("SV15", sv15), ("SV13", sv13), ("SV14", sv14)):
        try:
            part(V)
        except Exception as e:  # noqa: BLE001
            V.note(tid, "ran", False, f"{type(e).__name__}: {e}")
    sv11(V, call("Count"))
    return V.results(["SV8", "SV15", "SV13", "SV14", "SV11"], needs={"SV11": ["SV8"]})


def journal_of(boot, unit):
    """(seconds since the start, message) of every entry about unit in the
    journal of that start, -1 the one before (the TEST image keeps it)."""
    rc, out, _ = sh(f"journalctl -b {boot} -u {unit} -o json --no-pager")
    entries = [json.loads(line) for line in out.splitlines()] if rc == 0 else []
    return [(int(e["__MONOTONIC_TIMESTAMP"]) / 1e6, str(e.get("MESSAGE", ""))) for e in entries]


def sv15(V):
    """SV15: the partition's metadata has its room, and keeps it (spec 26
    section 10). The disk was made with it (os/tools/make-disk-subvol), so at
    the first start the unit ran, before the account service, and found
    nothing to do, as at this one; the metadata's total is what the rule says
    for this disk, only anchors are in its folder, and btrfs takes no metadata
    chunk back of its own. The rule is stated here again, so that a change of
    it in the program alone is seen."""
    unit = "rouge-metadata-room.service"
    first = journal_of(-1, unit)
    said = [m for _, m in first if m.startswith("metadata room:")]
    V.note("SV15", "made", len(said) == 1 and said[0].endswith("nothing to do"), f"the first start: {said}")
    starting = [t for t, m in first if m.startswith("Starting ")]
    finished = [t for t, m in first if m.startswith("Finished ")]
    took = finished[0] - starting[0] if starting and finished else -1
    V.note("SV15", "time", 0 <= took <= 60, f"the unit took {took:.1f} s on this disk (at most 60)")
    # The account service's first line: a simple unit says only "Started ".
    accounts = [t for t, m in journal_of(-1, "rouge-accounts.service") if m.startswith(("Starting ", "Started "))]
    V.note("SV15", "order", bool(finished and accounts) and finished[0] <= accounts[0],
           f"the room done at {finished[:1]} s, the account service starting at {accounts[:1]} s")
    now = [m for _, m in journal_of(0, unit) if m.startswith("metadata room:")]
    V.note("SV15", "nothing", len(now) == 1 and now[0].endswith("nothing to do"), f"this start: {now}")
    rc, usage, err = sh("btrfs filesystem usage -b /var/lib/rouge/machine")
    size = re.search(r"Device size:\s+(\d+)", usage)
    total = re.search(r"^Metadata,\w+: Size:(\d+)", usage, re.M)
    if rc != 0 or not size or not total:
        V.note("SV15", "total", False, f"rc={rc} {err} {usage[:400]}")
    else:
        size, total = int(size.group(1)), int(total.group(1))
        mib, gib = 1 << 20, 1 << 30
        if size <= 64 * gib:
            want = max(2, -(-(size // 32) // (256 * mib))) * 256 * mib
        else:
            want = min(8 * gib, 2 * gib + size // (256 * gib) * gib)
        chunk = gib if size > 50 * gib else 256 * mib
        V.note("SV15", "total", want <= total <= want + chunk,
               f"{total // mib} MiB of metadata on a disk of {size // mib} MiB; the rule says {want // mib} MiB")
    top = "/run/sv/top"
    rc, out, err = sh(f"mkdir -p {top} && mount --make-private -o ro,subvolid=5 "
                      f"\"$(findmnt -no SOURCE /var/lib/rouge/machine | sed 's/\\[.*//')\" {top} && ls -A {top}/metadata-room")
    names = out.split()
    V.note("SV15", "filler", rc == 0 and bool(names) and all(n.isdigit() for n in names), f"rc={rc} {names} {err}")
    sh(f"umount {top}")
    uuid = sh("findmnt -no UUID /var/lib/rouge/machine")[1]
    knobs = {}
    for k in ("bg_reclaim_threshold", "dynamic_reclaim", "periodic_reclaim"):
        knobs[k] = sh(f"cat /sys/fs/btrfs/{uuid}/allocation/metadata/{k}")[1]
    V.note("SV15", "reclaim", all(v == "0" for v in knobs.values()), knobs)


# The size limits of the machine area's folders (os/files/machine-area, task
# T916): the folder, and its limit in bytes. Parents before what is in them.
MIB = 1024 * 1024
# services/ has the sum of what the image declares inside it, and 1 MiB (T2653).
DECLARED = [m for f in glob.glob("/usr/lib/rouge/area.d/*.conf")
            for m in re.findall(r"(?m)^services/\S+ (\d+)([KM])$", open(f).read())]
LIMITS = {"shared": 4 * MIB, "crash": 6 * MIB,
          "services": MIB + sum(int(n) * (1024 if u == "K" else MIB) for n, u in DECLARED),
          "shared/bluetooth": 2 * MIB, "shared/networkmanager": MIB,
          "shared/networkmanager-state": MIB // 4, "services/rouge-example": MIB}
AREA_SCRIPT = "/usr/libexec/rouge/machine-area"


def limits_now():
    """{folder: its quota group's limit in bytes} for the folders that are
    subvolumes, and what was read, for the evidence."""
    rc, out, err = sh(f"btrfs qgroup show -r --raw {AREA}")
    by_group = {}
    for line in out.splitlines():
        f = line.split()
        if len(f) >= 4 and f[0].startswith("1/") and f[3].isdigit():
            by_group[f[0][2:]] = int(f[3])
    got = {}
    for name in LIMITS:
        r, ident, _ = sh(f"btrfs inspect-internal rootid {AREA}/{name}")
        if r == 0 and os.path.isdir(f"{AREA}/{name}") and os.stat(f"{AREA}/{name}").st_ino == 256:
            got[name] = by_group.get(ident)
    return got, f"rc={rc} {got} {err[-200:]}"


def fill(path, user=None):
    """Write to PATH until it fails: (bytes written, the error's name)."""
    code = ("import errno,os,sys\n"
            "n=0\n"
            "try:\n"
            "    f=os.open(sys.argv[1],os.O_WRONLY|os.O_CREAT,0o600)\n"
            "    while n<64<<20:\n"
            "        n+=os.write(f,os.urandom(4096)); os.fdatasync(f) if n%65536==0 else None\n"
            "    print(n,'none')\n"
            "except OSError as e:\n"
            "    print(n,errno.errorcode.get(e.errno,e.errno))\n")
    who = {"user": user, "group": user, "extra_groups": []} if user else {}
    r = subprocess.run([sys.executable, "-I", "-c", code, path], capture_output=True, text=True, timeout=120, **who)
    words = r.stdout.split()
    return (int(words[0]), words[1]) if r.returncode == 0 and len(words) == 2 else (-1, r.stderr[-300:])


def account(*args, **env):
    """One request to the account service: (held, the evidence, without the
    reply's recovery key)."""
    r = subprocess.run(["/usr/bin/rouge-accounts", *args], env=dict(os.environ, **env), capture_output=True,
                       text=True, timeout=600)
    j = last_json(r.stdout)
    return r.returncode == 0 and j.get("ok") is True, f"{args[0]}: rc={r.returncode} ok={j.get('ok')} {j.get('error', '')}"


def sv13(V):
    """SV13: each folder has its limit; with every limited folder full, an
    account is made and changed; and a full folder is written again once
    there is room."""
    got, read = limits_now()
    V.note("SV13", "limits", got == LIMITS, f"wanted {LIMITS}, read {read}")
    fills = []
    # The service's own folder first, by its own user; then every other one,
    # by root, what is in a folder before the folder, so that every byte the
    # limits allow is taken.
    own = "services/rouge-example"
    for name in [own] + [n for n in reversed(list(LIMITS)) if n != own]:
        path = f"{AREA}/{name}/sv13-fill"
        fills.append(path)
        n, why = fill(path, UID if name == own else None)
        # What the parent holds already (its children's files) is in its room.
        V.note("SV13", f"full-{name}", why == "EDQUOT" and 0 <= n <= LIMITS[name], f"{name}: {n} bytes, then {why}")
    V.note("SV13", "own-limit", os.path.getsize(fills[0]) > LIMITS["services/rouge-example"] // 2,
           f"the service's folder took {os.path.getsize(fills[0])} bytes")
    # The limit counts everything under the folder, a subvolume too: with the
    # folder emptied, one made in it by the service's user takes no more.
    os.unlink(fills[0])
    os.sync()
    inside = f"{AREA}/services/rouge-example/sv13-inside"
    made = subprocess.run(["btrfs", "subvolume", "create", inside], capture_output=True, text=True, timeout=60,
                          user=UID, group=UID, extra_groups=[])
    n, why = fill(f"{inside}/fill", UID) if made.returncode == 0 else (-1, made.stderr[-200:])
    V.note("SV13", "inside", why == "EDQUOT" and 0 <= n <= LIMITS["services/rouge-example"], f"{n} bytes, then {why}")
    rc, _, err = sh(f"rm -rf {inside}")
    V.note("SV13", "inside-removed", rc == 0, f"rc={rc} {err[-200:]}")
    n, why = fill(fills[0], UID)
    V.note("SV13", "full-again", why == "EDQUOT", f"{n} bytes, then {why}")
    try:
        r = call("Count")
    except OSError as e:
        r = {"oserror": str(e)}
    V.note("SV13", "service-at-limit", True, f"what the service answers with its folder full: {r}")
    V.note("SV13", "account-made", *account("create", "sv13", "--size", "256M", NEWPASSWORD="sv13-first-password"))
    V.note("SV13", "account-renamed", *account("update", "sv13", "--real-name", "Beside a full folder"))
    V.note("SV13", "account-password", *account("passwd", "sv13", PASSWORD="sv13-first-password",
                                               NEWPASSWORD="sv13-second-password"))
    for path in fills:
        if os.path.exists(path):
            os.unlink(path)
    os.sync()
    n, why = fill(f"{AREA}/services/rouge-example/sv13-fill", UID)
    V.note("SV13", "room-again", n > LIMITS["services/rouge-example"] // 2, f"after removing: {n} bytes, then {why}")
    os.unlink(f"{AREA}/services/rouge-example/sv13-fill")
    os.sync()
    sh(f"systemctl reset-failed {UNIT} rouge-example.socket; systemctl restart {UNIT}")
    r = call("Count")
    V.note("SV13", "service-after", "parameters" in r and "count" in r["parameters"], f"Count after: {r}")
    V.note("SV13", "account-wiped", *account("wipe", "sv13"))


def area_files():
    """Every entry of the area with its owner, mode, size, time and content."""
    out = {}
    for d, dirs, files in os.walk(AREA):
        for n in dirs + files:
            p = os.path.join(d, n)
            s = os.lstat(p)
            what = None
            if os.path.islink(p):
                what = os.readlink(p)
            elif os.path.isfile(p):
                with open(p, "rb") as f:
                    what = (hashlib.sha256(f.read()).hexdigest(), s.st_mtime_ns)
            out[os.path.relpath(p, AREA)] = (s.st_mode, s.st_uid, s.st_gid, what)
    return out


def killed_start(command, when):
    """Run the area's script with COMMAND replaced by one that runs it and,
    when the shell text WHEN holds for its arguments, kills the script with
    no chance to tidy up. Returns the script's status."""
    d = f"/run/sv/kill-{command}"
    os.makedirs(d, exist_ok=True)
    with open(f"{d}/{command}", "w") as f:
        f.write(f'#!/bin/sh\n/usr/bin/{command} "$@"\nr=$?\ncase "$*" in {when}) kill -9 "$PPID" ;; esac\nexit $r\n')
    os.chmod(f"{d}/{command}", 0o755)
    return sh(f"PATH={d}:$PATH {AREA_SCRIPT} start >/run/sv/killed-{command}.log 2>&1", 120)[0]


def sv14(V):
    """SV14: an area as an image from before the limits left it (plain
    folders, no quotas) gets them at its next start with nothing lost, though
    that start is killed once with a copy made and once just after the
    exchange."""
    # rouge-bluetooth before BlueZ: it asks for BlueZ again as soon as that is
    # gone, and BlueZ, started again, holds the area (seen).
    rc, _, err = sh("systemctl stop rouge-bluetooth.socket rouge-bluetooth.service", 60)
    V.note("SV14", "bluetooth-stopped", rc == 0, f"rc={rc} {err[-200:]}")
    rc, _, err = sh(f"systemctl stop rouge-example.socket {UNIT} rouge-accounts.service bluetooth.service "
                    "NetworkManager.service rouge-crash-logs.service upower.service", 120)
    V.note("SV14", "stopped", rc == 0, f"rc={rc} {err[-200:]}")
    with open(f"{AREA}/shared/sv14-marker", "w") as f:
        f.write("sv14\n")
    # Back to the old layout: the folders plain, the deepest first, and no
    # quotas.
    flat = []
    for name in reversed(list(LIMITS)):
        d = f"{AREA}/{name}"
        rc, _, err = sh(f"cp -a {d} {d}.plain && rm -rf {d} && mv -T {d}.plain {d}")
        flat.append((name, rc, err[-100:]))
    rc, _, err = sh(f"btrfs quota disable {AREA}")
    got, _ = limits_now()
    V.note("SV14", "old-layout", rc == 0 and got == {} and all(r == 0 for _, r, _ in flat),
           f"quota disable rc={rc} {err[-100:]}; {flat}; subvolumes left {got}")
    before = area_files()
    V.note("SV14", "holds-state", {"services/rouge-example/secret", "services/rouge-example/counts.json",
                                   "accounts/key", "shared/sv14-marker"} <= set(before), f"{len(before)} entries")
    rc, _, err = sh("systemctl stop rouge-machine-area.service")
    V.note("SV14", "closed", rc == 0 and not os.path.ismount(AREA), f"rc={rc} {err[-200:]}")
    # The first kill: after the first copy, before the exchange.
    rc = killed_start("cp", "*--reflink=never*")
    part = [n for n in LIMITS if os.path.isdir(f"{AREA}/{n}.limit-new")]
    V.note("SV14", "killed-copying", rc in (137, -9) and os.path.ismount(AREA) and part == ["shared"],
           f"status {rc}; copies left: {part}")
    V.note("SV14", "nothing-lost-1", {k: v for k, v in area_files().items() if ".limit-new" not in k} == before,
           "every entry as it was, beside the copy")
    V.note("SV14", "stop-1", sh(f"{AREA_SCRIPT} stop")[0] == 0 and not os.path.ismount(AREA), "stopped")
    # The second: just after an exchange, the old folder still at .limit-new.
    rc = killed_start("mv", "*--exchange*")
    part = [n for n in LIMITS if os.path.isdir(f"{AREA}/{n}.limit-new")]
    V.note("SV14", "killed-exchanged", rc in (137, -9) and part == ["shared"] and os.stat(f"{AREA}/shared").st_ino == 256,
           f"status {rc}; old folders left: {part}")
    V.note("SV14", "nothing-lost-2", {k: v for k, v in area_files().items() if ".limit-new" not in k} == before,
           "every entry as it was, beside the old folder")
    V.note("SV14", "stop-2", sh(f"{AREA_SCRIPT} stop")[0] == 0 and not os.path.ismount(AREA), "stopped")
    # The next start, as any start of the machine.
    rc, _, err = sh("systemctl start rouge-machine-area.service", 120)
    V.note("SV14", "started", rc == 0 and os.path.ismount(AREA), f"rc={rc} {err[-200:]}")
    after = area_files()
    differ = sorted(k for k in set(before) | set(after) if before.get(k) != after.get(k))
    V.note("SV14", "nothing-lost", not differ, f"entries that differ: {differ[:20]}")
    got, read = limits_now()
    V.note("SV14", "limits", got == LIMITS, f"wanted {LIMITS}, read {read}")
    rc, _, err = sh("systemctl start rouge-accounts.service rouge-example.socket", 120)
    r = call("Count") if rc == 0 else {"rc": err[-200:]}
    V.note("SV14", "service", "parameters" in r, f"Count after: {r}")
    os.unlink(f"{AREA}/shared/sv14-marker")


def sv11(V, control):
    """SV11: no machine area, no service, and nothing on the in-memory /var.
    With the area's service active but nothing mounted (A), the area's
    service failing (B), and masked (C): each time the socket is started and
    listening, a call is made, and the service's start job is seen to fail
    (A: its assertion; B and C: its dependency), with no process and the
    folder unchanged. SV8's Count is the control (mounted, it answers).
    Last: it takes the area away."""
    V.note("SV11", "control", "parameters" in control, control)
    mounted = os.path.ismount(AREA)
    # The user managers one by one, timed (the "stops" check), then the rest.
    _, running, _ = sh("systemctl list-units --no-legend --plain --state=active,activating,deactivating 'user@*.service'", 30)
    for line in running.splitlines():
        m = re.fullmatch(r"user@(\d+)\.service", line.split()[0]) if line.split() else None
        if m:
            stop_user(int(m.group(1)))
    note_stops(V, "SV11")
    # Whatever goes with the area when its service is stopped is stopped first,
    # as systemd does it: a unit still running while the area is unmounted by
    # hand would make its state folder on the in-memory /var as it ends.
    _, goes, _ = sh("systemctl show -p RequiredBy -p ConsistsOf --value rouge-machine-area.service")
    sh("systemctl stop rouge-bluetooth.socket rouge-bluetooth.service", 60)
    rc, _, err = sh(f"systemctl stop rouge-example.socket {UNIT} {' '.join(sorted(set(goes.split())))} "
                    "rouge-accounts.service NetworkManager.service 'user@*.service'", 120)
    um = []
    for m in (AREA,):
        if os.path.ismount(m):
            um.append((m, sh(f"umount {m}")[0]))
    after = os.path.ismount(AREA)
    V.note("SV11", "stopped", mounted and rc == 0 and all(r == 0 for _, r in um) and not after and os.path.isdir(AREA),
           f"a mount point before: {mounted}; stop rc={rc} {err[-200:]}; umount {um}; a mount point after: {after}")
    before_list = sorted(os.listdir(AREA)) if os.path.isdir(AREA) else None
    # Opening the area starts these again (its .wants), also when it fails to:
    # they work without it, and would make folders in the one in memory.
    sh("systemctl mask --runtime bluetooth.service rouge-bluetooth.service rouge-network.service")

    def show(unit, *props):
        rc, out, _ = sh(f"systemctl show {' '.join('-p ' + p for p in props)} {unit}")
        return dict(line.split("=", 1) for line in out.splitlines() if "=" in line) if rc == 0 else None

    def attempt(key, why):
        """One start of the socket and one call; `why` is systemd's own line
        for the start job that the call caused and that failed."""
        # The socket's trigger limit outlives reset-failed: a case started
        # inside the last one's interval is refused before any start job
        # (seen). So its interval is waited out first.
        lim = show("rouge-example.socket", "TriggerLimitIntervalUSec") or {}
        m = re.fullmatch(r"(\d+)(ms|s)", lim.get("TriggerLimitIntervalUSec", ""))
        time.sleep((int(m.group(1)) / (1000 if m.group(2) == "ms" else 1) if m else 2) + 0.5)
        sh(f"systemctl reset-failed {UNIT} rouge-example.socket rouge-machine-area.service")
        before = show(UNIT, "ExecMainStartTimestampMonotonic")
        # The journal's mark before anything of the case can write a line.
        mark = journal_mark()
        rc, _, err = sh("systemctl start rouge-example.socket")
        sock = show("rouge-example.socket", "ActiveState", "SubState")
        V.note("SV11", f"{key}-socket", rc == 0 and sock == {"ActiveState": "active", "SubState": "listening"}, f"rc={rc} {sock} {err[-200:]}")
        try:
            r = call("Count")
        except OSError as e:
            r = {"oserror": str(e)}
        # The start job's end, waited for (bounded): systemd's own line.
        end, j = time.time() + 30, None
        while time.time() < end:
            j = journal_after(mark, [UNIT, "rouge-example.socket", "rouge-machine-area.service"])
            if j is not None and why in j:
                break
            time.sleep(0.3)
        V.note("SV11", f"{key}-job", j is not None and why in j, f"{why!r} in the journal: {('(not read)' if j is None else j)[-300:]!r}")
        st = show(UNIT, "ActiveState", "MainPID", "NRestarts", "ExecMainStartTimestampMonotonic")
        V.note("SV11", f"{key}-refused", "parameters" not in r and before is not None and st is not None
               and st["ActiveState"] in ("inactive", "failed") and st["MainPID"] == "0" and st["NRestarts"] == "0"
               and st["ExecMainStartTimestampMonotonic"] == before["ExecMainStartTimestampMonotonic"], f"{r}; {before} then {st}")
        now = sorted(os.listdir(AREA)) if os.path.isdir(AREA) else None
        V.note("SV11", f"{key}-nothing", now == before_list and not os.path.ismount(AREA), f"{AREA}: {before_list} then {now}")
        sh(f"systemctl stop rouge-example.socket {UNIT}")

    st = show("rouge-machine-area.service", "ActiveState")
    V.note("SV11", "a-unmounted", st == {"ActiveState": "active"}, f"the area's service {st}, nothing mounted")
    attempt("a", f"{UNIT}: Starting requested but asserts failed.")
    sh("systemctl stop rouge-machine-area.service")
    os.makedirs("/run/systemd/system/rouge-machine-area.service.d", exist_ok=True)
    with open("/run/systemd/system/rouge-machine-area.service.d/sv11.conf", "w") as f:
        f.write("[Service]\nExecStart=\nExecStart=/bin/false\n")
    rc1, _, _ = sh("systemctl daemon-reload && systemctl reset-failed rouge-machine-area.service")
    rc, _, _ = sh("systemctl start rouge-machine-area.service")
    st = show("rouge-machine-area.service", "ActiveState")
    V.note("SV11", "b-failed", rc1 == 0 and rc != 0 and st == {"ActiveState": "failed"}, f"the area's service failed to start (rc={rc}, {st})")
    attempt("b", f"{UNIT}: Job {UNIT}/start failed with result 'dependency'.")
    os.unlink("/run/systemd/system/rouge-machine-area.service.d/sv11.conf")
    rc1, _, _ = sh("systemctl mask --runtime rouge-machine-area.service && systemctl daemon-reload && systemctl reset-failed rouge-machine-area.service")
    st = show("rouge-machine-area.service", "LoadState")
    V.note("SV11", "c-masked", rc1 == 0 and st == {"LoadState": "masked"}, f"{st}")
    attempt("c", "rouge-example.socket: Failed to queue service startup job")


def moved(target, method):
    try:
        os.makedirs(target, exist_ok=True)
        with open(os.path.join(target, "cgroup.procs"), "w") as f:
            f.write(str(os.getpid()))
    except OSError as e:
        print(json.dumps({"move_refused": str(e)}))
        return
    cg = open("/proc/self/cgroup").read().strip().split("::", 1)[-1]
    r = call(method)
    r["moved_to"] = cg
    print(json.dumps(r))


def boxed(method):
    """The call from inside a sandbox with Flatpak's mark, a file bound over
    /.flatpak-info, made in this process's own control group."""
    r, w = os.pipe()
    os.write(w, b"[Application]\nname=org.example.Fake\n")
    os.close(w)
    os.set_inheritable(r, True)
    os.execv("/usr/bin/bwrap", [
        "bwrap", "--tmpfs", "/", "--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc", "--ro-bind", "/run", "/run",
        "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--proc", "/proc", "--dev", "/dev", "--ro-bind", ME, "/service-guest.py", "--ro-bind", guest_lib.__file__, "/guest_lib.py",
        "--ro-bind-data", str(r), "/.flatpak-info",
        "/usr/bin/python3", "-I", "/service-guest.py", "in-box", method])


def main():
    cmd = sys.argv[1]
    # The two phases change the machine; the other calls are a caller's, one of them from a sandbox with no /sys.
    if cmd in ("before", "after"):
        guest_lib.test_machine_only()
    if cmd == "client":
        try:
            print(json.dumps(call(sys.argv[2])))
        except OSError as e:
            print(json.dumps({"oserror": str(e)}))
    elif cmd == "churn":
        churn(sys.argv[2])
    elif cmd == "moved":
        moved(sys.argv[2], sys.argv[3])
    elif cmd == "boxed":
        boxed(sys.argv[2])
    elif cmd == "in-box":
        try:
            r = call(sys.argv[2])
        except OSError as e:
            r = {"oserror": str(e)}
        r["info"] = os.path.exists("/.flatpak-info")
        print(json.dumps(r))
    elif cmd == "before":
        res, carry = before(*sys.argv[2:6])
        print(json.dumps({"results": res, "carry": carry}))
    elif cmd == "after":
        print(json.dumps({"results": after(*sys.argv[2:5])}))


if __name__ == "__main__":
    main()
