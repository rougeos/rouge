#!/usr/bin/env python3
"""The installer's service (task T1561), with no disk:
os/files/test-install/installer/rouge-installer, on a socket of its own, with
rouge-install's readings replaced by facts. Run by the lint jobs.

  python3 os/tests/rouge-installer-unit.py [SERVICE]

The peer's credentials are Linux's (SO_PEERCRED): elsewhere they are given.
"""
import atexit
import importlib.machinery
import importlib.util
import json
import os
import shutil
import socket
import struct
import sys
import tempfile
import threading
import time

here = os.path.dirname(os.path.abspath(__file__))
files = os.path.join(here, "..", "files", "test-install")
os.environ["ROUGE_LIBRARY"] = os.path.join(here, "..", "files", "update")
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
atexit.register(shutil.rmtree, tmp, True)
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


def check_chip(without):    # as ri's, whose other two arguments the service leaves out
    if chip["refusal"]:
        raise ri.Refuse(chip["refusal"])


def disk(seq, **more):
    t = dict.fromkeys(ri.DESCRIPTION)
    t.update(name="sdb", diskseq=seq, size=64 << 30, model="A model\x1b[2J" + "x" * 200, serial="S1", transport="usb",
             holders=set(), mounted=set(), verdict=("erase", [], None))
    t.update(more)
    return t


disks = {"sdb": disk(7), "sdc": disk(8, name="sdc", verdict=("not_offered", [], ri.Why("too_small", "sdc is\x1b[2J too small " + "y" * 500,
                                                        needed_bytes=12, label="a\x07b")))}


def describe(p):
    name = p.rsplit("/", 1)[1]
    t = disks[name] if name in disks else next(t for t in disks.values() if str(t["diskseq"]) == name)
    if t.get("hangs"):
        time.sleep(30)
    if t.get("fails"):
        raise OSError(5, "a dying disk")
    return dict(t)


ri.check_chip = check_chip
ri.windows_on = lambda name: (disks[name].get("windows") or "").split()
ri.describe = describe
asked_size = []
ri.verdict = lambda t, running, sold: asked_size.append(sold) or t["verdict"]
s.SMALLEST_FILE = os.path.join(tmp, "smallest-disk")
with open(s.SMALLEST_FILE, "w") as f:
    f.write("64000000000\n")
ri.running_disks = lambda: {"sda"}
ri.check_image = lambda o, arch: {"self": True, "verity": "v" * 64, "digest": None, "shown": "x"}
s.disk_names = lambda: sorted(disks)
s.sequence = lambda name: disks[name]["diskseq"]
s.sysfs_bytes = lambda name: disks[name]["size"]
ri.MEMINFO = os.path.join(tmp, "meminfo")
s.EFI_DIR = tmp
with open(ri.MEMINFO, "w") as f:
    f.write("MemTotal:    4000000 kB\n")
s.FOLLOW_FILE = os.path.join(tmp, "follow")
with open(s.FOLLOW_FILE, "w") as f:
    f.write("standard ghcr.io/x/y:z\n")

# The smallest disk is the file's, and without the file none is offered.
check("the smallest disk asked for", s.look("/dev/sdb", {"sda"})[1]["verdict"] != "not_offered" and asked_size[-1] == 64 * 10 ** 9, asked_size)
os.rename(s.SMALLEST_FILE, s.SMALLEST_FILE + ".away")
kept_journal, ri.journal = ri.journal, lambda msg: None
check("no file, no disk", {d["verdict"] for _, _, d in s.looked(sorted(disks))} == {"not_offered"})
ri.journal = kept_journal
os.rename(s.SMALLEST_FILE + ".away", s.SMALLEST_FILE)
with open(os.path.join(files, "installer", "smallest-disk")) as f:
    check("the TEST image's smallest disk is the engine's", int(f.read()) == ri.MIN_BYTES)

# Which system: by the card, and only one that the image's file names.
kept, said = (ri.nvidia_card, ri.journal, ri.signed_words), []
ri.signed_words = lambda word: []
ri.journal = said.append
for what, lines, card, want in (
        ("the standard one without such a card", "standard a.b/c:d\nnvidia a.b/n:d\n", None, (None, "a.b/c:d")),
        ("Nvidia's with one", "standard a.b/c:d\nnvidia a.b/n:d\n", "2684", ("nvidia", "a.b/n:d")),
        ("the only one there is", "standard a.b/c:d\n", "2684", (None, "a.b/c:d"))):
    with open(s.FOLLOW_FILE, "w") as f:
        f.write(lines)
    ri.nvidia_card = lambda card=card: card
    said.clear()
    got = s.system_for_here()
    check(f"the system: {what}", got == want and len(said) == 1 and (card or "none") in said[0]
          and (want[0] or "standard") in said[0], (got, said))
ri.signed_words = lambda word: ["a digest"] if word == "rouge.installer.nvidia" else []
try:
    got = s.system_for_here()
except ri.Refuse as e:
    got = str(e)
check("the system: a signed command line with a second one that the file does not name", got == ri.STICK_DAMAGED, got)
ri.nvidia_card = lambda: None
check("and a computer without such a card is not refused for it", s.system_for_here() == (None, "a.b/c:d"))
ri.nvidia_card, ri.journal, ri.signed_words = kept
ri.nvidia_card = lambda: None
with open(s.FOLLOW_FILE, "w") as f:
    f.write("standard ghcr.io/x/y:z\n")

# The child: a stand-in that says what it was told and follows orders in files.
# Reading the stick, it says each percentage in the file "stick", and ends with
# a word there.
CHILD = """
import json, os, sys, time
d = sys.argv[1]
parent = os.getppid()
def ev(**e):
    print(json.dumps(e), flush=True)
if sys.argv[2] == "--check":
    open(d + "/checks", "a").write("x")
    said = None
    while os.getppid() == parent:
        try:
            now = open(d + "/stick").read()
        except OSError:
            now = "0"
        if not now.isdigit():
            if now != "die":
                ev(stick=now)
            break
        if now != said:
            ev(percent=int(now))
        said = now
        time.sleep(0.02)
    sys.exit()
job = json.load(sys.stdin)
# Whole from the moment it is there: the test reads it as soon as it sees it.
with open(d + "/job.new", "w") as f:
    json.dump(job, f)
os.rename(d + "/job.new", d + "/job")
ev(step="erasing")
while not os.path.exists(d + "/go"):
    if os.getppid() != parent:
        sys.exit(1)  # the test is gone
    time.sleep(0.02)
how = open(d + "/go").read()
ev(step="copying")
if how == "die":
    sys.exit(9)
ev(result={"failed": how != "ok", "nothing_written": how in ("early", "disks"), "code": {"source": "source", "disks": "disk_changed"}.get(how)})
"""


def stick(how):
    with open(tmp + "/stick.new", "w") as f:
        f.write(how)
    os.replace(tmp + "/stick.new", tmp + "/stick")


def checks():
    """How many readings of the stick were begun."""
    return os.path.getsize(tmp + "/checks") if os.path.exists(tmp + "/checks") else 0


stick("whole")


def server(uid=None, state="state.json"):
    service = s.Service(os.path.join(tmp, state), child=[sys.executable, "-c", CHILD, tmp])
    address = os.path.join(tmp, f"{state}.sock{len(os.listdir(tmp))}")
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
n = d[8]["note"]
check("a sentence and its names are printable and cut", "\x1b" not in n["sentence"] and len(n["sentence"]) == 300
      and n["names"] == {"needed_bytes": "12", "label": "a?b"}, n)
check("holds is a list", d[7]["holds"] == [] and d[8]["holds"] == [], d)
check("text from a disk is printable and cut", "\x1b" not in d[7]["model"] and len(d[7]["model"]) == 64, d[7]["model"])

chip["refusal"] = ri.NO_CHIP
r = call(address, "Plan", {"disk": 7})
check("no chip: ComputerRefused", error(r) == "ComputerRefused" and r["parameters"]["note"]["code"] == "no_chip", r)
chip["refusal"] = None
with open(ri.MEMINFO, "w") as f:
    f.write("MemTotal:    500000 kB\n")
r = call(address, "Plan", {"disk": 7})
check("too little memory: ComputerRefused with the figures", error(r) == "ComputerRefused"
      and r["parameters"]["note"]["code"] == "low_memory"
      and r["parameters"]["note"]["names"] == {"needed_bytes": str(900 << 20), "memory_bytes": str(500000 << 10)}, r)
with open(ri.MEMINFO, "w") as f:
    f.write("MemTotal:    4000000 kB\n")
