#!/usr/bin/env python3
"""Guest side of part HC (task T1117): an account is made, signed in to, its
password changed, signed out of and wiped, each at a moment that is made to
be hard and shown to have been. Runs as root in the booted TEST image, on
top of accounts-guest.py (/run/ag/ag.py):

    hard-conditions-guest.py commit | writing | full | two | start | restart

Prints one JSON object: `requests`, each with the seconds its caller waited
and what shows the condition, and `shown`, whether every one had it. The
service's own times of the same requests are judged with all the others
(request_times.py)."""
import contextlib
import fcntl
import importlib.util
import json
import os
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
         "two": "two accounts at once", "start": "right after a start", "restart": "right after a restart of the service"}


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
    """Before each request, and every 100 ms while it runs, a commit of the
    partition is begun, and something new written for the next one: btrfs's
    own thread is writing, and does not hear the service ask for one."""
    d = os.open(ag.IMAGES, os.O_RDONLY | os.O_DIRECTORY)
    begun, stop, lock = [], threading.Event(), threading.Lock()

    def one():
        with lock:
            for name in "ab":
                if name == "b":
                    fcntl.ioctl(d, START_SYNC, bytearray(8))
                    begun.append(time.time())
                with open(f"{ag.IMAGES}/.ag-commit-{name}", "w") as f:
                    f.write(name)

    def more():
        while not stop.wait(0.1):
            one()

    def before(_):
        one()
        return time.time()

    def after(t0):
        n = sum(t >= t0 for t in begun)
        ms = 1000 * (t0 - max(t for t in begun if t <= t0))
        return {"shown": ms < 50, "commit began ms before": round(ms, 1), "commits begun during": n}

    th = threading.Thread(target=more)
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
        uid = os.stat("/home/hc-writer/user").st_uid
        w = subprocess.Popen(["setpriv", f"--reuid={uid}", f"--regid={uid}", "--clear-groups", "--", sys.executable, "-I", "-c", WRITER,
                              "/home/hc-writer/user/big"], stdout=subprocess.PIPE, text=True)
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

LEFT_MIB = 256


def full():
    """Someone is signed in, whose folder has all the free space there is,
    and the partition has LEFT_MIB above the system's reserve: a new account
    has to be given its first space from the other's folder."""
    room = lambda: ag.svc_space()["free_above_reserve"] >> 20
    with signed_in("hc-other"):
        reserve = ag.svc_space()["reserve"] >> 20
        filled = ag.fill(f"{ag.IMAGES}/.ag-fill", reserve_mib=reserve + LEFT_MIB)
        try:
            time.sleep(6)  # the service's next look at the partition
            out = life("hc-full", lambda _: room(), lambda r: {"shown": r <= 2 * LEFT_MIB, "MiB free above the reserve": r})
            out[0]["fill"] = {k: filled[k] for k in ("free_before", "free_after")}
            return out
        finally:
            ag.unfill(f"{ag.IMAGES}/.ag-fill")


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


# --- right after a start of the machine, and of the service --------------------------

def since_start():
    """Seconds since the service was started."""
    r = subprocess.run(["systemctl", "show", "-P", "ExecMainStartTimestampMonotonic", "rouge-accounts.service"], capture_output=True, text=True)
    return time.clock_gettime(time.CLOCK_MONOTONIC) - int(r.stdout) / 1e6


def start():
    return life("hc-start", lambda _: since_start(), lambda s: {"shown": s < 60, "s after the service's start": round(s, 1)})


def restart():
    def before(op):
        # A stop signs everybody out: for the sign-out the service is killed
        # instead, and systemd starts it again, with the folder still open.
        how = ["kill", "-s", "KILL"] if op == "signout" else ["restart"]
        subprocess.run(["systemctl", *how, "rouge-accounts.service"], check=True)
        return time.clock_gettime(time.CLOCK_MONOTONIC)

    def after(asked):
        started = time.clock_gettime(time.CLOCK_MONOTONIC) - since_start()
        return {"shown": abs(started - asked) < 3, "asked, s after the service's start": round(asked - started, 2)}
    return life("hc-again", before, after)


if __name__ == "__main__":
    main()
