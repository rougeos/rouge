"""I9's side on the installer's stick (task T1561, os/tests/updates.py). The
stick has no shell and no sign-in, so the TEST stick runs this, given as the
system credential rouge.test, through rouge-installer-test.service. It runs as
root, and takes the screens' user for the calls the screens would make.

It prints one line a check, "I9 <key> ok|FAIL: what", and "I9 end" last, then
switches the machine off. Disks are told by their serials: i9-t (to install
onto with the service; large enough to get swap), i9-c (with the command), and, made before by an
ordinary start: i9-m1 and i9-m2 (one md set), i9-l1 (an LVM group on it
alone), i9-l2 and i9-l3 (one group over both), i9-b1 and i9-b2 (one btrfs).
"""
import hashlib
import json
import os
import pty
import re
import subprocess
import time

SOCKET = "/run/rouge-installer/installer"
NAME = "com.rougeos.Installer"
MAY_RUN = "/usr/lib/rouge/installer/may-run"
AS = ["setpriv", "--reuid=rouge-setup", "--regid=rouge-setup", "--clear-groups"]
ENDS = 16 << 20


def say(key, good, what):
    print(f"I9 {key} {'ok' if good else 'FAIL'}: {what}", flush=True)


def sh(*cmd, timeout=120):
    return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)


def call(method, who=AS, **parameters):
    """(answer, None), or (None, what varlinkctl said)."""
    r = sh(*who, "varlinkctl", "--json=short", "call", "--timeout=180", SOCKET, f"{NAME}.{method}",
           json.dumps(parameters), timeout=200)
    if r.returncode:
        return None, (r.stderr or r.stdout).strip()[-300:]
    return json.loads(r.stdout or "{}"), None


def state():
    got, why = call("Watch")
    return got or {"state": f"unread ({why})"}


def wait(want, seconds):
    """The state, once want(state) holds or after seconds."""
    until = time.monotonic() + seconds
    while True:
        s = state()
        if want(s) or time.monotonic() > until:
            return s
        time.sleep(0.5)


def allowed(unit, may):
    name, _, kind = unit.rpartition(".")
    return unit in may or ("@" in name and f"{name.split('@')[0]}@.{kind}" in may)


def units(key="only what may run"):
    with open(MAY_RUN) as f:
        may = {l.strip() for l in f if l.strip() and not l.startswith("#")}
    r = sh("systemctl", "list-units", "--state=active,activating,reloading",
           "--type=service,socket,timer,path,swap,automount", "--plain", "--no-legend", "--no-pager")
    active = [l.split()[0] for l in r.stdout.splitlines() if l.split()]
    others = [u for u in active if not allowed(u, may)]
    say(key, r.returncode == 0 and "rouge-installer.socket" in active and not others,
        f"{len(active)} units active; not in the list: {others}")
    heard = [l.split() for l in sh("ss", "-lxtuHp").stdout.splitlines()]
    ours = ("/run/systemd/", "/run/udev/", "/run/dbus/", "/run/rouge-installer/")

    def fine(kind, at):
        if not kind.startswith("u_"):
            return False  # anything on the network
        if kind == "u_dgr" and not at.startswith("/"):
            return True  # not listening: an unbound end, or udevd's own for its workers
        return at.startswith(ours)

    others = sorted({f"{p[0]} {p[4]} {p[-1][:80]}" for p in heard if not fine(p[0], p[4])})
    if key != "only what may run":
        return
    say("only its sockets listen", heard and not others, f"others: {others}")
    links = json.loads(sh("ip", "-j", "link").stdout)
    up = [l["ifname"] for l in links if l["ifname"] != "lo" and "UP" in l["flags"]]
    say("no network", not up, f"interfaces {[l['ifname'] for l in links]}, up: {up}")


def ends(dev):
    with open(dev, "rb") as f:
        head = f.read(ENDS)
        f.seek(-ENDS, os.SEEK_END)
        return hashlib.sha256(head + f.read(ENDS)).hexdigest()