kept_looked, s.looked = s.looked, lambda names: (_ for _ in ()).throw(OSError("a reading failed"))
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

# The disk asked for is the disk described: a name that another disk took
# between the two is no plan for that one.
kept_sequence, s.sequence = s.sequence, lambda name: 99 if name == "sdb" else kept_sequence(name)
r = call(address, "Plan", {"disk": 99})
check("a plan is for the disk asked for or for none", error(r) == "UnknownDisk", r)
s.sequence = kept_sequence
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
while not os.path.exists(tmp + "/job"):
    time.sleep(0.02)
with open(os.path.join(tmp, "state.json")) as f:
    kept = f.read()
go("ok")
seen = to_end(late)
check("and sees it end", seen[-1]["state"] == "installed" and seen[-1]["disk_untouched"] is False, seen)
with open(tmp + "/job") as f:
    job = json.load(f)
check("the child gets the disk's facts and nothing from the caller",
      job["diskseq"] == 7 and job["facts"]["serial"] == "S2" and set(job) == {"facts", "diskseq", "image", "follows", "swap", "windows", "protect", "beside"} and job["beside"] is False and job["swap"] == 0 and job["windows"] == [], job)

for f in ("go", "job"):
    if os.path.exists(f"{tmp}/{f}"):
        os.unlink(f"{tmp}/{f}")
p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]["plan"]
with_answers = {"plan": p, "answers": {"timeZone": "Europe/Berlin", "language": None}}
r = call(address, "Start", with_answers)
check("Start with answers", r == {"parameters": {}}, r)
# A screen whose answer was lost: neither is a failure of the installation.
check("a second Start while it runs: Busy", error(call(address, "Start", with_answers)) == "Busy")
w = watcher()
check("and Watch says which plan runs", reply(w)["parameters"]["plan"]["plan"] == p)
go("ok")
to_end(w)
with open(tmp + "/job") as f:
    check("the child gets the answers that are known", json.load(f)["answers"] == {"timeZone": "Europe/Berlin"})
check("a second Start once it ended: UnknownPlan", error(call(address, "Start", with_answers)) == "UnknownPlan")

# Little room (D463): told under 100 GB, as disks are sold, and stops nothing.
for size, want in ((64 * 10 ** 9, 43 * 10 ** 9), (100 * 10 ** 9 - 512, 79 * 10 ** 9 - 512), (100 * 10 ** 9, None)):
    kept_size, disks["sdb"]["size"] = disks["sdb"]["size"], size
    got = call(address, "Plan", {"disk": 7})["parameters"]["plan"]["warnings"]
    check(f"little room on {size} bytes: {want}", [(n["code"], n["names"]) for n in got] == ([] if want is None else [
        ("little_room", {"size_bytes": str(size), "left_bytes": str(want), "suggested_bytes": "100000000000"})]), got)
    disks["sdb"]["size"] = kept_size
kept_swap, ri.swap_for = ri.swap_for, lambda memory, size: 16 << 30
got = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
ri.swap_for = kept_swap
check("  the plan's swap is not left for a person", got["swap_bytes"] == 16 << 30 and int(got["warnings"][0]["names"]["left_bytes"])
      == disks["sdb"]["size"] - (16 << 30) - 21 * 10 ** 9, got)

# The computer's start-up keys (task T2361).
kept_keys = ri.protection_offered, ri.enroll, ri.journal
ri.journal = lambda msg: None
ri.protection_offered = lambda given: False
check("keys: where they are not offered, nothing is run or said", s.protection() == "not_offered")
ri.protection_offered = lambda given: True
for state, want in (("setup", "can"), ("foreign_on", "needs_cleared_keys"), ("foreign_off", "needs_cleared_keys"),
                    ("protected", "already"), ("older_on", "already"), ("after_restart", "already"),
                    ("ours_off", "turned_off"), ("older_off", "not_offered"), ("something_new", "unknown")):
    ri.enroll = lambda *a, state=state: (0, {"state": state})
    check(f"keys: {state} is {want}", s.protection() == want, s.protection())
ri.enroll = lambda *a: (1, {"why": "no_secure_boot"})
check("keys: a firmware that cannot be read is unknown", s.protection() == "unknown")
def keys_of(plan_answer):
    p = plan_answer["parameters"]["plan"]
    return p["protection"], p["protect"]


ri.enroll = lambda *a: (0, {"state": "setup"})
kept_disks = dict(disks)
disks.clear()
disks["sdb"] = disk(7)
check("keys: the computer and the plan say they will be written",
      call(address, "Probe")["parameters"]["computer"]["protection"] == "can"
      and keys_of(call(address, "Plan", {"disk": 7})) == ("can", True))
# Beside another system, on a disk that stays.
for what, other, want in (
        ("an empty disk", ("erase", [], None), ("can", True)),
        ("a disk of files", ("erase_named", ["files"], None), ("can", True)),
        ("a disk with Windows, ours beside its keys", ("erase_named", ["windows", "files"], None), ("can", True)),
        ("a disk with Windows and Linux", ("erase_named", ["windows", "linux"], None), ("not_offered", False)),
        ("a disk with Linux", ("erase_named", ["linux"], None), ("not_offered", False)),
        ("a set shared with Linux", ("erase_shared", ["lvm"], None), ("not_offered", False)),
        ("a disk that could not be looked into", ("not_offered", [], ri.Why("in_use", "in use")), ("not_offered", False))):
    disks["sdc"] = disk(8, name="sdc", verdict=other)
    got = keys_of(call(address, "Plan", {"disk": 7}))
    check(f"keys, beside {what}: {want[0]}", got == want, got)
# Windows stays: what the firmware holds decides, and the person is told.
disks["sdc"] = disk(8, name="sdc", verdict=("erase_named", ["windows"], None))
asked_of = []
for state, want, told_ in (("setup", ("can", True), []), ("keys_gone", ("not_offered", False), ["keys_gone"]),
                           ("foreign_on", ("needs_cleared_keys", False), ["keys_delete_platform_only"]),
                           ("protected", ("already", False), [])):
    ri.enroll = lambda *a, state=state: asked_of.append(a) or (0, {"state": state})
    p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
    check(f"keys, beside Windows, {state}: {want[0]}, told {told_}", (p["protection"], p["protect"]) == want
          and [w["code"] for w in p["warnings"] if w["code"].startswith("keys")] == told_, p)
check("keys: beside Windows the look says so, and what is there is kept",
      asked_of[-1] == ("look", "--keep-held", "--beside"), asked_of[-2:])
ri.enroll = lambda *a: asked_of.append(a) or (0, {"state": "setup"})
call(address, "Probe")
check("keys: without it too", asked_of[-1] == ("look", "--keep-held"), asked_of[-1])
check("keys: the system on the disk that is erased does not count", keys_of(call(address, "Plan", {"disk": 8})) == ("can", True))
disks["sda"] = disk(1, name="sda", verdict=("not_offered", [], ri.Why("running", "the stick")))
del disks["sdc"]
check("keys: nor does the running system's disk", keys_of(call(address, "Plan", {"disk": 7})) == ("can", True))
# Into given partitions (rouge-install --into-*) the rest of the disk stays,
# whatever that disk is said to hold.
disks["sdb"] = disk(7, given={"root": {"name": "sdb3"}})
got = keys_of(call(address, "Plan", {"disk": 7}))
check("keys: into given partitions of a disk, another system stays on it", got == ("not_offered", False), got)
disks["sdb"] = disk(7)
# A system that comes between the plan and the start.
for f in ("go", "job"):
    if os.path.exists(f"{tmp}/{f}"):
        os.unlink(f"{tmp}/{f}")
p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
check("keys: offered before the other system is there", (p["protection"], p["protect"]) == ("can", True), p)
disks["sdc"] = disk(8, name="sdc", verdict=("erase_named", ["linux"], None))
r = call(address, "Start", {"plan": p["plan"]})
while not os.path.exists(tmp + "/job"):
    time.sleep(0.02)
with open(tmp + "/job") as f:
    job = json.load(f)
w = watcher()
said = reply(w)["parameters"]["plan"]
check("keys: a system that came since the plan: the run writes none, and Watch's plan says so",
      r == {"parameters": {}} and job["protect"] is False and (said["protection"], said["protect"]) == ("not_offered", False),
      (r, job["protect"], said))
go("ok")
last = to_end(w)[-1]
check("keys, at the end of a run that wrote none by its plan: nothing is said, and no reason",
      (last["protection"], last["protection_note"]) == (None, None), last)
