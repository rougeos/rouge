#!/usr/bin/env python3
"""Guest side of the tests SP1 to SP6: outside a sandbox only the system's
programs run (D413, task T276; os/docs/system-programs.md). Runs as root in
the booted TEST image, standard library only; driven by os/tests/accounts.py,
part SP, which signs one account in first.

    sp.py USER

The rule ships in the state "log"; these tests also set "refuse", which
nothing but a test's own machine does, and set "log" again at the end.

Prints one JSON object on its last line: {"results": [[id, passed,
evidence], ...]}. A result passes only if all of its checks ran and held.
"""
import importlib.util
import json
import os
import pwd
import shlex
import subprocess
import sys
import time
import traceback

# SP_PROGRAM: a command in its place, for a trial build outside the image.
PROGRAM = shlex.split(os.environ.get("SP_PROGRAM", "/usr/libexec/rouge-system-programs/rouge-system-programs"))
LOADER = "rouge-system-programs.service"
WRITER = "rouge-system-programs-journal.service"
WORK = "/run/sp"
PINS = "/sys/fs/bpf/rouge-system-programs"
NR_HUGE = "/proc/sys/vm/nr_hugepages"
# Set by main() when the machine can set huge pages aside.
HUGE = False
RUNTIME = "org.rouge.Test.Platform"
RESULTS = []
# flatpak-guest.py, beside this file.
spec = importlib.util.spec_from_file_location("fg", os.path.join(os.path.dirname(os.path.abspath(__file__)), "fg.py"))
fg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fg)


def sh(cmd, timeout=600, env=None):
    r = subprocess.run(cmd, shell=isinstance(cmd, str), capture_output=True, text=True, errors="replace",
                       timeout=timeout, env=env)
    return r.returncode, (r.stdout + r.stderr).strip()


