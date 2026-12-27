#!/usr/bin/env python3
"""A stand-in for the installer's service, for whoever draws the screens: the
same interface (com.rougeos.Installer) on a socket, off the stick. It has
made-up disks, touches none, and needs no rights, on Linux and macOS.

  python3 os/tests/installer-standin.py SOCKET [ENDING] [--seconds N]

ENDING says how the next installations go (installed when none is given):
installed, failed_early (before anything was written), failed_late (after),
room_short, discard_stuck, disk_changed (Start is refused) or stopped. A whole
run takes about 20 seconds, or N. Anyone who can reach the socket is answered;
the real service answers the screens' user alone.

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

ENDINGS = ("installed", "failed_early", "failed_late", "room_short", "discard_stuck", "disk_changed", "stopped")
# (step, its share of the run)
STEPS = (("erasing", 2), ("formatting", 3), ("copying", 9), ("installing", 3), ("verifying", 1), ("finishing", 1))
# Where each failure happens: the last step said before it.
FAILS_IN = {"failed_early": None, "failed_late": "copying", "room_short": "verifying", "discard_stuck": "erasing",
            "stopped": "copying"}

here = os.path.dirname(os.path.abspath(__file__))
files = os.path.join(here, "..", "files", "test-install")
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
    def Restart(self, target):
        with self.working:
            self.idle_only()
            ri.journal(f"would restart into {target}")
            return {}


def pretend(ending, seconds):
    """The run, as the real child tells it: steps, then one result."""
    json.load(sys.stdin)
    events = s.Events(sys.stdout)
    if ending == "failed_early":
        time.sleep(seconds / 20)
    for step, share in STEPS if ending != "failed_early" else ():
        events.step(step)
        time.sleep(seconds * share / sum(n for _, n in STEPS))
        if FAILS_IN.get(ending) == step:
            break
    events.send(result={"failed": ending != "installed", "nothing_written": ending == "failed_early",
                        "stopped": ending == "stopped", "code": ending if ending in ri.TOLD else None})


def serve(path, ending, seconds):
    def describe(at):
        by_number = "by-diskseq" in at
        t = next(d for d in DISKS.values() if at.rsplit("/", 1)[1] == str(d["diskseq"] if by_number else d["name"]))
        # Start looks again, by number.
        return dict(t, serial="ANOTHER") if by_number and ending == "disk_changed" else dict(t)

    ri.describe, ri.verdict, ri.running_disks = describe, verdict, lambda: {"sda"}
    ri.check_image = lambda o, arch: {"self": True, "verity": "0" * 64, "digest": None, "shown": "stand-in"}
    s.disk_names, s.sequence = lambda: sorted(DISKS), lambda name: DISKS[name]["diskseq"]
    s.smallest_disk = lambda: 64 * 10 ** 9
    s.system_for_here = lambda: (None, "ghcr.io/example/stand-in:test")
    s.computer = lambda: {"uefi": True, "memory_bytes": 16 << 30, "secure_boot": "off", "chip": "works",
                          "refusal": None}
    for old in (path, path + ".state"):
        if os.path.exists(old):
            os.unlink(old)
    service = StandIn(path + ".state", child=[sys.executable, os.path.abspath(__file__), path, ending,
                                              "--seconds", str(seconds), "--run"])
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
    p.add_argument("--run", action="store_true", help=argparse.SUPPRESS)
    a = p.parse_args()
    if a.run:
        return pretend(a.ending, a.seconds)
    try:
        serve(a.socket, a.ending, a.seconds)
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    sys.exit(main())
