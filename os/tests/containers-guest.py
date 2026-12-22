#!/usr/bin/env python3
"""Guest side of the container tests CT1 to CT8 (task T215): rootless Podman
as a signed-in account, with the account's subordinate user and group IDs.
Runs as root inside the booted TEST image, standard library only; driven by
os/tests/accounts.py, part CT. The machine has no network to the outside:
the image is made here, from the image's own programs, and every container
runs with --network=none.

    cg.py before U1 PW1 U2 PW2 U3 PW3   CT1, CT2, CT3, CT5, CT6, CT7
    cg.py after U1 PW1 U3 CARRY.json    CT4, CT8 (after a restart)

Prints one JSON object on its last line: {"results": [[id, passed,
evidence], ...], "carry": {...}}. Every result passes only if all of its
checks ran and held. Every command run as an account goes through that
account's systemd manager (systemd-run --user), as a sign-in gives it.
"""
import json
import os
import pwd
import re
import shutil
import subprocess
import sys
import time
import traceback

FE = "/usr/bin/rouge-accounts"
WORK = "/run/ct"
BASE, COUNT, FIRST = 0x70000000, 65536, 1000
# The rootfs of the test image: the image's own programs and their libraries.
BINS = ["/usr/bin/sh", "/usr/bin/id", "/usr/bin/chown", "/usr/bin/stat", "/usr/bin/sleep", "/usr/bin/cat",
        "/usr/bin/touch", "/usr/bin/mkdir", "/usr/bin/ls", "/usr/bin/setpriv"]
RESULTS = []
CARRY = {}


def sh(cmd, timeout=600, env=None, inp=None):
    r = subprocess.run(cmd, shell=isinstance(cmd, str), capture_output=True, text=True, timeout=timeout, env=env, input=inp)
    return r.returncode, (r.stdout + r.stderr).strip()


def lines(text):
    """A command's output without Podman's own log lines (time="..." level=...),
    which go to the same stream: a sign-in soon after a sign-out logs errors
    refreshing the containers the sign-out ended (their locks in /dev/shm
    last until logind lets the user go), and the command still runs."""
    return [l for l in text.splitlines() if not l.startswith('time="')]


def uid_of(user):
    return pwd.getpwnam(user).pw_uid


def rule(i):
    return BASE + (i - FIRST) * COUNT


