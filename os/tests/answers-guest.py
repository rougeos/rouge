#!/usr/bin/python3
"""The test of rouge-answers, inside the guest (os/services/answers/README.md;
task T1733). Run as root by os/tests/accounts.py, part AN, on the TEST image.

    answers-guest.py first    makes the accounts an1, an2 and an3, signs the
                              first two in, and runs AN1 to AN5
    answers-guest.py saves N  (after `first`) as an1, saves yes and no in turn
                              for ever, in the background; ends after N with
                              the last revision that was answered. The machine
                              is then cut
    answers-guest.py second REVISION
                              after the cut: AN6, and AN7 with an4, a new
                              account with the number that an3 had
    answers-guest.py call METHOD PARAMETERS
                              (as anybody) one call; prints the reply
    answers-guest.py boxed METHOD PARAMETERS
                              (as a person) the same, in a sandbox of an app
    answers-guest.py loop     (as an1) the saves

Prints one JSON object on its last line: {"results": [[id, passed, evidence],
...]}. A result passes only when every one of its checks ran and held.
"""
import json
import os
import pwd
import socket
import subprocess
import sys
import time

SOCKET = "/run/rouge-answers/answers"
GRANTS = "/run/rouge-answers/grants"
STATE = "/var/lib/rouge/area/services/rouge-answers"
UNIT = "rouge-answers.service"
ME = os.path.abspath(__file__)
PASSWORD = "an-Tested-7713"
APP, OTHER = "org.example.Maps", "org.example.Chat"
CHECKS = {
    "AN1": ["starts", "user", "capabilities", "locks", "threads", "state", "limit"],
    "AN2": ["first", "saved", "other-none", "other-all", "other-own", "once", "stale", "forgotten", "kept"],
    "AN3": ["own-folder", "not-the-others", "nobody-lists", "stopped", "socket-stays", "back"],
    "AN4": ["person", "root", "system", "sandbox"],
    "AN5": ["closed", "opened", "held", "opened-again", "after"],
    "AN6": ["read", "not-older", "whole", "no-leftover", "on"],
    "AN7": ["gone", "same-number", "none", "file"],
}
done = {}


def note(tid, key, good, line):
    assert key in CHECKS[tid], (tid, key)
    done.setdefault(tid, {})[key] = (bool(good), str(line))
    print(f"{tid} {key} {'ok' if good else 'FAIL'}: {line}", file=sys.stderr, flush=True)


def results(ids):
    out = []
    for tid in ids:
        seen = done.get(tid, {})
        lines = [("" if seen[k][0] else "FAIL: ") + f"[{k}] {seen[k][1]}" if k in seen else f"FAIL: [{k}] not reached" for k in CHECKS[tid]]
        out.append([tid, all(k in seen and seen[k][0] for k in CHECKS[tid]), "\n".join(lines)])
    print(json.dumps({"results": out}))


def sh(cmd, timeout=90, env=None):
    try:
        r = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout, env={**os.environ, **(env or {})})
    except subprocess.TimeoutExpired:
        return 124, f"{cmd}: did not end in {timeout} s"
    return r.returncode, (r.stdout + r.stderr).strip()


def must(cmd, env=None):
    rc, out = sh(cmd, env=env)
    if rc != 0:
        raise RuntimeError(f"{cmd}: {rc}: {out[-600:]}")
    return out


def call(method, parameters):
    """The reply; a connection that ends without one is tried again."""
    end = time.monotonic() + 15
    while True:
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(20)
        s.connect(SOCKET)
        s.sendall(json.dumps({"method": f"com.rougeos.Answers.{method}", "parameters": parameters}).encode() + b"\0")
        buf = b""
        try:
            while not buf.endswith(b"\0"):
                b = s.recv(65536)
                if not b:
                    break
                buf += b
        except ConnectionResetError:
            buf = b""
        if buf.endswith(b"\0"):
            return json.loads(buf[:-1])
        if time.monotonic() > end:
            return {"closed": True}
        time.sleep(0.1)


def run_as(prefix, how, method, parameters):
    rc, out = sh(f"{prefix} /usr/bin/python3 -I {ME} {how} {method} '{json.dumps(parameters)}'")
    try:
        return json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return {"rc": rc, "out": out[-400:]}


def person(user, method, how="call", unit="", **parameters):
    """A call by a program in a unit of the person's own manager."""
    return run_as(f"systemd-run -M {user}@ --user --collect --wait -q -P {unit}", how, method, parameters)


