#!/usr/bin/python3
"""The skeleton service's test, inside the guest (os/docs/service.md, "The
test a service brings"; task T213). Run as root by os/tests/accounts.py,
part SV, on the TEST image, which carries rouge-example.

    service-guest.py before USER OTHER OUT NEVER
        SV1 to SV7, SV9 and SV10. USER and OTHER signed in; OUT signed in
        once and out again; NEVER never signed in.
    service-guest.py after USER SECRET_SHA256 NEXT
        after a reboot: SV8, then SV11 (which stops the machine area: last).
    service-guest.py client METHOD       (as any user) one call; prints JSON
    service-guest.py moved TARGET METHOD (as a user) move into the user's
                                         own cgroup TARGET, then call

Prints one JSON object on its last line: {"results": [[id, passed, evidence],
...], "carry": {...}}. A result passes only when every one of its mandatory
checks ran and held (Verdicts, as in os/tests/integrity.py): a check not
reached, a command that failed, or an exception fails it. A result whose
positive control failed fails too.
"""
import glob
import hashlib
import hmac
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
UUNIT = "rouge-example-user.service"
AREA = "/var/lib/rouge/area"
STATE = f"{AREA}/services/rouge-example"
ME = os.path.abspath(__file__)
UID = 850
NA = "org.rouge.Example.NotAllowed"
HEX64 = re.compile(r"^[0-9a-f]{64}$")


class Verdicts:
    """Mandatory checks per result: a result passes only if each was noted
    and held."""

    def __init__(self, required):
        self.required = required
        self.done = {tid: {} for tid in required}
        self.ev = {tid: [] for tid in required}

    def note(self, tid, key, good, line):
        good = bool(good)
        self.done[tid][key] = self.done[tid].get(key, True) and good
        self.ev[tid].append(("" if good else "FAIL: ") + f"[{key}] " + str(line))
        return good

    def passed(self, tid):
        missing = [k for k in self.required[tid] if k not in self.done[tid]]
        if missing:
            self.ev[tid].append(f"FAIL: checks not reached: {missing}")
        return not missing and all(self.done[tid].values())

    def results(self, order, needs=None):
        out, ok = [], {}
        for tid in order:
            ok[tid] = self.passed(tid)
            for dep in (needs or {}).get(tid, []):
                if not ok.get(dep, False):
                    ok[tid] = False
                    self.ev[tid].append(f"FAIL: its control {dep} failed")
            out.append([tid, ok[tid], "\n".join(self.ev[tid])])
        return out


def call(method, path=SOCKET):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(15)
    s.connect(path)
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
    return r.returncode, r.stdout.strip(), r.stderr.strip()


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
    rc, out, err = as_user(user, args)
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


def journal_since(t0):
    rc, out, _ = sh(f"journalctl -b -u {UNIT} -o cat --no-pager --since=@{t0:.3f}", 30)
    return out


def logged(t0, line, wait=5):
    """The service's own log line (its class for the caller), waited for."""
    end = time.time() + wait
    while True:
        j = journal_since(t0)
        if line in j.splitlines():
            return True, line
        if time.time() > end:
            return False, f"not in the journal: {line!r}; seen: {j[-600:]!r}"
        time.sleep(0.3)


def manager_env(uid):
    rc, out, _ = sh(f"systemctl start user@{uid}.service; systemctl show -P MainPID user@{uid}.service")
    pid = out.splitlines()[-1] if out else ""
    if rc != 0 or not pid.isdigit() or pid == "0":
        return None
    with open(f"/proc/{pid}/environ", "rb") as f:
        return dict(x.split("=", 1) for x in f.read().decode().split("\0") if "=" in x)


