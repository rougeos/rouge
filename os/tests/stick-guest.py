"""I9's side on the installer's stick (task T1561, os/tests/updates.py). The
stick has no shell and no sign-in, so the TEST stick runs this, given as the
system credential rouge.test, through rouge-installer-test.service. It runs as
root, and takes the screens' user for the calls the screens would make.

It prints one line a check, "I9 <key> ok|FAIL: what", and "I9 end" last, then
switches the machine off. Disks are told by their serials: i9-t (to install
onto with the service; large enough to get swap), i9-c (with the command), and, made before by an
ordinary start: i9-m1 and i9-m2 (one md set), i9-l1 (an LVM group on it
alone), i9-l2 and i9-l3 (one group over both), i9-b1 and i9-b2 (one btrfs).

As I16 (task T1759; the harness writes that number in place of I9 below) it
runs on a stick with a second system in its store, and has it installed onto
the disk i16-t, of 62 GB; i16-s has 60 GB, less than what the stick asks for.
As I17 and I18 (task T2016) it runs on that stick with one damaged byte, in the
standard system and in the second one, with a disk i17-t or i18-t.
"""
import fcntl
import glob
import hashlib
import json
import mmap
import os
import pty
import random
import re
import subprocess
import sys
import time

from windows_drive import windows_drive

# Only in a test's own virtual machine, before anything else runs: it partitions and switches the machine off.
# The check of guest_lib.test_machine_only, written here: guest_lib.py is not among the files that the stick gets.
if not (os.path.isdir("/usr/libexec/rouge-test") and subprocess.run(["systemd-detect-virt", "--vm", "--quiet"]).returncode == 0):
    raise SystemExit("stick-guest.py: refused: not a test's virtual machine")

ID = "I9"
SOCKET = "/run/rouge-installer/installer"
NAME = "com.rougeos.Installer"
MAY_RUN = "/usr/lib/rouge/installer/may-run"
AS = ["setpriv", "--reuid=rouge-setup", "--regid=rouge-setup", "--clear-groups"]
ENDS = 16 << 20
SECOND = "ghcr.io/example/second:latest"


def say(key, good, what):
    print(f"{ID} {key} {'ok' if good else 'FAIL'}: {what}", flush=True)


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


def sockets():
    """What waits for anybody, in ss's columns: kind, state, two queues, own
    address, process. From /proc, but for TCP: ss asks the kernel's UNIX_DIAG
    and UDP_DIAG for the rest, which ours has not."""
    held = {}
    for fd in glob.glob("/proc/[0-9]*/fd/*"):
        try:
            held.setdefault(os.readlink(fd), open(fd.split("/fd/")[0] + "/comm").read().strip())
        except OSError:
            pass  # it ended meanwhile
    who = lambda inode: held.get(f"socket:[{inode}]", "?").replace(" ", "_")
    heard = [["tcp", *l.split()] for l in sh("ss", "-ltHnp").stdout.splitlines()]
    for name in ("udp", "udp6"):
        for f in map(str.split, open(f"/proc/net/{name}").readlines()[1:]):
            if f[3] == "07":
                heard.append([name, "UNCONN", "0", "0", f[1], who(f[9])])
    kinds = {"0001": "u_str", "0002": "u_dgr", "0005": "u_seq"}
    for f in (l.split(None, 7) for l in open("/proc/net/unix").readlines()[1:]):
        is_listening = int(f[3], 16) & 0x10000 != 0
        if is_listening or f[5] == "01":  # or at no other end
            at = f[7].strip() if len(f) > 7 else "*"
            heard.append([kinds[f[4]], "LISTEN" if is_listening else "UNCONN", "0", "0", at, who(f[6])])
    return heard


