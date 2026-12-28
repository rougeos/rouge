"""The trial's part of os/tests/accounts.py (T1954; README.md)."""
import json
import os

import accounts_lib
from accounts_lib import Box, FG, FG_REPO, last_json, record

HERE = os.path.dirname(os.path.abspath(__file__))


def part_t32():
    accounts_lib.A.size = "4G"  # Wine's files are large
    b = Box("T32")
    b.netdev = ",restrict=on"
    img = os.environ["TRIAL_PAYLOAD"]
    b.extra_args = ["-drive", f"file={img},format=raw,if=none,id=t32,readonly=on", "-device", "virtio-blk-pci,drive=t32,serial=t32"]
    b.boot()
    b.run("mkdir -p /run/t32", check=True)
    b.push(FG, "/run/t32/fg.py")
    b.push(FG_REPO, "/run/t32/flatpak-repo.sh")
    b.push(os.path.join(HERE, "guest.py"), "/run/t32/guest.py")
    b.ag("setup", "u1")
    b.ag("prep", "u1", "in")
    rc, out = b.run("python3 /run/t32/guest.py u1 2>/run/t32/err", timeout=2400)
    try:
        steps = last_json(out)["steps"]
    except (ValueError, KeyError):
        steps = [["the guest's answer", False, out[-3000:] + b.run("tail -c 3000 /run/t32/err", timeout=60)[1]]]
    b.poweroff()
    text = "\n".join(f"{'ok  ' if held else 'NO  '} {name}\n        {json.dumps(saw)}" for name, held, saw in steps)
    record("T32", "A translator for 32-bit programs in the sandbox of the image's Flatpak (a trial)", "every step held", all(s[1] for s in steps), text)
