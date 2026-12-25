#!/usr/bin/env python3
"""The installer's service (task T1561), with no disk:
os/files/test-install/installer/rouge-installer, on a socket of its own, with
rouge-install's readings replaced by facts. Run by the lint jobs.

  python3 os/tests/rouge-installer-unit.py [SERVICE]

The peer's credentials are Linux's (SO_PEERCRED): elsewhere they are given.
"""
import importlib.machinery
import importlib.util
import json
import os
import socket
import struct
import sys
import tempfile
import threading
import time

here = os.path.dirname(os.path.abspath(__file__))
files = os.path.join(here, "..", "files", "test-install")
path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(files, "installer", "rouge-installer")


def load(name, p):
    loader = importlib.machinery.SourceFileLoader(name, p)
    m = importlib.util.module_from_spec(importlib.util.spec_from_loader(name, loader))
    loader.exec_module(m)
    return m


s = load("rouge_installer", path)
ri = s.ri = s.load_engine(os.path.join(files, "rouge-install"))
ri.journal = lambda msg: None
fails = 0


def check(name, cond, got=""):
    global fails
    fails += not cond
    print(f"{'ok  ' if cond else 'FAIL'} {name}{'' if cond else f': {got}'}")


tmp = tempfile.mkdtemp(prefix="ri-service-", dir="/tmp")
if not hasattr(socket, "SO_PEERCRED"):
    socket.SO_PEERCRED = 17
    real = socket.socket.getsockopt

    def getsockopt(self, level, name, *more):
        if name == socket.SO_PEERCRED and more == (12,):
            return struct.pack("3i", 1, os.getuid(), 0)
        return real(self, level, name, *more)

    socket.socket.getsockopt = getsockopt

# -- the computer and its disks, as facts --
chip = {"refusal": None}


def check_chip(without):
    if chip["refusal"]:
        raise ri.Refuse(chip["refusal"])


def disk(seq, **more):
    t = dict.fromkeys(ri.DESCRIPTION)
    t.update(name="sdb", diskseq=seq, size=64 << 30, model="A model\x1b[2J" + "x" * 200, serial="S1", transport="usb",
             holders=set(), mounted=set(), verdict=("erase", None))
    t.update(more)
    return t


disks = {"sdb": disk(7), "sdc": disk(8, name="sdc", verdict=("not_offered", ri.Why("too_small", "sdc is too small")))}


def describe(p):
    name = p.rsplit("/", 1)[1]
    t = disks[name] if name in disks else next(t for t in disks.values() if str(t["diskseq"]) == name)
    if t.get("hangs"):
        time.sleep(30)
    return dict(t)


ri.check_chip = check_chip
ri.describe = describe
ri.verdict = lambda t, running: t["verdict"]
ri.running_disks = lambda: {"sda"}
ri.check_image = lambda o, arch: {"self": True, "verity": "v" * 64, "digest": None, "shown": "x"}
s.disk_names = lambda: sorted(disks)
s.MEMINFO = os.path.join(tmp, "meminfo")
s.EFI_DIR = tmp
with open(s.MEMINFO, "w") as f:
    f.write("MemTotal:    4000000 kB\n")
s.FOLLOW_FILE = os.path.join(tmp, "follow")
with open(s.FOLLOW_FILE, "w") as f:
    f.write("ghcr.io/x/y:z\n")

# The child: a stand-in that says what it was told and follows orders in files.
CHILD = """
import json, os, sys, time
job = json.load(sys.stdin)
d = sys.argv[1]
json.dump(job, open(d + "/job", "w"))
def ev(**e):
    print(json.dumps(e), flush=True)
ev(step="erasing")
while not os.path.exists(d + "/go"):
    time.sleep(0.02)
how = open(d + "/go").read()
ev(step="copying")
if how == "die":
    sys.exit(9)
ev(result={"failed": how != "ok", "nothing_written": how == "early"})
"""


