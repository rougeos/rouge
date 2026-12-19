#!/usr/bin/python3
"""The skeleton service's test, inside the guest (os/docs/service.md, "The
test a service brings"; task T213). Run as root by os/tests/accounts.py,
part SV, on the TEST image, which carries rouge-example.

    service-guest.py before USER OTHER   checks SV1 to SV7 (USER signed in)
    service-guest.py after USER          after a reboot: SV8
    service-guest.py client METHOD       (as any user) one call; prints JSON
    service-guest.py moved TARGET METHOD (as a user) move into the user's
                                         own cgroup TARGET, then call

Prints one JSON object on its last line: {"results": [[id, passed, evidence], ...]}.
A result is a pass only with its positive control in the same run.
"""
import json
import os
import pwd
import re
import socket
import subprocess
import sys
import time

SOCKET = "/run/rouge-example/socket"
UNIT = "rouge-example.service"
STATE = "/var/lib/rouge/area/services/rouge-example"
ME = os.path.abspath(__file__)
UID = 850


def call(method):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(15)
    s.connect(SOCKET)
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
    r = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout)
    return r.returncode, (r.stdout + r.stderr).strip()


def as_user(user, args, unit=None):
    """Run this script as `user`, in a unit of the user's own manager."""
    u = f"-u {unit}" if unit else ""
    rc, out = sh(f"systemd-run -M {user}@ --user --wait -q -P {u} /usr/bin/python3 -I {ME} {args}", 60)
    return out


def last_json(out):
    for line in reversed(out.splitlines()):
        i = line.find("{")
        if i >= 0:
            try:
                return json.loads(line[i:])
            except ValueError:
                pass
    return {"unparsed": out[-500:]}


def count_of(r):
    return r.get("parameters", {}).get("count") if isinstance(r, dict) else None


