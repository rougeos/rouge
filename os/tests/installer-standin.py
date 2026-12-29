#!/usr/bin/env python3
"""A stand-in for the installer's service, for whoever draws the screens: the
same interface (com.rougeos.Installer) on a socket, off the stick. It has
made-up disks, touches none, and needs no rights, on Linux and macOS.

  python3 os/tests/installer-standin.py SOCKET [ENDING] [--seconds N]

ENDING says how the next installations go (installed when none is given):
installed, failed_early (before anything was written), failed_late (after),
room_short, discard_stuck, disk_changed (Start is refused), disk_came (another
disk came after Start, before anything was written) or stopped. A whole
run takes about 20 seconds, or N. Anyone who can reach the socket is answered;
the real service answers the screens' user alone.

Three more are a damaged stick, note source each time:
  stick_early    found two seconds after the first Probe: the next Probe and
                 any Plan refuse the computer
  stick_waiting  found while a Start waits: Watch says checking with a
                 percentage, then failed, disk_untouched true
  stick_late     found only once the disk was erased: failed while copying,
                 disk_untouched false
With --windows STATE the disk with other systems holds a drive that Windows
encrypted: active, no_key, unknown (each stops an installation on another disk
until it is confirmed) or paused ("start Windows once" at the end).
With --unnamed both|second there are two more disks (15 and 16), of one size and
without a model or a serial. Of both, or of the second alone, it cannot be read
whether Windows encrypted a drive there: only Disk.id tells which.
With --small-disk there is one more disk (17), of 64 GB: its plan warns that
little room is left (little_room).
With --slow-stick the others wait for the stick too: the reading stops at 40
percent and goes on after Start.

The messages, the states and the checks of a call are the real service's own
code (os/files/test-install); only what it asks of the computer is made up."""
import argparse
import importlib.machinery
import importlib.util
import json
import os
import socket
import sys
import threading
import time

ENDINGS = ("installed", "failed_early", "failed_late", "room_short", "discard_stuck", "disk_changed", "disk_came", "stopped",
           "stick_early", "stick_waiting", "stick_late")
# (step, its share of the run)
STEPS = (("erasing", 2), ("formatting", 3), ("copying", 9), ("installing", 3), ("verifying", 1), ("finishing", 1))
# Where each failure happens: the last step said before it.
FAILS_IN = {"failed_early": None, "disk_came": None, "failed_late": "copying", "room_short": "verifying", "discard_stuck": "erasing",
            "stopped": "copying", "stick_late": "copying"}
CODES = {"disk_came": "disk_changed", "room_short": "room_short", "discard_stuck": "discard_stuck", "stick_late": "source"}

here = os.path.dirname(os.path.abspath(__file__))
files = os.path.join(here, "..", "files", "test-install")
os.environ["ROUGE_LIBRARY"] = os.path.join(here, "..", "files", "update")
loader = importlib.machinery.SourceFileLoader("rouge_installer", os.path.join(files, "installer", "rouge-installer"))
s = importlib.util.module_from_spec(importlib.util.spec_from_loader("rouge_installer", loader))
loader.exec_module(s)
ri = s.ri = s.load_engine(os.path.join(files, "rouge-install"))
ri.journal = lambda msg: print(msg, file=sys.stderr, flush=True)


def disk(name, seq, gib, model, verdict="erase", holds=(), **more):
    return {"name": name, "diskseq": seq, "size": gib << 30, "model": model, "serial": f"STANDIN{seq}",
            "transport": "nvme" if name.startswith("nvme") else "usb", "is_partition": False, "plain": True,
            "sector": 512, "holders": set(), "mounted": set(), "may": (verdict, list(holds)), **more}


DISKS = {d["name"]: d for d in (
    disk("nvme0n1", 11, 512, "Empty disk"),
    disk("nvme1n1", 12, 1024, "Disk with other systems", "erase_named", ("windows", "linux")),
    disk("sdb", 13, 16, "Small stick"),
    disk("sdc", 14, 128, "Disk in use", mounted={"sdc1 on /mnt"}))}


def verdict(t, running, sold):
    if t["size"] >= sold and not t["mounted"]:
        return t["may"][0], t["may"][1], None
    return "not_offered", [], ri.check_target(t, running, 0, True, sold=sold)[1]


class Screens(s.Server):
    """The real server, but for who may call: no peer is asked who it is."""

    def serve(self):
        while True:
            conn, _ = self.listener.accept()
            if self.slots.acquire(blocking=False):
                threading.Thread(target=self.one, args=(conn,), daemon=True).start()
            else:
                conn.close()