def units(key="only what may run"):
    with open(MAY_RUN) as f:
        may = {l.strip() for l in f if l.strip() and not l.startswith("#")}
    r = sh("systemctl", "list-units", "--state=active,activating,reloading",
           "--type=service,socket,timer,path,swap,automount", "--plain", "--no-legend", "--no-pager")
    active = [l.split()[0] for l in r.stdout.splitlines() if l.split()]
    others = [u for u in active if not allowed(u, may)]
    say(key, r.returncode == 0 and "rouge-installer.socket" in active and not others,
        f"{len(active)} units active; not in the list: {others}")
    heard = sockets()
    # The screen's own sockets, in its user's folder (T2512): Wayland's, and the
    # one where a sign-out is said to the compositor (specs/34-session.md).
    uid = sh("id", "-u", "rouge-setup").stdout.strip()
    ours = ("/run/systemd/", "/run/udev/", "/run/dbus/", "/run/rouge-installer/",
            "/run/rouge-voice/speech-dispatcher/speechd.sock",  # systemd's: a line asked for starts the voice (T2650)
            f"/run/user/{uid}/wayland-",
            f"/run/user/{uid}/rouge-compositor/session")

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


def left_behind(seconds=120):
    """(the engine's processes, its mounts, the seconds waited), once none of
    either is left, or what still is after seconds. A killed engine is not gone
    at once: its last thread commits the target's file system as it unmounts
    it, which lasts as long as the disk takes; until then the process is a
    zombie and the disk is in use."""
    began = time.monotonic()
    while True:
        left = sh("pgrep", "-a", "bootc|skopeo|unshare").stdout.strip()
        mounts = engine_mounts()
        waited = time.monotonic() - began
        if not (left or mounts) or waited > seconds:
            return left, mounts, waited
        time.sleep(0.5)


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


def put_windows(name, *ways):
    """One partition with such a drive on the disk of that name."""
    r = subprocess.run(["sfdisk", "-q", "--wipe", "always", f"/dev/{name}"], input="label: gpt\nsize=1G\n",
                       capture_output=True, text=True, timeout=60)
    sh("udevadm", "settle")
    with open(f"/dev/{name}p1" if name[-1].isdigit() else f"/dev/{name}1", "r+b") as f:
        for at, data in windows_drive(*ways).items():
            f.seek(at)
            f.write(data)
        f.flush()
        os.fsync(f.fileno())
    sh("udevadm", "settle")
    return r.returncode == 0


def taken_out(serial):
    """An NVMe disk taken out of the computer: whether it is gone."""
    for n in os.listdir("/sys/class/nvme"):
        with open(f"/sys/class/nvme/{n}/serial") as f:
            if f.read().strip() != serial:
                continue
        with open(f"/sys/class/nvme/{n}/device/remove", "w") as f:
            f.write("1")
    sh("udevadm", "settle")
    return serial not in by_serial()


def put_back(serial):
    """And put in again: its name, or None."""
    with open("/sys/bus/pci/rescan", "w") as f:
        f.write("1")
    for _ in range(100):
        sh("udevadm", "settle")
        if serial in by_serial():
            return by_serial()[serial]
        time.sleep(0.2)
    return None


def command(name, follow, windows="no"):
    """rouge-install at a terminal: the disk's name typed at its question, and
    windows at the one about a drive that Windows encrypted."""
    pid, fd = pty.fork()
    if not pid:
        os.execv("/usr/bin/rouge-install", ["rouge-install", "--follow", follow, "--from-self", f"/dev/{name}"])
    text, answered, asked = b"", False, False
    while True:
        try:
            got = os.read(fd, 4096)
        except OSError:
            got = b""
        if not got:
            break
        text += got
        if not asked and b"Type yes only" in text:
            os.write(fd, windows.encode() + b"\n")
            asked = True
        if not answered and b"Type the disk's name" in text:
            os.write(fd, name.encode() + b"\n")
            answered = True
    return os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]), text.decode("utf-8", "replace")[-600:]


def plan(disk):
    got, why = call("Plan", disk=disk)
    return got["plan"]["plan"] if got else f"none ({why})"


def start(disk):
    """call("Start") for a new plan of the disk. A refused Plan is told as
    what it is: its words sent as a plan would be refused for their length."""
    got, why = call("Plan", disk=disk)
    if not got:
        return None, f"Plan: {why}"
    return call("Start", plan=got["plan"]["plan"])


SCREEN = "rouge-setup-screen.service"
SCREEN_DROPIN = f"/run/systemd/system/{SCREEN}.d"