def before(user, other):
    res = []
    uid = pwd.getpwnam(user).pw_uid
    mgr = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service"

    # SV1: hardened, as its own user with no capability, score in bound.
    r0 = call("Count")
    rc, show = sh(f"systemctl show -P MainPID {UNIT}")
    pid = show.strip()
    rc, status = sh(f"grep -E '^(Uid|CapEff|CapBnd|NoNewPrivs|Seccomp):' /proc/{pid}/status")
    rc, sec = sh(f"systemd-analyze security {UNIT} --no-pager | tail -1")
    m = re.search(r"exposure level for \S+: ([0-9.]+)", sec)
    score = float(m.group(1)) if m else 99.0
    rc, ident = sh(f"getent passwd rouge-example; stat -c '%u %a %n' {STATE}")
    ok = (count_of(r0) is not None and re.search(rf"^Uid:\s+{UID}\s", status, re.M) is not None
          and re.search(r"^CapEff:\s+0+$", status, re.M) is not None and re.search(r"^CapBnd:\s+0+$", status, re.M) is not None
          and re.search(r"^NoNewPrivs:\s+1", status, re.M) is not None and re.search(r"^Seccomp:\s+2", status, re.M) is not None
          and score <= 1.0 and f"rouge-example:x:{UID}:{UID}:" in ident and f"{UID} 700 {STATE}" in ident)
    res.append(["SV1", ok, f"root's Count: {r0}\n{status}\n{sec}\n{ident}"])

    # SV2: the positive controls. The user's process counts, as "user";
    # another user's counts apart; root counts and resets.
    a = last_json(as_user(user, "client Count"))
    b = last_json(as_user(user, "client Count"))
    o = last_json(as_user(other, "client Count"))
    rz = call("Reset")
    a2 = last_json(as_user(user, "client Count"))
    ok = (a.get("parameters", {}).get("class") == "user" and count_of(b) == (count_of(a) or 0) + 1
          and o.get("parameters", {}).get("uid") == pwd.getpwnam(other).pw_uid and count_of(o) == 1
          and rz == {"parameters": {}} and count_of(a2) == 1)
    res.append(["SV2", ok, f"user {a} then {b}; other {o}; root Reset {rz}; user after reset {a2}"])

    # SV3: refusals. A system unit not running as root; the user asking for
    # root's call; a process in a Flatpak-named scope (a sandbox: it may
    # only lose rights). With SV2's successes as the controls.
    n = sh(f"systemd-run --wait -q -P -p User=nobody /usr/bin/python3 -I {ME} client Count", 60)[1]
    nobody = last_json(n)
    ur = last_json(as_user(user, "client Reset"))
    fp = last_json(as_user(user, f"moved {mgr}/app.slice/app-flatpak-org.example.Fake-1.scope Count"))
    na = "org.rouge.Example.NotAllowed"
    ok = (nobody.get("error") == na and ur.get("error") == na and fp.get("error") == na
          and fp.get("moved_to", "").endswith("/app-flatpak-org.example.Fake-1.scope"))
    res.append(["SV3", ok, f"nobody (system unit): {nobody}; user Reset: {ur}; Flatpak-named scope: {fp}"])

    # SV4: the forged control group of T213. The user's process moves itself
    # into session.slice and into a scope named after a system app; the move
    # must succeed (else this proves nothing), and the service must see the
    # user and nothing more: Count as "user", Reset refused.
    out = {}
    for tgt in (f"{mgr}/session.slice/fake-shell.scope", f"{mgr}/app.slice/app-org.rouge.Settings-9.scope"):
        out[tgt] = (last_json(as_user(user, f"moved {tgt} Count")), last_json(as_user(user, f"moved {tgt} Reset")))
    ok = all(c.get("moved_to", "").endswith(t[len("/sys/fs/cgroup"):]) and c.get("parameters", {}).get("class") == "user"
             and r.get("moved_to", "").endswith(t[len("/sys/fs/cgroup"):]) and r.get("error") == na
             for t, (c, r) in out.items())
    res.append(["SV4", ok, json.dumps(out)])

    # SV5: the per-user half: its state and secret in the user's folder.
    home = pwd.getpwnam(user).pw_dir
    d = f"{home}/config/xdg/state/rouge-example"
    rc, o5 = sh(f"systemctl -M {user}@ --user start rouge-example-user.service; echo rc=$?; "
                f"stat -c '%U %a %n' {d} {d}/secret {d}/last.json; cat {d}/last.json", 60)
    rc, top = sh(f"ls -A {home}")
    ok = ("rc=0" in o5 and f"{user} 700 {d}" in o5 and f"{user} 600 {d}/secret" in o5 and f"{user} 600 {d}/last.json" in o5
          and '"user_mac"' in o5 and top.split() == ["apps", "config", "user"])
    o5 += f"\nthe folder's root: {top.split()}"
    res.append(["SV5", ok, o5])

    # SV6: a restart and a kill keep the count and the secret.
    rc, h1 = sh(f"sha256sum {STATE}/secret")
    c1 = count_of(call("Count"))
    sh(f"systemctl restart {UNIT}")
    c2 = count_of(call("Count"))
    sh(f"systemctl kill -s KILL {UNIT}; sleep 1")
    c3 = count_of(call("Count"))
    rc, h2 = sh(f"sha256sum {STATE}/secret")
    ok = c1 is not None and c2 == c1 + 1 and c3 == c2 + 1 and h1 == h2 and h1 != ""
    res.append(["SV6", ok, f"root's counts {c1} {c2} {c3}; secret {h1[:16]} then {h2[:16]}"])

    # SV7: stopped, it leaves nothing but its socket.
    sh(f"systemctl stop {UNIT}; sleep 1")
    rc, o7 = sh(f"systemctl show -P ActiveState {UNIT}; systemctl show -P ActiveState rouge-example.socket; "
                f"cat /sys/fs/cgroup/system.slice/{UNIT}/cgroup.procs 2>&1 | head -3; "
                f"ls -A /run/rouge-example; ls -d /run/credentials/{UNIT} /run/rouge-example-run 2>&1; "
                f"pgrep -u {UID} | wc -l")
    lines = o7.splitlines()
    ok = (lines[:2] == ["inactive", "active"] and "socket" in o7 and o7.count("No such file") >= 2
          and lines[-1].strip() == "0")
    c8 = count_of(call("Count"))
    res.append(["SV7", ok and c8 == c3 + 1, f"{o7}\nnext Count (activated again): {c8}"])
    with open("/var/lib/rouge/area/services/.sv-expect", "w") as f:  # read after the reboot (root's, outside its folder)
        f.write(str(c8 + 1))
    return res


def after(user):
    want = open("/var/lib/rouge/area/services/.sv-expect").read().strip()
    os.unlink("/var/lib/rouge/area/services/.sv-expect")
    r = call("Count")
    rc, o = sh(f"stat -c '%u %a %n' {STATE} {STATE}/secret {STATE}/counts.json; systemctl is-active rouge-example.socket")
    ok = str(count_of(r)) == want and f"{UID} 700 {STATE}" in o and f"{UID} 600 {STATE}/secret" in o
    return [["SV8", ok, f"after the reboot: Count {r} (expected {want})\n{o}"]]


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


def main():
    cmd = sys.argv[1]
    if cmd == "client":
        try:
            print(json.dumps(call(sys.argv[2])))
        except OSError as e:
            print(json.dumps({"oserror": str(e)}))
    elif cmd == "moved":
        moved(sys.argv[2], sys.argv[3])
    elif cmd == "before":
        print(json.dumps({"results": before(sys.argv[2], sys.argv[3])}))
    elif cmd == "after":
        print(json.dumps({"results": after(sys.argv[2])}))


if __name__ == "__main__":
    main()