def error(name):
    return {"error": f"com.rougeos.Answers.{name}", "parameters": {}}


def said(reply, app=APP):
    """(state, may_ask, revision) of the one app in a reply, or the reply."""
    p = reply.get("parameters") or {}
    apps = p.get("apps") or [p.get("app")]
    if len(apps) != 1 or not apps[0] or apps[0]["id"] != app or [w["word"] for w in apps[0]["words"]] != ["notifications"]:
        return reply
    return apps[0]["words"][0]["state"], apps[0]["words"][0]["may_ask"], p["revision"]


def save(user, yes, origin="alone", app=APP, **more):
    return person(user, "Save", app=app, origin=origin, answers=[{"word": "notifications", "yes": yes}], **more)


def show(name):
    return must(f"systemctl show -P {name} {UNIT}")


def uid(user):
    return pwd.getpwnam(user).pw_uid


def account(user):
    must(f"rouge-accounts create {user} --size 1G", {"NEWPASSWORD": PASSWORD})


def sign_in(user):
    must(f"rouge-accounts signin {user}", {"PASSWORD": PASSWORD})
    must(f"loginctl enable-linger {user}")
    must(f"systemctl start user@{uid(user)}.service")


def as_uid(user, cmd):
    return sh(f"setpriv --reuid={uid(user)} --regid={uid(user)} --clear-groups {cmd}")


def on_disk(user):
    return os.path.exists(f"{STATE}/{uid(user)}.json")


def an1():
    r = person("an1", "Read")
    note("AN1", "starts", r == {"parameters": {"apps": [], "revision": 0}}, r)
    pid = show("MainPID")
    status = dict(l.split(":\t", 1) for l in open(f"/proc/{pid}/status").read().splitlines() if ":\t" in l)
    note("AN1", "user", status["Uid"].split() == ["856"] * 4, f"uid {status['Uid']}")
    note("AN1", "capabilities", all(int(status[c], 16) == 0 for c in ("CapInh", "CapPrm", "CapEff", "CapBnd", "CapAmb")) and status["NoNewPrivs"] == "1",
         f"CapBnd {status['CapBnd']}, NoNewPrivs {status['NoNewPrivs']}")
    rc, out = sh(f"systemd-analyze security --no-pager {UNIT} | tail -1")
    score = float(out.split(":")[1].split()[0]) if ":" in out else 99
    note("AN1", "locks", rc == 0 and score <= 1.0 and status["Seccomp"] == "2", out)
    note("AN1", "threads", status["Threads"] == "37" and show("TasksMax") == "37", f"{status['Threads']} threads, TasksMax {show('TasksMax')}")
    st = os.stat(STATE)
    note("AN1", "state", (st.st_uid, st.st_mode & 0o777) == (856, 0o700) and os.path.ismount("/var/lib/rouge/area"), f"{st.st_uid} {st.st_mode & 0o777:o}")
    line = open("/usr/lib/rouge/area.d/rouge-answers.conf").read().splitlines()[-1]
    note("AN1", "limit", line == "services/rouge-answers 1M", line)


def an2():
    r = said(person("an1", "Read", app=APP))
    note("AN2", "first", r == ("unanswered", True, 0), r)
    r = said(save("an1", True))
    note("AN2", "saved", r == ("yes", False, 1), r)
    r = said(person("an2", "Read", app=APP))
    note("AN2", "other-none", r == ("unanswered", True, 0), r)
    r = person("an2", "Read")
    note("AN2", "other-all", r == {"parameters": {"apps": [], "revision": 0}}, r)
    r = [said(save("an2", False, app=OTHER), OTHER), said(person("an1", "Read"))]
    note("AN2", "other-own", r == [("no", False, 1), ("yes", False, 1)], r)
    r = [save("an1", False), said(person("an1", "Read"))]
    note("AN2", "once", r == [error("AlreadyAsked"), ("yes", False, 1)], r)
    r = [said(save("an1", False, "settings", revision=1)), save("an1", True, "settings", revision=1)]
    note("AN2", "stale", r == [("no", False, 2), error("Changed")], r)
    r = [person("an1", "Forget", app=APP), save("an1", True, "settings", revision=2), said(person("an1", "Read", app=APP))]
    note("AN2", "forgotten", r == [{"parameters": {}}, error("Changed"), ("unanswered", True, 3)], r)
    first = said(save("an1", False))
    sh(f"systemctl kill -s KILL {UNIT}")
    r = [first, said(person("an1", "Read")), said(person("an2", "Read"), OTHER)]
    note("AN2", "kept", r == [("no", False, 4), ("no", False, 4), ("no", False, 1)], f"killed, then: {r}")


