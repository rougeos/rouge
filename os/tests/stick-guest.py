"""I9's side on the installer's stick (task T1561, os/tests/updates.py). The
stick has no shell and no sign-in, so the TEST stick runs this, given as the
system credential rouge.test, through rouge-installer-test.service. It runs as
root, and takes the screens' user for the calls the screens would make.

It prints one line a check, "I9 <key> ok|FAIL: what", and "I9 end" last, then
switches the machine off. Disks are told by their serials: i9-t (to install
onto), i9-m1 and i9-m2 (one md set, made before).
"""
import hashlib
import json
import os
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


def units():
    with open(MAY_RUN) as f:
        may = {l.strip() for l in f if l.strip() and not l.startswith("#")}
    r = sh("systemctl", "list-units", "--state=active,activating,reloading",
           "--type=service,socket,timer,path,swap,automount", "--plain", "--no-legend", "--no-pager")
    active = [l.split()[0] for l in r.stdout.splitlines() if l.split()]
    others = [u for u in active if not allowed(u, may)]
    say("only what may run", r.returncode == 0 and "rouge-installer.socket" in active and not others,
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

    _, why = call("Probe", who=[])
    say("root is refused", why is not None, f"Probe as root: {why}")
    _, why = call("Probe", who=["setpriv", "--reuid=65534", "--regid=65534", "--clear-groups"])
    say("another user is refused", why is not None, f"Probe as nobody: {why}")

    disk = t["id"]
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
    say("a new plan is taken", why is None, f"Start: {why or 'taken'}")
    got = wait(lambda s: s["state"] != "running", 1500)
    say("installed", got["state"] == "installed" and "rouge-incomplete" not in labels(target),
        f"{got['state']} {got.get('note')}; partitions: {labels(target)}")


try:
    main()
except Exception as e:  # noqa: BLE001 (the host must hear of it)
    say("the script", False, repr(e))
print("I9 end", flush=True)
subprocess.run(["systemctl", "poweroff"])