def screens(name):
    """The pids of the screens' user's processes of that name."""
    return sh("pgrep", "-u", "rouge-setup", "-f", name).stdout.split()


def said_by_screen():
    return sh("journalctl", "-b", "-t", "rouge-setup-screen", "-o", "cat", "--no-pager").stdout


def until(holds, seconds):
    end = time.monotonic() + seconds
    while not holds() and time.monotonic() < end:
        time.sleep(0.5)
    return holds()


def terminal():
    """What stands on terminal 1, its lines as one text."""
    with open("/dev/vcs1", "rb") as f:
        return " ".join(f.read().decode("ascii", "replace").split())


def text_mode():
    """Whether terminal 1 shows its letters. vcs1 holds them also while the
    terminal is in graphics mode, as a killed compositor leaves it until the
    login service puts it back: KDGETMODE must say KD_TEXT (0)."""
    # O_NOCTTY: a test with no terminal of its own must not get this one.
    tty = os.open("/dev/tty1", os.O_RDONLY | os.O_NOCTTY | os.O_CLOEXEC)
    try:
        return int.from_bytes(fcntl.ioctl(tty, 0x4B3B, bytes(4)), sys.byteorder) == 0
    finally:
        os.close(tty)


def screen():
    """The stick's screen (task T2512): the stand-in's picture, asked for by
    the harness once "screen ready" is said, in a session with no user service
    manager."""
    shown = until(lambda: "still: shown" in said_by_screen() and "Probe: " in said_by_screen(), 120)
    log = said_by_screen()
    say("the screen's program asks and is answered", shown and "Watch: state=idle" in log, log.strip()[-500:])
    sessions = [l.split() for l in sh("loginctl", "list-sessions", "--no-legend").stdout.splitlines()]
    ours = [l[0] for l in sessions if "rouge-setup" in l]
    classes = [sh("loginctl", "show-session", s, "-P", "Class").stdout.strip() for s in ours]
    uid = sh("id", "-u", "rouge-setup").stdout.strip()
    manager = sh("systemctl", "is-active", f"user@{uid}.service").stdout.strip()
    say("no user service manager", classes == ["user-light"] and manager != "active",
        f"sessions of the screens' user: {classes}; user@{uid}: {manager}")
    print(f"{ID} screen ready", flush=True)


def text_started():
    """When the unit of the text without a screen last started, "0" for never."""
    return sh("systemctl", "show", "-P", "ExecMainStartTimestampMonotonic", "rouge-setup-screen-failed.service").stdout.strip()


def comes_again(what, end):
    """The program or the compositor, ended while an installation runs, is
    there again, joins it with Watch and starts nothing. One end is no
    screen that cannot come: the text for that is not started."""
    before, run, text = screens(what), state(), text_started()
    seen = said_by_screen().count("Watch: state=running")
    end(before)
    came = until(lambda: screens(what) and not set(screens(what)) & set(before)
                 and said_by_screen().count("Watch: state=running") > seen, 60)
    after = state()
    say(f"{'the program' if what == 'rouge-gfx-client' else 'the compositor'} comes again and joins",
        bool(before) and came and after["state"] == "running" and after.get("plan") == run.get("plan")
        and text_started() == text,
        f"{before} then {screens(what)}; {after['state']}; the text's unit started: {text_started() != text}; "
        f"{said_by_screen().strip()[-300:]!r}")


def unable_to_come():
    """The running compositor killed, and every start after it made to fail: the
    unit gives up, and its OnFailure= starts the text on terminal 1."""
    os.makedirs(SCREEN_DROPIN, exist_ok=True)
    with open(f"{SCREEN_DROPIN}/50-i9.conf", "w") as f:
        f.write("[Service]\nExecStart=\nExecStart=/usr/bin/false\n")
    sh("systemctl", "daemon-reload")
    sh("systemctl", "kill", "--kill-whom=main", "-s", "KILL", SCREEN)


def able_to_come():
    os.unlink(f"{SCREEN_DROPIN}/50-i9.conf")
    sh("systemctl", "daemon-reload")
    sh("systemctl", "reset-failed", SCREEN)
    sh("systemctl", "start", SCREEN)