del disks["sdc"]
for f in ("go", "job"):
    if os.path.exists(f"{tmp}/{f}"):
        os.unlink(f"{tmp}/{f}")
p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
disks["sdc"] = disk(8, name="sdc", verdict=("erase_named", ["windows"], None))
r = call(address, "Start", {"plan": p["plan"]})
while not os.path.exists(tmp + "/job"):
    time.sleep(0.02)
with open(tmp + "/job") as f:
    job = json.load(f)
w = watcher()
reply(w)
check("keys: Windows that came since the plan: written, beside its keys",
      r == {"parameters": {}} and job["protect"] is True and job["beside"] is True, (r, job))
go("ok")
last = to_end(w)[-1]
check("keys, at the end of a run that was to write them and says nothing of them: failed, not_written",
      (last["protection"], (last["protection_note"] or {}).get("code")) == ("failed", "not_written"), last)
del disks["sdc"]
kept_here, s.system_for_here = s.system_for_here, lambda: ("nvidia", "ghcr.io/x/n:z")
got = keys_of(call(address, "Plan", {"disk": 7}))
check("keys: the stick's second system is not offered them", got == ("not_offered", False), got)
s.system_for_here = kept_here
disks.clear()
disks.update(kept_disks)
ri.enroll = lambda *a: (0, {"state": "protected"})
disks["sdc"], kept_sdc = disk(8, name="sdc"), disks["sdc"]
got = keys_of(call(address, "Plan", {"disk": 7}))
check("keys: nothing to write, the plan says so", got == ("already", False), got)
disks["sdc"] = kept_sdc
ri.protection_offered, ri.enroll, ri.journal = kept_keys


def found(state=None, why=None, wrote=()):
    return ri.protection(state, why, wrote)


for what, asked, told, want in (
        ("not asked for", False, found("setup"), None),
        ("written, to be enforced at the next start", True, found("ours_off", wrote=["db", "KEK", "PK"]), "protected"),
        ("found in place meanwhile", True, found("protected"), "protected"),
        ("Secure Boot off and nothing written", True, found("ours_off"), "failed"),
        ("a write that failed", True, found(why="read_back", wrote=["db"]), "failed"),
        ("a run that said nothing of them", True, None, "failed")):
    check(f"keys, at the end: {what}", s.ending(asked, told) == want, s.ending(asked, told))

# Why, where it failed: the two that a person can do something about, and one
# for every other reason, known or not.
for what, asked, told, want in (
        ("not asked for", False, found("setup", "other_would_not_start"), None),
        ("protected", True, found("ours_off", wrote=["db", "KEK", "PK"]), None),
        ("Windows would not start", True, found(why="other_would_not_start"), "windows_would_not_start"),
        ("the keys for Windows's updates were emptied", True, found(why="kek_gone"), "windows_keys_missing"),
        *((why, True, found(why=why), "not_written") for why in (
            "other_unreadable", "other_not_read", "no_start_entry", "nothing_to_keep", "not_known", "read_back",
            "not_saved", "one that comes later")),
        ("Secure Boot off and nothing written", True, found("ours_off"), "not_written"),
        ("a run that said nothing of them", True, None, "not_written")):
    got = s.ending_note(asked, told)
    check(f"keys, why not: {what}", (got and got["code"]) == want and (got is None) == (s.ending(asked, told) != "failed")
          and (got is None or (got["names"] == {} and got["sentence"].endswith("."))), got)

# The plan's swap: from the computer's memory and the disk's size, and the run
# is told the same.
kept_size, disks["sdb"]["size"] = disks["sdb"]["size"], 512 * 10 ** 9
p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
check("a large disk's plan has swap, at least 8 GiB", p["swap_bytes"] == 8 << 30, p)
start()
go("ok")
to_end(watcher())
with open(tmp + "/job") as f:
    check("and the run is told the same", json.load(f)["swap"] == 8 << 30)
disks["sdb"]["size"] = kept_size

# A drive that Windows encrypted, on a disk that stays (task T2185).
def windows(there, here=None):
    """Plan for the disk 7 with drives in these states on the disk 8 and on 7
    itself: (the plan, the computer that Probe tells of)."""
    disks["sdc"]["windows"], disks["sdb"]["windows"] = there, here
    return (call(address, "Plan", {"disk": 7})["parameters"]["plan"], call(address, "Probe")["parameters"]["computer"])


for state in ("active", "no_key", "unknown"):
    p, computer = windows(state)
    n = p["windows"][0]
    check(f"a Windows drive, {state}: the plan names its disk", [x["code"] for x in p["windows"]] == [f"windows_{state}"]
          and n["names"] == {"disk": "8", "model": ri.printable(disks["sdc"]["model"])[:64], "serial": "S1", "size_bytes": str(64 << 30)}
          and len(n["sentence"]) < 300 and not p["start_windows"] and not computer["start_windows"], p["windows"])
    for word in ({}, {"windows_confirmed": None}, {"windows_confirmed": False}):
        r = call(address, "Start", {"plan": p["plan"], **word})
        check(f"Start without the person's word {word}", error(r) == "WindowsNotConfirmed", r)
    r = call(address, "Start", {"plan": p["plan"], "windows_confirmed": 1})
    check("a word that is none", error(r) == "InvalidParameter" and r["parameters"]["parameter"] == "windows_confirmed", r)
    check("nothing began", call(address, "Watch")["parameters"]["state"] != "running")
for f in ("go", "job"):
    if os.path.exists(f"{tmp}/{f}"):
        os.unlink(f"{tmp}/{f}")
r = call(address, "Start", {"plan": p["plan"], "windows_confirmed": True})
check("the same plan is still good with it", r == {"parameters": {}}, r)
go("ok")
check("no word of a paused drive where there is none", to_end(watcher())[-1]["start_windows"] is False)
with open(tmp + "/job") as f:
    check("and the run is told what was confirmed", json.load(f).get("windows") == [[8, "windows_unknown"]])


def between(before, change, **word):
    """What Start says when the computer's disks change after the plan, and how
    a run that it began ends."""
    windows(before)
    for f in ("go", "job"):
        if os.path.exists(f"{tmp}/{f}"):
            os.unlink(f"{tmp}/{f}")
    p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]["plan"]
    there = dict(disks)
    change()
    r = call(address, "Start", {"plan": p, **word})
    end = None
    if r == {"parameters": {}}:
        go("ok")
        end = to_end(watcher())[-1]
    disks.clear()
    disks.update(there)
    disks["sdc"]["windows"] = None
    return r, end, p


def comes(state):
    return lambda: disks.update(sdx=disk(20, name="sdx", windows=state))


SURE = {"windows_confirmed": True}
for what, before, change, word in (
        ("a disk with one came", None, comes("active"), {}), ("a disk that cannot be read came", None, comes("unknown"), {}),
        ("one on that was paused", "paused", lambda: disks["sdc"].update(windows="active"), {}),
        ("a second one came beside the one confirmed", "active", comes("active"), SURE),
        ("another disk took the place of the one confirmed", "active", lambda: disks["sdc"].update(diskseq=21), SURE)):
    r, _, p = between(before, change, **word)
    n = r.get("parameters", {}).get("note") or {"sentence": ""}
    check(f"Windows after the plan, {what}: Start is refused", error(r) == "DiskChanged" and n["code"] == "disk_changed"
          and n["sentence"].startswith("Another disk came") and n["sentence"].endswith("begin again.")
          and not os.path.exists(tmp + "/job") and error(call(address, "Start", {"plan": p})) == "UnknownPlan", r)
for what, before, change, word, want in (
        ("the confirmed disk was taken away", "active", lambda: disks.pop("sdc"), SURE, False),
        ("a disk without one came", None, comes(None), {}, False), ("a paused one came", None, comes("paused"), {}, True),
        ("a paused one was taken away", "paused", lambda: disks.pop("sdc"), {}, True)):
    r, end, _ = between(before, change, **word)
    check(f"Windows after the plan, {what}: it goes on", end and end["state"] == "installed" and end["start_windows"] is want, (r, end))
p, computer = windows(None, "active")
check("on the disk to erase it stops nothing", p["windows"] == [], p)
p, computer = windows("active paused")
check("one on and one paused on the same disk: both count", [x["code"] for x in p["windows"]] == ["windows_active"]
      and p["start_windows"] and computer["start_windows"], (p, computer))