def server(uid=None, state="state.json"):
    service = s.Service(os.path.join(tmp, state), child=[sys.executable, "-c", CHILD, tmp])
    address = os.path.join(tmp, f"sock{len(os.listdir(tmp))}")
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(address)
    listener.listen(32)
    srv = s.Server(service, listener, os.getuid() if uid is None else uid)
    threading.Thread(target=srv.serve, daemon=True).start()
    return service, address


def connect(address):
    c = socket.socket(socket.AF_UNIX)
    c.settimeout(20)
    c.connect(address)
    return c


def reply(c, buffered=[b""]):
    data = b""
    while not data.endswith(b"\0"):
        got = c.recv(1)
        if not got:
            return None
        data += got
    return json.loads(data[:-1])


def raw(address, data):
    c = connect(address)
    try:
        c.sendall(data)
        return reply(c)
    except (ConnectionError, BrokenPipeError):
        return None
    finally:
        c.close()


def call(address, method, parameters=None):
    return raw(address, json.dumps({"method": f"com.rougeos.Installer.{method}",
                                    "parameters": parameters or {}}).encode() + b"\0")


def error(r):
    return r and r.get("error", "").rsplit(".", 1)[-1]


service, address = server()
r = call(address, "Probe")["parameters"]
check("Probe: the computer", r["computer"]["chip"] == "works" and r["computer"]["refusal"] is None, r)
d = {x["id"]: x for x in r["disks"]}
check("Probe: both disks, with verdicts", d[7]["verdict"] == "erase" and d[8]["verdict"] == "not_offered"
      and d[8]["note"]["code"] == "too_small" and d[7]["note"] is None, r["disks"])
check("text from a disk is printable and cut", "\x1b" not in d[7]["model"] and len(d[7]["model"]) == 64, d[7]["model"])

chip["refusal"] = ri.NO_CHIP
r = call(address, "Plan", {"disk": 7})
check("no chip: ComputerRefused", error(r) == "ComputerRefused" and r["parameters"]["note"]["code"] == "no_chip", r)
chip["refusal"] = None
kept_looked, s.looked = s.looked, lambda: (_ for _ in ()).throw(OSError("a reading failed"))
r = call(address, "Probe")
check("a reading that fails: CannotCheck, not silence", error(r) == "CannotCheck", r)
s.looked = kept_looked
check("an unknown disk", error(call(address, "Plan", {"disk": 99})) == "UnknownDisk")
r = call(address, "Plan", {"disk": 8})
check("a disk not offered", error(r) == "DiskRefused" and r["parameters"]["note"]["code"] == "too_small", r)
check("Start with no plan", error(call(address, "Start", {"plan": "x"})) == "UnknownPlan")
p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
check("a plan says what will be done", p["disk"]["id"] == 7 and p["follows"] == "ghcr.io/x/y:z" and p["swap_bytes"] == 0, p)
check("Start with another plan's number", error(call(address, "Start", {"plan": "x" * 32})) == "UnknownPlan")
disks["sdb"]["serial"] = "S2"
r = call(address, "Start", {"plan": p["plan"]})
check("a disk changed since the plan", error(r) == "DiskChanged" and not os.path.exists(tmp + "/job"), r)
check("and the plan is gone", error(call(address, "Start", {"plan": p["plan"]})) == "UnknownPlan")

for name, data, want in (
        ("an unknown method", {"method": "com.rougeos.Installer.Format"}, "MethodNotFound"),
        ("another interface", {"method": "org.other.Probe"}, "MethodNotFound"),
        ("an extra field", {"method": "com.rougeos.Installer.Plan", "parameters": {"disk": 7, "path": "/dev/sda"}},
         "InvalidParameter"),
        ("a wrong type", {"method": "com.rougeos.Installer.Plan", "parameters": {"disk": "7"}}, "InvalidParameter"),
        ("a truth for a number", {"method": "com.rougeos.Installer.Plan", "parameters": {"disk": True}},
         "InvalidParameter"),
        ("a missing field", {"method": "com.rougeos.Installer.Plan"}, "InvalidParameter"),
        ("a restart to elsewhere", {"method": "com.rougeos.Installer.Restart", "parameters": {"target": "usb"}},
         "InvalidParameter")):
    r = raw(address, json.dumps(data).encode() + b"\0")
    check(name, error(r) == want, r)