def on_terminal(key, sentence, before="", also=lambda: True):
    """The sentence stands on terminal 1 and the terminal shows it. In graphics
    mode vcs1 is no witness: the kernel does not scroll there, so every line
    past the last row overwrites that row."""
    good = until(lambda: sentence in terminal() and text_mode() and also(), 90)
    unit = "rouge-setup-screen-failed.service"
    props = sh("systemctl", "show", "-p", "ActiveState,SubState,Result,ExecMainStatus", unit).stdout.split()
    log = sh("journalctl", "-b", "-u", unit, "-n", "6", "-o", "cat", "--no-pager").stdout.strip()
    say(key, good, f"{before}text mode: {text_mode()}; the text's unit: {props}; its journal: {log[-400:]!r}; "
        f"{terminal()[-600:]}")


def cannot_come():
    """A screen that cannot come, with no installation: said on the terminal."""
    drawing = not text_mode()
    unable_to_come()
    on_terminal("cannot come: it is said on the terminal", "Nothing on it was changed.",
                f"graphics mode before: {drawing}; ", lambda: drawing and "cannot be shown" in terminal())
    able_to_come()


def main():
    screen()
    cannot_come()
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
    # A drive that Windows encrypted, on a disk that stays: its protection on,
    # then paused, as it stays until the command erases that disk.
    with open("/usr/lib/rouge/installer/follow") as f:
        follow = f.read().split()[-1]
    before = ends(f"/dev/{target}")
    made = put_windows(names["i9-c"], 0x100, 0x800)
    got, why = call("Plan", disk=disk)
    p = (got or {}).get("plan", {})
    _, refused = call("Start", plan=p.get("plan", ""))
    rc, text = command(target, follow)
    say("windows' protection is on: nothing starts", made
        and [(n["code"], n["names"].get("disk")) for n in p.get("windows", [])] == [("windows_active", str(other))]
        and "WindowsNotConfirmed" in str(refused) and rc == 1 and "nothing written" in text
        and "manage-bde -protectors -disable" in text and ends(f"/dev/{target}") == before and state()["state"] == "idle",
        f"{why or ''} {p.get('windows')}; Start: {refused}; the command: {rc} {text[-300:]!r}")
    # The same disk is out of the computer when the plan is made, and comes
    # back before Start.
    gone = taken_out("i9-c")
    got, why = call("Plan", disk=disk)
    p = (got or {}).get("plan", {})
    back = names["i9-c"] = put_back("i9-c")
    listed, _ = call("Probe")  # it has a new number now, and the plan stays good
    now = next((d["id"] for d in (listed or {}).get("disks", []) if d["serial"] == "i9-c"), None)
    _, refused = call("Start", plan=p.get("plan", ""))
    say("a windows disk that comes after the plan: nothing starts", gone and p.get("windows") == [] and back
        and now not in (None, other)
        and "DiskChanged" in str(refused) and "not asked about" in journal() and ends(f"/dev/{target}") == before
        and state()["state"] == "idle", f"{why or ''} out: {gone}; {p.get('windows')}; back as {back}, {other} is now {now}; Start: {refused}")
    made = put_windows(names["i9-c"], 0, 0x100, 0x800)
    got, why = call("Probe")
    say("windows' protection is paused: it is said", made and (got or {}).get("computer", {}).get("start_windows") is True,
        f"{why or ''} {(got or {}).get('computer')}")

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
    comes_again("rouge-gfx-client", lambda pids: sh("kill", "-KILL", *pids))
    comes_again("rouge-compositor", lambda pids: sh("systemctl", "kill", "--kill-whom=main", "-s", "KILL", SCREEN))
    # The screen gives up while an installation runs. Not the text's unit by
    # hand beside a screen that draws: nobody sees that terminal.
    unable_to_come()
    on_terminal("cannot come: a running installation is said", "An installation is running. Leave the computer on.")
    time.sleep(5)
    held = engine_mounts()
    sh("systemctl", "kill", "-s", "KILL", "rouge-installer.service")
    time.sleep(5)
    # A call that waits while the service starts again is closed: ask again.
    s = wait(lambda s: not s["state"].startswith("unread"), 60)
    say("killed: failed", s["state"] == "failed" and not s["disk_untouched"] and s.get("start_windows") is True,
        json.dumps([s["state"], s.get("note"), s.get("start_windows")]))
    left, mounts, waited = left_behind()
    say("killed: nothing left", held and not left and not mounts,
        f"mounted before: {len(held)}; {waited:.0f} s on, processes: {left!r}, mounts: {mounts}")
    say("killed: unfinished disk", "rouge-incomplete" in labels(target), f"partitions: {labels(target)}")
    on_terminal("cannot come: how it ended is said", "the chosen disk is not installed")
    able_to_come()

    _, why = start(disk)
    s = wait(lambda s: s.get("step") == "installing" or s["state"] != "running", 600)
    time.sleep(5)
    held = engine_mounts()
    began = time.monotonic()
    sh("systemctl", "stop", "rouge-installer.service")
    took = time.monotonic() - began
    left, mounts, waited = left_behind()
    after = sh("journalctl", "-b", "-u", "rouge-installer", "-o", "cat", "--no-pager").stdout
    s = state()
    say("stopped: failed", why is None and s["state"] == "failed" and not s["disk_untouched"]
        and (s.get("note") or {}).get("code") == "stopped" and "the installation stops" in after and took < 60,
        f"Start: {why or 'taken'}; stop took {took:.0f} s; {json.dumps([s['state'], s.get('note')])}")
    say("stopped: nothing left", held and not left and not mounts and "rouge-incomplete" in labels(target),
        f"mounted before: {len(held)}; {waited:.0f} s on, processes: {left!r}, mounts: {mounts}; partitions: {labels(target)}")

    _, why = start(disk)
    say("a new plan is taken", why is None, f"Start: {why or 'taken'}")
    got = wait(lambda s: s["state"] != "running", 1500)
    say("installed", got["state"] == "installed" and "rouge-incomplete" not in labels(target) and got.get("start_windows") is True,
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
    rc, text = command(names["i9-c"], follow)
    say("no word of windows once its disk was erased", rc == 0 and "start Windows" not in text, text[-200:])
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


def nvidia_computer():
    """A computer with a card for the second system. The card is made up, and
    so are the image's words that there is such a system and that a disk of 64
    GB is needed: they lie over the real files before the service first starts.
    -> whether they do."""
    made = {"/run/i16/follow": f"standard ghcr.io/example/first:latest\nnvidia {SECOND}\n",
            "/run/i16/smallest-disk": "64000000000\n",
            "/run/i16/pci/0000:01:00.0/class": "0x030000\n", "/run/i16/pci/0000:01:00.0/vendor": "0x10de\n",
            "/run/i16/pci/0000:01:00.0/device": "0x2684\n"}
    for path, text in made.items():
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text)
    return not any([sh("mount", "--bind", a, b).returncode for a, b in (
        ("/run/i16/follow", "/usr/lib/rouge/installer/follow"), ("/run/i16/pci", "/sys/bus/pci/devices"),
        ("/run/i16/smallest-disk", "/usr/lib/rouge/installer/smallest-disk"))])