p, computer = windows("paused", "active")
check("a paused one stops nothing and is told", p["windows"] == [] and p["start_windows"] and computer["start_windows"], (p, computer))
# Two disks of one size with neither a model nor a serial: the number alone
# says which row of the list a note belongs to.
windows(None)
kept_journal, ri.journal = ri.journal, lambda msg: None
for what, ways, want in (("both", ({"windows": "unknown"}, {"windows": "unknown"}), ["30", "31"]),
                         ("only the second", ({}, {"windows": "unknown"}), ["31"]),
                         ("neither can be read", ({"fails": True}, {"fails": True}), ["30", "31"])):
    for name, seq, more in zip(("sdx", "sdy"), (30, 31), ways):
        disks[name] = disk(seq, name=name, model="", serial="", **more)
    rows = [d for d in call(address, "Probe")["parameters"]["disks"] if d["id"] in (30, 31)]
    notes = call(address, "Plan", {"disk": 7})["parameters"]["plan"]["windows"]
    check(f"two disks without a name, {what}: each note says its disk's id", [n["names"].get("disk") for n in notes] == want
          and {**rows[0], "id": 0} == {**rows[1], "id": 0} and {n["code"] for n in notes} == {"windows_unknown"}
          and all({**n["names"], "disk": ""} == {"disk": "", "model": "", "serial": "", "size_bytes": str(64 << 30)} for n in notes), notes)
    check(f"two disks without a name, {what}: no two sentences are the same", len({n["sentence"] for n in notes}) == len(want), notes)
# One is taken out and put back after the list was made: the plan has its new
# number, the next list has it too, and asking for that leaves the plan good.
disks["sdy"]["diskseq"] = 32
p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
told = [n["names"].get("disk") for n in p["windows"]]
rows = [str(d["id"]) for d in call(address, "Probe")["parameters"]["disks"]]
check("a disk put back since the list: the next list has the plan's number", told == ["30", "32"] and set(told) < set(rows), (told, rows))
check("and the plan is still good", error(call(address, "Start", {"plan": p["plan"]})) == "WindowsNotConfirmed")
del disks["sdx"], disks["sdy"]
ri.journal = kept_journal
for what, there, how, want in (("on a disk that stays, installed", "paused", "ok", True),
                               ("on a disk that stays, failed", "paused", "fail", True),
                               ("on the disk that was erased", None, "ok", False),
                               ("on the disk to erase, failed after a write", None, "fail", False),
                               ("on the disk to erase, nothing written", None, "early", True)):
    windows(there, None if there else "paused")
    start()
    w = watcher()
    go(how)
    end = to_end(w)[-1]
    check(f"a paused drive {what}: start Windows once {'' if want else 'is not said'}", end["start_windows"] is want, end)
windows(None, "paused")
kept_describe_, s.ri.describe = ri.describe, lambda p: (_ for _ in ()).throw(OSError(5, "a dying disk"))
kept_journal, ri.journal = ri.journal, lambda msg: None
states = s.windows_states(s.looked(["sdb"]))
ri.describe, ri.journal = kept_describe_, kept_journal
check("a disk that cannot be read may hold one", states == {7: ["unknown"]}, states)
chip["refusal"] = ri.BAD_CHIP
got = []
for state in (None, "active", "paused", "unknown"):
    disks["sdc"]["windows"], disks["sdb"]["windows"] = state, None
    got.append(call(address, "Probe")["parameters"]["computer"]["refusal"]["code"])
r = call(address, "Plan", {"disk": 7})
check("the chip's refusal beside such a drive never says to clear it", got == ["chip_unusable"] + ["chip_of_windows"] * 3
      and r["parameters"]["note"]["code"] == "chip_of_windows" and "Do not clear it" in r["parameters"]["note"]["sentence"], (got, r))
chip["refusal"] = disks["sdc"]["windows"] = None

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
go("disks")
end = to_end(watcher())[-1]
check("a run that found another disk with Windows says it, and that nothing was written", end["note"]["code"] == "disk_changed"
      and end["note"]["sentence"].startswith("Another disk came") and end["disk_untouched"], end)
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

# A watcher that does not look between a run's end and the next one's start is
# told its own run's end.
service.idle_only()
start()
w = watcher()
reply(w)
go("fail")
to_end(watcher())
start()
end = to_end(w)[-1]
check("a watcher gets its own run's end, the next one running", end["state"] == "failed" and service.running(), end)
go("ok")
to_end(watcher())

# Restart answers, and does not wait for the restart.
ran = []
real_run, s.subprocess.run = s.subprocess.run, lambda cmd, **kw: ran.append(cmd) or type("R", (), {"returncode": 0})()
r = call(address, "Restart", {"target": "firmware_settings"})
s.subprocess.run = real_run
check("Restart", r == {"parameters": {}} and ran == [["/usr/bin/systemctl", "reboot", "--no-block", "--firmware-setup"]],
      (r, ran))

# The state says a run goes on before the run is there.
states = []
real_popen = s.subprocess.Popen
s.subprocess.Popen = lambda *a, **k: states.append(json.load(open(os.path.join(tmp, "state.json")))["state"]) or real_popen(*a, **k)
start()
go("ok")
to_end(watcher())
s.subprocess.Popen = real_popen
check("running is kept before the child starts", states == ["running"], states)
s.subprocess.Popen = lambda *a, **k: (_ for _ in ()).throw(OSError("no"))
p = call(address, "Plan", {"disk": 7})["parameters"]["plan"]
r = call(address, "Start", {"plan": p["plan"]})
got = to_end(watcher())[-1]
s.subprocess.Popen = real_popen
check("a run that cannot be started is told", got["state"] == "failed" and got["note"]["code"] == "start"
      and got["disk_untouched"], (r, got))
os.mkdir(os.path.join(tmp, "state.json.new"))
start()
time.sleep(0.5)
begun = os.path.exists(tmp + "/job")
go("ok")
got = to_end(watcher())[-1]
os.rmdir(os.path.join(tmp, "state.json.new"))
check("a run whose beginning cannot be kept does not begin", not begun and got["state"] == "failed" and got["note"]["code"] == "start"
      and got["disk_untouched"], (begun, got))

# The service stops: its run is stopped, and the state says failed when it
# has ended.
stubborn = CHILD.replace('ev(step="erasing")', 'import signal\nsignal.signal(signal.SIGTERM, lambda *a: (ev(result={"failed": True, '
                         '"nothing_written": False, "stopped": True}), sys.exit(1)))\nev(step="erasing")')
stop_service, stop_address = server(state="stop.json")
stop_service.child = [sys.executable, "-c", stubborn, tmp]
for f in ("go", "job"):
    if os.path.exists(f"{tmp}/{f}"):
        os.unlink(f"{tmp}/{f}")
p = call(stop_address, "Plan", {"disk": 7})["parameters"]["plan"]
call(stop_address, "Start", {"plan": p["plan"]})
w = connect(stop_address)
w.sendall(b'{"method":"com.rougeos.Installer.Watch","more":true}\0')
while not os.path.exists(f"{tmp}/job"):
    time.sleep(0.02)
time.sleep(0.3)
stop_service.stop()
with open(os.path.join(tmp, "stop.json")) as f:
    got = json.load(f)
check("stopped means stopped: the run ends and the state says failed", got["state"] == "failed"
      and got["note"]["code"] == "stopped" and not got["disk_untouched"], got)
check("and no run is started while it stops", error(call(stop_address, "Start", {"plan": p["plan"]})) == "Busy")

# -- the stick is read whole before a disk is erased (task T2016) --
check("one reading serves every installation of a service: two were asked", checks() == 2, checks())


def eventually(true):
    end = time.monotonic() + 10
    while not true() and time.monotonic() < end:
        time.sleep(0.02)
    return true()


def fresh(how, name):
    """A service that has not looked at the stick, whose reading goes as told:
    its address becomes the one that start(), watcher() and the rest use."""
    global address, service
    stick(how)
    service, address = server(state=f"{name}.json")
    return service


def refusal():
    return (call(address, "Probe")["parameters"]["computer"]["refusal"] or {}).get("code")


kept_server = service, address
fresh("damaged", "early")
check("damage found early: the next Probe says so", eventually(lambda: refusal() == "source"), refusal())
r = call(address, "Plan", {"disk": 7})
check("and Plan refuses the computer, with no word of what was changed", error(r) == "ComputerRefused"
      and r["parameters"]["note"]["code"] == "source" and "changed" not in r["parameters"]["note"]["sentence"], r)
chip["refusal"] = ri.NO_CHIP
check("the computer's own refusal comes first", refusal() == "no_chip", refusal())
chip["refusal"] = None