class StandIn(s.Service):
    def Start(self, plan, answers=None, windows_confirmed=False):
        if self.child[3] == "disk_changed":
            for d in DISKS.values():
                d["serial"] += "X"
        answer = super().Start(plan, answers, windows_confirmed)
        open(started(self.child[2]), "w").close()
        return answer

    def Restart(self, target):
        with self.working:
            self.idle_only()
            ri.journal(f"would restart into {target}")
            return {}


def started(path):
    """The file that says to the reading that a Start was made."""
    return path + ".started"


def read(path, ending, seconds, slow):
    """The reading of the stick, as the real child tells it."""
    events, service = s.Events(sys.stdout), os.getppid()
    for percent in range(101):
        events.send(percent=percent)
        while slow and percent == 40 and not os.path.exists(started(path)):
            if os.getppid() != service:
                return 1
            time.sleep(0.05)
        if percent == 70 and ending in ("stick_early", "stick_waiting"):
            return events.send(stick="damaged")
        time.sleep(seconds / (200 if slow else 700))
    events.send(stick="whole")


def pretend(ending, seconds):
    """The run, as the real child tells it: steps, then one result."""
    json.load(sys.stdin)
    events = s.Events(sys.stdout)
    early = FAILS_IN.get(ending, "") is None
    if early:
        time.sleep(seconds / 20)
    for step, share in STEPS if not early else ():
        events.step(step)
        time.sleep(seconds * share / sum(n for _, n in STEPS))
        if FAILS_IN.get(ending) == step:
            break
    events.send(result={"failed": ending != "installed", "nothing_written": early,
                        "stopped": ending == "stopped", "code": CODES.get(ending),
                        "protection": ri.protection("ours_off", wrote=["db", "KEK", "PK"])})


def serve(path, ending, seconds, slow):
    ri.describe, ri.verdict, ri.running_disks = lambda at: dict(DISKS[at.rsplit("/", 1)[1]]), verdict, lambda: {"sda"}
    ri.check_image = lambda o, arch: {"self": True, "verity": "0" * 64, "digest": None, "shown": "stand-in"}
    s.disk_names, s.sequence = lambda: sorted(DISKS), lambda name: DISKS[name]["diskseq"]
    s.smallest_disk = lambda: 64 * 10 ** 9
    s.system_for_here = lambda: (None, "ghcr.io/example/stand-in:test")
    # Its other disks are not counted as systems that stay, or no plan would
    # offer the start-up keys and the screens' words for them never show.
    s.another_stays = lambda found, t: False
    ri.windows_on = lambda name: DISKS[name].get("windows", [])
    s.computer = lambda windows: {"uefi": True, "memory_bytes": 16 << 30, "secure_boot": "off", "chip": "works",
                                  "refusal": None, "protection": "can", "start_windows": "paused" in windows}
    for old in (path, path + ".state", started(path)):
        if os.path.exists(old):
            os.unlink(old)
    service = StandIn(path + ".state", child=[sys.executable, os.path.abspath(__file__), path, ending,
                                              "--seconds", str(seconds), *(["--slow-stick"] if slow else [])])
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(path)
    os.chmod(path, 0o600)
    listener.listen(8)
    ri.journal(f"the stand-in answers on {path}; installations end as: {ending}")
    Screens(service, listener, os.getuid()).serve()


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("socket")
    p.add_argument("ending", nargs="?", default="installed", choices=ENDINGS)
    p.add_argument("--seconds", type=float, default=20)
    p.add_argument("--slow-stick", action="store_true")
    p.add_argument("--windows", choices=ri.WINDOWS_STATES)
    p.add_argument("--unnamed", choices=("both", "second"))
    p.add_argument("--small-disk", action="store_true")
    p.add_argument("--run", action="store_true", help=argparse.SUPPRESS)
    p.add_argument("--check", action="store_true", help=argparse.SUPPRESS)
    a = p.parse_args()
    slow = a.slow_stick or a.ending == "stick_waiting"
    if a.run:
        return pretend(a.ending, a.seconds)
    if a.check:
        return read(a.socket, a.ending, a.seconds, slow)
    DISKS["nvme1n1"]["windows"] = [a.windows] if a.windows else []
    if a.unnamed:
        DISKS["sdd"], DISKS["sde"] = (disk(name, seq, 256, "", "erase_named", ("unknown",), serial="", windows=states) for name, seq, states
                                      in (("sdd", 15, ["unknown"] if a.unnamed == "both" else []), ("sde", 16, ["unknown"])))
    if a.small_disk:
        DISKS["sdf"] = disk("sdf", 17, 60, "Small disk")
    try:
        serve(a.socket, a.ending, a.seconds, slow)
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    sys.exit(main())