check("not JSON", error(raw(address, b"erase everything\0")) == "InvalidParameter")
check("a request too long is closed", raw(address, b"x" * 10000 + b"\0") is None)
s.REQUEST_SECONDS = 1
began = time.time()
c = connect(address)
check("a silent caller is closed", c.recv(1) == b"" and time.time() - began < 5)
s.REQUEST_SECONDS = 10
quiet = [connect(address) for _ in range(s.CONNECTIONS)]
time.sleep(0.3)
check("no more than its connections", call(address, "Probe") is None)
for c in quiet:
    c.close()
time.sleep(0.5)
check("and again once they left", call(address, "Watch") is not None)

other_service, other = server(uid=os.getuid() + 1, state="other.json")
check("another user is closed without a word", call(other, "Probe") is None)


# -- an installation --
def start():
    for f in ("go", "job"):
        if os.path.exists(f"{tmp}/{f}"):
            os.unlink(f"{tmp}/{f}")
    p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
    return call(address, "Start", {"plan": p["plan"]})


def go(how):
    with open(tmp + "/go.new", "w") as f:
        f.write(how)
    os.replace(tmp + "/go.new", tmp + "/go")


def watcher():
    c = connect(address)
    c.sendall(b'{"method":"com.rougeos.Installer.Watch","more":true}\0')
    return c


def to_end(c):
    seen = []
    while True:
        r = reply(c)
        if r is None:
            return seen
        seen.append(r["parameters"])
        if not r.get("continues"):
            return seen


check("idle", call(address, "Watch")["parameters"]["state"] == "idle")
r = start()
check("Start", r == {"parameters": {}}, r)
w1 = watcher()
first = reply(w1)["parameters"]
check("Watch says it runs", first["state"] == "running" and first["percent"] is None, first)
for method, parameters in (("Probe", None), ("Plan", {"disk": 7}), ("Start", {"plan": "x"}),
                           ("Restart", {"target": "system"})):
    check(f"{method} while it runs: Busy", error(call(address, method, parameters)) == "Busy")
w1.close()                                      # the screens die
late = watcher()
got = reply(late)["parameters"]
check("one who joins late hears the same", got["state"] == "running" and got["plan"]["follows"] == "ghcr.io/x/y:z", got)
with open(os.path.join(tmp, "state.json")) as f:
    kept = f.read()
go("ok")
seen = to_end(late)
check("and sees it end", seen[-1]["state"] == "installed" and seen[-1]["disk_untouched"] is False, seen)
with open(tmp + "/job") as f:
    job = json.load(f)
check("the child gets the disk's facts and nothing from the caller",
      job["diskseq"] == 7 and job["facts"]["serial"] == "S2" and set(job) == {"facts", "diskseq", "image", "follows"}, job)

start()
go("fail")
end = to_end(watcher())[-1]
check("a failed run names its step", end["state"] == "failed" and end["note"]["code"] == "copying"
      and end["note"]["sentence"].startswith("The system could not be copied") and not end["disk_untouched"], end)
start()
go("early")
end = to_end(watcher())[-1]
check("a run refused before any write", end["note"]["code"] == "not_started" and end["disk_untouched"], end)
start()
go("die")
end = to_end(watcher())[-1]
check("a child that dies", end["note"]["code"] == "stopped" and not end["disk_untouched"], end)

# The service died while it ran: the next one says so.
with open(os.path.join(tmp, "was.json"), "w") as f:
    f.write(kept)
again_service, again = server(state="was.json")
got = call(again, "Watch")["parameters"]
check("after the service died", got["state"] == "failed" and got["note"]["code"] == "stopped"
      and not got["disk_untouched"], got)