fresh("0", "waiting")
check("a Start with no reading begun begins it, and is not refused", start() == {"parameters": {}})
w = watcher()
seen = [reply(w)["parameters"]]
while seen[-1]["percent"] != 0:
    seen.append(reply(w)["parameters"])
stick("40")
seen.append(reply(w)["parameters"])
check("a Start that waits: checking, with how much was read", [(x["state"], x["step"], x["percent"], x["disk_untouched"])
      for x in seen[-2:]] == [("running", "checking", 0, True), ("running", "checking", 40, True)], seen)
check("and it is Busy like every run", error(call(address, "Restart", {"target": "system"})) == "Busy"
      and error(call(address, "Probe")) == "Busy")
with open(os.path.join(tmp, "waiting.json")) as f:
    kept_waiting = f.read()
stick("damaged")
end = to_end(w)
check("damage found while it waits: nothing was written, and no installation began", len(end) == 1 and end[0]["state"] == "failed"
      and end[0]["note"]["code"] == "source" and end[0]["note"]["sentence"] == s.DAMAGED_BEFORE and end[0]["disk_untouched"]
      and end[0]["percent"] is None and not os.path.exists(tmp + "/job"), end)
check("and the next Probe says so", refusal() == "source", refusal())

fresh("0", "whole")
before = checks()
start()
w = watcher()
stick("100")
seen = [reply(w)["parameters"]]
while seen[-1]["percent"] != 100:
    seen.append(reply(w)["parameters"])
time.sleep(0.2)
check("a stick read to its end and not yet judged: no installation yet", not os.path.exists(tmp + "/job"))
stick("whole")
while seen[-1]["step"] == "checking":
    seen.append(reply(w)["parameters"])
go("ok")
seen += to_end(w)
check("a whole stick: the installation follows, and only checking has a percentage", seen[-1]["state"] == "installed"
      and 100 in [x["percent"] for x in seen] and all(x["percent"] is None for x in seen if x["step"] != "checking"), seen)
start()
go("source")
end = to_end(watcher())[-1]
check("a stick that fails after the erase", end["note"]["code"] == "source" and not end["disk_untouched"], end)
check("no other disk is erased for it, and the stick was read once", refusal() == "source" and checks() == before + 1, checks())

fresh("die", "unknown")
start()
end = to_end(watcher())[-1]
check("a reading that ends without a word: nothing is erased, and the stick is not called damaged",
      end["note"]["code"] == "not_started" and end["disk_untouched"] and not os.path.exists(tmp + "/job"), end)
stick("whole")
start()
go("ok")
check("and the next call reads it again", to_end(watcher())[-1]["state"] == "installed")
s.subprocess.Popen = lambda *a, **k: (_ for _ in ()).throw(OSError("no"))
fresh("whole", "unreadable")
start()
end = to_end(watcher())[-1]
s.subprocess.Popen = real_popen
check("a reading that cannot be started is no damage either", end["note"]["code"] == "not_started" and end["disk_untouched"], end)

fresh("0", "stopping")
start()
eventually(lambda: service.reader)
service.stop()
with open(os.path.join(tmp, "stopping.json")) as f:
    got = json.load(f)
check("the service stopped while it waits: nothing was written, and the reading ends", got["state"] == "failed"
      and got["note"]["code"] == "stopped" and got["disk_untouched"] and got["percent"] is None
      and eventually(lambda: service.reader.poll() is not None), got)
with open(os.path.join(tmp, "died.json"), "w") as f:
    f.write(kept_waiting)
got = call(server(state="died.json")[1], "Watch")["parameters"]
check("and one that died while it waited says the same", got["state"] == "failed" and got["note"]["code"] == "stopped"
      and got["disk_untouched"] and got["percent"] is None and "began" not in got, got)
# A drive that is paused on the disk to erase: said while nothing was written.
for what, was, untouched in (("before the first percentage", dict(json.loads(kept_waiting), percent=None), True),
                             ("once the run was begun, before its first step", dict(json.loads(kept), step="checking"), False)):
    with open(os.path.join(tmp, "died.json"), "w") as f:
        json.dump({**was, "start_windows": True}, f)
    got = call(server(state="died.json")[1], "Watch")["parameters"]
    check(f"a service that died {what}: disk_untouched is {untouched}", got["state"] == "failed" and got["note"]["code"] == "stopped"
          and got["disk_untouched"] is untouched and got["start_windows"] is untouched, got)

# A thread that cannot be started leaves nothing that is waited for.
refused_threads, real_start = set(), threading.Thread.start


def start_thread(self):
    if getattr(getattr(self, "_target", None), "__name__", None) in refused_threads:
        raise RuntimeError("can't start new thread")
    real_start(self)


threading.Thread.start = start_thread
kept_journal, ri.journal = ri.journal, lambda msg: None
fresh("whole", "threads")
refused_threads.add("read_stick")
r = call(address, "Probe")
refused_threads.clear()
call(address, "Probe")
check("no thread for the stick's reading: the next call begins it", error(r) == "CannotCheck" and eventually(lambda: service.stick == "whole"),
      (r, service.stick))
refused_threads.add("follow")
r = start()
refused_threads.clear()
threading.Thread.start, ri.journal = real_start, kept_journal
check("no thread for the run: there is none", error(r) == "CannotCheck" and not service.running(), (r, service.state))
stick("whole")
service, address = kept_server


# What the reading child reads, and what it makes of an answer.
class Said(list):
    def send(self, **event):
        self.append(event)


def judged(read, card=None):
    said, asked = Said(), []
    kept = {n: getattr(ri, n) for n in ("own_system", "other_system", "read_stored", "resolve_tools", "nvidia_card", "journal")}
    kept_os = {n: getattr(os, n, None) for n in ("sched_setscheduler", "SCHED_IDLE", "sched_param")}
    ri.own_system, ri.other_system = lambda: ("@own", "v", "c", "own"), lambda name: (name, "w", "d", f"the {name} one")
    ri.resolve_tools, ri.nvidia_card, ri.journal = lambda names: {}, lambda: card, asked.append
    ri.read_stored = lambda systems, tell: asked.append([n for n, *_ in systems]) or read(tell)
    os.sched_setscheduler, os.SCHED_IDLE, os.sched_param = lambda *a: asked.append(a), 5, lambda n: n
    try:
        s.check(said)
    finally:
        for where, was in ((ri, kept), (os, kept_os)):
            for n, f in was.items():
                setattr(where, n, f) if f is not None else delattr(where, n)
    return said, asked


def raising(e):
    def read(tell):
        tell(0, 10)
        raise e
    return read


def in_pieces(tell):
    for n in range(1001):
        tell(n, 1000)
    return 1000


said, _ = judged(lambda tell: [tell(n, 1000) for n in (0, 500, 1000, 1100)] and 1100)
check("a stick that gives more than it said: 100 at most", said == [{"percent": 0}, {"percent": 50}, {"percent": 100}, {"stick": "whole"}], said)
said, asked = judged(in_pieces)
check("the reading says each percentage once, then that the stick is whole",
      said == [*({"percent": n} for n in range(101)), {"stick": "whole"}], said[-3:])
check("the lowest priority is asked for, and the standard system alone is read", asked[0] == (0, 5, 0) and ["@own"] in asked, asked)
with open(s.FOLLOW_FILE, "a") as f:
    f.write("nvidia ghcr.io/x/n:z\n")
said, asked = judged(in_pieces, card="2684")
check("on a computer with such a card, both", ["@own", "nvidia"] in asked and said[-1] == {"stick": "whole"}, asked)
for what, e, want in (("a damaged layer", ri.StickDamaged("the layer x"), {"stick": "damaged"}),
                      ("a system that is not the signed one", ri.Refuse(ri.STICK_DAMAGED), {"stick": "damaged"}),
                      ("a tool that gave no answer", ri.ToolHung("x"), {"stick": "damaged"}),
                      ("a file of the stick's own that cannot be read", OSError(5, "EIO"), {"stick": "damaged"}),
                      ("an answer that makes no sense", TypeError("no list"), {"stick": "damaged"}),
                      ("a tool that was killed", ri.ToolFailed("bootc was killed"), {"percent": 0}),
                      ("no memory for a tool", OSError(12, "ENOMEM"), {"percent": 0})):
    said, _ = judged(raising(e))
    check(f"the reading, {what}: {want}", said[-1] == want, said)