def as_user(user, cmd, timeout=300):
    """`cmd` (shell) as a service of the account's systemd manager: a program
    of the person, outside any sandbox, in pid 1's mount namespace."""
    u = pwd.getpwnam(user)
    env = {"PATH": "/usr/bin:/bin", "XDG_RUNTIME_DIR": f"/run/user/{u.pw_uid}",
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path=/run/user/{u.pw_uid}/bus"}
    pre = ["setpriv", f"--reuid={u.pw_uid}", f"--regid={u.pw_gid}", "--init-groups", "--"]
    return sh(pre + ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--", "sh", "-c", cmd],
              timeout=timeout, env=env)


def result(tid, checks, evidence):
    ok = bool(checks) and all(v is True for v in checks.values())
    RESULTS.append([tid, ok, json.dumps({"checks": checks, **evidence}, indent=1)[:6000]])


def guard(tid, fn):
    try:
        fn()
    except Exception:  # noqa: BLE001 - reported to the host as a failed result
        RESULTS.append([tid, False, "harness error in the guest:\n" + traceback.format_exc()[-3000:]])


def mode(want=None):
    rc, out = sh(PROGRAM + ["mode"] + ([want] if want else []))
    return out if rc == 0 else f"failed: {out}"


def cursor():
    rc, out = sh("journalctl -n 0 --show-cursor")
    return out.split("cursor: ", 1)[1].strip()


def written(since=None):
    """The rule's lines in the journal."""
    time.sleep(2)
    rc, out = sh("journalctl --sync")
    assert rc == 0, f"journalctl --sync: {out}"
    after = f"--after-cursor='{since}'" if since else "-b"
    rc, out = sh(f"journalctl {after} -u {WRITER} -o cat --no-pager")
    # A journal that cannot be read is not an empty one.
    assert rc == 0, f"journalctl: {out}"
    return [l for l in out.splitlines() if "not one of the system's files" in l]


# --- the ways ---------------------------------------------------------------------

PY = {
    "memfd": "import os,sys;d=open(sys.argv[1],'rb').read();f=os.memfd_create('x',0x10);os.write(f,d);"
             "os.execv(f'/proc/self/fd/{f}',['tool','RAN'])",
    "map": "import mmap,os,sys;f=os.open(sys.argv[1],os.O_RDONLY);"
           "mmap.mmap(f,4096,flags=mmap.MAP_PRIVATE,prot=mmap.PROT_READ|mmap.PROT_EXEC);print('RAN')",
    "protect": "import ctypes as c,os,sys;l=c.CDLL(None,use_errno=True);l.mmap.restype=c.c_void_p;"
               "l.mmap.argtypes=[c.c_void_p,c.c_size_t,c.c_int,c.c_int,c.c_int,c.c_long];"
               "l.mprotect.argtypes=[c.c_void_p,c.c_size_t,c.c_int];"
               "why=lambda: sys.exit(os.strerror(c.get_errno()));"
               "p=l.mmap(None,4096,1,2,os.open(sys.argv[1],os.O_RDONLY),0);"
               "p!=c.c_void_p(-1).value or why();"
               "l.mprotect(p,4096,5)==0 or why();print('RAN')",
    # Anonymous huge pages (MAP_PRIVATE or MAP_SHARED, MAP_ANONYMOUS,
    # MAP_HUGETLB), mapped as code and made into code.
    "huge": "import ctypes as c,os,sys;l=c.CDLL(None,use_errno=True);l.mmap.restype=c.c_void_p;"
            "l.mmap.argtypes=[c.c_void_p,c.c_size_t,c.c_int,c.c_int,c.c_int,c.c_long];"
            "l.mprotect.argtypes=[c.c_void_p,c.c_size_t,c.c_int];"
            "n=int(next(x for x in open('/proc/meminfo') if x.startswith('Hugepagesize')).split()[1])*1024;"
            "why=lambda: sys.exit(os.strerror(c.get_errno()));bad=c.c_void_p(-1).value\n"
            "for f in (0x40022,0x40021):\n"
            " p=l.mmap(None,n,7,f,-1,0); p!=bad or why(); l.munmap(c.c_void_p(p),c.c_size_t(n))\n"
            " p=l.mmap(None,n,3,f,-1,0); p!=bad or why(); l.mprotect(p,n,5)==0 or why(); l.munmap(c.c_void_p(p),c.c_size_t(n))\n"
            "print('RAN')",
    # Anonymous memory, private and shared, and /dev/zero: what compilers at
    # run time use.
    "anonymous": "import ctypes as c,mmap,os;l=c.CDLL(None,use_errno=True);l.mmap.restype=c.c_void_p;"
                 "l.mmap.argtypes=[c.c_void_p,c.c_size_t,c.c_int,c.c_int,c.c_int,c.c_long];"
                 "l.mprotect.argtypes=[c.c_void_p,c.c_size_t,c.c_int];"
                 "bad=[f for f in (0x22,0x21) if l.mprotect(l.mmap(None,4096,3,f,-1,0),4096,5)];"
                 "mmap.mmap(os.open('/dev/zero',os.O_RDWR),4096,flags=mmap.MAP_PRIVATE,prot=5);"
                 "print('RAN' if not bad else bad)",
}


def ways(home, run):
    """name -> (command, what "refuse" does to it). "system" runs in both
    states because it is the system's; "gap" runs in both because a mount
    namespace of one's own is not judged (os/docs/system-programs.md)."""
    w = {}
    for label, d in (("tmp", "/tmp"), ("var-tmp", "/var/tmp"), ("shm", "/dev/shm"), ("runtime", run),
                     ("user", f"{home}/files"), ("config", f"{home}/config"), ("apps", f"{home}/apps"),
                     ("cache", f"{home}/config/cache")):
        w[f"copy in {label}"] = (f"cp /usr/bin/echo {d}/sp-tool && {d}/sp-tool RAN", "refused")
    own = f"{home}/files/sp"
    tool, lib = f"{own}/tool", f"{own}/lib.so"
    py = lambda name, arg="": f"python3 -c \"{PY[name]}\" {arg}"
    w.update({
        "loader given a program": (f"\"$(echo /lib/ld-linux-*.so.* /lib64/ld-linux-*.so.* | tr ' ' '\\n' | grep -v '*' | head -1)\" {tool} RAN", "refused"),
        "preload": (f"LD_PRELOAD={lib} /usr/bin/echo RAN", "refused"),
        "memfd": (py("memfd", tool), "refused"),
        "mapped as code": (py("map", tool), "refused"),
        "made into code": (py("protect", tool), "refused"),
        "script by its path": (f"{own}/script.sh", "refused"),
        "unit of the person": (f"systemd-run --user --wait --pipe --quiet --collect -- {tool} RAN", "refused"),
        "anonymous memory": (py("anonymous"), "system"),
        # On the root's overlay and on /etc's: under them the mapping's file
        # is the lower layer's.
        "a file of /usr made into code": (py("protect", "/usr/bin/echo"), "system"),
        "a file of /etc made into code": (py("protect", "/etc/passwd"), "system"),
        "script given to the shell": (f"sh {own}/script.sh", "system"),
        "shell text": ("echo 'echo RAN' | sh", "system"),
        "own tmpfs": (f"unshare -Urm sh -c 'mount -t tmpfs t /mnt && cp {tool} /mnt/t && /mnt/t RAN'", "gap"),
        "bwrap by hand": (f"bwrap --dev-bind / / {tool} RAN", "gap"),
        "unit with PrivateTmp": (f"systemd-run --user --wait --pipe --quiet --collect -p PrivateTmp=yes -- {tool} RAN", "gap"),
    })
    if HUGE:
        w["anonymous huge pages"] = (py("huge"), "system")
    return w


def outcome(rc, out):
    if "cannot be preloaded" in out or "failed to map segment" in out:
        return "refused"
    if "RAN" in out.split():
        return "ran"
    if "Permission denied" in out or rc == 203:  # 203: the unit's program did not start
        return "refused"
    return f"neither (exit {rc}): {out[-300:]}"


def set_up(user, home):
    own = f"{home}/files/sp"
    rc, out = as_user(user, f"mkdir -p {own} && cp /usr/bin/echo {own}/tool && "
                            f"cp \"$(ls /usr/lib/*-linux-gnu/libz.so.1)\" {own}/lib.so && "
                            f"printf '#!/bin/sh\\necho RAN\\n' > {own}/script.sh && chmod 755 {own}/script.sh")
    assert rc == 0, out


def try_ways(user, state):
    u = pwd.getpwnam(user)
    got = {}
    for name, (cmd, kind) in ways(u.pw_dir, f"/run/user/{u.pw_uid}").items():
        rc, out = as_user(user, cmd)
        got[name] = outcome(rc, out)
    return got


# --- the results --------------------------------------------------------------------

def desktop(user):
    """A graphical session of USER with every app of the TEST image's set
    open: (checks, evidence). The rule's lines are read by the caller."""
    rc, out = sh(f"rouge-session start {user}", timeout=180)
    time.sleep(30)
    names = [l.split("\t")[0] for l in open("/usr/lib/rouge/dev/apps.list") if l.strip() and not l.startswith("#")]
    opened = {n: as_user(user, f"/usr/libexec/rouge-dev/rouge-dev-app {n}")[0] for n in names}
    time.sleep(30)
    _, apps = as_user(user, "systemctl --user list-units 'app-*.service' --state=running --no-legend --plain | cut -d' ' -f1")
    apps = apps.split()
    sh(f"rouge-session stop {user}", timeout=120)
    return ({"a graphical session started": rc == 0, "apps of it ran": len(apps) >= 3},
            {"session": out[-600:], "asked to open": opened, "running": apps})


def start_cost():
    """What the loader takes at this start, and whether sign-in waited."""
    _, unit = sh(f"systemctl show {LOADER} -p ExecMainStartTimestampMonotonic -p ExecMainExitTimestampMonotonic -p CPUUsageNSec")
    _, sessions = sh("systemctl show systemd-user-sessions.service -p ExecMainStartTimestampMonotonic")
    _, blame = sh("systemd-analyze blame --no-pager | grep -E 'rouge-system-programs|systemd-user-sessions'")
    return {"loader": unit.split(), "sign-in allowed": sessions, "blame": blame}


def sp1(user):
    cost = start_cost()
    opened, session = desktop(user)
    units = {u: sh(f"systemctl is-active {u}")[1] for u in (LOADER, WRITER)}
    lines = written()
    result("SP1", {
        "both units active": all(v == "active" for v in units.values()),
        "the state is log": mode() == "log",
        **opened,
        "nothing of the system's own was written, from the start through a desktop session with apps": lines == [],
    }, {"cost at this start": cost, "lines written": len(lines), "lines": lines[:60], "desktop": session, "units": units})


def sp2(user, home):
    since = cursor()
    got = try_ways(user, "log")
    lines = written(since)
    text = "\n".join(lines)
    result("SP2", {
        "log only: every way runs": all(v == "ran" for v in got.values()),
        "written: a copy, with its folder": f"Would refuse /tmp/sp-tool:" in text,
        "written: the person's own folder": f"Would refuse {home}/files/sp-tool:" in text,
        "written: a preload": f"{home}/files/sp/lib.so: not one of the system's files (loaded as code" in text,
        "written: made into code": "(made into code" in text,
        "written: memfd": "/memfd:x" in text,
        "nothing written of the system's files": not any(s in text for s in (" echo:", " passwd:", " anon_hugepage", "/usr/", "/etc/")),
        "nothing written as refused": not any("Refused " in l for l in lines),
    }, {"ways": got, "lines": lines[:40], "huge pages": "tried" if HUGE else "untried: none could be set aside"})


def sp3(user, home):
    assert mode("refuse") == "refuse"
    since = cursor()
    got = try_ways(user, "refuse")
    want = {n: "refused" if k == "refused" else "ran" for n, (_, k) in ways(home, "").items()}
    rc, out = sh(f"cp /usr/bin/echo {WORK}/root-tool && {WORK}/root-tool RAN")
    lines = written(since)
    result("SP3", {
        **{f"{n}: {want[n]}": got[n] == want[n] for n in want},
        "root's copy outside the system is refused too": outcome(rc, out) == "refused",
        "written as refused, with the folder and name": any(f"Refused {home}/files/sp-tool:" in l for l in lines),
        "nothing written of the system's files": not any(s in l for l in lines for s in (" echo:", " passwd:", " anon_hugepage", " /usr/", " /etc/")),
    }, {"ways": got, "lines": lines[:40]})


def sp4(user, home):
    """Sandboxes work in "refuse", their own folders and the project's
    included; what they leave behind does not run outside."""
    assert mode() == "refuse"
    u = pwd.getpwnam(user)
    ev, checks = {}, {}

    def step(name, cmd, want="ran"):
        rc, out = as_user(user, cmd, timeout=900)
        ev[name] = {"rc": rc, "out": out[-600:]}
        checks[name] = outcome(rc, out) == want

    rc, out = sh(f"bash {os.path.dirname(os.path.abspath(__file__))}/flatpak-repo.sh {WORK}/flatpak")
    assert rc == 0, out
    rc, out = as_user(user, f"flatpak remote-add --user --if-not-exists --gpg-import={WORK}/flatpak/key.gpg sp file://{WORK}/flatpak/repo && "
                            f"flatpak install --user -y --noninteractive sp org.rouge.Test", timeout=900)
    ev["install"] = out[-800:]
    checks["a Flatpak app installs"] = rc == 0
    fg.allow(user, "org.rouge.Test")
    step("a Flatpak app runs", "flatpak run --command=sh org.rouge.Test -c 'echo RAN'")
    as_user(user, f"cp /usr/bin/bash {home}/files/sp/shell")
    step("a program in the person's files runs inside the app",
         f"flatpak run --filesystem={home}/files --command=sh org.rouge.Test -c \"{home}/files/sp/shell -c 'echo RAN'\"")
    step("the same file is refused outside", f"{home}/files/sp/shell -c 'echo RAN'", "refused")

    # A container made from the image's own programs, with no network.
    root = f"{WORK}/rootfs"
    for b in ("/usr/bin/sh", "/usr/bin/cp", "/usr/bin/echo"):
        rc, out = sh(f"ldd {b}")
        for f in [b] + [w for w in out.split() if w.startswith("/")]:
            os.makedirs(root + os.path.dirname(f), exist_ok=True)
            subprocess.run(["cp", "-L", f, root + f], check=True)
    for d in ("bin", "lib", "lib64"):
        if not os.path.lexists(f"{root}/{d}") and os.path.isdir(f"/usr/{d}"):
            os.symlink(f"usr/{d}", f"{root}/{d}")
    for d in ("proc", "dev", "sys", "tmp", "root"):
        os.makedirs(f"{root}/{d}", exist_ok=True)
    subprocess.run(["tar", "-C", root, "--owner=0", "--group=0", "-cf", f"{WORK}/base.tar", "."], check=True)
    os.chmod(f"{WORK}/base.tar", 0o644)
    rc, out = as_user(user, f"podman import {WORK}/base.tar localhost/sp", timeout=900)
    ev["import"] = out[-800:]
    checks["a container image is made"] = rc == 0
    run = "podman run --rm --pull=never --network=none"
    step("a container runs", f"{run} localhost/sp /usr/bin/echo RAN")
    step("a container runs what it made", f"{run} localhost/sp sh -c 'cp /usr/bin/echo /root/t && /root/t RAN'")
    step("a container runs what it made in the project's folder",
         f"mkdir -p {home}/files/sp/project && {run} -v {home}/files/sp/project:/p localhost/sp sh -c 'cp /usr/bin/echo /p/t && /p/t RAN'")
    step("that file is refused outside", f"{home}/files/sp/project/t RAN", "refused")
    result("SP4", checks, ev)


def sp5(user, home):
    """The journal's lines: once a file, a limit, no forged line."""
    assert mode() == "refuse"
    d = f"{home}/files/sp"
    since = cursor()
    as_user(user, f"cp {d}/tool {d}/twice; {d}/twice; {d}/twice; {d}/twice; true")
    once = [l for l in written(since) if f"{d}/twice:" in l]
    since = cursor()
    as_user(user, f"cp {d}/tool \"$(printf '{d}/two\\nRefused forged')\"; \"$(printf '{d}/two\\nRefused forged')\"; true")
    forged = written(since)
    time.sleep(35)  # the bucket full again
    since = cursor()
    as_user(user, f"i=0; while [ $i -lt 80 ]; do cp {d}/tool {d}/many$i; {d}/many$i; i=$((i+1)); done; true", timeout=600)
    many = [l for l in written(since) if f"{d}/many" in l]
    since = cursor()
    time.sleep(5)
    as_user(user, f"cp {d}/tool {d}/after; {d}/after; true")
    after = written(since)
    result("SP5", {
        "one line for a file tried three times": len(once) == 1,
        "a newline in a name makes no line": len(forged) == 1 and "two?Refused forged" in forged[0],
        "80 files give no more than the limit's lines": 20 <= len(many) < 60,
        "what was dropped is said": any("more not written" in l for l in after),
    }, {"once": once, "forged": forged, "many": len(many), "after": after})


def sp6(user, home):
    """A stop takes the rule away and a start brings it back in the unit's
    state; an incomplete load is done anew; a rule that does not load is one
    clear line and a failed unit, and the start goes on."""
    tool = f"{home}/files/sp/tool"

    def foreign(name):
        """A new foreign file, run: whether it ran, and the lines about it."""
        since = cursor()
        rc, out = as_user(user, f"cp {tool} {home}/files/sp/{name} && {home}/files/sp/{name} RAN")
        return outcome(rc, out), [l for l in written(since) if f"/{name}:" in l]

    def start(verb="start"):
        # reset-failed also forgets the starts counted against the unit's limit.
        sh(f"systemctl reset-failed {LOADER} {WRITER}")
        sh(f"systemctl {verb} {LOADER}")

    ev, checks = {}, {}
    mode("refuse")
    rc, out = sh(f"systemctl stop {LOADER}")
    time.sleep(2)
    ran, lines = foreign("stopped")
    checks["after a stop nothing is pinned"] = rc == 0 and not os.path.exists(PINS)
    checks["after a stop programs run, and nothing is written"] = ran == "ran" and lines == []
    start()
    ran, lines = foreign("started")
    checks["a start loads it in the unit's state"] = mode() == "log" and os.path.exists(f"{PINS}/protect")
    checks["after a start a foreign program is written"] = ran == "ran" and len(lines) >= 1
    mode("refuse")
    start("restart")
    checks["a restart applies the unit's state again"] = mode() == "log" and sh(f"systemctl is-active {WRITER}")[1] == "active"

    sh(f"systemctl stop {LOADER}")
    os.mkdir(PINS, 0o700)
    start()
    checks["an incomplete folder is loaded anew"] = mode() == "log" and os.path.exists(f"{PINS}/protect")

    sh(f"systemctl stop {LOADER}")
    since = cursor()
    rc, out = sh(f"systemd-run --wait --quiet --collect --unit=sp-noload -p CapabilityBoundingSet=CAP_SYS_PTRACE {shlex.join(PROGRAM)} load refuse")
    time.sleep(1)
    sh("journalctl --sync")
    _, log = sh(f"journalctl --after-cursor='{since}' -u sp-noload -o cat --no-pager")
    said = [l for l in log.splitlines() if "NOT ENFORCED" in l]
    ran, _ = foreign("noload")
    checks["the loader without its rights fails"] = rc != 0
    checks["one line says it is not enforced"] = len(said) == 1
    checks["programs run as without the rule"] = ran == "ran"
    start()
    ran, lines = foreign("again")
    checks["loaded again, a foreign program is written"] = mode() == "log" and ran == "ran" and len(lines) >= 1
    ev["log"] = log[-1500:]
    result("SP6", checks, ev)


def main():
    user = sys.argv[1]
    home = pwd.getpwnam(user).pw_dir
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    global HUGE
    guard("SP1", lambda: sp1(user))
    had = open(NR_HUGE).read().strip() if os.path.exists(NR_HUGE) else None
    if had is not None:
        sh(f"echo 8 > {NR_HUGE}")
        HUGE = int(open(NR_HUGE).read()) > 0
    try:
        set_up(user, home)
        guard("SP2", lambda: sp2(user, home))
        guard("SP3", lambda: sp3(user, home))
        guard("SP4", lambda: sp4(user, home))
        guard("SP5", lambda: sp5(user, home))
        guard("SP6", lambda: sp6(user, home))
    finally:
        mode("log")
        if had is not None:
            sh(f"echo {had} > {NR_HUGE}")
    print(json.dumps({"results": RESULTS}))


if __name__ == "__main__":
    main()