def journal(*more):
    return sh("journalctl", "-b", "-u", "rouge-installer", "--no-pager", *(more or ("-o", "cat"))).stdout


def refusal():
    """(the code for which Probe says that nothing can be installed here, the
    call's own error)."""
    got, why = call("Probe")
    return ((got or {}).get("computer", {}).get("refusal") or {}).get("code"), why


def refused_within(seconds):
    """refusal(), once there is one or after seconds, and how long that took."""
    began = time.monotonic()
    while not any(got := refusal()) and time.monotonic() - began < seconds:
        time.sleep(1)
    return *got, time.monotonic() - began


def second():
    """The system for Nvidia cards, on a computer that has such a card."""
    over = nvidia_computer()
    with open("/proc/cmdline") as f:
        digests = re.findall(r"rouge\.installer\.nvidia=([0-9a-f]{128}):[0-9a-f]{64}(?:\s|$)", f.read())
    say("the second digest", len(digests) == 1 and over, " ".join(digests))

    # Its name in the store hidden: a stick that lost its second system.
    refs = "/sysroot/composefs/streams/refs/oci"
    hidden = all(sh(*c).returncode == 0 for c in (
        ["cp", "-a", refs, "/run/names"], ["rm", "/run/names/nvidia"], ["mount", "--bind", "/run/names", refs]))
    code, why, took = refused_within(120)
    _, plan_why = call("Plan", disk=1)
    log = journal()
    say("a damaged stick is refused", hidden and code == "source" and "ComputerRefused" in str(plan_why)
        and "the config of nvidia in the store" in log, f"after {took:.0f} s: {why or code}; Plan: {plan_why}; {log.strip()[-500:]!r}")
    sh("umount", refs)
    sh("systemctl", "restart", "rouge-installer.service")

    got, why = call("Probe")
    found = {d["serial"]: d for d in (got or {}).get("disks", [])}
    disk, small = found.get("i16-t", {}).get("id"), (found.get("i16-s", {}).get("note") or {})
    say("the smallest disk", found.get("i16-t", {}).get("verdict") == "erase"
        and small.get("code") == "too_small" and small["names"].get("needed_bytes") == "64000000000",
        f"{why or ''} 62 GB: {found.get('i16-t', {}).get('verdict')}; 60 GB: {small}")

    began = time.monotonic()
    got, why = call("Plan", disk=disk)
    p = (got or {}).get("plan", {})
    say("the second system is planned", p.get("follows") == SECOND,
        f"in {time.monotonic() - began:.0f} s: {why or p.get('follows')}")
    _, why = call("Start", plan=p.get("plan", ""))
    s, seen, took = watched(2400)
    steps = [x[1] for x in seen]
    log = journal()
    read, erased = log.find("the stick was read whole"), log.find("erasing /dev/")
    say("the stick is read before the erase", 0 <= read < erased and "checking" in steps
        and all(x[2] is None for x in seen if x[1] != "checking"), f"{told(seen)}; {log[max(read, 0):].splitlines()[:1]}")
    say("installed", why is None and s["state"] == "installed",
        f"{why or ''} {s['state']} {s.get('note')} after {took:.0f} s ({told(seen)})"
        + ("" if s["state"] == "installed" else f": {log.strip()[-1500:]!r}"))
    print(f"{ID}: the service's journal, with its times:\n{journal('-o', 'short-monotonic')}", flush=True)