# And what Plan makes of it.
kept_image, kept_journal, ri.journal = ri.check_image, ri.journal, lambda msg: None
for what, e, want in (("a tool that was killed", ri.ToolFailed("bootc was killed"), "cannot_check"),
                      ("an answer that makes no sense", TypeError("no list"), "source"), ("damage", ri.Refuse(ri.STICK_DAMAGED), "source")):
    ri.check_image = lambda o, arch: (_ for _ in ()).throw(e)
    r = call(address, "Plan", {"disk": 7})
    check(f"Plan, {what}: {want}", error(r) == "CannotCheck" and r["parameters"]["note"]["code"] == want, r)
ri.check_image, ri.journal = kept_image, kept_journal

# What the child that installs hands to the engine.
kept = {n: getattr(ri, n) for n in ("describe", "resolve_tools", "execute")}, s.child_events, {
    n: s.signal.getsignal(n) for n in (s.signal.SIGINT, s.signal.SIGTERM, s.signal.SIGHUP)}, os.umask(0o022), kept
handed = []
s.child_events, ri.resolve_tools = Said, lambda names: {}
ri.execute = lambda t, o, keys, arch, image: handed.append(o) or {"failed": False}
s.run({"diskseq": 7, "facts": s.facts(disks["sdb"]), "image": {}, "follows": "x", "swap": 0, "windows": [[8, "windows_active"]],
       "protect": True, "beside": True})
for n, f in kept[0].items():
    setattr(ri, n, f)
s.child_events = kept[1]
for n, f in kept[2].items():
    s.signal.signal(n, f)
os.umask(kept[3])
kept = kept[4]
check("the engine gets what was confirmed, and whether to write the keys",
      [(o.get("windows"), o.get("protect"), o.get("beside")) for o in handed] == [([[8, "windows_active"]], True, True)], handed)

# The last write was made and the run could not say so: the disk's own table
# decides.
for name, finished in (("root", True), ("rouge-incomplete", False)):
    with open(os.path.join(tmp, "last.json"), "w") as f:
        json.dump(dict(json.loads(kept), step="finishing"), f)
    s.whole = lambda seq: finished
    got = call(server(state="last.json")[1], "Watch")["parameters"]
    check(f"the service died at the last step, the root named {name}",
          got["state"] == ("installed" if finished else "failed"), got)

# Disks that do not answer are listed as unreadable, not waited for one by one.
s.DISK_SECONDS = 2
disks["sdd"] = disk(9, name="sdd", hangs=True)
disks["sde"] = disk(10, name="sde", hangs=True)
disks["sdf"] = disk(11, name="sdf", hangs=True)
began = time.time()
r = call(address, "Probe")["parameters"]
took = time.time() - began
d = {x["id"]: x for x in r["disks"]}
check("three disks that hang cost their time once", took < 4.5, took)
check("and are not offered, the others are", all(d[n]["verdict"] == "not_offered" and d[n]["note"]["code"] == "unreadable"
                                                 for n in (9, 10, 11)) and d[7]["verdict"] == "erase", r)
began = time.time()
# While what was left behind is still there, the disk gets no further look.
looks = []
kept_describe, ri.describe = ri.describe, lambda p: looks.append(p) or kept_describe(p)
before = threading.active_count()
r = call(address, "Probe")["parameters"]
time.sleep(0.2)
check("one look at a time for each disk", not {"/dev/sdd", "/dev/sde", "/dev/sdf"} & set(looks) and "/dev/sdb" in looks
      and threading.active_count() <= before and next(x for x in r["disks"] if x["id"] == 9)["note"]["code"] == "unreadable",
      (looks, before, threading.active_count()))
ri.describe = kept_describe
# A look that left something behind and ends only after the next call began:
# what it left still counts.
gone, ended, looks = threading.Event(), threading.Event(), []


def dying(p):
    if p == "/dev/sdg":
        looks.append(p)
        ri.left_behind(lambda: not gone.is_set())
        ended.wait(20)
    return kept_describe(p)


disks["sdg"], ri.describe = disk(12, name="sdg"), dying
call(address, "Probe")
call(address, "Probe")
ended.set()
time.sleep(0.3)
call(address, "Probe")
first = len(looks)
gone.set()
call(address, "Probe")
del disks["sdg"]
ri.describe = kept_describe
check("a look that ends late does not forget what it left behind", (first, len(looks)) == (1, 2), (first, len(looks)))
began = time.time()
r = call(address, "Plan", {"disk": 7})
check("a plan looks at its own disk alone", "parameters" in r and "plan" in r["parameters"] and time.time() - began < 1.5, r)

# What the units say (A5, C12, C13).
def unit(name):
    with open(os.path.join(files, "installer", name)) as f:
        return f.read().splitlines()


service_unit, socket_unit = unit("rouge-installer.service"), unit("rouge-installer.socket")
for line in ("StartLimitIntervalSec=0", "Restart=on-failure", "OOMPolicy=continue", "ManagedOOMPreference=omit"):
    check(f"the service: {line}", line in service_unit)
for line in ("TriggerLimitIntervalSec=0", "PollLimitIntervalSec=1s", "SocketMode=0600"):
    check(f"the socket: {line}", line in socket_unit)

# The interface file and the program agree on the methods.
with open(os.path.join(files, "installer", "com.rougeos.Installer.varlink")) as f:
    idl = f.read()
import re
check("the methods of the interface file",
      sorted(re.findall(r"^method (\w+)", idl, re.M)) == sorted(s.METHODS), re.findall(r"^method (\w+)", idl, re.M))

# -- the stick's mode: closed first, then what is masked --
import subprocess

GEN = os.path.join(files, "installer", "rouge-stick-generator")
MASK = os.path.join(files, "installer", "rouge-stick-mask")
g = load("rouge_stick_mask", MASK)
root = os.path.join(tmp, "root")


def put(p, text=""):
    os.makedirs(os.path.dirname(f"{root}/{p}"), exist_ok=True)
    with open(f"{root}/{p}", "w") as f:
        f.write(text)


LIST = "# kept\nrouge-installer.socket\nsystemd-udevd.service\nsystemd-backlight@.service  # the screen\ndbus.service\n"
put("usr/lib/rouge/installer/may-run", LIST)
# Unit files, wherever the image keeps them; nothing wants most of them.
for name in ("systemd-udevd.service", "rouge-installer.socket", "systemd-backlight@.service", "systemd-firstboot.service",
             "dbus-broker.service", "org.freedesktop.hostname1.busname.service", "systemd-hostnamed.service",
             "a.service", "c.socket", "d.path", "mdmonitor.service", "mdadm-last-resort@.timer", "basic.target",
             "sys-kernel-debug.mount", "getty@.service"):
    put(f"usr/lib/systemd/system/{name}", "[Unit]\n")
put("etc/systemd/system/sshd.socket", "[Unit]\n")
put("run/systemd/system/x.timer", "[Unit]\n")
put("run/systemd/generator/from-a-generator.service", "[Unit]\n")


def alias(name, to):
    os.symlink(to, f"{root}/usr/lib/systemd/system/{name}")


alias("dbus.service", "dbus-broker.service")          # listed under its alias
alias("dbus-org.freedesktop.hostname1.service", "systemd-hostnamed.service")
alias("udev.service", "systemd-udevd.service")


def generator(cmdline="quiet rouge.installer=1", mask=None, before=None):
    """The real generator, then the real second half on the made-up root."""
    early = os.path.join(tmp, "early")
    shutil.rmtree(early, ignore_errors=True)
    os.mkdir(early)
    if before:
        before(early)
    with open(os.path.join(tmp, "cmdline"), "w") as f:
        f.write(cmdline + "\n")
    wrapper = os.path.join(tmp, "mask")
    with open(wrapper, "w") as f:
        f.write("#!/bin/sh\nexec " + (mask or f"""'{sys.executable}' -c 'import sys, importlib.machinery as m, importlib.util as u
l = m.SourceFileLoader("x", "{MASK}"); x = u.module_from_spec(u.spec_from_loader("x", l)); l.exec_module(x)
x.generate("{root}", sys.argv[2])' "$@" """) + "\n")
    os.chmod(wrapper, 0o755)
    r = subprocess.run(["sh", GEN, tmp + "/normal", early, tmp + "/late"], capture_output=True, text=True,
                       env={**os.environ, "ROUGE_STICK_CMDLINE": os.path.join(tmp, "cmdline"), "ROUGE_STICK_MASK": wrapper})
    return early, r