# A disk that does not answer is listed as unreadable, not waited for.
s.DISK_SECONDS = 1
disks["sdd"] = disk(9, name="sdd", hangs=True)
began = time.time()
r = call(address, "Probe")["parameters"]
check("a disk that hangs does not hang Probe", time.time() - began < 10 and len(r["disks"]) >= 2, r)

# The interface file and the program agree on the methods.
with open(os.path.join(files, "installer", "com.rougeos.Installer.varlink")) as f:
    idl = f.read()
import re
check("the methods of the interface file",
      sorted(re.findall(r"^method (\w+)", idl, re.M)) == sorted(s.METHODS), re.findall(r"^method (\w+)", idl, re.M))

# -- the stick's mode: what is masked --
g = load("rouge_stick_generator", os.path.join(files, "installer", "rouge-stick-generator"))
check("the mode by its argument alone", g.is_stick("a rouge.installer=1 b") and not g.is_stick("rouge.installer=0")
      and not g.is_stick("a xrouge.installer=1") and not g.is_stick("quiet"))
root = os.path.join(tmp, "root")


def put(p, text=""):
    os.makedirs(os.path.dirname(f"{root}/{p}"), exist_ok=True)
    with open(f"{root}/{p}", "w") as f:
        f.write(text)


put("usr/lib/rouge/installer/may-run", "# kept\nsystemd-udevd.service\nsystemd-backlight@.service  # the screen\n")
put("usr/lib/systemd/system/sysinit.target.wants/systemd-udevd.service")
put("usr/lib/systemd/system/sysinit.target.wants/systemd-firstboot.service")
put("usr/lib/systemd/system/sysinit.target.wants/sys-kernel-debug.mount")
put("etc/systemd/system/sockets.target.wants/sshd.socket")
put("run/systemd/system/timers.target.requires/x.timer")
put("usr/lib/systemd/system/basic.target", "[Unit]\nWants=a.service b.target\nRequires=c.socket\n")
put("usr/lib/systemd/system/paths.target.d/1.conf", "[Unit]\nWants=d.path\n")
put("usr/lib/udev/rules.d/1.rules", 'ENV{SYSTEMD_WANTS}+="mdmonitor.service systemd-backlight@leds:$name.service"\n'
    'ENV{SYSTEMD_WANTS}="mdadm-last-resort@$env{MD_DEVICE}.timer"\n')
early = os.path.join(tmp, "early")
os.mkdir(early)
g.generate(root, early)
masked = sorted(n for n in os.listdir(early) if os.path.islink(f"{early}/{n}"))
check("everything not listed is masked, from every source",
      masked == ["a.service", "autovt@.service", "c.socket", "console-getty.service", "d.path", "getty@.service",
                 "mdadm-last-resort@.timer", "mdmonitor.service", "serial-getty@.service", "sshd.socket",
                 "systemd-firstboot.service", "x.timer"], masked)
check("a mask is /dev/null", all(os.readlink(f"{early}/{n}") == "/dev/null" for n in masked))
with open(f"{early}/systemd-udevd.service.d/50-rouge-stick.conf") as f:
    dropin = f.read()
check("udevd masks the assembly rules before it starts",
      all(f"ln -sfn /dev/null /run/udev/rules.d/{r}\n" in dropin for r in
          ("64-md-raid-assembly.rules", "69-dm-lvm.rules")) and "[Service]" in dropin, dropin)
with open(os.path.join(files, "installer", "may-run")) as f:
    may = g.listed(f.read())
check("the image's list: the installer is in it, sign-ins and the network are not",
      {"rouge-installer.socket", "rouge-installer.service", "rouge-stick-screen.service"} <= may
      and not any(x.startswith(("sshd", "getty", "serial-getty", "rouge-accounts", "rouge-machine-area",
                                "systemd-networkd", "rouge-update", "udisks", "systemd-repart",
                                "systemd-firstboot")) for x in may), may)

print(f"{fails} failed")
sys.exit(1 if fails else 0)