def as_user(user, cmd, timeout=600):
    """`cmd` (shell) as a service of the account's systemd manager."""
    uid = uid_of(user)
    env = {"PATH": "/usr/bin:/bin", "XDG_RUNTIME_DIR": f"/run/user/{uid}",
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path=/run/user/{uid}/bus"}
    pre = ["setpriv", f"--reuid={uid}", f"--regid={pwd.getpwnam(user).pw_gid}", "--init-groups", "--"]
    return sh(pre + ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--", "sh", "-c", cmd],
              timeout=timeout, env=env)


def fe(*args, env=None):
    e = dict(os.environ)
    e.update(env or {})
    rc, out = sh([FE, *args], env=e, timeout=900)
    try:
        reply = json.loads(out.splitlines()[-1]) if out else {}
    except ValueError:
        reply = {"raw": out[-1000:]}
    return rc == 0 and reply.get("ok") is True, reply


def manager(user):
    uid = uid_of(user)
    sh(f"systemctl start user@{uid}.service", 120)
    st = ""
    for _ in range(120):
        _, st = sh(f"systemctl is-active user@{uid}.service")
        if st == "active":
            break
        time.sleep(0.5)
    return st == "active"


def signin(user, pw):
    ok, reply = fe("signin", user, env={"PASSWORD": pw})
    return ok and manager(user), reply


def result(tid, checks, evidence):
    """One result: passes when every check ran and held."""
    ok = bool(checks) and all(v is True for v in checks.values())
    RESULTS.append([tid, ok, json.dumps({"checks": checks, **evidence}, indent=1, default=str)[:6000]])


def guard(tid, fn):
    try:
        fn()
    except Exception:  # noqa: BLE001 - reported to the host as a failed result
        RESULTS.append([tid, False, "harness error in the guest:\n" + traceback.format_exc()[-3000:]])


def sub_lines(path):
    """{owner: (start, count)} from /etc/subuid or /etc/subgid, every line."""
    out = {}
    try:
        for line in open(path).read().splitlines():
            p = line.split(":")
            if len(p) == 3:
                out.setdefault(p[0], []).append((int(p[1]), int(p[2])))
    except (OSError, ValueError) as e:
        out["error"] = str(e)
    return out


def maps(user):
    """The account's user and group maps inside `podman unshare`."""
    rc1, u = as_user(user, "podman unshare cat /proc/self/uid_map")
    rc2, g = as_user(user, "podman unshare cat /proc/self/gid_map")
    parse = lambda t: [tuple(int(x) for x in l.split()) for l in t.splitlines() if re.fullmatch(r"\s*\d+\s+\d+\s+\d+\s*", l)]
    return {"rc": [rc1, rc2], "uid_map": parse(u), "gid_map": parse(g), "raw": [u[-600:], g[-600:]]}


def maps_ok(m, uid, gid):
    return (m["rc"] == [0, 0] and m["uid_map"] == [(0, uid, 1), (1, rule(uid), COUNT)]
            and m["gid_map"] == [(0, gid, 1), (1, rule(gid), COUNT)])


def owners_of(pred):
    """Processes any of whose user IDs `pred` accepts: pid, comm, ids."""
    found = []
    for p in os.listdir("/proc"):
        if not p.isdigit():
            continue
        try:
            st = open(f"/proc/{p}/status").read()
        except OSError:
            continue
        ids = [int(x) for x in re.search(r"^Uid:\s+(.*)$", st, re.M).group(1).split()]
        if any(pred(i) for i in ids):
            found.append((int(p), re.search(r"^Name:\s+(.*)$", st, re.M).group(1), ids))
    return found


def of_account(uid):
    return lambda i: i == uid or rule(uid) <= i < rule(uid) + COUNT


# --- the test image ---------------------------------------------------------------

CONTAINERFILE = """FROM localhost/ct-base
RUN mkdir -p /data && touch /data/by-root /data/by-1000 /data/by-2000 \\
 && chown 1000:1000 /data/by-1000 && chown 2000:3000 /data/by-2000
USER 1000:1000
CMD ["/usr/bin/sleep", "100000"]
"""


def make_rootfs():
    """/run/ct/base.tar: a root file system from the image's own programs,
    every file root's inside, readable by every account."""
    if os.path.exists(f"{WORK}/base.tar"):
        return
    root = f"{WORK}/rootfs"
    libs = set()
    for b in BINS:
        out = subprocess.run(["ldd", b], capture_output=True, text=True).stdout
        libs.update(m.group(1) for m in re.finditer(r"(/\S+\.so[^\s]*)", out))
    for f in BINS + sorted(libs):
        dst = root + f
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        subprocess.run(["cp", "-L", f, dst], check=True)
    for d in ("bin", "lib", "lib64"):
        if not os.path.lexists(f"{root}/{d}") and os.path.isdir(f"/usr/{d}"):
            os.symlink(f"usr/{d}", f"{root}/{d}")
    for d in ("proc", "dev", "sys", "tmp", "etc", "run"):
        os.makedirs(f"{root}/{d}", exist_ok=True)
    os.chmod(f"{root}/tmp", 0o1777)
    subprocess.run(["tar", "-C", root, "--owner=0", "--group=0", "--numeric-owner", "-cf", f"{WORK}/base.tar", "."], check=True)
    os.makedirs(f"{WORK}/ctx", exist_ok=True)
    with open(f"{WORK}/ctx/Containerfile", "w") as f:
        f.write(CONTAINERFILE)
    for p in (f"{WORK}/base.tar", f"{WORK}/ctx/Containerfile"):
        os.chmod(p, 0o644)
    os.chmod(f"{WORK}/ctx", 0o755)


def build(user):
    """The image, made by the account: imported, then built with a RUN step
    that gives files to two users inside."""
    res = {}
    rc, res["import"] = as_user(user, f"podman import {WORK}/base.tar localhost/ct-base")
    res["import_rc"] = rc
    rc, res["build"] = as_user(user, f"podman build --pull=never --network=none -t localhost/ct-multi {WORK}/ctx 2>&1 | tail -25",
                               timeout=900)
    rc, res["images"] = as_user(user, "podman images --format '{{.Repository}}:{{.Tag}}'")
    res["built"] = "localhost/ct-multi:latest" in res["images"].split()
    return res


def storage_file(user, name):
    """The file `name` of the image's layer in the account's storage, read
    by root from the host: its owner and group."""
    root = f"/home/{user}/config/xdg/data/containers/storage"
    rc, out = sh(f"find {root} -xdev -path '*/diff/data/{name}' -printf '%U %G %p\\n' 2>/dev/null | head -3")
    lines = [l.split(" ", 2) for l in out.splitlines() if l.strip()]
    return [(int(a), int(b), p) for a, b, p in lines]


# --- before the restart -------------------------------------------------------------

def before(u1, pw1, u2, pw2, u3, pw3):
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    made = {}
    for u, pw in ((u1, pw1), (u2, pw2)):
        ok, reply = fe("create", u, "--size", "2G", env={"NEWPASSWORD": pw})
        made[u] = {"create": ok, "reply": {k: reply.get(k) for k in ("uid", "error")}}
        made[u]["signin"] = signin(u, pw)[0]
    CARRY["made"] = made
    ids = {u: (uid_of(u), pwd.getpwnam(u).pw_gid) for u in (u1, u2)}
    roots_before = {u: sorted(os.listdir(f"/home/{u}")) for u in (u1, u2)}
    make_rootfs()
    guard("CT1", lambda: ct1(u1, u2, ids))
    built = {}
    guard("CT2", lambda: built.update(ct2(u1, ids[u1])))
    guard("CT3", lambda: ct3(u1, u2, ids))
    guard("CT5", lambda: ct5(u1, ids[u1], roots_before[u1], built))
    guard("CT6", lambda: ct6(u1, ids[u1]))
    guard("CT7", lambda: ct7(u2, ids[u2], u3, pw3))
    CARRY["ids"] = {u: list(v) for u, v in ids.items()}


def ct1(u1, u2, ids):
    """Each account has its range, of the rule, in the files and in Podman's
    user namespace; the files are root's; the mapping tools have their
    capabilities."""
    su, sg = sub_lines("/etc/subuid"), sub_lines("/etc/subgid")
    checks, ev = {}, {"subuid": su, "subgid": sg}
    for u in (u1, u2):
        uid, gid = ids[u]
        checks[f"{u} subuid line"] = su.get(u) == [(rule(uid), COUNT)]
        checks[f"{u} subgid line"] = sg.get(u) == [(rule(gid), COUNT)]
        m = maps(u)
        ev[f"{u} maps"] = m
        checks[f"{u} podman maps"] = maps_ok(m, uid, gid)
    st = {p: os.stat(p) for p in ("/etc/subuid", "/etc/subgid")}
    checks["files root's, 0644"] = all(s.st_uid == 0 and s.st_gid == 0 and s.st_mode & 0o7777 == 0o644 for s in st.values())
    rc, caps = sh("getcap /usr/bin/newuidmap /usr/bin/newgidmap")
    ev["getcap"] = caps
    checks["newuidmap cap_setuid"] = re.search(r"/usr/bin/newuidmap\s+cap_setuid[=+]e?p", caps) is not None
    checks["newgidmap cap_setgid"] = re.search(r"/usr/bin/newgidmap\s+cap_setgid[=+]e?p", caps) is not None
    CARRY["subuid"], CARRY["subgid"] = open("/etc/subuid").read(), open("/etc/subgid").read()
    result("CT1", checks, ev)


def ct2(u1, ids):
    """A container whose inside has more than one user: made and run with
    no network, the owners seen inside and from the host."""
    uid, gid = ids
    ev = build(u1)
    checks = {"image built": ev["built"]}
    rc, ev["inside"] = as_user(u1, "podman run --rm --network=none --pull=never localhost/ct-multi "
                                   "sh -c 'id -u; id -g; stat -c \"%u:%g %n\" /data/by-root /data/by-1000 /data/by-2000'")
    checks["inside: runs as 1000, files of three owners"] = (rc == 0 and lines(ev["inside"])[-5:] ==
                                                           ["1000", "1000", "0:0 /data/by-root", "1000:1000 /data/by-1000",
                                                            "2000:3000 /data/by-2000"])
    rc, ev["chown at run time"] = as_user(u1, "podman run --rm --network=none --pull=never --user 0 localhost/ct-multi "
                                              "sh -c 'touch /tmp/x && chown 4000:5000 /tmp/x && stat -c %u:%g /tmp/x'")
    checks["chown at run time"] = rc == 0 and lines(ev["chown at run time"])[-1:] == ["4000:5000"]
    f = storage_file(u1, "by-2000")
    ev["by-2000 from the host"] = f
    checks["by-2000 from the host is the range's 1999:2999"] = bool(f) and all(
        (a, b) == (rule(uid) + 1999, rule(gid) + 2999) for a, b, _ in f)
    # A process as a user inside, seen from the host.
    rc, ev["run -d"] = as_user(u1, "podman run -d --name ct-sleep --network=none --pull=never localhost/ct-multi")
    rc, pid = as_user(u1, "podman inspect --format '{{.State.Pid}}' ct-sleep")
    ev["pid"] = pid
    try:
        st = open(f"/proc/{int(lines(pid)[-1])}/status").read()
        ev["host ids"] = [re.search(r"^Uid:.*$", st, re.M).group(0), re.search(r"^Gid:.*$", st, re.M).group(0)]
        hu = [int(x) for x in ev["host ids"][0].split()[1:]]
        hg = [int(x) for x in ev["host ids"][1].split()[1:]]
        checks["the process from the host is the range's 999:999"] = hu == [rule(uid) + 999] * 4 and hg == [rule(gid) + 999] * 4
    except (ValueError, OSError, AttributeError, IndexError) as e:
        ev["host ids"] = str(e)
        checks["the process from the host is the range's 999:999"] = False
    result("CT2", checks, ev)
    return {"built": checks["image built"]}


def ct3(u1, u2, ids):
    """No two ranges overlap, nor any range the system uses; an account
    cannot map another's range, nor write the files."""
    su, sg = sub_lines("/etc/subuid"), sub_lines("/etc/subgid")
    ev = {"subuid": su, "subgid": sg}
    checks = {}
    spans = lambda d: sorted((s, s + c - 1, o) for o, v in d.items() if o != "error" for s, c in v)
    for name, d in (("subuid", su), ("subgid", sg)):
        sp = spans(d)
        checks[f"{name}: no two overlap"] = len(sp) >= 2 and all(a[1] < b[0] for a, b in zip(sp, sp[1:]))
        # The system's IDs, the accounts', homed's, the greeters', the
        # dynamic users', nobody, nspawn's and nsresourced's container
        # ranges and the foreign range (systemd's docs/UIDS-GIDS.md), and
        # nothing from 2^31.
        reserved = [(0, 65535), (524288, 1879048191), (2147352576, 2147418111), (2147483648, 4294967295)]
        checks[f"{name}: clear of the system's ranges"] = bool(sp) and not any(
            a <= y and x <= b for a, b, _ in sp for x, y in reserved)
    system_ids = set()
    for f in ("/etc/passwd", "/etc/group", "/usr/lib/passwd", "/usr/lib/group"):
        try:
            for line in open(f):
                p = line.split(":")
                if len(p) > 2 and p[2].isdigit():
                    system_ids.add(int(p[2]))
        except OSError:
            pass
    checks["no system ID in any range"] = not any(a <= i <= b for a, b, _ in spans(su) + spans(sg) for i in system_ids)
    # newuidmap: u1 maps its own range (control), never u2's.
    uid1, uid2 = ids[u1][0], ids[u2][0]
    probe = ("unshare -U sleep 20 & p=$!; sleep 0.5; newuidmap $p 0 {me} 1 1 {start} {n}; echo rc=$?; kill $p")
    rc, ev["own range"] = as_user(u1, probe.format(me=uid1, start=rule(uid1), n=COUNT))
    rc, ev["other's range"] = as_user(u1, probe.format(me=uid1, start=rule(uid2), n=COUNT))
    rc, ev["one past its own"] = as_user(u1, probe.format(me=uid1, start=rule(uid1), n=COUNT + 1))
    checks["newuidmap: own range"] = ev["own range"].endswith("rc=0")
    checks["newuidmap: another's refused"] = re.search(r"rc=[1-9]", ev["other's range"]) is not None
    checks["newuidmap: one more than its own refused"] = re.search(r"rc=[1-9]", ev["one past its own"]) is not None
    rc, ev["write /etc/subuid"] = as_user(u1, "echo x >> /etc/subuid; echo rc=$?")
    checks["the account cannot write /etc/subuid"] = "rc=0" not in ev["write /etc/subuid"] and sub_lines("/etc/subuid") == su
    result("CT3", checks, ev)


def ct5(u1, ids, root_before, built):
    """Storage inside the account's folder, nothing at the folder's root,
    nothing of the account's on a disk outside its folder."""
    uid, _ = ids
    ev, checks = {}, {}
    rc, ev["store"] = as_user(u1, "podman info --format '{{.Store.GraphRoot}} {{.Store.RunRoot}}'")
    parts = lines(ev["store"])[-1].split() if lines(ev["store"]) else []
    checks["image built (CT2)"] = built.get("built") is True
    checks["storage in config/xdg/data"] = len(parts) == 2 and parts[0] == f"/home/{u1}/config/xdg/data/containers/storage"
    checks["run root in the account's runtime folder"] = len(parts) == 2 and parts[1].startswith(f"/run/user/{uid}/")
    ev["root before"], ev["root after"] = root_before, sorted(os.listdir(f"/home/{u1}"))
    checks["the folder's root unchanged"] = root_before == ev["root after"] == ["apps", "config", "user"]
    # Every file system that survives a restart, outside /home.
    rc, mnts = sh("findmnt -rn -o TARGET,FSTYPE")
    keep = {"btrfs", "ext4", "xfs", "vfat", "erofs", "overlay", "squashfs"}
    disks = [l.split()[0] for l in mnts.splitlines() if len(l.split()) >= 2 and l.split()[1] in keep
             and not l.split()[0].startswith("/home")]
    ev["disks"] = disks
    own = of_account(uid)
    leaks = []
    for m in disks:
        rc, out = sh(["find", m, "-xdev", "(", "-path", "/home", "-prune", ")", "-o", "-printf", "%U %G %p\n"], timeout=900)
        for l in out.splitlines():
            p = l.split(" ", 2)
            if len(p) == 3 and p[0].isdigit() and p[1].isdigit() and (own(int(p[0])) or own(int(p[1]))):
                leaks.append(l)
    ev["on disk, outside the folder"] = leaks[:20]
    checks["nothing of the account's on a disk outside its folder"] = not leaks and bool(disks)
    # Recorded: what it has in memory outside the folder (gone at restart).
    mem = []
    for m in ("/tmp", "/var/tmp", "/dev/shm"):
        rc, out = sh(["find", m, "-xdev", "-printf", "%U %G %p\n"])
        mem += [l for l in out.splitlines() if l.split(" ", 2)[0].isdigit() and own(int(l.split(" ", 2)[0]))]
    ev["in memory, outside the folder (recorded)"] = mem[:20]
    result("CT5", checks, ev)


def ct6(u1, uid_gid):
    """Sign-out with containers running leaves no process of the account
    or of its range: one whose process 1 runs as a user inside and ignores
    SIGTERM (CT2's ct-sleep), and one as root inside."""
    uid, _ = uid_gid
    ev, checks = {}, {}
    rc, ev["second"] = as_user(u1, "podman run -d --name ct-root --network=none --pull=never --user 0 localhost/ct-multi "
                                   "sleep 100000")
    time.sleep(1)
    running = owners_of(lambda i: rule(uid) <= i < rule(uid) + COUNT)
    ev["range's processes before"] = running
    checks["a container's process in the range before"] = any(p[1] == "sleep" for p in running)
    rc, ev["ps"] = as_user(u1, "podman ps --format '{{.Names}} {{.Status}}'")
    checks["both containers up"] = "ct-sleep Up" in ev["ps"] and "ct-root Up" in ev["ps"]
    t0 = time.time()
    ok, reply = fe("signout", u1)
    ev["signout"] = {"ok": ok, "seconds": round(time.time() - t0, 1), "reply": reply}
    left = owners_of(of_account(uid))
    ev["left after sign-out"] = left
    checks["sign-out succeeded"] = ok
    checks["no process of the account or its range"] = left == []
    rc, mnt = sh(f"findmnt -rn /home/{u1}")
    checks["the folder is closed"] = mnt == ""
    result("CT6", checks, ev)


def ct7(u2, uid_gid, u3, pw3):
    """An account with container storage and a running container is wiped;
    its range leaves the files and goes to no new account this boot."""
    uid, gid = uid_gid
    ev, checks = {}, {}
    b = build(u2)
    ev["build"] = {k: v for k, v in b.items() if k != "build"}
    rc, ev["run -d"] = as_user(u2, "podman run -d --name ct-sleep --network=none --pull=never localhost/ct-multi")
    checks["storage and a running container before"] = b["built"] and len(owners_of(
        lambda i: rule(uid) <= i < rule(uid) + COUNT)) >= 1
    ok, reply = fe("wipe", u2)
    ev["wipe"] = reply
    checks["wiped"] = ok
    checks["no process of the account or its range"] = owners_of(of_account(uid)) == []
    su, sg = sub_lines("/etc/subuid"), sub_lines("/etc/subgid")
    ev["subuid after"], ev["subgid after"] = su, sg
    checks["its lines gone"] = u2 not in su and u2 not in sg
    ok, reply = fe("create", u3, "--size", "1G", env={"NEWPASSWORD": pw3})
    ev["create u3"] = {k: reply.get(k) for k in ("uid", "error")}
    uid3 = reply.get("uid")
    checks["a new account created"] = ok and isinstance(uid3, int)
    su = sub_lines("/etc/subuid")
    ev["subuid with u3"] = su
    checks["the new account gets neither its ID nor its range"] = (isinstance(uid3, int) and uid3 != uid
                                                                  and su.get(u3) == [(rule(uid3), COUNT)]
                                                                  and rule(uid3) != rule(uid))
    CARRY["u3"] = su.get(u3)
    result("CT7", checks, ev)


# --- after the restart --------------------------------------------------------------

def after(u1, pw1, u3, carry):
    guard("CT4", lambda: ct4(u1, pw1, u3, carry))
    guard("CT8", lambda: ct8(u1, pw1, carry))


def ct4(u1, pw1, u3, carry):
    """After a restart: the same ranges, in the files and in Podman's
    namespace, and the image's files still the same IDs."""
    uid, gid = carry["ids"][u1]
    ev, checks = {}, {}
    ok, reply = signin(u1, pw1)
    ev["signin"] = reply
    checks["signed in again"] = ok
    su, sg = open("/etc/subuid").read(), open("/etc/subgid").read()
    ev["subuid"], ev["subgid"] = su, sg
    # The wiped account's line went, and nothing else changed.
    checks["the same files"] = (sub_lines("/etc/subuid").get(u1) == sub_lines_text(carry["subuid"]).get(u1)
                                == [(rule(uid), COUNT)]
                                and sub_lines("/etc/subgid").get(u1) == [(rule(gid), COUNT)]
                                and sub_lines("/etc/subuid").get(u3) == [tuple(x) for x in carry["u3"]])
    m = maps(u1)
    ev["maps"] = m
    checks["the same maps"] = maps_ok(m, uid, gid)
    rc, ev["inside"] = as_user(u1, "podman run --rm --network=none --pull=never localhost/ct-multi "
                                   "stat -c '%u:%g %n' /data/by-1000 /data/by-2000")
    checks["inside, the same owners"] = rc == 0 and lines(ev["inside"])[-2:] == ["1000:1000 /data/by-1000",
                                                                                        "2000:3000 /data/by-2000"]
    f = storage_file(u1, "by-2000")
    ev["by-2000 from the host"] = f
    checks["from the host, the same IDs"] = bool(f) and all((a, b) == (rule(uid) + 1999, rule(gid) + 2999) for a, b, _ in f)
    result("CT4", checks, ev)


def sub_lines_text(text):
    out = {}
    for line in text.splitlines():
        p = line.split(":")
        if len(p) == 3:
            out.setdefault(p[0], []).append((int(p[1]), int(p[2])))
    return out


def ct8(u1, pw1, carry):
    """The service's own operations on a folder that holds files of
    subordinate IDs: a sign-out (its shrink) and a sign-in (its space
    steps) succeed, the files keep their IDs, and the image still runs."""
    uid, gid = carry["ids"][u1]
    ev, checks = {}, {}
    ok, reply = fe("signout", u1)
    ev["signout"] = reply
    checks["sign-out"] = ok and owners_of(of_account(uid)) == []
    ok, reply = signin(u1, pw1)
    ev["signin"] = reply
    checks["sign-in"] = ok
    f = storage_file(u1, "by-2000")
    ev["by-2000 from the host"] = f
    checks["the files keep their IDs"] = bool(f) and all((a, b) == (rule(uid) + 1999, rule(gid) + 2999) for a, b, _ in f)
    rc, ev["inside"] = as_user(u1, "podman run --rm --network=none --pull=never localhost/ct-multi id -u")
    checks["the image still runs"] = rc == 0 and lines(ev["inside"])[-1:] == ["1000"]
    result("CT8", checks, ev)


def main():
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "before":
        before(*args)
    elif cmd == "after":
        after(args[0], args[1], args[2], json.load(open(args[3])))
    else:
        raise SystemExit(f"unknown command {cmd}")
    print(json.dumps({"results": RESULTS, "carry": CARRY}))


if __name__ == "__main__":
    main()