def closed(early):
    """Whether what was written leaves only the closing unit to start."""
    try:
        with open(f"{early}/rouge-stick.target") as f:
            target = f.read()
        with open(f"{early}/rouge-stick-closed.service") as f:
            unit = f.read()
    except OSError:
        return False
    return ("Requires=rouge-stick-closed.service\n" in target and "DefaultDependencies=no" in target
            and "Wants=" not in target and "SuccessAction=poweroff-force" in unit and "cannot start" in unit
            # It can be reached during an installation: it claims nothing of the disks.
            and "changed" not in unit)


def masks(early):
    return sorted(n for n in os.listdir(early) if os.path.islink(f"{early}/{n}") and os.readlink(f"{early}/{n}") == "/dev/null")


SHELLS = {"emergency.service", "rescue.service", "debug-shell.service", "getty@.service", "serial-getty@.service",
          "autovt@.service", "console-getty.service", "systemd-ask-password-console.path",
          "systemd-ask-password-wall.path"}
for name, line in (("a normal start", "quiet"), ("another value", "rouge.installer=0"), ("a longer word", "xrouge.installer=1")):
    early, r = generator(line)
    check(f"{name}: nothing is written", r.returncode == 0 and os.listdir(early) == [], os.listdir(early))
early, r = generator()
got = set(masks(early))
check("the mode opens: the closed target is gone", r.returncode == 0 and not os.path.exists(f"{early}/rouge-stick.target"),
      (r.returncode, r.stderr[-300:]))
want = {"a.service", "c.socket", "d.path", "mdadm-last-resort@.timer", "mdmonitor.service", "sshd.socket",
        "systemd-firstboot.service", "x.timer", "systemd-hostnamed.service",
        "dbus-org.freedesktop.hostname1.service"}
check("every unit file that is not listed is masked, whoever would start it, under every name", want <= got,
      sorted(want - got))
check("what generators make is masked by name, their folders not read", set(g.GENERATED) <= got
      and "from-a-generator.service" not in got, sorted(set(g.GENERATED) - got))
check("shells and sign-ins are masked", SHELLS <= got, sorted(SHELLS - got))
check("what is listed is not, nor another name of it; targets and mounts of the image are left",
      not got & {"rouge-installer.socket", "systemd-udevd.service", "udev.service", "systemd-backlight@.service",
                 "dbus.service", "dbus-broker.service", "sys-kernel-debug.mount", "basic.target"}, got)
for t in ("emergency", "rescue"):
    with open(f"{early}/{t}.target") as f:
        text = f.read()
    check(f"{t}.target leads to the closing unit", "Requires=rouge-stick-closed.service" in text, text)
with open(f"{early}/systemd-udevd.service.d/50-rouge-stick.conf") as f:
    dropin = f.read()
check("udevd masks the assembly rules before it starts",
      all(f"ln -sfn /dev/null /run/udev/rules.d/{r}\n" in dropin for r in
          ("64-md-raid-assembly.rules", "69-dm-lvm.rules")) and "[Service]" in dropin, dropin)

# Every failure ends closed.
for name, text in (("the list missing", None), ("the list empty", ""), ("a list that is not whole", "systemd-udevd.service\n")):
    if text is None:
        os.unlink(f"{root}/usr/lib/rouge/installer/may-run")
    else:
        put("usr/lib/rouge/installer/may-run", text)
    early, r = generator()
    check(f"{name}: closed", r.returncode != 0 and closed(early) and SHELLS <= set(masks(early)), r.stderr[-200:])
put("usr/lib/rouge/installer/may-run", LIST)
early, r = generator(before=lambda d: os.mkdir(f"{d}/sshd.socket"))
check("a link that cannot be made: closed", r.returncode != 0 and closed(early), r.stderr[-200:])
early, r = generator(before=lambda d: open(f"{d}/getty@.service", "w").close())
check("a shell's mask that cannot be made: closed", r.returncode != 0 and closed(early), r.stderr[-200:])
early, r = generator(mask="/no/such/program")
check("no second half at all: closed", r.returncode != 0 and closed(early), r.stderr[-200:])
with open(os.path.join(files, "installer", "may-run")) as f:
    may = g.listed(f.read())
check("the image's list: the installer is in it, sign-ins and the network are not",
      {"rouge-installer.socket", "rouge-installer.service", "rouge-setup-screen.service", "systemd-poweroff.service",
         "systemd-reboot.service", "systemd-fsck@.service", "systemd-logind.service"} <= may
      and not any(x.startswith(("sshd", "getty", "serial-getty", "rouge-accounts", "rouge-machine-area",
                                "systemd-networkd", "NetworkManager", "wpa_supplicant", "rouge-update", "udisks", "systemd-repart",
                                "systemd-firstboot", "emergency", "rescue", "debug-shell")) for x in may), may)

# -- the note codes and the stand-in, against the interface -------------------
import ast
import re

with open(os.path.join(files, "installer", "com.rougeos.Installer.varlink")) as f:
    INTERFACE = f.read()
listed = {code: set(filter(None, names.split(", ")))
          for code, names in re.findall(r"^#   (\w+) \(([\w, ]*)\): ", INTERFACE, re.M)}
sent, unknown = {}, []
for source, maker in ((os.path.join(files, "rouge-install"), "Why"), (path, "note")):
    with open(source) as f:
        tree = ast.parse(f.read())
        # What these say is the command's alone: the service gives no
        # partitions (its options have no "into", so plan_for never asks them).
        tree.body = [n for n in tree.body if getattr(n, "name", None) not in ("table_fault", "check_given", "check_inside")]
        for n in ast.walk(tree):
            if not (isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == maker):
                continue
            names = {k.arg for k in n.keywords if k.arg}
            if isinstance(n.args[0], ast.Constant):
                sent.setdefault(n.args[0].value, set()).update(names)
            elif ast.unparse(n.args[0]) not in ("why.code", "result['code']", "step"):
                unknown.append(ast.unparse(n))
for code in [*ri.TOLD, *s.FAILED]:
    sent.setdefault(code, set())
check("the service gives no partitions", s.options(7, "x").get("into") is None)
check("every note's code can be read from the source", not unknown, unknown)
check("the interface lists the codes and names that are sent, and no other", listed == sent,
      {c: (listed.get(c), sent.get(c)) for c in set(listed) ^ set(sent) | {c for c in set(listed) & set(sent)
                                                                          if listed[c] != sent[c]}})


def split(text):
    """The parts of a list at its own commas."""
    parts, depth, part = [], 0, ""
    for c in text:
        depth += (c == "(") - (c == ")")
        if c == "," and not depth:
            parts, part = [*parts, part], ""
        else:
            part += c
    return [p.strip() for p in [*parts, part] if p.strip()]


bare = re.sub(r"#.*", "", INTERFACE)


def block(at):
    """What is inside the parentheses that open at `at`, and where they end."""
    depth = 0
    for i in range(at, len(bare)):
        depth += (bare[i] == "(") - (bare[i] == ")")
        if not depth:
            return bare[at + 1:i], i + 1


types = {m[1]: "(" + block(m.end() - 1)[0] + ")" for m in re.finditer(r"^type (\w+) \(", bare, re.M)}
replies = {}
for m in re.finditer(r"^method (\w+)\(", bare, re.M):
    end = block(m.end() - 1)[1]
    replies[m[1]] = "(" + block(bare.index("(", end))[0] + ")"


def fits(value, kind):
    kind = kind.strip()
    if kind.startswith("?"):
        return value is None or fits(value, kind[1:])
    if kind.startswith("[]"):
        return isinstance(value, list) and all(fits(v, kind[2:]) for v in value)
    if kind.startswith("[string]"):
        return isinstance(value, dict) and all(fits(v, kind[8:]) for v in value.values())
    if kind.startswith("("):
        parts = split(kind[1:-1])
        if parts and ":" not in parts[0]:
            return value in parts
        wanted = dict(p.split(":", 1) for p in parts)
        return isinstance(value, dict) and set(value) == set(wanted) and all(fits(value[k], t) for k, t in wanted.items())
    if kind in types:
        return fits(value, types[kind])
    return type(value) is {"bool": bool, "int": int, "string": str}[kind]


# -- what Start's answers may hold ---------------------------------------------
def start_with(answers):
    try:
        return s.parse_call(json.dumps({"method": "com.rougeos.Installer.Start",
                                        "parameters": {"plan": "x", "answers": answers}}))[1]
    except s.Error as e:
        return (e.name, e.parameters["parameter"])


whole_answers = {"language": "de_DE.UTF-8", "keyboard": {"layout": "de,us", "variant": ""}, "timeZone": "Etc/UTC",
                 "accessibility": {"largerText": True, "moreContrast": False, "lessMotion": None}}