def an3():
    one, two = f"{GRANTS}/{uid('an1')}", f"{GRANTS}/{uid('an2')}"
    r = [as_uid("an1", f"ls -A {one}"), as_uid("an2", f"ls -A {two}")]
    note("AN3", "own-folder", r == [(0, ""), (0, "")], r)
    r = [as_uid("an2", f"ls -A {one}"), as_uid("an1", f"ls -A {two}"), as_uid("an2", f"cat {one}/{APP}"), as_uid("an1", f"touch {one}/{APP}")]
    note("AN3", "not-the-others", all(rc != 0 and "Permission denied" in out for rc, out in r), r)
    r = [as_uid("an1", f"ls {GRANTS}"), as_uid("an1", f"ls {STATE}")]
    note("AN3", "nobody-lists", all(rc != 0 and "Permission denied" in out for rc, out in r), r)
    must(f"systemctl stop {UNIT}")
    note("AN3", "stopped", not os.path.exists(GRANTS), f"{GRANTS} is there: {os.path.exists(GRANTS)}")
    r = said(person("an1", "Read"))
    note("AN3", "socket-stays", r == ("no", False, 4), r)
    note("AN3", "back", os.path.isdir(one) and not os.path.exists(two), f"after one call of an1: {sorted(os.listdir(GRANTS))}")


def an4():
    r = said(person("an1", "Read"))
    note("AN4", "person", r == ("no", False, 4), r)
    r = call("Read", {})
    note("AN4", "root", r == error("NotAllowed"), r)
    r = run_as("systemd-run --wait -q -P -p User=rouge-example", "call", "Read", {})
    note("AN4", "system", r == error("NotAllowed"), r)
    # In an app's scope and in a sandbox with Flatpak's mark, with the socket's
    # folder given to it.
    r = person("an1", "Read", how="boxed")
    note("AN4", "sandbox", r == error("NotAllowed"), r)


def an5():
    """The folder closed and opened again: first with nothing holding it, then
    with a program that keeps a file of it open."""
    u = uid("an1")
    must("rouge-accounts signout an1")
    must(f"systemctl start user@{u}.service")
    r = person("an1", "Read")
    note("AN5", "closed", r == error("Failed"), f"their manager runs, their folder is closed: {r}")
    sign_in("an1")
    r = said(person("an1", "Read"))
    note("AN5", "opened", r == ("no", False, 4), r)
    # Root's, so that the sign-out does not end it.
    p = subprocess.Popen(["sleep", "300"], cwd="/home/an1/user")
    rc, out = sh("rouge-accounts signout an1")
    sign_in("an1")
    seen = must("for f in /sys/fs/btrfs/*-*; do for d in $f/devices/*; do echo ${f##*/} $(cat $f/metadata_uuid) $(cat /sys/block/${d##*/}/dm/name 2>/dev/null || echo -); done; done")
    note("AN5", "held", p.poll() is None and seen.count("home-an1") >= 1, f"signout: {rc} {out[-200:]}; file systems (name, UUID, device):\n{seen}")
    r = said(person("an1", "Read"))
    note("AN5", "opened-again", r == ("no", False, 4), r)
    p.kill()
    p.wait()
    r = said(save("an1", True, "settings"))
    note("AN5", "after", r == ("yes", False, 5), r)


def first():
    for user in ("an1", "an2", "an3"):
        account(user)
    for user in ("an1", "an2", "an3"):
        sign_in(user)
    try:
        an1()
        an2()
        an3()
        an4()
        an5()
        # For `second`: an3 has an answer, and is removed.
        r = said(save("an3", True))
        if r != ("yes", False, 1) or not on_disk("an3"):
            raise RuntimeError(f"an3: {r}")
        with open(f"{STATE}/../an3-was", "w") as f:
            f.write(str(uid("an3")))
        must("rouge-accounts signout an3")
        must("rouge-accounts wipe an3")
    finally:
        results(["AN1", "AN2", "AN3", "AN4", "AN5"])


def loop():
    """Saves for ever, yes when the revision it makes is even."""
    revision = call("Read", {})["parameters"]["revision"]
    while True:
        r = call("Save", {"app": APP, "origin": "settings", "answers": [{"word": "notifications", "yes": revision % 2 == 1}], "revision": revision})
        revision = r["parameters"]["revision"]
        with open("/tmp/an-revision.new", "w") as f:
            f.write(str(revision))
        os.rename("/tmp/an-revision.new", "/tmp/an-revision")