def by_serial():
    r = sh("lsblk", "-dJ", "-o", "NAME,SERIAL")
    return {d["serial"].strip(): d["name"] for d in json.loads(r.stdout)["blockdevices"] if d["serial"]}


def labels(name):
    r = sh("lsblk", "-nlo", "PARTLABEL", f"/dev/{name}")
    return r.stdout.split()


def engine_mounts():
    """The mounts of rouge-install, whatever process sees them: it makes them
    under /run/rouge-install.XXXX, in a namespace of its own. (The units'
    own folders, rouge-installer..., are not them.)"""
    found = set()
    for pid in os.listdir("/proc"):
        if pid.isdigit():
            try:
                with open(f"/proc/{pid}/mountinfo") as f:
                    found |= {l.split()[4] for l in f if "/run/rouge-install." in l.split()[4]}
            except OSError:
                pass
    return sorted(found)


def bus_starts_nothing():
    """Nothing the message bus could start on demand starts, but what is on the
    list (systemd itself, oomd, logind)."""
    r = sh("busctl", "--system", "list", "--activatable", "--no-legend", "--no-pager")
    names = [l.split()[0] for l in r.stdout.splitlines() if "(activatable)" in l]
    started = [n for n in names if sh("busctl", "--system", "call", "org.freedesktop.DBus", "/org/freedesktop/DBus",
                                      "org.freedesktop.DBus", "StartServiceByName", "su", n, "0").returncode == 0
               and n not in ("org.freedesktop.systemd1", "org.freedesktop.oom1", "org.freedesktop.login1")]
    can = sh("busctl", "--system", "call", "org.freedesktop.login1", "/org/freedesktop/login1",
             "org.freedesktop.login1.Manager", "CanRebootToFirmwareSetup")
    say("a restart to the firmware can be asked for", can.stdout.strip() == 's "yes"', can.stdout + can.stderr)
    say("the bus starts nothing", r.returncode == 0 and not started, f"activatable: {len(names)}; started: {started}")


def listing(name):
    """Every file of the disk's two partitions, with its mode and owners."""
    found = {}
    for n, options in ((1, "ro"), (2, "ro,subvolid=5")):
        at = f"/run/i9-look{n}"
        os.makedirs(at, exist_ok=True)
        r = sh("mount", "-o", options, f"/dev/{name}p{n}" if name.startswith("nvme") else f"/dev/{name}{n}", at)
        if r.returncode:
            raise RuntimeError(f"mount: {r.stderr}")
        try:
            for folder, folders, files in os.walk(at):
                for x in folders + files:
                    st = os.lstat(os.path.join(folder, x))
                    found[f"p{n}:{os.path.relpath(os.path.join(folder, x), at)}"] = f"{st.st_mode:o} {st.st_uid}:{st.st_gid}"
        finally:
            sh("umount", at)
    return found


def command(name, follow):
    """rouge-install at a terminal: the disk's name typed at its question."""
    pid, fd = pty.fork()
    if not pid:
        os.execv("/usr/bin/rouge-install", ["rouge-install", "--follow", follow, "--from-self", f"/dev/{name}"])
    text, answered = b"", False
    while True:
        try:
            got = os.read(fd, 4096)
        except OSError:
            got = b""
        if not got:
            break
        text += got
        if not answered and b"Type the disk's name" in text:
            os.write(fd, name.encode() + b"\n")
            answered = True
    return os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]), text.decode("utf-8", "replace")[-600:]


def plan(disk):
    got, why = call("Plan", disk=disk)
    return got["plan"]["plan"] if got else f"none ({why})"


def start(disk):
    return call("Start", plan=plan(disk))