def secret_sha():
    with open(f"{STATE}/secret", "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def before(user, other, out_user, never_user):
    V = Verdicts({
        "SV1": ["count", "status", "uid", "caps", "nnp", "seccomp", "score", "passwd", "folder"],
        "SV2": ["a1", "a2", "other", "root", "reset", "a3", "other2"],
        "SV3": ["nobody", "nobody-log", "reset", "reset-log", "fp", "fp-moved", "fp-log"],
        "SV4": ["session", "session-reset", "app", "app-reset", "logs"],
        "SV5": ["start", "modes", "reply", "service-mac", "user-mac", "root", "core", "filter", "after"],
        "SV6": ["c1", "restart", "c2", "pid-restart", "kill", "c3", "pid-kill", "secret"],
        "SV7": ["stop", "inactive", "socket", "cgroup", "credentials", "folder", "processes", "again"],
        "SV9": ["repo", "install", "scope", "default", "granted", "granted-log", "host", "host-log"],
        "SV10": ["out-mount", "out-fails", "out-238", "out-nothing", "never-fails", "never-238", "never-nothing",
                 "person-env", "root-env", "high-env", "unit-path", "folder-dropin", "runtime-dropin"],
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
    # for the caller), not by the shared NotAllowed alone. A system unit as
    # nobody; the user asking for root's call; a process in a Flatpak-named
    # scope (a sandbox: it may only lose rights). SV2 is the control.
    t0 = time.time()
    rc, n, _ = sh(f"systemd-run --wait -q -P -p User=nobody /usr/bin/python3 -I {ME} client Count", 60)
    nobody = last_json(n)
    V.note("SV3", "nobody", rc == 0 and nobody == {"error": NA, "parameters": {}}, nobody)
    V.note("SV3", "nobody-log", *logged(t0, "rouge-example: uid 65534 (system): Count refused"))
    t0 = time.time()
    ur = user_json(user, "client Reset")
    V.note("SV3", "reset", ur.get("_rc") == 0 and ur.get("error") == NA, ur)
    V.note("SV3", "reset-log", *logged(t0, f"rouge-example: uid {uid} (user): Reset refused"))
    t0 = time.time()
    fp = user_json(user, f"moved {mgr}/app.slice/app-flatpak-org.example.Fake-1.scope Count")
    V.note("SV3", "fp", fp.get("error") == NA, fp)
    V.note("SV3", "fp-moved", fp.get("moved_to", "").endswith("/app-flatpak-org.example.Fake-1.scope"), fp.get("moved_to"))
    V.note("SV3", "fp-log", *logged(t0, f"rouge-example: uid {uid} (sandbox org.example.Fake): Count refused"))

    # SV4: the forged control group of T213. The user's process moves itself
    # into session.slice and into a scope named after a system app; the move
    # must succeed (else this proves nothing), and the service must see the
    # user and nothing more: Count as "user", Reset refused.
    t0 = time.time()
    for key, tgt in (("session", f"{mgr}/session.slice/fake-shell.scope"), ("app", f"{mgr}/app.slice/app-org.rouge.Settings-9.scope")):
        rel = tgt[len("/sys/fs/cgroup"):]
        c = user_json(user, f"moved {tgt} Count")
        V.note("SV4", key, c.get("moved_to") == rel and c.get("parameters", {}).get("class") == "user"
               and c.get("parameters", {}).get("uid") == uid, c)
        r = user_json(user, f"moved {tgt} Reset")
        V.note("SV4", f"{key}-reset", r.get("moved_to") == rel and r.get("error") == NA, r)
    j = journal_since(t0)
    V.note("SV4", "logs", j.count(f"rouge-example: uid {uid} (user): Reset refused") == 2, j[-400:])

    # SV5: the per-user half: its state and secret in the user's folder, its
    # reply whole and both MACs right, the unit's lines as the guide says.
    home = pwd.getpwnam(user).pw_dir
    d = f"{home}/config/xdg/state/rouge-example"
    rc, o5, e5 = sh(f"systemctl -M {user}@ --user start {UUNIT}", 60)
    V.note("SV5", "start", rc == 0, f"rc={rc} {e5}")
    modes = {p: os.stat(p) for p in (d, f"{d}/secret", f"{d}/last.json") if os.path.exists(p)}
    V.note("SV5", "modes", len(modes) == 3 and all(s.st_uid == uid for s in modes.values())
           and modes[d].st_mode & 0o777 == 0o700 and all(modes[p].st_mode & 0o777 == 0o600 for p in (f"{d}/secret", f"{d}/last.json")),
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
    V.note("SV5", "root", top == ["apps", "config", "user"], f"the folder's root: {top}")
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
    # process (its main PID changed).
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
    rc, _, e = sh(f"systemctl kill -s KILL {UNIT}")
    V.note("SV6", "kill", rc == 0, f"rc={rc} {e}")
    for _ in range(50):
        if sh(f"systemctl is-active {UNIT}")[1] != "active":
            break
        time.sleep(0.1)
    c3 = call("Count")
    p3 = main_pid()
    V.note("SV6", "c3", counted(c3, 0, n1 + 2, "root"), c3)
    V.note("SV6", "pid-kill", p3 > 0 and p3 not in (p1, p2), f"{p2} then {p3}")
    h2 = secret_sha()
    V.note("SV6", "secret", HEX64.match(h1) and h1 == h2, f"{h1[:16]} then {h2[:16]}")

    # SV7: stopped, it leaves nothing but its socket; each checked on its own.
    rc, _, e = sh(f"systemctl stop {UNIT}")
    V.note("SV7", "stop", rc == 0, f"rc={rc} {e}")
    V.note("SV7", "inactive", sh(f"systemctl show -P ActiveState {UNIT}")[1] == "inactive", "ActiveState")
    V.note("SV7", "socket", sh("systemctl show -P ActiveState rouge-example.socket")[1] == "active", "the socket's ActiveState")
    V.note("SV7", "cgroup", not os.path.exists(f"/sys/fs/cgroup/system.slice/{UNIT}"), "no control group")
    V.note("SV7", "credentials", not os.path.exists(f"/run/credentials/{UNIT}"), "no credentials folder")
    V.note("SV7", "folder", sorted(os.listdir("/run/rouge-example")) == ["socket"], sorted(os.listdir("/run/rouge-example")))
    procs = [p for p in os.listdir("/proc") if p.isdigit() and os.path.exists(f"/proc/{p}") and _owner(p) == UID]
    V.note("SV7", "processes", procs == [], f"processes of {UID}: {procs}")
    c4 = call("Count")
    V.note("SV7", "again", counted(c4, 0, n1 + 3, "root"), f"next Count (activated again): {c4}")
    carry["secret"] = secret_sha()
    carry["next"] = n1 + 4

    sv9(V, user, uid)
    sv10(V, user, out_user, never_user)
    res = V.results(["SV1", "SV2", "SV3", "SV4", "SV5", "SV6", "SV7", "SV9", "SV10"],
                    needs={"SV3": ["SV2"], "SV4": ["SV2"], "SV10": ["SV5"]})
    return res, carry


def _owner(pid):
    try:
        return os.stat(f"/proc/{pid}").st_uid
    except OSError:
        return None


APP = "org.rouge.Test.Hy-Phen"


def sv9(V, user, uid):
    """SV9: a real Flatpak sandbox, of an app whose id holds a '-' (Flatpak
    writes it \\x2d in the scope's name). By default it cannot see the
    socket; given the socket's folder, or the whole host, it reaches it and
    the service sees a sandbox of that app (its log line). Made from the
    small signed repository of os/tests/flatpak-repo.sh, with no network."""
    rc, out, err = sh("bash /run/sv/flatpak-repo.sh /run/sv/fr", 300)
    fpr = out.splitlines()[-1] if out else ""
    if not V.note("SV9", "repo", rc == 0 and re.match(r"^[0-9A-F]{40}$", fpr), f"rc={rc} {fpr} {err[-300:]}"):
        return
    rc, out, err = sh(f"""set -e; export GNUPGHOME=/run/sv/fr/gnupg; arch=$(flatpak --default-arch); a=/run/sv/fr/hy
mkdir -p $a/files $a/export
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
    rc, out, err = sh(f"{run} {APP} -c 'echo seen: /run/rouge-example/* /run/host/root/run/rouge-example/*'")
    V.note("SV9", "default", rc == 0 and out == "seen: /run/rouge-example/* /run/host/root/run/rouge-example/*", out or err)
    want = f"rouge-example: uid {uid} (sandbox {APP}): bad request"
    for key, opt, path in (("granted", "--filesystem=/run/rouge-example", SOCKET), ("host", "--filesystem=host", f"/run/host/root{SOCKET}")):
        t0 = time.time()
        # busctl opens the socket and sends D-Bus's first bytes (a NUL, then
        # AUTH): the service checks the caller, then reads an empty message.
        rc, out, err = sh(f"{run} {opt} {APP} -c 'echo seen: {path}; busctl --address=unix:path={path} status >/dev/null 2>&1; echo rc=$?'")
        V.note("SV9", key, rc == 0 and out.startswith(f"seen: {path}\n") and out.endswith("rc=1"), out or err)
        V.note("SV9", f"{key}-log", *logged(t0, want))


def sv10(V, user, out_user, never_user):
    """SV10: the PAM line that gives the user's manager the folder's XDG
    paths. A person whose folder is not mounted (signed out: the empty mount
    point; never signed in: no folder): the manager, started by root, runs
    the per-user half, which fails with 238 (STATE_DIRECTORY) and writes
    nothing. A person's manager gets XDG_STATE_HOME and XDG_CACHE_HOME and
    nothing else of the session, root's and a user above UID_MAX none; the
    manager reads no unit from the folder (its unit path there holds only
    places that cannot exist, and a drop-in planted under ~/config/xdg has
    no effect, while the same in the runtime folder does)."""
    for key, u in (("out", out_user), ("never", never_user)):
        uid = pwd.getpwnam(u).pw_uid
        home = pwd.getpwnam(u).pw_dir
        if key == "out":
            st = os.stat(home)
            V.note("SV10", "out-mount", st.st_uid == 0 and st.st_mode & 0o777 == 0o700 and os.listdir(home) == [],
                   f"{home}: {st.st_uid} {oct(st.st_mode)} {os.listdir(home)}")
        rc, out, err = sh(f"systemctl start user@{uid}.service && systemctl -M {u}@ --user start {UUNIT}", 60)
        V.note("SV10", f"{key}-fails", rc != 0, f"rc={rc} {err[-200:]}")
        rc, st238, _ = sh(f"systemctl -M {u}@ --user show -P ExecMainStatus {UUNIT}")
        V.note("SV10", f"{key}-238", st238 == "238", f"ExecMainStatus={st238}")
        found = [p for p in glob.glob(f"{home}/**", recursive=True) if p != f"{home}/"] if os.path.exists(home) else []
        V.note("SV10", f"{key}-nothing", found == [], f"under {home}: {found[:5]}")
        sh(f"systemctl stop user@{uid}.service")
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
    rc, _, err = sh("getent passwd svhigh >/dev/null || useradd -u 60500 -M -d /nonexistent svhigh")
    envh = manager_env(60500) if rc == 0 else None
    V.note("SV10", "high-env", envh is not None and not ((xdg | others) & set(envh)), f"rc={rc} {err} {sorted(k for k in (envh or {}) if k.startswith('XDG'))}")
    sh("systemctl stop user@0.service user@60500.service")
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
        rc, _, err = sh(f"systemctl restart user@{uid}.service && timeout 60 systemctl -M {user}@ --user is-system-running --wait", 90)
        rc2, e, _ = sh(f"systemctl -M {user}@ --user show -P Environment {UUNIT}")
        return rc, e

    def plant(where):
        d = planted[where]
        sh(f"install -d -o {uid} -g {pw.pw_gid} -m 0755 '{d}' && printf '[Service]\\nEnvironment=SV10_MARK={where}\\n' > '{d}/sv10.conf' && chown {uid}:{pw.pw_gid} '{d}/sv10.conf'")
        return os.path.exists(f"{d}/sv10.conf")

    ok = plant("folder")
    rc, e = env_after_restart()
    V.note("SV10", "folder-dropin", ok and rc == 0 and "SV10_MARK" not in e, f"planted={ok} restart rc={rc} Environment={e!r}")
    ok = plant("runtime")
    rc, e = env_after_restart()
    V.note("SV10", "runtime-dropin", ok and rc == 0 and "SV10_MARK=runtime" in e.split(), f"planted={ok} restart rc={rc} Environment={e!r}")
    for d in planted.values():
        sh(f"rm -rf '{d}'")
    sh(f"systemctl restart user@{uid}.service")


def after(user, want_secret, want_next):
    V = Verdicts({
        "SV8": ["count", "secret", "modes", "socket"],
        "SV11": ["control", "stopped", "a-unmounted", "a-refused", "a-nothing", "b-failed", "b-refused", "b-nothing",
                 "c-masked", "c-refused", "c-nothing"],
    })
    r = call("Count")
    V.note("SV8", "count", counted(r, 0, int(want_next), "root"), f"after the reboot: Count {r} (expected {want_next})")
    V.note("SV8", "secret", secret_sha() == want_secret, f"{secret_sha()[:16]} (expected {want_secret[:16]})")
    st = {p: os.stat(p) for p in (STATE, f"{STATE}/secret", f"{STATE}/counts.json")}
    V.note("SV8", "modes", all(s.st_uid == UID for s in st.values()) and st[STATE].st_mode & 0o777 == 0o700
           and all(st[p].st_mode & 0o777 == 0o600 for p in (f"{STATE}/secret", f"{STATE}/counts.json")),
           {p: (s.st_uid, oct(s.st_mode)) for p, s in st.items()})
    V.note("SV8", "socket", sh("systemctl is-active rouge-example.socket")[1] == "active", "socket active")
    sv11(V, r)
    return V.results(["SV8", "SV11"], needs={"SV11": ["SV8"]})


def sv11(V, control):
    """SV11: no machine area, no service, and nothing on the in-memory /var.
    With the area's service active but nothing mounted (A), the area's
    service failing (B), and masked (C): a call starts nothing, and
    /var/lib/rouge/area stays empty. SV8's Count is the control (mounted, it
    answers). Last: it takes the area away."""
    V.note("SV11", "control", "parameters" in control, control)
    rc, _, err = sh(f"systemctl stop rouge-example.socket {UNIT} rouge-accounts.service systemd-homed.service 'user@*.service'", 120)
    for m in ("/var/lib/systemd/home", "/var/cache/systemd/home", AREA):
        sh(f"mountpoint -q {m} && umount -l {m}")
    V.note("SV11", "stopped", rc == 0 and sh(f"mountpoint -q {AREA}")[0] != 0, f"rc={rc} {err[-200:]}")

    def attempt(key):
        sh(f"systemctl reset-failed {UNIT} rouge-example.socket; systemctl start rouge-example.socket")
        try:
            r = call("Count")
        except OSError as e:
            r = {"oserror": str(e)}
        time.sleep(0.5)
        active = sh(f"systemctl is-active {UNIT}")[1]
        V.note("SV11", f"{key}-refused", "parameters" not in r and active != "active", f"{r}; service {active}")
        left = os.listdir(AREA) if os.path.isdir(AREA) else []
        V.note("SV11", f"{key}-nothing", left == [] and sh(f"mountpoint -q {AREA}")[0] != 0, f"{AREA}: {left}")
        sh(f"systemctl stop rouge-example.socket {UNIT}")

    V.note("SV11", "a-unmounted", sh("systemctl is-active rouge-machine-area.service")[1] == "active", "the area's service active, nothing mounted")
    attempt("a")
    sh("systemctl stop rouge-machine-area.service")
    os.makedirs("/run/systemd/system/rouge-machine-area.service.d", exist_ok=True)
    with open("/run/systemd/system/rouge-machine-area.service.d/sv11.conf", "w") as f:
        f.write("[Service]\nExecStart=\nExecStart=/bin/false\n")
    sh("systemctl daemon-reload; systemctl reset-failed rouge-machine-area.service")
    rc, _, _ = sh("systemctl start rouge-machine-area.service")
    V.note("SV11", "b-failed", rc != 0 and sh("systemctl is-active rouge-machine-area.service")[1] == "failed",
           f"the area's service failed to start (rc={rc})")
    attempt("b")
    os.unlink("/run/systemd/system/rouge-machine-area.service.d/sv11.conf")
    sh("systemctl mask --runtime rouge-machine-area.service; systemctl daemon-reload; systemctl reset-failed rouge-machine-area.service")
    V.note("SV11", "c-masked", sh("systemctl show -P LoadState rouge-machine-area.service")[1] == "masked", "masked")
    attempt("c")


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
        res, carry = before(*sys.argv[2:6])
        print(json.dumps({"results": res, "carry": carry}))
    elif cmd == "after":
        print(json.dumps({"results": after(*sys.argv[2:5])}))


if __name__ == "__main__":
    main()