def saves(n):
    sh("rm -f /tmp/an-revision")
    must(f"systemd-run -M an1@ --user -q -u an-loop /usr/bin/python3 -I {ME} loop")
    end = time.monotonic() + 60
    start = None
    while time.monotonic() < end:
        try:
            now = int(open("/tmp/an-revision").read())
        except (OSError, ValueError):
            now = None
        start = start or now
        if now and now >= start + n:
            print(json.dumps({"revision": now}))
            return
        time.sleep(0.01)
    raise RuntimeError(f"no {n} saves in 60 s: {sh('journalctl -b -n 20 --no-pager')[1]}")


def second(revision):
    was = int(open(f"{STATE}/../an3-was").read())
    os.unlink(f"{STATE}/../an3-was")
    sign_in("an1")
    names = os.listdir(STATE)
    r = said(person("an1", "Read", app=APP))
    ok = isinstance(r, tuple)
    note("AN6", "read", ok, r)
    if ok:
        note("AN6", "not-older", r[2] >= revision, f"revision {r[2]}; {revision} was answered before the cut")
        note("AN6", "whole", r[0] == ("yes" if r[2] % 2 == 0 else "no"), f"the answer that belongs to it: {r}")
        note("AN6", "no-leftover", not [n for n in os.listdir(STATE) if n.startswith(".")], f"before the first call {names}, after it {os.listdir(STATE)}")
        s = said(save("an1", False, "settings", revision=r[2]))
        note("AN6", "on", s == ("no", False, r[2] + 1), s)
    note("AN7", "gone", f"{was}.json" in names and not os.path.exists(f"{STATE}/{was}.json"), f"{was}.json at the start: {f'{was}.json' in names}")
    # What the first account with this number would have left, had the service
    # not been there when it was removed.
    left = {"version": 1, "folder": "11111111-2222-3333-4444-555555555555", "revision": 7, "apps": {APP: {"notifications": "yes"}}}
    path = f"{STATE}/{was}.json"
    with open(path, "w") as f:
        json.dump(left, f)
    os.chown(path, 856, 856)
    os.chmod(path, 0o600)
    account("an4")
    sign_in("an4")
    note("AN7", "same-number", uid("an4") == was, f"an3 had {was}, an4 has {uid('an4')}")
    r = [person("an4", "Read"), said(person("an4", "Read", app=APP))]
    note("AN7", "none", r == [{"parameters": {"apps": [], "revision": 7}}, ("unanswered", True, 7)], r)
    r = said(save("an4", False, app=OTHER), OTHER)
    kept = json.load(open(path))
    note("AN7", "file", r == ("no", False, 8) and list(kept["apps"]) == [OTHER] and kept["folder"] != left["folder"], kept)
    results(["AN6", "AN7"])


def boxed(method, parameters):
    """The call from a sandbox as Flatpak makes one: its mark is a file bound
    over /.flatpak-info, and its control group is the app's scope."""
    top = f"/sys/fs/cgroup/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice/app-flatpak-org.example.Maps-77.scope"
    os.makedirs(top, exist_ok=True)
    with open(f"{top}/cgroup.procs", "w") as f:
        f.write(str(os.getpid()))
    r, w = os.pipe()
    os.write(w, b"[Application]\nname=org.example.Maps\n")
    os.close(w)
    os.set_inheritable(r, True)
    os.execv("/usr/bin/bwrap", [
        "bwrap", "--tmpfs", "/", "--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc", "--ro-bind", "/run", "/run",
        "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--proc", "/proc", "--dev", "/dev", "--ro-bind", ME, "/answers-guest.py", "--ro-bind-data", str(r), "/.flatpak-info",
        "/usr/bin/python3", "-I", "/answers-guest.py", "call", method, parameters])


def main():
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "call":
        try:
            print(json.dumps(call(args[0], json.loads(args[1]))))
        except OSError as e:
            print(json.dumps({"oserror": str(e)}))
    elif cmd == "boxed":
        boxed(*args)
    elif cmd == "loop":
        loop()
    elif cmd == "first":
        first()
    elif cmd == "saves":
        saves(int(args[0]))
    elif cmd == "second":
        second(int(args[0]))
    else:
        sys.exit(__doc__)


main()