def main():
    units()
    names = by_serial()
    target = names["i9-t"]
    got, why = call("Probe")
    if not got:
        say("probe", False, f"Probe: {why}")
        return
    computer, disks = got["computer"], got["disks"]
    say("computer", computer["uefi"] and computer["secure_boot"] == "on" and computer["chip"] == "works"
        and computer["refusal"] is None, json.dumps(computer))
    found = {d["serial"]: d for d in disks if d["serial"]}
    t = found.get("i9-t", {})
    say("the target is offered", t.get("verdict") in ("erase", "erase_named"), f"{t.get('verdict')} {t.get('holds')}")
    own = [d for d in disks if d["verdict"] == "not_offered"]
    say("the stick is not offered", len(own) == 1 and not (own[0]["serial"] or "").startswith("i9-"),
        json.dumps([(d["serial"], d["verdict"], (d["note"] or {}).get("code")) for d in disks]))
    try:
        with open("/proc/mdstat") as f:
            md = [l for l in f if l.startswith("md")]
    except FileNotFoundError:
        md = []  # nothing has asked for md at all
    members = [found.get(s, {}) for s in ("i9-m1", "i9-m2")]
    say("the md set stays unassembled", not md and all(d.get("verdict") == "erase_shared" for d in members),
        f"mdstat: {md}; members: {[(d.get('verdict'), (d.get('note') or {}).get('code')) for d in members]}")
    sets = {s: (found.get(f"i9-{s}", {}).get("verdict"), found.get(f"i9-{s}", {}).get("holds"))
            for s in ("l1", "l2", "l3", "b1", "b2")}
    mapped = [n for n in os.listdir("/dev/mapper") if n != "control"]
    say("lvm on one disk and on two", sets["l1"] == ("erase_named", ["lvm"])
        and sets["l2"] == sets["l3"] == ("erase_shared", ["lvm"]) and not mapped, f"{sets}; mapped: {mapped}")
    say("a btrfs over two disks", sets["b1"][0] == sets["b2"][0] == "erase_shared", f"{sets}")

    _, why = call("Probe", who=[])
    say("root is refused", why is not None, f"Probe as root: {why}")
    _, why = call("Probe", who=["setpriv", "--reuid=65534", "--regid=65534", "--clear-groups"])
    say("another user is refused", why is not None, f"Probe as nobody: {why}")

    disk = t["id"]
    other = found.get("i9-c", {}).get("id")
    sizes = {}
    for name, d in (("t", disk), ("c", other)):
        got, why = call("Plan", disk=d)
        sizes[name] = got["plan"]["swap_bytes"] if got else why
    say("the plan says the swap", sizes == {"t": 8 << 30, "c": 0}, f"{sizes}")
    chosen = plan(disk)
    r = subprocess.run(["sfdisk", "-q", "--wipe", "always", f"/dev/{target}"], input="label: gpt\nsize=1G\n",
                       capture_output=True, text=True, timeout=60)
    sh("udevadm", "settle")
    before = ends(f"/dev/{target}")
    _, why = call("Start", plan=chosen)
    say("a changed disk is not installed", r.returncode == 0 and "DiskChanged" in str(why)
        and ends(f"/dev/{target}") == before and state()["state"] == "idle",
        f"Start: {why}; hash unchanged: {ends(f'/dev/{target}') == before}")

    # A watcher that dies, a second Start, and then the service is killed.
    _, why = start(disk)
    say("first run", why is None, f"Start: {why or 'taken'}")
    watcher = subprocess.Popen([*AS, "varlinkctl", "--json=short", "call", "--more", "--timeout=infinity", SOCKET,
                                f"{NAME}.Watch", "{}"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(2)
    watcher.kill()
    watcher.wait()
    s = state()
    say("joins again", s["state"] == "running", f"after a watcher was killed: {s['state']}")
    _, why = call("Start", plan="x")
    say("one at a time", "Busy" in str(why), f"a second Start: {why}")
    s = wait(lambda s: s.get("step") == "installing" or s["state"] != "running", 600)
    say("reached the copy", s.get("step") == "installing", f"{s['state']} {s.get('step')}")
    time.sleep(5)
    held = engine_mounts()
    sh("systemctl", "kill", "-s", "KILL", "rouge-installer.service")
    time.sleep(5)
    s = state()
    say("killed: failed", s["state"] == "failed" and not s["disk_untouched"], json.dumps([s["state"], s.get("note")]))
    left = sh("pgrep", "-a", "bootc|skopeo|unshare").stdout.strip()
    mounts = engine_mounts()
    say("killed: nothing left", held and not left and not mounts,
        f"mounted before: {len(held)}; after, processes: {left!r}, mounts: {mounts}")
    say("killed: unfinished disk", "rouge-incomplete" in labels(target), f"partitions: {labels(target)}")

    _, why = start(disk)
    s = wait(lambda s: s.get("step") == "installing" or s["state"] != "running", 600)
    time.sleep(5)
    held = engine_mounts()
    began = time.monotonic()
    sh("systemctl", "stop", "rouge-installer.service")
    took = time.monotonic() - began
    time.sleep(5)  # as after the kill: a PID namespace takes a moment to go
    left = sh("pgrep", "-a", "bootc|skopeo|unshare").stdout.strip()
    mounts = engine_mounts()
    after = sh("journalctl", "-b", "-u", "rouge-installer", "-o", "cat", "--no-pager").stdout
    s = state()
    say("stopped: failed", why is None and s["state"] == "failed" and not s["disk_untouched"]
        and (s.get("note") or {}).get("code") == "stopped" and "the installation stops" in after and took < 60,
        f"Start: {why or 'taken'}; stop took {took:.0f} s; {json.dumps([s['state'], s.get('note')])}")
    say("stopped: nothing left", held and not left and not mounts and "rouge-incomplete" in labels(target),
        f"mounted before: {len(held)}; after, processes: {left!r}, mounts: {mounts}; partitions: {labels(target)}")

    _, why = start(disk)
    say("a new plan is taken", why is None, f"Start: {why or 'taken'}")
    got = wait(lambda s: s["state"] != "running", 1500)
    say("installed", got["state"] == "installed" and "rouge-incomplete" not in labels(target),
        f"{got['state']} {got.get('note')}; partitions: {labels(target)}")
    after, why = call("Probe")
    d = {x["serial"]: x for x in (after or {}).get("disks", [])}.get("i9-t", {})
    say("then read as a finished disk", d.get("verdict") == "erase_named" and d.get("holds") == ["linux"],
        f"{why or ''} {d.get('verdict')} {d.get('holds')}")
    bus_starts_nothing()
    boot = sh("ls", "/boot")
    say("the stick's own partition is read", boot.returncode == 0 and "EFI" in boot.stdout, boot.stdout + boot.stderr)
    units("still only what may run")

    # The same system installed by the command: the service's umask and limits
    # leave nothing on the disk that differs.
    with open("/usr/lib/rouge/installer/follow") as f:
        follow = f.read().split()[-1]
    rc, text = command(names["i9-c"], follow)
    one, other = listing(target) if rc == 0 else {}, listing(names["i9-c"]) if rc == 0 else {}
    differ = sorted(k for k in set(one) & set(other) if one[k] != other[k])
    # A few of the repository's objects are of one installation alone (their
    # names are their contents' digests), and so are some of the folders that
    # hold the metadata's room, one a chunk: the two disks differ in size.
    # Their modes are like the others'.
    alone = sorted(set(one) ^ set(other))

    def expected(k):
        mode = {**one, **other}[k]
        return ("/composefs/objects/" in k and mode == "100644 0:0"
                or re.fullmatch(r"p2:metadata-room/\d+", k) is not None and mode == "40755 0:0")

    odd = [k for k in alone if not expected(k)]
    say("the same modes as the command's", rc == 0 and len(one) > 100 and not differ and not odd and len(alone) < 20,
        f"status {rc}; {len(one)} and {len(other)} files; {len(alone)} of one alone; differing: "
        f"{[(k[:120], one.get(k), other.get(k)) for k in (differ + odd)[:8]]} {'' if rc == 0 else text}")


try:
    main()
except Exception as e:  # noqa: BLE001 (the host must hear of it)
    say("the script", False, repr(e))
print("I9 end", flush=True)
subprocess.run(["systemctl", "poweroff"])