def watched(seconds):
    """The run, until it ends or for seconds: (the last state, each (time,
    step, percentage) seen, how long)."""
    began, seen = time.monotonic(), []
    while (s := state())["state"] == "running" and time.monotonic() - began < seconds:
        if not seen or (s.get("step"), s.get("percent")) != seen[-1][1:]:
            seen.append((time.monotonic() - began, s.get("step"), s.get("percent")))
        time.sleep(0.5)
    return s, seen, time.monotonic() - began


def told(seen):
    """What watched() saw, short: each step's beginning, and checking's
    percentages."""
    firsts = [f"{step} at {at:.0f} s" for n, (at, step, _) in enumerate(seen) if not n or seen[n - 1][1] != step]
    percents = [p for _, _, p in seen if p is not None]
    return ", ".join(firsts) + (f"; percentages {percents[0]} to {percents[-1]}, {len(percents)} seen" if percents else "")


def damaged():
    """One byte of the standard system is damaged, and the person is quick."""
    got, why = call("Probe")
    disk = {d["serial"]: d for d in (got or {}).get("disks", [])}.get("i17-t", {}).get("id")
    began = time.monotonic()
    got, why = call("Plan", disk=disk)
    took = time.monotonic() - began
    say("a quick person gets a plan", got is not None and took < 60, f"after {took:.0f} s: {why or 'planned'}")
    _, why = call("Start", plan=(got or {}).get("plan", {}).get("plan", ""))
    s, seen, took = watched(2400)
    percents = [p for _, _, p in seen if p is not None]
    say("a start waits for the stick", why is None and {x[1] for x in seen} == {"checking"} and len(percents) > 3
        and percents == sorted(percents), f"{why or ''} {told(seen)}")
    say("the damage is told before the erase", s["state"] == "failed" and (s.get("note") or {}).get("code") == "source"
        and s["disk_untouched"], f"after {took:.0f} s: {json.dumps([s['state'], s.get('note'), s.get('disk_untouched')])}")
    code, why = refusal()
    _, plan_why = call("Plan", disk=disk)
    say("nothing more is offered", code == "source" and "ComputerRefused" in str(plan_why),
        f"Probe: {why or code}; Plan: {plan_why}; {journal().strip()[-600:]!r}")


