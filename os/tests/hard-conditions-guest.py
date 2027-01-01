#!/usr/bin/env python3
"""Guest side of part HC (task T1117): an account is made, signed in to, its
password changed, signed out of and wiped, each at a moment that is made to
be hard and shown to have been. Runs as root in the booted TEST image, on
top of accounts-guest.py (/run/ag/ag.py):

    hard-conditions-guest.py commit | writing | full | two | start | restart | many

Prints one JSON object: `requests`, each with the seconds its caller waited
and what shows the condition, and `shown`, whether every one had it. The
service's own times of the same requests are judged with all the others
(request_times.py)."""
import contextlib
import fcntl
import importlib.util
import json
import os
import signal
import socket
import subprocess
import sys
import threading
import time

spec = importlib.util.spec_from_file_location("ag", "/run/ag/ag.py")
ag = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ag)
ag.S = {"users": {}, "pace": {}, "events": []}

STEPS = ("create", "signin", "passwd", "signout", "wipe")
START_SYNC = 0x80089418
NAMES = {"commit": "right after another commit began", "writing": "beside heavy writing", "full": "on a nearly full partition",
         "two": "two accounts at once", "start": "right after a start", "restart": "right after a restart of the service",
         "many": "many passwords at once"}


def request(op, user, *more):
    """One request, and how long its caller waited."""
    env = {"create": {"NEWPASSWORD": "one"}, "signin": {"PASSWORD": "one"},
           "passwd": {"PASSWORD": "one", "NEWPASSWORD": "two"}}.get(op, {})
    ok, reply, seconds = ag.fe(op, user, *more, env=env)
    return {"op": op, "user": user, "ok": ok, "seconds": round(seconds, 2), "error": reply.get("error")}


def life(user, before, after):
    """The five requests of an account's life. `before` makes the condition
    for the next one; `after` returns what shows that it held."""
    out = []
    for op in STEPS:
        held = before(op)
        r = request(op, user)
        r.update(after(held))
        out.append(r)
    return out


def main():
    cond = sys.argv[1]
    with ag.condition(NAMES[cond]):
        requests = globals()[cond]()
    print(json.dumps({"condition": NAMES[cond], "requests": requests, "shown": all(r["shown"] for r in requests)}))


# --- right after another commit of the partition has begun (T1107) ----------------

def commit():
    """Over and over, 50 ms apart: a commit of the partition is begun,
    something new is written, and the service is asked for room, for which it
    commits too, with the lock on the partition's space held. btrfs's own
    thread is still writing the first commit and does not hear the second.
    The service must ask again: before T1107 it waited for that thread's next
    round, up to 30 s, and whoever needed the lock waited with it.

    The 50 ms: a request that waits for the lock looks every 10 ms whether it
    is free, and against a caller that takes it again at once it gets it by
    chance only (a sign-in then took 1.9 to 5.7 s; run 51478632268)."""
    d = os.open(ag.IMAGES, os.O_RDONLY | os.O_DIRECTORY)
    asked, stop = [], threading.Event()

    def write(name):
        with open(f"{ag.IMAGES}/.ag-commit-{name}", "w") as f:
            f.write(name)

    def loop():
        while not stop.wait(0.05):
            write("a")
            fcntl.ioctl(d, START_SYNC, bytearray(8))
            write("b")
            asked.append([time.time(), None])
            with socket.socket(socket.AF_UNIX) as s:
                s.connect("/run/rouge/accounts/socket")
                s.sendall(b'{"op": "room", "bytes": 1}\n')
                s.recv(4096)
            asked[-1][1] = time.time()

    def unheard(since):
        """How long each commit not heard at first took, of those under way
        after `since`: the service asks again after 0.2 s (`COMMIT_AGAIN`)."""
        now = time.time()
        took = [(t1 or now) - t0 for t0, t1 in list(asked) if (t1 or now) > since]
        return [t for t in took if t >= 0.2]

    def before(_):
        t0 = time.time()
        while not unheard(t0) and time.time() - t0 < 60:
            time.sleep(0.01)
        return time.time()

    def after(t0):
        time.sleep(max(0.0, 2.0 - (time.time() - t0)))
        late = unheard(t0)
        return {"shown": bool(late), "commits not heard at first": len(late), "the longest, s": round(max(late, default=0), 2)}

    th = threading.Thread(target=loop)
    th.start()
    try:
        return life("hc-commit", before, after)
    finally:
        stop.set()
        th.join()
        os.close(d)
        for name in "ab":
            os.unlink(f"{ag.IMAGES}/.ag-commit-{name}")


# --- beside heavy writing by a signed-in person ------------------------------------

WRITER = """
import os, sys
fd = os.open(sys.argv[1], os.O_WRONLY | os.O_CREAT, 0o600)
b = os.urandom(8 << 20)
print("writing", flush=True)
while True:
    os.lseek(fd, 0, os.SEEK_SET)
    for _ in range(32):
        os.write(fd, b)
        os.fdatasync(fd)
"""