kept = {**whole_answers, "accessibility": {"largerText": True, "moreContrast": False}}
check("answers: null is unknown, false and an empty variant are kept",
      start_with(whole_answers) == {"plan": "x", "answers": kept}, start_with(whole_answers))
check("answers: null and none at all are the same", start_with(None) == {"plan": "x"})
check("answers: an object with nothing in it is left out",
      start_with({"accessibility": {"largerText": None}, "timeZone": "Etc/UTC"}) == {"plan": "x", "answers": {"timeZone": "Etc/UTC"}})
for answers, field in (([], "answers"), ({"name": "x"}, "answers.name"), ({"timeZone": 1}, "answers.timeZone"),
                       ({"timeZone": "x" * 65}, "answers.timeZone"), ({"keyboard": {"layout": "de"}}, "answers.keyboard.variant"),
                       ({"keyboard": {"layout": "x" * 129, "variant": ""}}, "answers.keyboard.layout"),
                       ({"accessibility": {"largerText": "yes"}}, "answers.accessibility.largerText"),
                       ({"accessibility": {"zoom": True}}, "answers.accessibility.zoom")):
    got = start_with(answers)
    check(f"answers refused, the field named: {field}", got == ("org.varlink.service.InvalidParameter", field), got)
esp = os.path.join(tmp, "esp")
os.mkdir(esp)
ri.write_answers(esp, kept)
with open(os.path.join(esp, "loader", "rouge", "setup.json"), encoding="utf-8") as f:
    check("the answers are written for the setup, as version 1", json.load(f) == {"version": 1, **kept})
with open(os.path.join(tmp, "a-file"), "w") as f:
    f.write("x")
ri.write_answers(os.path.join(tmp, "a-file"), kept)
check("answers that cannot be written stop nothing", True)

STANDIN = os.path.join(here, "installer-standin.py")


def answers(at):
    try:
        connect(at).close()
        return True
    except OSError:
        return False


for ending, state, untouched, code, *more in (
        ("installed", "installed", False, None), ("failed_early", "failed", True, "not_started"),
        ("failed_late", "failed", False, "copying"), ("room_short", "failed", False, "room_short"),
        ("discard_stuck", "failed", False, "discard_stuck"), ("stopped", "failed", False, "stopped"),
        ("disk_changed", None, None, "disk_changed"), ("disk_came", "failed", True, "disk_changed"), ("stick_early", "refused", None, "source"),
        ("stick_waiting", "failed", True, "source"), ("stick_late", "failed", False, "source"),
        ("installed", "installed", False, None, "--slow-stick"),
        ("installed", "installed", False, None, "--windows", "active"),
        ("installed", "installed", False, None, "--windows", "paused")):
    at = os.path.join(tmp, f"standin-{ending}")
    waits = ending == "stick_waiting" or "--slow-stick" in more
    windows_is = more[1] if "--windows" in more else None
    standin = subprocess.Popen([sys.executable, STANDIN, at, ending, "--seconds", "0.5", *more], stderr=subprocess.DEVNULL)
    try:
        eventually(lambda: answers(at))
        probe = call(at, "Probe")["parameters"]
        verdicts = sorted(d["verdict"] for d in probe["disks"])
        codes = sorted(d["note"]["code"] for d in probe["disks"] if d["note"])
        check(f"stand-in {ending}: Probe", fits(probe, replies["Probe"]) and codes == ["in_use", "too_small"]
              and verdicts == ["erase", "erase_named", "not_offered", "not_offered"], probe)
        if state == "refused":
            found = eventually(lambda: call(at, "Probe")["parameters"]["computer"]["refusal"])
            got = call(at, "Plan", {"disk": 12})
            check(f"stand-in {ending}: the next Probe and Plan refuse", fits(found, "Note") and found["code"] == code
                  and error(got) == "ComputerRefused" and got["parameters"]["note"] == found, got)
            continue
        # Another disk than the one with Windows, where there is one.
        plan = call(at, "Plan", {"disk": 11 if windows_is else 12})["parameters"]
        check(f"stand-in {ending}: Plan", fits(plan, replies["Plan"]), plan)
        if windows_is == "active":
            refused = call(at, "Start", {"plan": plan["plan"]["plan"]})
            check("stand-in: a Windows drive stops it", error(refused) == "WindowsNotConfirmed"
                  and plan["plan"]["windows"][0]["names"]["model"] == "Disk with other systems", (refused, plan))
        started = call(at, "Start", {"plan": plan["plan"]["plan"], "windows_confirmed": True})
        if state is None:
            got = started.get("parameters", {}).get("note")
            check(f"stand-in {ending}: Start is refused", fits(got, "Note") and got["code"] == code, started)
            continue
        watching = connect(at)
        watching.sendall(b'{"method":"com.rougeos.Installer.Watch","more":true}\0')
        seen = to_end(watching)
        check(f"stand-in {ending}: the run", all(fits(r, replies["Watch"]) for r in seen)
              and seen[-1]["state"] == state and seen[-1]["start_windows"] is (windows_is == "paused") and seen[-1]["disk_untouched"] is untouched
              and (seen[-1]["note"] or {}).get("code") == code
              and seen[-1]["protection"] == ("protected" if state == "installed" else None)
              and seen[-1]["protection_note"] is None, seen[-1:])
        # Watch sends the newest state: a watcher that wakes late misses the
        # percentages in between, the last one too.
        percents, last = [x["percent"] for x in seen if x["percent"] is not None], 70 if waits and code else 100
        check(f"stand-in {ending}: a percentage in checking alone, that only grows",
              percents == sorted(percents) and max(percents, default=0) <= last
              and all(x["step"] == "checking" for x in seen if x["percent"] is not None), percents)
        if waits:
            # What its reading says, from the reading itself.
            said = subprocess.run([sys.executable, STANDIN, at, ending, "--seconds", "0.1", *more, "--check"],
                                  capture_output=True, text=True, timeout=60).stdout.splitlines()
            check(f"stand-in {ending}: where Start waits for the stick, each percentage is said", [json.loads(x) for x in said]
                  == [*({"percent": n} for n in range(last + 1)), {"stick": "damaged" if code else "whole"}], said[-3:])
    finally:
        standin.kill()
        standin.wait()

# Two of its disks that only their numbers tell apart.
for which, want in (("both", ["15", "16"]), ("second", ["16"])):
    at = os.path.join(tmp, f"standin-unnamed-{which}")
    standin = subprocess.Popen([sys.executable, STANDIN, at, "--unnamed", which, "--seconds", "0.5"], stderr=subprocess.DEVNULL)
    try:
        there = eventually(lambda: answers(at))
        probe = call(at, "Probe")["parameters"] if there else {"disks": []}
        rows = {str(d["id"]): {**d, "id": 0} for d in probe["disks"]}
        plan = call(at, "Plan", {"disk": 11})["parameters"] if there else {"plan": {"windows": []}}
        notes = plan["plan"]["windows"]
        check(f"stand-in, two disks without a name, {which}: each note says its disk's id", there and fits(probe, replies["Probe"])
              and fits(plan, replies["Plan"]) and rows["15"] == rows["16"] and not rows["15"]["model"] and not rows["15"]["serial"]
              and [(n["code"], n["names"].get("disk")) for n in notes] == [("windows_unknown", n) for n in want], (probe, notes))
    finally:
        standin.kill()
        standin.wait()

# A disk of 64 GB, and one that is large enough.
at = os.path.join(tmp, "standin-small")
standin = subprocess.Popen([sys.executable, STANDIN, at, "--small-disk", "--seconds", "0.5"], stderr=subprocess.DEVNULL)
try:
    there = eventually(lambda: answers(at)) and call(at, "Probe")
    plans = [call(at, "Plan", {"disk": n})["parameters"] for n in (17, 11)] if there else []
    check("stand-in, a small disk: its plan warns, another's does not", there and all(fits(p, replies["Plan"]) for p in plans)
          and [[n["code"] for n in p["plan"]["warnings"]] for p in plans] == [["little_room"], []], plans)
finally:
    standin.kill()
    standin.wait()

# Nothing on the stick puts a computer to sleep: logind's targets need these
# services, which the mask leaves off while they are not listed.
SLEEPS = {f"systemd-{n}.service" for n in ("suspend", "hibernate", "hybrid-sleep", "suspend-then-hibernate")}
with open(os.path.join(files, "installer", "may-run")) as f:
    may = {line.split("#")[0].strip() for line in f}
check("no sleep service may run on the stick", not SLEEPS & may, SLEEPS & may)

print(f"{fails} failed")
sys.exit(1 if fails else 0)