def lateness(dev, seconds):
    """How late a timer of 5 ms comes, and how long a read of 4 KiB from the
    stick takes, in ms: the middle one, the 99th of 100 and the longest."""
    size = int(sh("blockdev", "--getsize64", dev).stdout)
    page, timers, reads = mmap.mmap(-1, 4096), [], []
    fd = os.open(dev, os.O_RDONLY | os.O_DIRECT)
    try:
        until = time.monotonic() + seconds
        while time.monotonic() < until:
            t = time.monotonic()
            time.sleep(0.005)
            timers.append(time.monotonic() - t - 0.005)
        until = time.monotonic() + seconds
        while time.monotonic() < until:
            t = time.monotonic()
            os.preadv(fd, [page], random.randrange(size // 4096) * 4096)
            reads.append(time.monotonic() - t)
            time.sleep(0.02)
    finally:
        os.close(fd)

    def three(values):
        values = sorted(1000 * v for v in values)
        return f"{values[len(values) // 2]:.1f}, {values[len(values) * 99 // 100]:.1f}, {values[-1]:.1f}"

    return f"a timer {three(timers)}; a read {three(reads)}"


def damaged_second():
    """One byte that only the second system has is damaged: that is told on a
    computer that gets this system, and on no other. With 1 GiB of memory."""
    over = nvidia_computer()
    code, why, took = refused_within(900)
    _, plan_why = call("Plan", disk=1)
    log = journal()
    say("told where that system is needed", over and code == "source" and "ComputerRefused" in str(plan_why),
        f"after {took:.0f} s: {why or code}; Plan: {plan_why}; {log.strip()[-500:]!r}")

    sh("umount", "/sys/bus/pci/devices")
    sh("systemctl", "restart", "rouge-installer.service")
    stick = sh("findmnt", "-no", "SOURCE", "/sysroot").stdout.split("[")[0].strip()
    got, why = call("Probe")
    disk = {d["serial"]: d for d in (got or {}).get("disks", [])}.get("i18-t", {}).get("id")
    print(f"{ID}: while the stick is read (middle, 99th of 100, longest, ms): {lateness(stick, 15)}", flush=True)
    least, until = 1 << 40, time.monotonic() + 900
    while "the stick was read whole" not in (log := journal()) and time.monotonic() < until:
        with open("/proc/meminfo") as f:
            least = min(least, int(re.search(r"MemAvailable: +(\d+)", f.read())[1]) >> 10)
        time.sleep(1)
    print(f"{ID}: after that: {lateness(stick, 15)}", flush=True)
    killed = [l for l in sh("dmesg").stdout.splitlines() if "Out of memory" in l or "oom-kill" in l]
    got, plan_why = call("Plan", disk=disk)
    say("not told where it is not", "the stick was read whole" in log and got is not None, f"{why or ''} {plan_why or 'planned'}; "
        f"{log.strip()[-300:]!r}")
    with open("/proc/meminfo") as f:
        total = int(re.search(r"MemTotal: +(\d+)", f.read())[1]) >> 10
    say("with little memory", total < 1024 and not killed, f"{total} MiB in all, {least} available at least while it was read; "
        f"ended for memory: {killed}")
    schedulers = {d: open(f"/sys/block/{d}/queue/scheduler").read().strip() for d in os.listdir("/sys/block")
                  if os.path.exists(f"/sys/block/{d}/device")}
    print(f"{ID}: disk schedulers: {schedulers}; the stick is {stick}", flush=True)


try:
    {"I9": main, "I16": second, "I17": damaged, "I18": damaged_second}[ID]()
except Exception as e:  # noqa: BLE001 (the host must hear of it)
    say("the script", False, repr(e))
print(f"{ID} end", flush=True)
subprocess.run(["systemctl", "poweroff"])