@contextlib.contextmanager
def signed_in(user):
    """An account of the default size, signed in: the partition's free space
    is its folder's."""
    for op in ("create", "signin"):
        r = request(op, user)
        if not r["ok"]:
            raise RuntimeError(f"{op} of {user}: {r}")
    try:
        yield
    finally:
        request("signout", user)
        request("wipe", user)


def written(pid):
    with open(f"/proc/{pid}/io") as f:
        return int(dict(line.split(": ") for line in f)["write_bytes"])


def writing():
    with signed_in("hc-writer"):
        uid = os.stat("/home/hc-writer/files").st_uid
        w = subprocess.Popen(["setpriv", f"--reuid={uid}", f"--regid={uid}", "--clear-groups", "--", sys.executable, "-I", "-c", WRITER,
                              "/home/hc-writer/files/big"], stdout=subprocess.PIPE, text=True)
        try:
            w.stdout.readline()

            def after(held):
                t0, n0 = held
                time.sleep(max(0.0, 1.0 - (time.time() - t0)))  # a request of a few ms: the second it began in
                mib = (written(w.pid) - n0) >> 20
                return {"shown": mib >= 8, "MiB a second written beside it": round(mib / (time.time() - t0))}
            return life("hc-beside", lambda _: (time.time(), written(w.pid)), after)
        finally:
            w.kill()
            w.wait()


# --- a nearly full partition -------------------------------------------------------

LEFT_MIB = 512


def full():
    """Someone is signed in, whose folder has been given all the free space
    there is above the system's reserve, and who fills it, before each
    request, but for LEFT_MIB: a new account's first space has to be taken
    from that folder."""
    free = lambda: (lambda st: st.f_bavail * st.f_frsize >> 20)(os.statvfs("/home/hc-other"))

    def before(op):
        end = time.time() + 60
        with open(f"/home/hc-other/files/fill-{op}", "wb") as f:
            size = 0
            while free() >= LEFT_MIB + 16 and time.time() < end:
                piece = min(free() - LEFT_MIB, 256) << 20
                try:
                    os.posix_fallocate(f.fileno(), size, piece)
                    size += piece
                except OSError:  # the service has just taken space back
                    time.sleep(1)
        return free() + (ag.svc_space()["free_above_reserve"] >> 20)

    with signed_in("hc-other"):
        return life("hc-full", before, lambda n: {"shown": n <= 2 * LEFT_MIB, "MiB free in the folder and on the partition": n})


# --- two accounts at once ----------------------------------------------------------

def two():
    gate, spans, out = threading.Barrier(2), {}, {}

    def one(user):
        def before(op):
            gate.wait(60)
            return op, time.time()

        def after(held):
            op, t0 = held
            spans[user, op] = (t0, time.time())
            gate.wait(60)
            (a0, a1), (b0, b1) = spans["hc-one", op], spans["hc-two", op]
            return {"shown": min(a1, b1) > max(a0, b0), "both at work, s": round(min(a1, b1) - max(a0, b0), 2)}
        out[user] = life(user, before, after)
    ts = [threading.Thread(target=one, args=(u,)) for u in ("hc-one", "hc-two")]
    for t in ts:
        t.start()
    for t in ts:
        t.join()
    return out["hc-one"] + out["hc-two"]


# --- many passwords at once (T1178) ------------------------------------------------

# A check takes 512 MiB, so the service makes one at a time. The limit also
# has room for the page cache; two checks at once are above 1024 MiB.
MANY = [f"hc-many-{i}" for i in range(1, 9)]
MOST_MIB = 1000


def asked_of_service(message, timeout):
    """One request on the socket itself (ag.fe would pace it): the reply."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(timeout)
        s.connect("/run/rouge/accounts/socket")
        s.sendall(json.dumps(message).encode() + b"\n")
        return json.loads(s.makefile().readline())


def answering():
    """Wait until the service answers a ping, 30 s at most."""
    end = time.time() + 30
    while True:
        with contextlib.suppress(OSError, ValueError):
            if asked_of_service({"op": "ping"}, 5)["ok"]:
                return
        if time.time() > end:
            raise RuntimeError("the service did not answer a ping within 30 s of its restart")
        time.sleep(0.05)


def memory():
    """(the most memory the service has held since its start, MiB; how often
    the kernel ended one of its processes for memory)."""
    r = subprocess.run(["systemctl", "show", "-P", "ControlGroup", "rouge-accounts.service"], capture_output=True, text=True, check=True)
    cg = f"/sys/fs/cgroup{r.stdout.strip()}"
    with open(f"{cg}/memory.peak") as f:
        peak = int(f.read()) >> 20
    with open(f"{cg}/memory.events") as f:
        return peak, int(dict(line.split() for line in f)["oom_kill"])


class Wrong:
    """Sign-ins with wrong passwords, each on a thread of its own."""

    def __init__(self):
        self.replies, self.faults, self.asked, self.threads = [], [], {}, []
        self.answered = []  # (user, when)
        self.stop = threading.Event()

    def once(self, user):
        me = threading.get_ident()
        self.asked[me] = user
        try:
            self.replies.append((user, asked_of_service({"op": "signin", "user": user, "password": "not it"}, 60).get("error", "no error")))
        except Exception as e:  # noqa: BLE001 (a thread that dies must fail the part)
            self.faults.append(f"{user}: {e!r}")
        finally:
            self.answered.append((user, time.time()))
            del self.asked[me]

    def again(self, user):
        while not self.stop.is_set() and not self.faults:
            self.once(user)

    def start(self, target, users):
        ts = [threading.Thread(target=target, args=(u,)) for u in users]
        for t in ts:
            t.start()
        self.threads += ts

    def join(self):
        for t in self.threads:
            t.join()

    def accounts_under_way(self):
        return len(set(list(self.asked.values())))


def many():
    """Eight accounts are all tried at once with wrong passwords. Then three
    of them are tried again and again, two requests each at a time, while a
    fourth person signs in. Then that account is tried with a wrong password
    too, all others keep being tried, and it is signed out."""
    made = []
    try:
        for u in MANY:
            r = request("create", u)
            if not r["ok"]:
                raise RuntimeError(f"create of {u}: {r}")
            made.append(u)
        return at_once()
    finally:
        failed = [r for r in [request("wipe", u) for u in made] if not r["ok"]]
        if failed:
            raise RuntimeError(f"wipes: {failed}")


def at_once():
    # A new start: the most memory held is that of what follows.
    subprocess.run(["systemctl", "restart", "rouge-accounts.service"], check=True)
    answering()
    pid = of_service("MainPID")
    t0 = time.time_ns()
    right, other, rest = MANY[-1], MANY[:3], MANY[3:-1]

    # Left out of the times by name: they wait behind up to seven checks, and
    # are there to fill the queue.
    def left_out(users, since=t0):
        for u in users:
            ag.note(since, op="signin", user=u, what="a wrong password, many at once")

    w = Wrong()
    w.start(w.once, MANY)
    w.join()
    first = sorted(u for u, _ in w.replies)
    # Before the right sign-in, which these notes must not cover.
    left_out(MANY[len(other):])
    try:
        # Two requests an account: one waits for the account's lock meanwhile.
        # More would wait for minutes on a slow computer.
        w.start(w.again, other * 2)
        time.sleep(3)
        under_way = w.accounts_under_way()
        signin = request("signin", right)
        # Enough others that the sign-out would pass its limit if it waited
        # for one check of each.
        t1 = time.time_ns()
        # Three at once for the account that signs out, so that several of its
        # checks wait for its lock when the sign-out asks for it.
        w.start(w.again, rest + [right] * 3)
        time.sleep(3)
        checking = right in list(w.asked.values())
        asked = time.time()
        signout = request("signout", right)
        # The page promises one at most.
        done = time.time()
        ahead = sum(u == right and max(asked, done - signout["seconds"]) < t < done for u, t in list(w.answered))
        signout["the account's checks that went before the sign-out"] = ahead
    finally:
        w.stop.set()
        w.join()
        left_out(other + rest)
    left_out([right], t1)
    peak, ooms = memory()
    others = sorted({f"{u}: {e[:80]}" for u, e in w.replies if not e.startswith("BadPassword")})
    held = {"wrong passwords tried": len(w.replies), "first wave": len(first), "not refused as wrong": others, "faults": w.faults,
            "accounts under way at the sign-in": under_way, "checked at the sign-out": checking, "most memory, MiB": peak,
            "ended for memory": ooms, "the same service": of_service("MainPID") == pid}
    shown = (first == sorted(MANY) and not others and not w.faults and under_way >= 3 and checking and peak < MOST_MIB and ooms == 0
             and held["the same service"])
    signin.update(held, shown=shown)
    signout["shown"] = shown
    return [signin, signout]


# --- right after a start of the machine, and of the service --------------------------

def of_service(name):
    r = subprocess.run(["systemctl", "show", "-P", name, "rouge-accounts.service"], capture_output=True, text=True)
    return int(r.stdout)


def since_start():
    """Seconds since the service was started."""
    return time.clock_gettime(time.CLOCK_MONOTONIC) - of_service("ExecMainStartTimestampMonotonic") / 1e6


def start():
    return life("hc-start", lambda _: since_start(), lambda s: {"shown": s < 60, "s after the service's start": round(s, 1)})


def restart():
    def before(op):
        # A stop signs everybody out: for the sign-out the service is killed
        # instead, and systemd starts it again, with the folder still open.
        if op == "signout":
            pid = of_service("MainPID")
            os.kill(pid, signal.SIGKILL)
            while os.path.exists(f"/proc/{pid}"):  # it would still take the request, and never answer
                time.sleep(0.001)
        else:
            subprocess.run(["systemctl", "restart", "rouge-accounts.service"], check=True)
        return time.clock_gettime(time.CLOCK_MONOTONIC)

    def after(asked):
        started = time.clock_gettime(time.CLOCK_MONOTONIC) - since_start()
        return {"shown": abs(started - asked) < 3, "asked, s after the service's start": round(asked - started, 2)}
    return life("hc-again", before, after)


if __name__ == "__main__":
    main()
