#!/usr/bin/env python3
"""The decisions of rouge-install (task T214), from facts, with no disk:
os/files/test-install/rouge-install. Run by the lint jobs.

  python3 os/tests/rouge-install-unit.py [SCRIPT]
"""
import importlib.machinery
import importlib.util
import errno
import hashlib
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import types
import contextlib
import io

here = os.path.dirname(os.path.abspath(__file__))
os.environ["ROUGE_LIBRARY"] = os.path.join(here, "..", "files", "update")
path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(here, "..", "files", "test-install", "rouge-install")
loader = importlib.machinery.SourceFileLoader("rouge_install", path)
spec = importlib.util.spec_from_loader("rouge_install", loader)
ri = importlib.util.module_from_spec(spec)
loader.exec_module(ri)

fails = 0


def check(name, cond, got=""):
    global fails
    fails += not cond
    print(f"{'ok  ' if cond else 'FAIL'} {name}{'' if cond else f': {got}'}")


def refused(name, fn, want):
    try:
        got = fn()
    except ri.Refuse as e:
        check(name, want in str(e), f"refused with {e!r}, want {want!r}")
        return
    check(name, False, f"accepted: {got!r}")


GOOD = "ghcr.io/rougeos/rouge-lab:lab"

# -- the signature (task T1546) ------------------------------------------------------
files_ = os.path.join(here, "..", "files")
policy = os.path.join(files_, "image-policy", "policy.json")
with open(os.path.join(files_, "test-install", "installer", "follow"), encoding="utf-8") as f:
    followed = f.read().split()[-1]
repository = followed.rsplit(":", 1)[0]
check("what the stick's installation follows is asked for a signature",
      ri.signature_asked(followed, [policy]) and ri.signature_asked(f"{repository}@sha256:{'a' * 64}", [policy]), followed)
with open(os.path.join(files_, "image-policy", "40-rouge-TEST-dev.yaml"), encoding="utf-8") as f:
    attached = f"  {repository}:\n    use-sigstore-attachments: true\n" in f.read()
check("and its signatures are fetched", attached, repository)
check("another repository is not asked", not ri.signature_asked("ghcr.io/rougeos/rouge-lab:lab", [policy])
      and not ri.signature_asked(f"{repository}-other:latest", [policy]))
check("the first policy file there is decides", ri.signature_asked(followed, ["/nonexistent", policy]))
check("no policy to read asks for none", not ri.signature_asked(followed, ["/nonexistent"]))
with tempfile.TemporaryDirectory() as d:
    wide = os.path.join(d, "policy.json")
    with open(wide, "w") as f:
        f.write('{"default": [{"type": "signedBy"}], "transports": {"docker": '
                '{"h.example/open": [{"type": "insecureAcceptAnything"}]}}}')
    check("the narrowest scope that names it, else the default",
          not ri.signature_asked("h.example/open/a:b", [wide]) and ri.signature_asked("h.example/shut/a", [wide]))

# -- the command line --------------------------------------------------------------
o = ri.parse_args(["--follow", GOOD, "/dev/sdb"])
check("follow and a disk", o["follow"] == GOOD and o["disk"] == "/dev/sdb" and not o["self"])
check("--from-self", ri.parse_args(["--follow", GOOD, "--from-self", "/dev/sdb"])["self"])
check("two key files", ri.parse_args(["--follow", GOOD, "--ssh-key", "a", "--ssh-key", "b", "/dev/sdb"])["keys"] == ["a", "b"])
refused("no --follow", lambda: ri.parse_args(["/dev/sdb"]), "--follow is needed")
refused("no disk", lambda: ri.parse_args(["--follow", GOOD]), "no disk")
refused("two disks", lambda: ri.parse_args(["--follow", GOOD, "/dev/sdb", "/dev/sdc"]), "one disk only")
refused("an option as a value", lambda: ri.parse_args(["--from", "--tls-verify=false", "--follow", GOOD, "/dev/sdb"]), "needs a value")
refused("an option as a key file", lambda: ri.parse_args(["--follow", GOOD, "--ssh-key", "-f", "/dev/sdb"]), "needs a value")
refused("a value missing at the end", lambda: ri.parse_args(["/dev/sdb", "--follow"]), "needs a value")
refused("--follow twice", lambda: ri.parse_args(["--follow", GOOD, "--follow", GOOD, "/dev/sdb"]), "given twice")
refused("--from and --from-self", lambda: ri.parse_args(["--follow", GOOD, "--from", GOOD, "--from-self", "/dev/sdb"]), "exclude")
refused("an unknown option", lambda: ri.parse_args(["--follow", GOOD, "--unattended-erase", "sdb", "/dev/sdb"]), "unknown option")
for bad, why in (("localhost/rouge-test:lab", "not a registry"), ("localhost:5000/rouge:lab", "not a registry another"),
                 ("containers-storage:localhost/x", "not a registry name"), ("docker://ghcr.io/x/y:z", "not a registry name"),
                 ("oci:/tmp/x", "not a registry name"), ("ghcr.io/rougeos/rouge-lab", "no tag"),
                 ("rouge-lab:lab", "not a registry name"), ("ghcr.io/x/y:z --foo", "not a registry name")):
    refused(f"--follow {bad}", lambda bad=bad: ri.parse_args(["--follow", bad, "/dev/sdb"]), why)
    refused(f"--from {bad}", lambda bad=bad: ri.parse_args(["--follow", GOOD, "--from", bad, "/dev/sdb"]), why)
refused("a name with a trailing newline", lambda: ri.check_ref(GOOD + "\n"), "not a registry name")
for good in ("10.0.2.2:5000/rouge-test:follow", "ghcr.io/rougeos/rouge-lab@sha256:" + "a" * 64, "registry.example.org/a/b/c:1.0"):
    check(f"a registry name {good}", ri.check_ref(good) == good)

# -- the keys --------------------------------------------------------------------
K1 = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl"
# A whole RSA public key (made for this file; its private half was never kept).
K2 = ("ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQDDAxtp+LXHfxRv7b2qbczRB/kWHcCEsFC8lqeT1AdxGRmmcnRCWwfwX6knqvAh8ww8U7Lg"
      "Q0YeKX9VFBrfqkhpEnPXyiBXQ+p1eJw8ljWhueKuQ5V0GYFgKd883yhWy3gP/PkwfXlTQunSQabWQmVCERqeLbJYLsZdoHy8UZP4lLthkMn9+JHv"
      "LU/R6eGEA24zqk9nEjkYDlu+MNYgWynITEQhXMRnWO2ym6a7CYgWW7McVBLdPO4xoBFSFxYWJkJhJyFT4Y5/5JOjv+O3kcgp2vn0fIMPANnNs6q"
      "QR4z/73ykbEs/K6VeD68HVMKU2scYW+EdOAnpa5VMMHofu295")
check("keys kept as type and key", ri.parse_keys([("a", f"# mine\n{K1} me@host\n\n")]) == [K1])
check("two files, the first without a final newline", ri.parse_keys([("a", K1), ("b", K2 + "\n")]) == [K1, K2])
refused("a key with options", lambda: ri.parse_keys([("a", f'restrict,from="10.0.0.0/8" {K1}\n')]), "not a public key")
refused("a private key", lambda: ri.parse_keys([("a", "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n")]), "private key")
refused("a file with no key", lambda: ri.parse_keys([("a", "# nothing\n")]), "no public key")
refused("an unknown key type", lambda: ri.parse_keys([("a", "ssh-nonsense AAAAB3NzaC1yc2E\n")]), "not a public key")
refused("a line that is not a key", lambda: ri.parse_keys([("a", "root:x:0:0::/root:/bin/sh\n")]), "not a public key")
refused("a key cut short (its base64 does not decode)", lambda: ri.parse_keys([("a", "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQC7\n")]), "not a public key")
refused("an ed25519 key under the type word ssh-rsa", lambda: ri.parse_keys([("a", "ssh-rsa " + K1.split()[1] + "\n")]), "not a public key")
refused("base64 of nothing like a key", lambda: ri.parse_keys([("a", "ssh-ed25519 AAAA\n")]), "not a public key")
import tempfile
kd = tempfile.mkdtemp(prefix="ri-unit-")
def kf(name, data):
    p = os.path.join(kd, name)
    with open(p, "wb") as f:
        f.write(data)
    return p
check("a key file read whole", ri.read_key_file(kf("good", (K1 + "\n").encode())) == (kf("good", (K1 + "\n").encode()), K1 + "\n"))
refused("a key file over the limit is refused, not cut", lambda: ri.read_key_file(kf("big", b"#" * (ri.KEY_FILE_MAX + 1))), "larger than")
refused("a key file that is not UTF-8", lambda: ri.read_key_file(kf("bad", b"ssh-ed25519 \xff\xfe\n")), "UTF-8")
refused("a key file that is a folder", lambda: ri.read_key_file(kd), "not a regular file")
os.mkfifo(os.path.join(kd, "fifo"))
refused("a key file that is a pipe (never blocks)", lambda: ri.read_key_file(os.path.join(kd, "fifo")), "not a regular file")
refused("a key file that is missing", lambda: ri.read_key_file(os.path.join(kd, "none")), "cannot be read")

# -- the kind of device: sysfs trees shaped as the kernel makes them --------------
# The parts that matter: a disk with a parent device has a `device` link
# (drivers/base/core.c makes it for every device with a parent that is not a
# partition); device mapper, RAID, loop, zram and nbd devices have no parent;
# a stacked device lists what it is made of in `slaves`; a partition has a
# `partition` file. A name alone decides nothing.
SYS = tempfile.mkdtemp(prefix="ri-sys-")


def sysdev(path, name, parent=None, slaves=(), sector=512, partitions=(), extra=()):
    """A block device's sysfs folder at SYS/devices/PATH/NAME."""
    s = os.path.join(SYS, "devices", path, name)
    os.makedirs(os.path.join(s, "queue"))
    os.makedirs(os.path.join(s, "holders"))
    os.makedirs(os.path.join(s, "slaves"))
    for f, v in (("size", "67108864"), ("diskseq", "12"), ("removable", "0"), ("dev", "8:16"),
                 ("queue/logical_block_size", str(sector)), ("queue/physical_block_size", "4096")):
        with open(os.path.join(s, f), "w") as fh:
            fh.write(v + "\n")
    if parent:
        os.symlink(parent, os.path.join(s, "device"))
    for sl in slaves:
        os.symlink(f"../../../../devices/{sl}", os.path.join(s, "slaves", os.path.basename(sl)))
    for d in extra:
        os.makedirs(os.path.join(s, d), exist_ok=True)
    for n, pn in enumerate(partitions, 1):
        os.makedirs(os.path.join(s, pn, "holders"))
        with open(os.path.join(s, pn, "partition"), "w") as fh:
            fh.write(f"{n}\n")
    return s


SATA = "pci0000:00/0000:00:1f.2/ata1/host0/target0:0:0/0:0:0:0/block"
trees = {
    "sdb": sysdev(SATA, "sdb", parent="../../../0:0:0:0", partitions=["sdb1", "sdb2"]),
    "nvme0n1": sysdev("pci0000:00/0000:00:04.0/nvme/nvme0", "nvme0n1", parent="../../nvme0", partitions=["nvme0n1p1"]),
    # A namespace under native NVMe multipath: its parent is the subsystem.
    "nvme1n1": sysdev("virtual/nvme-subsystem/nvme-subsys1", "nvme1n1", parent="../../nvme-subsys1"),
    "vdb": sysdev("pci0000:00/0000:00:05.0/virtio3/block", "vdb", parent="../../../virtio3"),
    "mmcblk0": sysdev("platform/fe320000.mmc/mmc_host/mmc0/mmc0:0001/block", "mmcblk0", parent="../../../mmc0:0001",
                      partitions=["mmcblk0p1"]),
    "4kn": sysdev(SATA.replace("0:0:0:0", "1:0:0:0"), "sdc", parent="../../../1:0:0:0", sector=4096),
    "520": sysdev(SATA.replace("0:0:0:0", "2:0:0:0"), "sdd", parent="../../../2:0:0:0", sector=520),
}
refuse_trees = {
    "dm-0": (sysdev("virtual/block", "dm-0", slaves=[f"{SATA}/sdb/sdb2"], extra=["dm"]), "device-mapper"),
    "md127": (sysdev("virtual/block", "md127", slaves=[f"{SATA}/sdb/sdb1"], extra=["md"]), "software RAID"),
    "loop0": (sysdev("virtual/block", "loop0", extra=["loop"]), "loop device"),
    "zram0": (sysdev("virtual/block", "zram0"), "compressed memory"),
    "nbd0": (sysdev("virtual/block", "nbd0"), "network block device"),
    "sr0": (sysdev("pci0000:00/0000:00:1f.2/ata2/host1/target1:0:0/1:0:0:0/block", "sr0", parent="../../../1:0:0:0"),
            "optical"),
    "mmcblk0boot0": (sysdev("platform/fe320000.mmc/mmc_host/mmc0/mmc0:0001/block", "mmcblk0boot0",
                            parent="../../../mmc0:0001"), "eMMC boot"),
    "mmcblk0rpmb": (sysdev("platform/fe320000.mmc/mmc_host/mmc0/mmc0:0001/block", "mmcblk0rpmb",
                           parent="../../../mmc0:0001"), "eMMC boot"),
    # Names of a known kind, built wrongly: no parent device, or made of others.
    "sdz without a device": (sysdev("virtual/block", "sdz"), "no parent device"),
    "vdz over another disk": (sysdev("pci0000:00/0000:00:06.0/virtio4/block", "vdz", parent="../../../virtio4",
                                     slaves=[f"{SATA}/sdb"]), "made of"),
    "xvda (a name of no known kind)": (sysdev("vbd-51712/block", "xvda", parent="../../../vbd-51712"), "not a kind of disk"),
    "a partition": (os.path.join(trees["sdb"], "sdb1"), "partition"),
}


def disk(s, **kw):
    """The facts of the tree at s, with the rest of a free disk."""
    t = ri.block_facts(s)
    t.update({"diskseq": 12, "size": 32 << 30, "holders": set(), "mounted": set(), "swap": set(), "btrfs_members": set(),
              "loop_backing": set(), "signatures": {t["name"]: ["gpt"]}, "btrfs_devices": {},
              "exclusive": {t["name"]: True}})
    t.update(kw)
    return t


RUN = {"sda"}
for name in ("sdb", "nvme0n1", "nvme1n1", "vdb", "mmcblk0", "4kn"):
    ok, why = ri.check_target(disk(trees[name]), RUN)
    check(f"a plain disk may be erased: {name}", ok, why)
for name, (s, want) in refuse_trees.items():
    ok, why = ri.check_target(disk(s), RUN)
    check(f"refused, not a plain disk: {name}", not ok and want in why, why)
ok, why = ri.check_target(disk(trees["520"]), RUN)
check("refused: logical sectors of another size than 512 or 4096 bytes", not ok and "520-byte" in why, why)
ok, why = ri.check_target(disk(trees["sdb"], sector=None), RUN)
check("refused: the sector size cannot be read", not ok and "sector" in why, why)

SDB = trees["sdb"]
# The command's own way to the refusal, with no size of swap asked for: the
# kind of the target is told, though nothing else can be asked of it. (The
# facts are what describe returns for these: it ends at the kind.)
kept = ri.describe, ri.running_disks, ri.check_image, ri.memory_bytes
ri.running_disks, ri.check_image, ri.memory_bytes = lambda: {"sda"}, lambda o, arch: {}, lambda: 16 << 30
for what, s_, want in (("a partition", refuse_trees["a partition"][0], "is a partition"),
                       ("a loop device", refuse_trees["loop0"][0], "is a loop device"),
                       ("a device-mapper device", refuse_trees["dm-0"][0], "is a device-mapper device")):
    ri.describe = lambda path, s_=s_: ri.block_facts(s_)
    try:
        ri.plan_for({"disk": "/dev/x", "swap": None}, "x86_64")
        why = "allowed"
    except Exception as e:  # noqa: BLE001
        why = ri.why_refused(e, "/dev/x")[0]
    check(f"the command says why it refuses {what}", want in why, why)
ri.describe, ri.running_disks, ri.check_image, ri.memory_bytes = kept
# A tool that does not answer while the disk is described ends in no facts,
# not in a failure that would hide the reason.
kept_sh = ri.sh


def hangs(*a, **k):
    raise ri.ToolHung("sfdisk did not answer")


ri.sh = hangs
check("a table that sfdisk does not answer about is one that cannot be read", ri.read_table("/dev/x") is None)
ri.sh = kept_sh
check("exactly 24 GiB may be erased", ri.check_target(disk(SDB, size=24 << 30), RUN)[0])
for name, t, running, want in (
        ("the running disk unknown: refused", disk(SDB), set(), "cannot be told"),
        ("the disk the system runs from", disk(SDB), {"sdb"}, "runs from"),
        ("no sequence number", disk(SDB, diskseq=None), RUN, "sequence"),
        ("one byte under 24 GiB", disk(SDB, size=(24 << 30) - 1), RUN, "24 GiB"),
        ("a retail 24 GB disk", disk(SDB, size=24_000_000_000), RUN, "24 GiB"),
        ("held by device mapper", disk(SDB, holders={"dm-0"}), RUN, "in use by dm-0"),
        ("mounted", disk(SDB, mounted={"sdb1 on /mnt"}), RUN, "mounted"),
        ("swap", disk(SDB, swap={"/dev/sdb2"}), RUN, "swap"),
        ("a device of a mounted btrfs", disk(SDB, btrfs_members={"sdb2 (btrfs x)"}), RUN, "mounted btrfs"),
        ("backing a loop device", disk(SDB, loop_backing={"loop3"}), RUN, "loop"),
        ("signatures nothing can read", disk(SDB, signatures={"sdb": ["gpt"], "sdb1": None}), RUN, "cannot be read: check"),
        ("the disk's own signatures, when nothing can read them", disk(SDB, signatures={"sdb": None}), RUN, "cannot be read: check"),
        ("an LVM physical volume", disk(SDB, signatures={"sdb": ["gpt"], "sdb1": ["LVM2_member"]}), RUN, "LVM"),
        ("a RAID member", disk(SDB, signatures={"sdb": ["linux_raid_member"]}), RUN, "RAID"),
        ("a LUKS volume", disk(SDB, signatures={"sdb1": ["crypto_LUKS"]}), RUN, "LUKS"),
        ("any *_member type", disk(SDB, signatures={"sdb1": ["adaptec_raid_member"]}), RUN, "member of a storage set"),
        ("a btrfs of two devices", disk(SDB, btrfs_devices={"sdb1": 2}), RUN, "2 devices"),
        ("a btrfs that cannot be read", disk(SDB, btrfs_devices={"sdb1": None}), RUN, "cannot be read"),
        ("a partition held exclusively", disk(SDB, exclusive={"sdb": True, "sdb1": "Device or resource busy"}), RUN, "exclusively"),
        ("the disk held exclusively", disk(SDB, exclusive={"sdb": "Device or resource busy"}), RUN, "exclusively"),
        ("a node that is not the kernel's device", disk(SDB, exclusive={"sdb": "/dev/sdb is not the kernel's device 8:16"}), RUN,
         "exclusively")):
    ok, why = ri.check_target(t, running)
    check(f"refused: {name}", not ok and want in why, why)

# -- a disk whose installation was cut -------------------------------------------
def cut_table(**over):
    """The partitions and types an unfinished installation of ours has."""
    parts = {"sdb1": {"number": 1, "label": "EFI-SYSTEM"}, "sdb2": {"number": 2, "label": ri.UNFINISHED}}
    return {"partitions": over.get("parts", parts), "types": over.get("types", {1: ri.ESP_TYPE, 2: ri.UNFINISHED_TYPE})}


CUT = cut_table()
check("an installation that did not finish is told", ri.unfinished(disk(SDB, **CUT)))
swapped = cut_table(parts={**CUT["partitions"], "sdb3": {"number": 3, "label": "swap"}},
                    types={**CUT["types"], 3: ri.SWAP_TYPE})
check("with its swap too", ri.unfinished(disk(SDB, **swapped)))
check("a finished one is not", not ri.unfinished(disk(SDB, **cut_table(
    parts={**CUT["partitions"], "sdb2": {"number": 2, "label": "root"}}, types={**CUT["types"], 2: ri.ROOT_TYPES["x86_64"]}))))
for what, over in (("one partition of that name alone", {"parts": {"sdb2": {"number": 2, "label": ri.UNFINISHED}},
                                                        "types": {2: ri.UNFINISHED_TYPE}}),
                   ("the name with another type", {"types": {1: ri.ESP_TYPE, 2: ri.ROOT_TYPES["x86_64"]}}),
                   ("a table that cannot be read", {"types": None}),
                   ("a further partition", {"parts": {**CUT["partitions"], "sdb3": {"number": 3, "label": "data"}},
                                            "types": {**CUT["types"], 3: ri.UNFINISHED_TYPE}})):
    check(f"a stranger's disk is not taken for ours: {what}", not ri.unfinished(disk(SDB, **cut_table(**over))))
ok, why = ri.check_target(disk(SDB, btrfs_devices={"sdb2": None}, **CUT), RUN)
check("half a btrfs on it may be erased", ok, why)
ok, why = ri.check_target(disk(SDB, signatures={"sdb1": ["linux_raid_member"]}, **CUT), RUN)
check("and what it had not erased yet", ok, why)

# -- the whole description taken again after the confirmation ---------------------
D = disk(SDB, devnum=2064, serial="S1", wwn="0x5", model="M", links=["/dev/disk/by-id/ata-M_S1"], transport="ata",
         partitions={"sdb1": {"number": 1, "start": 2048, "size": 4096, "devnum": 2065, "parent": "sdb"}},
         signatures={"sdb": ["gpt"], "sdb1": ["vfat"]}, exclusive={"sdb": True, "sdb1": True}, path="/dev/sdb")
check("the same description (the path it was named by aside)", ri.same_description(D, dict(D, path="/dev/disk/by-diskseq/12"))[0])
for k, v in (("serial", "S2"), ("signatures", {"sdb": ["gpt"], "sdb1": ["ext4"]}), ("holders", {"dm-1"}),
             ("loop_backing", {"loop0"}), ("btrfs_members", {"sdb1 (btrfs x)"}), ("swap", {"/dev/sdb1"}),
             ("mounted", {"sdb1 on /x"}), ("exclusive", {"sdb": True, "sdb1": "busy"}), ("btrfs_devices", {"sdb1": 1}),
             ("partitions", {"sdb1": {"number": 1, "start": 2048, "size": 8192, "devnum": 2065, "parent": "sdb"}}),
             ("diskseq", 13), ("size", 64 << 30), ("model", "N"), ("links", [])):
    ok, why = ri.same_description(D, dict(D, **{k: v}))
    check(f"a different description refuses: {k}", not ok and k in why, why)
check("a description that could not be taken refuses", not ri.same_description(D, None)[0])

# -- the tools, by absolute path -----------------------------------------------------
tb = tempfile.mkdtemp(prefix="ri-bin-")
for n in ("wipefs", "sfdisk"):
    with open(os.path.join(tb, n), "w") as f:
        f.write("#!/bin/sh\n")
    os.chmod(os.path.join(tb, n), 0o755)
check("tools resolved to absolute paths", ri.resolve_tools(["wipefs", "sfdisk"], tb) ==
      {"wipefs": os.path.join(tb, "wipefs"), "sfdisk": os.path.join(tb, "sfdisk")})
refused("a missing tool refuses before anything is written", lambda: ri.resolve_tools(["wipefs", "mkfs.btrfs"], tb), "mkfs.btrfs")
check("the environment of a child: fixed, nothing inherited", ri.child_env() == {"PATH": ri.SAFE_PATH, "LANG": "C.UTF-8"})
check("the environment with a temporary folder and a proxy",
      ri.child_env(tmp="/t", proxy="http://p:3128") == {"PATH": ri.SAFE_PATH, "LANG": "C.UTF-8", "TMPDIR": "/t",
                                                         "HTTPS_PROXY": "http://p:3128", "HTTP_PROXY": "http://p:3128",
                                                         "https_proxy": "http://p:3128", "http_proxy": "http://p:3128"})
check("--proxy", ri.parse_args(["--follow", GOOD, "--proxy", "http://proxy.example:3128", "/dev/sdb"])["proxy"] == "http://proxy.example:3128")
refused("--proxy that is not a proxy address", lambda: ri.parse_args(["--follow", GOOD, "--proxy", "file:///etc/x", "/dev/sdb"]), "--proxy")

# -- the image: the one confirmed is the one installed --------------------------------
import hashlib
import json as _json
single = _json.dumps({"schemaVersion": 2, "mediaType": "application/vnd.oci.image.manifest.v1+json",
                      "config": {"digest": "sha256:" + "c" * 64}, "layers": []}).encode()
check("a single manifest: its own digest", ri.instance_digest(single, "x86_64") == "sha256:" + hashlib.sha256(single).hexdigest())
index = _json.dumps({"schemaVersion": 2, "mediaType": "application/vnd.oci.image.index.v1+json", "manifests": [
    {"digest": "sha256:" + "1" * 64, "platform": {"os": "linux", "architecture": "arm64"}},
    {"digest": "sha256:" + "2" * 64, "platform": {"os": "linux", "architecture": "amd64"}}]}).encode()
check("an index: the entry for this machine", ri.instance_digest(index, "x86_64") == "sha256:" + "2" * 64)
check("an index: the entry for aarch64", ri.instance_digest(index, "aarch64") == "sha256:" + "1" * 64)
refused("an index with no entry for this machine", lambda: ri.instance_digest(index.replace(b"amd64", b"s390x"), "x86_64"),
        "no image for")
refused("not a manifest", lambda: ri.instance_digest(b"<html>", "x86_64"), "manifest")
check("by digest", ri.by_digest("ghcr.io/rougeos/rouge-lab:lab", "sha256:" + "a" * 64) == "ghcr.io/rougeos/rouge-lab@sha256:" + "a" * 64)
check("by digest, from a name with both", ri.by_digest("h.io:5000/a/b:t@sha256:" + "b" * 64, "sha256:" + "a" * 64)
      == "h.io:5000/a/b@sha256:" + "a" * 64)
DIG = "sha256:" + "d" * 64
GOOD_IMG = {"Digest": DIG, "Architecture": "amd64", "Labels": {"containers.bootc": "1"}}
check("a bootc image for this machine", ri.check_image_info(GOOD_IMG, DIG, "x86_64")[0])
for name, info, want in (
        ("another digest", dict(GOOD_IMG, Digest="sha256:" + "e" * 64), "digest"),
        ("another architecture", dict(GOOD_IMG, Architecture="arm64"), "arm64"),
        ("an ordinary container image (no bootc label)", dict(GOOD_IMG, Labels={"a": "b"}), "not a bootc image"),
        ("no labels at all", dict(GOOD_IMG, Labels=None), "not a bootc image"),
        ("no digest", dict(GOOD_IMG, Digest=None), "digest")):
    ok, why = ri.check_image_info(info, DIG, "x86_64")
    check(f"refused image: {name}", not ok and want in why, why)

# -- the same disk ------------------------------------------------------------------
A = {"diskseq": 12, "devnum": 2064, "size": 32 << 30, "serial": "S1", "wwn": "0x5", "name": "sdb"}
check("the same disk", ri.same_disk(A, dict(A))[0])
for k, v, name in (("diskseq", 13, "re-plugged: a new sequence number"), ("devnum", 2080, "another device number"),
                   ("serial", "S2", "another serial"), ("size", 16 << 30, "another size"), ("wwn", "0x6", "another WWN"),
                   ("name", "sdc", "another kernel name")):
    check(f"not the same disk: {name}", not ri.same_disk(A, dict(A, **{k: v}))[0])
check("not the same disk: gone", not ri.same_disk(A, None)[0])

# -- the new partitions -----------------------------------------------------------
plan = ri.plan_table("x86_64", root_name="root")
check("a new table names its root unfinished", ri.plan_table("x86_64")[1][2] == "rouge-incomplete")
check("no swap by default", len(plan) == 2)
table = {"label": "gpt", "sectorsize": 512, "lastlba": 67108830, "partitions": [
    {"node": "/dev/sdb1", "start": 2048, "size": 2097152, "type": ri.ESP_TYPE, "name": "EFI-SYSTEM"},
    {"node": "/dev/sdb2", "start": 2099200, "size": 65007616, "type": ri.ROOT_TYPES["x86_64"], "name": "root"}]}
kernel = {1: {"number": 1, "start": 2048, "size": 2097152, "parent": "sdb"},
          2: {"number": 2, "start": 2099200, "size": 65007616, "parent": "sdb"}}
check("the partitions written", ri.check_new_table(plan, table, kernel, "sdb")[0])
import copy
for name, mut in (
        ("an MBR table", lambda t, k: t.update(label="dos")),
        ("a third partition", lambda t, k: t["partitions"].append(dict(t["partitions"][1], start=99999999))),
        ("the kernel sees one partition", lambda t, k: k.pop(2)),
        ("a partition of another disk", lambda t, k: k[2].update(parent="sdc")),
        ("the kernel's start differs", lambda t, k: k[2].update(start=4096)),
        ("the kernel's size differs", lambda t, k: k[1].update(size=1)),
        ("the root's type differs", lambda t, k: t["partitions"][1].update(type=ri.ROOT_TYPES["aarch64"])),
        ("the ESP's size differs", lambda t, k: t["partitions"][0].update(size=1024)),
        ("the root ends before the disk's end", lambda t, k: (t["partitions"][1].update(size=65007615), k[2].update(size=65007615))),
        ("no last usable sector given", lambda t, k: t.pop("lastlba")),
        ("the names swapped", lambda t, k: (t["partitions"][0].update(name="root"), t["partitions"][1].update(name="EFI-SYSTEM")))):
    t2, k2 = copy.deepcopy(table), copy.deepcopy(kernel)
    mut(t2, k2)
    ok, why = ri.check_new_table(plan, t2, k2, "sdb")
    check(f"not the partitions written: {name}", not ok, why)

# -- with swap, last ------------------------------------------------------------
GIB = 1 << 30
splan = ri.plan_table("x86_64", 2 * GIB)
check("swap is the third and last, of its own type", [p[2] for p in splan] == ["EFI-SYSTEM", "rouge-incomplete", "swap"]
      and splan[2][1] == ri.SWAP_TYPE and ri.SWAP_TYPE != "0657FD6D-A4AB-43C4-84E5-0933C84B4F4F", splan)
script = ri.table_script(splan, 32 * GIB, 512)
rows = [dict(kv.strip().split("=") for kv in l.split(",")) for l in script.splitlines()[1:]]
end = ri.root_end({"lastlba": 32 * GIB // 512 - 34, "sectorsize": 512})
check("the script's partitions follow one another and end where the disk does",
      int(rows[0]["start"]) + int(rows[0]["size"]) == int(rows[1]["start"])
      and int(rows[1]["start"]) + int(rows[1]["size"]) == int(rows[2]["start"])
      and int(rows[2]["start"]) + int(rows[2]["size"]) - 1 == end and int(rows[2]["size"]) == 2 * GIB // 512, script)
root = dict(kv.strip().split("=") for kv in ri.table_script(ri.plan_table("x86_64"), 32 * GIB, 512).splitlines()[2].split(","))
check("without swap too every start and size is said",
      root["start"] == str(2048 + ri.ESP_BYTES // 512) and int(root["start"]) + int(root["size"]) - 1 == end, root)
# The same on a disk with 4096-byte sectors, whose last usable sector sfdisk
# gave as 6815738 for 6815744 sectors (26 GiB, on a loop device).
rows4 = [dict(kv.strip().split("=") for kv in l.split(",")) for l in ri.table_script(splan, 26 * GIB, 4096).splitlines()[1:]]
table4 = {"label": "gpt", "sectorsize": 4096, "lastlba": 6815738, "partitions": [
    {"start": int(r["start"]), "size": int(r["size"]), "type": r["type"], "name": r["name"]} for r in rows4]}
kernel4 = {n: {"number": n, "start": p["start"] * 8, "size": p["size"] * 8, "parent": "sdc"}
           for n, p in enumerate(table4["partitions"], 1)}
ok, why = ri.check_new_table(splan, table4, kernel4, "sdc")
check("4096-byte sectors: the script's partitions are the ones expected, the first at 1 MiB",
      ok and rows4[0]["start"] == "256" and rows4[0]["size"] == "262144", (why, rows4))
check("an unfinished root has a type no system takes for its root", ri.plan_table("x86_64")[1][1] == ri.UNFINISHED_TYPE
      and ri.UNFINISHED_TYPE not in ri.ROOT_TYPES.values() and ri.plan_table("aarch64", root_name="root")[1][1]
      == ri.ROOT_TYPES["aarch64"])
DUMP = ('label: gpt\ndevice: /dev/sdb\n\n'
        f'/dev/sdb1 : start= 2048, size= 2097152, type={ri.ESP_TYPE}, uuid=A, name="EFI-SYSTEM"\n'
        f'/dev/sdb2 : start= 2099200, size= 100, type={ri.UNFINISHED_TYPE}, uuid=B, name="rouge-incomplete"\n')
whole = ri.finished_script(DUMP, "x86_64")
check("the last write gives the root its type and name together, and changes nothing else",
      whole == DUMP.replace(ri.UNFINISHED_TYPE, ri.ROOT_TYPES["x86_64"]).replace('"rouge-incomplete"', '"root"'), whole)
for what, dump in (("no unfinished root", whole), ("two of them", DUMP + DUMP.splitlines()[-1] + "\n")):
    try:
        ri.finished_script(dump, "x86_64")
        kept = False
    except ri.ToolFailed:
        kept = True
    check(f"a dump that is not the one written is not written back: {what}", kept)
stable = {"label": "gpt", "sectorsize": 512, "lastlba": 32 * GIB // 512 - 34, "partitions": [
    {"start": int(r["start"]), "size": int(r["size"]), "type": r["type"], "name": r["name"]} for r in rows]}
skernel = {n: {"number": n, "start": p["start"], "size": p["size"], "parent": "sdb"} for n, p in enumerate(stable["partitions"], 1)}
ok, why = ri.check_new_table(splan, stable, skernel, "sdb")
check("the partitions written, with swap", ok, why)
for name, mut in (("swap ends before the disk's end", lambda t, k: (t["partitions"][2].update(size=t["partitions"][2]["size"] - 2048),
                                                                   k[3].update(size=k[3]["size"] - 2048))),
                  ("a gap between root and swap", lambda t, k: (t["partitions"][1].update(size=t["partitions"][1]["size"] - 2048),
                                                                k[2].update(size=k[2]["size"] - 2048)))):
    t2, k2 = copy.deepcopy(stable), copy.deepcopy(skernel)
    mut(t2, k2)
    ok, why = ri.check_new_table(splan, t2, k2, "sdb")
    check(f"not the partitions written: {name}", not ok, why)
ok, why = ri.check_target(disk(SDB, size=24 * GIB), RUN, 2 * GIB)
check("swap raises the smallest disk", not ok and "2 GiB of swap" in why, why)
check("--swap in bytes", ri.parse_args(["--follow", GOOD, "--swap", "16", "/dev/sdb"])["swap"] == 16 * GIB)
check("no --swap leaves the size to the disk and the memory", ri.parse_args(["--follow", GOOD, "/dev/sdb"])["swap"] is None)
# MemTotal as computers report it: a little under what is installed.
for memory, want in ((4, 8), (7.6, 8), (8, 8), (11.4, 12), (15.4, 16), (16, 16), (31.3, 32), (32, 32), (62.8, 32)):
    got = ri.swap_for(int(memory * GIB), 512 * 10 ** 9)
    check(f"swap for {memory} GiB of memory", got == want * GIB, got / GIB)
check("memory a byte over a whole number goes up", ri.swap_for(16 * GIB + 1, 512 * 10 ** 9) == 17 * GIB)
check("none on a disk just under the limit", ri.swap_for(16 * GIB, 120 * 10 ** 9 - 512) == 0)
check("some on a disk at the limit", ri.swap_for(16 * GIB, 120 * 10 ** 9) == 16 * GIB)
check("and on one sold as 128 GB", ri.swap_for(64 * GIB, 128_035_676_160) == 32 * GIB)
check("none on a 64 GB disk", ri.swap_for(64 * GIB, 64 * 10 ** 9) == 0)
# With today's sizes every disk past the limit holds both; were the system's
# smallest size to grow, the swap gives way.
# The size the screens ask for (task T1759), as disks are sold.
GB = 10 ** 9
for what, size, sold, ok, told_ in (
        ("a 60 GB disk where 64 GB is asked for", 60_022_480_896, 64 * GB, False, 64 * GB),
        ("flash sold as 64 GB", 62 * GB, 64 * GB, True, None), ("5 % less", 60_800_000_000, 64 * GB, True, None),
        ("a sector under 5 % less", 60_800_000_000 - 512, 64 * GB, False, 64 * GB),
        ("a 64 GB disk", 64_023_257_088, 64 * GB, True, None),
        ("24 GiB on the TEST image", 24 * GIB, 24 * GIB, True, None),
        ("a sector under 24 GiB there: no 5 % off the engine's own", 24 * GIB - 512, 24 * GIB, False, 24 * GIB),
        ("a file that says less than the engine", 20 * GB, 10 * GB, False, 24 * GIB)):
    got, why = ri.check_target(disk(SDB, size=size), RUN, sold=sold)
    check(f"the smallest disk: {what}", got == ok and (ok or why.names == {"needed_bytes": str(told_), "size_bytes": str(size)}), why)
check("and in words", "at least 64 GB," in ri.check_target(disk(SDB, size=60 * GB), RUN, sold=64 * GB)[1])
kept_min, ri.MIN_BYTES = ri.MIN_BYTES, 100 * GIB
check("a disk that cannot hold both gets no swap", ri.swap_for(32 * GIB, 128 * 10 ** 9) == 0
      and ri.check_target(disk(SDB, size=128 * 10 ** 9), RUN, ri.swap_for(32 * GIB, 128 * 10 ** 9))[0])
ri.MIN_BYTES = kept_min
for bad in ("0", "1.5", "129", "8G"):
    refused(f"--swap {bad}", lambda bad=bad: ri.parse_args(["--follow", GOOD, "--swap", bad, "/dev/sdb"]), "--swap takes")
check("--without-chip", ri.parse_args(["--follow", GOOD, "--without-chip", "/dev/sdb"])["without_chip"])

# -- the security chip: the keeper's answer decides, then its derive, twice ------
chip = tempfile.mkdtemp(prefix="ri-chip-")


def fake(name, body):
    p = os.path.join(chip, name)
    with open(p, "w") as f:
        f.write("#!/bin/sh\n" + body)
    os.chmod(p, 0o755)
    return p


# The rule for a variant's keeper is machine-secret's own (its tests are in
# test_machine_secret.py): an image without one has none.
ri.MACHINE_SECRET = os.path.join(files_, "machine-area", "machine-secret")
check("no variant, no keeper of its own", ri.variant_keeper() is None)
kept_rule = ri.variant_keeper
ri.variant_keeper = lambda: None
ri.AREA_LOCK = os.path.join(chip, "lock")
ASKED = os.path.join(chip, "asked")
KEY32 = "k" * 32


def keeper(probe="echo tpm2", derive=f"printf %s {KEY32}"):
    return f'case "$1" in\nprobe) {probe} ;;\nderive) printf "%s\\n" "$2" >> {ASKED}; {derive} ;;\nesac\n'


def chip_case(name, body, without, want):
    ri.TOOL["keeper"] = fake("keeper", body)
    if os.path.exists(ASKED):
        os.unlink(ASKED)
    detail = ""
    try:
        ri.check_chip(without)
        got = None
    except ri.Refuse as e:
        got, detail = str(e), e.detail or ""
    check(name, got == want, got)
    check(f"{name}: what the keeper printed is not in the detail", "kkkk" not in detail, detail)
    return open(ASKED).read().splitlines() if os.path.exists(ASKED) else []


labels = chip_case("a chip the keeper gets a key from", keeper(), False, None)
check("derived twice with one label", len(labels) == 2 and labels[0] == labels[1], labels)
check("a label of the check's own", bool(labels) and "never a key" in labels[0]
      and not labels[0].startswith("rouge machine-area"), labels)
check("another label each run", chip_case("again", keeper(), False, None)[:1] != labels[:1])
chip_case("no chip: refused", keeper("exit 1"), False, ri.NO_CHIP)
chip_case("no chip, --without-chip: goes on", keeper("exit 1"), True, None)
chip_case("a chip that does not answer", keeper("exit 2"), False, ri.BAD_CHIP)
chip_case("a chip that does not answer, --without-chip: still refused", keeper("exit 2"), True, ri.BAD_CHIP)
chip_case("a chip that will not make a key", keeper(derive="echo 'the owner password is wrong' >&2; exit 1"),
          False, ri.BAD_CHIP)
chip_case("a derive that fails after printing", keeper(derive=f"printf %s {KEY32}; exit 1"), False, ri.BAD_CHIP)
chip_case("an answer that is short", keeper(derive="printf kkkkkkkk"), False, ri.BAD_CHIP)
chip_case("two answers that differ", keeper(derive=f"printf '%032d' $(/usr/bin/wc -l < {ASKED})"), False, ri.BAD_CHIP)
# A hardware variant's own keeper: asked first, with its folder, and only its
# "not on this computer" leads on to the TPM's.
def own_case(name, own, tpm, want, without=False):
    state = os.path.join(chip, "state")
    ri.variant_keeper = lambda: (fake("own", f'[ "$ROUGE_KEEPER_STATE" = {state} ] || exit 9\n' + own), state)
    return chip_case(name, tpm, without, want)


none_asked = "exit 7\n"
labels = own_case("a variant's keeper that works: the TPM is not asked", keeper(), none_asked, None)
check("it derives twice with one label of the check's own", len(labels) == 2 and labels[0] == labels[1]
      and "never a key" in labels[0], labels)
own_case("a variant's keeper that is broken: the TPM is not asked", keeper("exit 2"), keeper(), ri.BAD_KEEPER)
own_case("nor with --without-chip", keeper("exit 2"), keeper(), ri.BAD_KEEPER, without=True)
own_case("a variant's keeper that gives no key", keeper(derive="exit 1"), keeper(), ri.BAD_KEEPER)
own_case("neither is there", keeper("exit 1"), keeper("exit 1"), ri.NO_CHIP)
labels = own_case("a variant's keeper not on this computer: the TPM is asked", keeper("exit 1"),
                  'test -z "$ROUGE_KEEPER_STATE" || exit 9\n' + keeper(), None)
check("and it is the TPM's that derives", len(labels) == 2, labels)
ri.variant_keeper = lambda: None
import fcntl
import threading
ri.TOOL["keeper"] = fake("keeper", keeper())
os.unlink(ASKED)
held = os.open(ri.AREA_LOCK, os.O_WRONLY | os.O_CREAT, 0o600)
fcntl.flock(held, fcntl.LOCK_EX)
try:
    TOOL_ = dict(ri.TOOL)
    kept_own, ri.variant_keeper = ri.variant_keeper, lambda: None
    kept_sh, ri.sh = ri.sh, lambda *a, **kw: ri.Ran(2, "", "")
    said = []
    for beside, windows in ((False, False), (True, False), (False, True), (True, True)):
        try:
            ri.check_chip(False, beside, windows)
        except ri.Refuse as e:
            said.append(str(e))
finally:
    ri.sh, ri.variant_keeper = kept_sh, kept_own
check("beside another system, clearing the chip is not advised without its price",
      said[0] == ri.BAD_CHIP and said[1].startswith(ri.BAD_CHIP) and "recovery key first" in said[1], said)
check("with a drive that Windows encrypted, clearing the chip is never advised",
      said[2] == said[3] == ri.CHIP_OF_WINDOWS and "Do not clear it" in said[2] and "clear it in" not in said[2], said)
waiting = threading.Thread(target=ri.check_chip, args=(False,))
waiting.start()
waiting.join(1.5)
check("nothing is derived while the machine area's lock is held", waiting.is_alive() and not os.path.exists(ASKED))
os.close(held)
waiting.join(30)
check("and it is once the lock is free", not waiting.is_alive() and os.path.exists(ASKED))
# A variant's keeper that is half made is refused, never passed over; a whole
# one is found, with its folder made (on the stick nothing of its path is there).
half = os.path.join(chip, "variants", "somemac")
os.makedirs(half)
with open(os.path.join(half, "machine-secret"), "w") as f:
    f.write("#!/bin/sh\n")
os.chmod(f"{half}/machine-secret", 0o755)
with open(ri.MACHINE_SECRET) as f:
    rule = f.read()
for was, now in (('VARIANTS_EXEC = "/usr/libexec/rouge/variants"', f'VARIANTS_EXEC = "{chip}/variants"'),
                 ('VARIANTS_CONF = "/usr/lib/rouge/variants"', f'VARIANTS_CONF = "{chip}/variants"'),
                 ('STATE_ROOT = "/var/lib/rouge/machine/keeper"', f'STATE_ROOT = "{chip}/area/machine/keeper"'),
                 ("st.st_uid != 0", f"st.st_uid != {os.getuid()}")):
    assert was in rule, was
    rule = rule.replace(was, now)
ri.MACHINE_SECRET = os.path.join(chip, "machine-secret")
with open(ri.MACHINE_SECRET, "w") as f:
    f.write(rule)
refused("a variant's keeper that nothing names", kept_rule, ri.BAD_KEEPER)
with open(f"{half}/machine-secret.conf", "w") as f:
    f.write(f"{half}/machine-secret\n")
found = kept_rule()
check("a variant's keeper that is whole is found, with a folder of its own",
      found == (f"{half}/machine-secret", f"{chip}/area/machine/keeper/somemac") and os.path.isdir(found[1]), found)

# -- signatures blkid does not name ---------------------------------------------
def signed(blkid, wipefs):
    ri.TOOL.update({"blkid": fake("blkid", blkid), "wipefs": fake("wipefs", wipefs)})
    return ri.signatures("/dev/x")


TWO = """echo '{"signatures": [{"type": "vfat"}, {"type": "linux_raid_member"}, {"type": "vfat"}]}'\n"""
for name, rc in (("nothing named (util-linux 2.42 on contradicting signatures)", 2), ("an ambiguous result", 8)):
    got = signed(f"exit {rc}\n", TWO)
    check(f"{name}: every signature wipefs finds", got == ["linux_raid_member", "vfat"], got)
got = signed("echo PART_ENTRY_SCHEME=gpt\n", "exit 0\n")
check("a blank partition: none", got == [], got)
got = signed("echo TYPE=ext4\n", "exit 1\n")
check("what blkid names is taken", got == ["ext4"], got)
got = signed("exit 4\n", "exit 1\n")
check("neither can read it", got is None, got)

# -- text from the disk -------------------------------------------------------------
check("bidi and control characters are not shown", ri.printable("disk\u202eevil\x1b[2J") == "disk?evil?[2J")

# -- a terminal that is gone (an SSH connection dropped mid-install) --------------
import errno
import io


class GoneTerminal(io.TextIOBase):
    def write(self, s):
        raise OSError(errno.EIO, "Input/output error")

    def flush(self):
        raise OSError(errno.EIO, "Input/output error")

    def close(self):
        pass


saved = sys.stderr, sys.stdout
sys.stderr = sys.stdout = GoneTerminal()
raised = []
for name, fn in (("say()", lambda: ri.say("still installing")),
                 ("the held-signal note", lambda: (ri.SIGNALS.update(hold=True, held=[]), ri.on_signal(1, None))),
                 ("show()'s and the result's lines", lambda: ri.out("Installed on /dev/sdb"))):
    try:
        fn()
    except Exception as e:  # noqa: BLE001
        raised.append(f"{name}: {e!r}")
ri.SIGNALS.update(hold=False, held=[])
sys.stderr, sys.stdout = saved
check("nothing raises when the terminal answers EIO", not raised, "; ".join(raised))

# -- the three parts main() and the service both call ------------------------------
class Heard:
    def __init__(self):
        self.lines = []

    def say(self, msg):
        self.lines.append(msg)

    def out(self, msg=""):
        self.lines.append(msg)

    def step(self, name):
        self.lines.append(f"step {name}")


kept_report, kept_install, kept_journal = ri.REPORT, ri.Install, ri.journal
ri.REPORT, ri.journal = Heard(), lambda msg: None
ri.say("x")
ri.out("y")
check("say and out go to REPORT", ri.REPORT.lines == ["x", "y"], ri.REPORT.lines)


class FakeInstall:
    fail = None
    phase_at_failure = "nothing written"

    def __init__(self, *a):
        self.doing, self.work, self.phase, self.unmounted = "erase the disk", None, "nothing written", False
        self.lock = None
        self.protection = None
        self.entry = None

    def run(self):
        ri.SIGNALS["hold"] = True
        if self.fail:
            ri.SIGNALS["writing"] = self.phase_at_failure != "nothing written"
            self.phase = self.phase_at_failure
            raise self.fail
        return 1.0, 2.0, "v" * 64

    def unmount_all(self):
        return []


ri.Install = FakeInstall
ri.INSTALL_LOCK = os.path.join(tempfile.mkdtemp(prefix="ri-lock-"), "lock")


def ran(fail=None, phase="nothing written"):
    FakeInstall.fail, FakeInstall.phase_at_failure = fail, phase
    r = ri.execute({"name": "sdb"}, {}, [], "x86_64", {})
    check("signals are no longer held after the run", ri.SIGNALS["hold"] is False)
    return r


r = ran()
check("a whole run", r["failed"] is False and r["verity"] == "v" * 64 and r["image_seconds"] == 1.0, r)
r = ran(ri.Refuse("the disk is gone"))
check("own reason, before a write", r["failed"] and r["why"] == "the disk is gone" and r["nothing_written"], r)
r = ran(ri.ToolFailed("sfdisk failed", detail="secret words of a tool"), "partitioned; file systems being made")
check("a tool's failure says what could not be done", r["why"] == "it could not erase the disk"
      and not r["nothing_written"], r)
r = ran(ri.Stopped(), "partitioned; file systems being made")
check("a stop is a failure that says it was one", r["failed"] and r["stopped"] and not r["nothing_written"], r)
ri.REPORT, ri.Install, ri.journal = kept_report, kept_install, kept_journal

# -- the run itself, with every tool a stand-in --
import json
import tempfile


LAYER = "sha256:" + hashlib.sha256(b"a layer").hexdigest()
CONFIG = json.dumps({"architecture": "amd64", "config": {"Labels": {"containers.bootc": "1"}},
                     "rootfs": {"diff_ids": [LAYER]}}).encode()
OWN = {"stored": f"localhost/bootc-sha256:{'a' * 64}", "called": "this system's own (x)", "verity": "v" * 64,
       "config": hashlib.sha256(CONFIG).hexdigest(), "digest": None}


# What fsck.vfat says where nothing is broken.
CLEAN = "fsck.fat 4.2 (2021-01-31)\n/dev/disk/by-diskseq/7-part1: 6 files, 1029/130811 clusters\n"


def drive(tool=lambda name, args: None, flush=lambda named: None, patches=(), given=None, esp=None, image=None,
          windows=None, asked=(), options=()):
    """execute() over the real Install: the tools and the disk are stand-ins.
    tool(name, args) may raise for a call; flush(named) for a flush, named
    saying whether the last write has been tried. given: the partitions given,
    and esp: a folder that stands for what is on the start-up partition, or
    one for each partition that is looked into ({"part1": folder}).
    windows: the states of the Windows drives there are by then, by their
    disks' numbers, and asked: what was confirmed of them.
    -> (result or the exception that came out, what happened)."""
    box = tempfile.mkdtemp(prefix="ri-run-")
    seen, named = [], [False]

    def sh(name, *args, inp=None, **kw):
        seen.append((name, args))
        if name == "sfdisk" and inp is not None and "finished" in inp:
            named[0] = True
        out = ""
        if name == "skopeo":
            out = "{}"
        if name == "fsck.vfat":
            out = CLEAN
        if name == "btrfs" and "create" in args:
            os.mkdir(args[-1])
        if name == "btrfs" and "delete" in args:
            shutil.rmtree(args[-1])
        if name == "unshare":
            os.makedirs(f"{args[-1]}/state/deploy/{'v' * 64}")
        # Only ever under this run's own folder: the stand-ins' other paths are
        # real ones of the machine that runs the test.
        if name == "umount" and args[-1].startswith(box + "/") and os.path.isdir(args[-1]):
            # What was on the file system is not in the folder once it is gone.
            for entry in os.scandir(args[-1]):
                shutil.rmtree(entry.path) if entry.is_dir() else os.unlink(entry.path)
        if name == "sfdisk" and "--json" in args:
            out = json.dumps({"partitiontable": {"partitions": [{"name": "EFI-SYSTEM"}, {"name": "root"}]}})
        if name == "bootc" and "inspect" in args:
            out = CONFIG + b"\n"
        said = tool(name, args)
        if isinstance(said, ri.Ran):
            return said
        return ri.Ran(0, said or out, b"" if kw.get("binary") else "")

    def layer(d, out):
        seen.append(("bootc", ("layer", d)))
        tool("bootc", ("layer", d))
        out.write(b"a layer")

    def described(path):
        seen.append(("describe", ()))
        return {}

    real = {n: getattr(os, n, None) for n in ("unshare", "open", "close", "fsync", "makedirs")}

    def opened(p, *a, **kw):
        return -7 if str(p).startswith("/dev/disk/") else real["open"](p, *a, **kw)

    def fsync(fd):
        if fd != -7:
            return real["fsync"](fd)
        flush(named[0])

    os.unshare, os.open, os.fsync = lambda flags: None, opened, fsync
    if not hasattr(os, "CLONE_NEWNS"):
        os.CLONE_NEWNS = 0x20000
    os.close = lambda fd: None if fd == -7 else real["close"](fd)
    os.makedirs = lambda p, *a, **kw: None if p == "/var/lib/containers/storage" else real["makedirs"](p, *a, **kw)
    kept = {n: getattr(ri, n) for n in ("sh", "describe", "same_description", "take_lock", "finished_script",
                                        "table_script", "check_image_info", "REPORT", "journal", "TOOL",
                                        "take_given", "mounted_at", "only_one", "can_start", "stored_layer", "windows_here")}
    patched = {n: getattr(ri.Install, n) for n, _ in patches}
    methods = {n: getattr(ri.Install, n, None) for n in ("same", "table", "part", "discard", "wipe_signatures",
                                                          "written_back", "kernel_reads", "node", "start_entry")}
    ri.sh, ri.describe, ri.REPORT, ri.journal = sh, described, Heard(), lambda msg: None
    ri.stored_layer = layer
    ri.windows_here = lambda: seen.append(("windows", ())) or {n: (f"sd{n}", states.split()) for n, states in (windows or {}).items()}
    ri.TOOL = {n: n for n in ri.TOOLS}
    ri.same_description = lambda a, b: (True, None)
    ri.take_lock = lambda fd, what: seen.append(("lock", ()))
    ri.finished_script = lambda dump, arch: "finished"
    ri.table_script = lambda *a: "new table"
    ri.check_image_info = lambda *a: (True, None)
    kept_mkdtemp, tempfile.mkdtemp = tempfile.mkdtemp, lambda **kw: box
    for n in methods:
        setattr(ri.Install, n, lambda self, *a: None)
    ri.Install.part = lambda self, n: f"{box}/part{n}"
    ri.Install.node = lambda self, n, devnum: f"{box}/part{n}"
    ri.take_given = lambda t, into, arch, lost: (True, None)
    ri.only_one = lambda: seen.append(("alone", ())) or real["open"](os.devnull, os.O_RDONLY)
    ri.can_start = lambda esp, loader, store: True
    ri.mounted_at = lambda node, fstype, options, see: (seen.append(("look", (node, options))), see(
        esp[os.path.basename(node)] if isinstance(esp, dict) else esp))[1]
    for n, f in patches:
        setattr(ri.Install, n, f)
    try:
        t = {"name": "sdb", "diskseq": 7, "size": 64 << 30, "sector": 512}
        o = {"swap": 0, "self": True, "follow": "x", "proxy": None, "windows": asked, "lost": [], **dict(options)}
        if given:
            t.update(given=given, partitions={p["name"]: {"devnum": 0} for p in given.values()})
            o["into"] = {role: p["id"] for role, p in given.items()}
        try:
            r = ri.execute(t, o, [], "x86_64", image or OWN)
        except BaseException as e:  # noqa: BLE001
            r = e
    finally:
        tempfile.mkdtemp = kept_mkdtemp
        for n, f in real.items():
            setattr(os, n, f)
        for n, f in kept.items():
            setattr(ri, n, f)
        for n, f in {**patched, **methods}.items():
            if f is None:
                delattr(ri.Install, n)
            else:
                setattr(ri.Install, n, f)
        shutil.rmtree(box, ignore_errors=True)
    return r, seen


def failing(*when):
    """A tool() that raises what it is given for the calls it is told of."""
    def tool(name, args):
        for match, error in when:
            if match(name, args):
                raise error
    return tool


def start_keys(looked, wrote=None, status=0, offered=True, options=(("protect", True),), disks=(), refuses=(),
               holds_=(), tables=(), no_machine=False):
    """A whole run with the start-up keys asked for, over a rouge-enroll that
    says `looked` to look and `wrote` to write (its exit: status).
    disks: (partition, its disk, its type, whether Windows' boot manager is on
    it) of what lsblk lists; refuses: partitions that cannot be mounted.
    holds_: {partition: {file: content}} of programs there, b"ours" one that
    our key signed. tables: (disk, pttype, what sfdisk says of it or None)
    for disks with a table of the old kind. no_machine: the new system's
    @machine cannot be mounted.
    -> (result, rouge-enroll's calls, everything that happened)."""
    def tool(name, args):
        if name == "lsblk" and args[-1].startswith("NAME,PKNAME,PARTTYPE"):
            kinds = {d[1]: "gpt" for d in disks} | {disk: kind for disk, kind, _ in tables}
            return ri.Ran(0, json.dumps({"blockdevices": [
                {"name": f"/dev/{disk}", "pkname": None, "parttype": None, "type": "disk", "pttype": kind}
                for disk, kind in kinds.items()] + [
                {"name": f"/dev/{part}", "pkname": f"/dev/{disk}", "parttype": kind.lower(), "type": "part",
                 "pttype": kinds[disk]} for part, disk, kind, _ in disks]}), "")
        for disk, _, said_ in tables:
            if name == "sfdisk" and args == ("--json", f"/dev/{disk}"):
                return ri.Ran(1, "", "cannot") if said_ is None else ri.Ran(0, json.dumps({"partitiontable": {
                    "label": "dos", "partitions": [{"node": f"/dev/{disk}{i}", "start": 1, "size": 1, "type": "7",
                                                     **more} for i, more in enumerate(said_, 1)]}}), "")
        if name == "mount" and any("subvol=@machine" in a for a in args) and no_machine:
            raise ri.ToolFailed("cannot mount", detail="@machine")
        if name == "mount" and args[-2] in [f"/dev/{d[0]}" for d in disks]:
            part = args[-2][5:]
            if part in refuses:
                raise ri.ToolFailed("cannot mount", detail=part)
            if next(d[3] for d in disks if d[0] == part):
                os.makedirs(f"{args[-1]}/EFI/Microsoft/Boot")
                with open(f"{args[-1]}/{ri.WINDOWS_LOADER}", "wb") as f:
                    f.write(part.encode())
            for at, content in dict(holds_).get(part, {}).items():
                os.makedirs(os.path.dirname(f"{args[-1]}/{at}"), exist_ok=True)
                with open(f"{args[-1]}/{at}", "wb") as f:
                    f.write(content)
        if name == "rouge-enroll" and args[0] == "write":
            held.extend(open(a, "rb").read().decode() for b, a in zip(args, args[1:]) if b == "--other-loader")
        if name == "rouge-enroll":
            said = looked if args[0] == "look" else wrote
            # The exit code is the failing run's: write's, or look's alone.
            code = status if args[0] == "write" or wrote is None else 0
            return ri.Ran(code, said if isinstance(said, str) else json.dumps(said), "")

    held = []
    real = ri.protection_offered, ri.start_files, ri.running_disks
    signing = ri.own_signers, ri.rouge_signer.inspect

    def inspect(at):
        with open(at, "rb") as f:
            return {"signers": frozenset({"ours" if f.read() == b"ours" else "theirs"})}
    ri.own_signers, ri.rouge_signer.inspect = lambda arch: frozenset({"ours"}), inspect
    ri.protection_offered = lambda given_: offered and not given_
    ri.start_files = lambda image_, folder: [f"{folder}/0.efi"]
    ri.running_disks = lambda: {"sda"}
    try:
        r, seen = drive(tool, options=options)
    finally:
        ri.own_signers, ri.rouge_signer.inspect = signing
        ri.protection_offered, ri.start_files, ri.running_disks = real
    start_keys.held = held
    return r, [a for n, a in seen if n == "rouge-enroll"], seen


def answer(state, setup=False, wrote=()):
    return {"state": state, "setup_mode": setup, "secure_boot": False, "wrote": list(wrote)}


r, calls, seen = start_keys(answer("setup", True), answer("ours_off", wrote=["db", "KEK", "PK"]))
check("setup mode: looked, then written from a read-only start-up partition",
      [c[0] for c in calls] == ["look", "write"] and calls[1][2] == "--esp" and calls[1][4] == "--like"
      and any(n == "mount" and "ro,nosuid,nodev,noexec" in a and a[-1] == calls[1][3] for n, a in seen), (calls, seen))
named = max(i for i, (n, a) in enumerate(seen) if n == "sfdisk")
check("the keys go in after the disk says it is whole", named < [n for n, _ in seen].index("rouge-enroll"), seen)
check("and the result says what was written", r["failed"] is False and r["protection"]
      == ri.protection("ours_off", wrote=["db", "KEK", "PK"], setup_mode=False), r)
check("what db and KEK hold is kept, on a disk of its own too",
      [c[:2] for c in calls] == [("look", "--keep-held"), ("write", "--keep-held")] and "--beside" not in calls[1], calls)
ONE = (("sdc1", "sdc", ri.ESP_TYPE, True),)
r, calls, _ = start_keys(answer("setup", True), answer("ours_off"), options=(("protect", True), ("beside", True)),
                         disks=ONE)
check("where Windows stays on another disk, both are told", [c[1:3] for c in calls] == [("--keep-held", "--beside")] * 2, calls)
r, calls, _ = start_keys(answer("keys_gone", True), options=(("protect", True), ("beside", True)), disks=ONE)
check("keys all deleted beside Windows: nothing written",
      [c[0] for c in calls] == ["look"] and r["failed"] is False
      and r["protection"] == ri.protection("keys_gone", "nothing_to_keep", setup_mode=True), (calls, r))
# Windows' boot manager on the start-up partitions of the disks that stay is
# handed to rouge-enroll, which judges it.
ESP = ri.ESP_TYPE
DISKS = (("sda1", "sda", ESP, True), ("sdb1", "sdb", ESP, True), ("sdc1", "sdc", ESP, True), ("sdc2", "sdc", "0FC63DAF", True),
         ("sdd1", "sdd", ESP, False), ("nvme0n1p1", "nvme0n1", ESP, True))
r, calls, seen = start_keys(answer("setup", True), answer("ours_off"), disks=DISKS)
check("Windows' boot manager of each disk that stays is judged; not of the stick, nor of the disk erased",
      start_keys.held == ["sdc1", "nvme0n1p1"], (start_keys.held, calls))
check("  each of them read only, and released",
      all("ro,nosuid,nodev,noexec" in a for n, a in seen if n == "mount" and a[-2].startswith("/dev/sd"))
      and sum(n == "umount" and a[-1].endswith("/stays") for n, a in seen) == 3, seen)
r, calls, _ = start_keys(answer("setup", True), answer("ours_off"), disks=DISKS, refuses=("sdd1",))
check("a start-up partition that cannot be read: nothing written, and said",
      [c[0] for c in calls] == ["look"] and r["failed"] is False
      and r["protection"] == ri.protection("setup", "other_unreadable", setup_mode=True), (calls, r))
for state in ("protected", "older_on", "ours_off", "older_off", "after_restart"):
    r, calls, _ = start_keys(answer(state))
    check(f"{state}: nothing written", [c[0] for c in calls] == ["look"]
          and r["protection"] == ri.protection(state, setup_mode=False), (calls, r))
for state in ("foreign_on", "foreign_off"):
    r, calls, _ = start_keys(answer(state))
    check(f"{state}: not ours, nothing written", [c[0] for c in calls] == ["look"]
          and r["protection"] == ri.protection(state, "not_ours", setup_mode=False), (calls, r))
for what, looked, status in (("a firmware that cannot be read", {"why": "no_secure_boot", "wrote": []}, 1),
                             ("an answer that is not one", "Segmentation fault", 0)):
    r, calls, _ = start_keys(looked, status=status)
    check(f"{what}: nothing written, and the installation is done",
          [c[0] for c in calls] == ["look"] and r["failed"] is False and r["protection"]["wrote"] == []
          and r["protection"]["why"] in ("no_secure_boot", "not_known"), (calls, r))
for what, said, status in (("a refusal", {"why": "not_ours", "setup_mode": True, "wrote": []}, 1),
                           ("a write that failed", {"why": "read_back", "setup_mode": False, "wrote": ["db"]}, 2)):
    r, _, _ = start_keys(answer("setup", True), said, status=status)
    check(f"{what}: the installation is done, and the result says why",
          r["failed"] is False and r["protection"]
          == ri.protection(why=said["why"], wrote=said["wrote"], setup_mode=said["setup_mode"]), r)
r, calls, _ = start_keys(answer("setup", True), offered=False)
check("where it is not offered: rouge-enroll is not run", calls == [] and r["protection"]["why"] == "not_offered", r)
r, calls, _ = start_keys(answer("setup", True), options=(("protect", True), ("stored", "nvidia")))
check("the stick's other system: rouge-enroll is not run", calls == [] and r["protection"]["why"] == "other_image",
      (calls, r))
r, calls, _ = start_keys(answer("setup", True), options=())
check("not asked for: rouge-enroll is not run", calls == [] and r["failed"] is False and r["protection"] is None, r)
# Windows' files on a disk that stays, and nothing that could start them: the
# keys are written as for a computer with no other system.
BESIDE = (("protect", True), ("beside", True))
DATA = (("sdc1", "sdc", ri.ESP_TYPE, False), ("sdc2", "sdc", "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7", False))
OURS_TOO = {"sdc1": {"EFI/BOOT/BOOTX64.EFI": b"ours", "EFI/Linux/bootc/k.efi": b"ours", "loader/loader.conf": b"x"}}
for what, more in (("no start-up partition", {}), ("an empty one", {"disks": DATA}),
                   ("one with our own programs", {"disks": DATA, "holds_": OURS_TOO.items()}),
                   ("keys all deleted and an empty one", {"disks": DATA, "looked": "keys_gone"}),
                   ("an old table with nothing marked active",
                    {"tables": (("sdd", "dos", [{}]),), "disks": DATA})):
    r, calls, _ = start_keys(answer(more.pop("looked", "setup"), True), answer("ours_off"), options=BESIDE, **more)
    check(f"Windows' files and {what}: written as alone",
          [c[0] for c in calls] == ["look", "write"] and "--beside" not in calls[-1] and "--keep-held" in calls[-1]
          and r["protection"]["why"] is None, (calls, r))
for what, holds_ in (("another loader", {"sdc1": {"EFI/ubuntu/grubx64.EFI": b"theirs"}}),
                     ("another fallback program", {"sdc1": {"EFI/BOOT/BOOTX64.EFI": b"theirs"}})):
    r, calls, _ = start_keys(answer("setup", True), answer("ours_off"), options=BESIDE, disks=DATA,
                             holds_=holds_.items())
    check(f"Windows' files and {what}: rouge-enroll is told that another system stays, with no boot manager to judge",
          [c[0] for c in calls] == ["look", "write"] and "--beside" in calls[1] and "--other-loader" not in calls[1],
          calls)
    r, calls, _ = start_keys(answer("keys_gone", True), options=BESIDE, disks=DATA, holds_=holds_.items())
    check(f"  and with the keys all deleted: nothing written", [c[0] for c in calls] == ["look"]
          and r["protection"]["why"] == "nothing_to_keep", (calls, r))
for what, table in (("a partition marked active", [{}, {"bootable": True}]), ("no listing", None)):
    for options in (BESIDE, (("protect", True),)):
        r, calls, _ = start_keys(answer("setup", True), answer("ours_off"), options=options, disks=ONE,
                                 tables=(("sdd", "dos", table),))
        check(f"a disk that stays with an old table and {what}: no keys", [c[0] for c in calls] == ["look"]
              and r["failed"] is False and r["protection"] == ri.protection("setup", "other_not_read", setup_mode=True),
              (calls, r))
r, calls, _ = start_keys(answer("setup", True), answer("ours_off"), tables=(("sda", "dos", [{"bootable": True}]),))
check("the stick's own old table does not count", [c[0] for c in calls] == ["look", "write"], (calls, r))

# The firmware's lists as they are go to the new installation before a write.
r, calls, seen = start_keys(answer("setup", True), answer("ours_off"))
machine = [a for n, a in seen if n == "mount" and any("subvol=@machine" in x for x in a)]
at_ = [n if n != "rouge-enroll" else a[0] for n, a in seen]
check("the new system's @machine is mounted, and rouge-enroll saves there",
      len(machine) == 1 and machine[0][-2].endswith("part2") and "nosuid,nodev,noexec" in machine[0][3]
      and calls[1][calls[1].index("--save") + 1] == machine[0][-1] + "/firmware-keys-before"
      and "--save" not in calls[0], (machine, calls))
check("  and released after the write",
      bool(machine) and any(n == "umount" and a[-1] == machine[0][-1] for n, a in seen[at_.index("write"):]), at_)
r, calls, _ = start_keys(answer("setup", True), answer("ours_off"), no_machine=True)
check("where it cannot be mounted: nothing is written", [c[0] for c in calls] == ["look"] and r["failed"] is False
      and r["protection"] == ri.protection("setup", "not_saved", setup_mode=True), (calls, r))


def offered(given, test_image=True, virtual=True):
    real = os.path.isdir, subprocess.run
    os.path.isdir = lambda p: test_image if p == ri.TEST_IMAGE else real[0](p)
    subprocess.run = lambda *a, **kw: types.SimpleNamespace(returncode=0 if virtual else 1)
    try:
        return ri.protection_offered(given)
    finally:
        os.path.isdir, subprocess.run = real


BOOT_OF_ITS_OWN = {"esp": {}, "boot": {}, "root": {}}
check("offered in a virtual machine of the TEST image, and nowhere else; into given partitions only with a boot partition",
      [offered(False), offered(BOOT_OF_ITS_OWN), offered({"esp": {}, "root": {}}), offered(False, test_image=False),
       offered(False, virtual=False)] == [True, True, False, False, False])


def started_with(members):
    """start_files over a store whose top layer holds these files."""
    folder = tempfile.mkdtemp(prefix="ri-like-")
    real = ri.stored_data, ri.stored_layer, ri.SCREEN

    def layer(d, out):
        assert d == "sha256:top"
        with tarfile.open(fileobj=out, mode="w") as tar:
            for name, data in members:
                member = tarfile.TarInfo(name)
                member.size = len(data)
                tar.addfile(member, io.BytesIO(data))

    ri.stored_data = lambda *a: (json.dumps({"rootfs": {"diff_ids": ["sha256:low", "sha256:top"]}}).encode(), None)
    ri.stored_layer, ri.SCREEN = layer, os.path.join(folder, "no-screen")
    try:
        got = [open(p, "rb").read() for p in ri.start_files({"stored": "n", "config": "c"}, folder)]
        return got, sorted(os.listdir(folder))
    finally:
        ri.stored_data, ri.stored_layer, ri.SCREEN = real
        shutil.rmtree(folder)


got, left = started_with([("boot/EFI/Linux/6.1.efi", b"kernel"), ("./usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed",
                          b"loader"), ("usr/lib/systemd/boot/efi/systemd-bootx64.efi", b"bare"),
                          ("boot/EFI/Linux/../../x.efi", b"astray"), ("usr/lib/x.efi.signed", b"other")])
check("compared with: the top layer's boot image and signed loader, under names of this run's",
      got == [b"kernel", b"loader"] and left == ["0.efi", "1.efi"], (got, left))


def told(r, **want):
    return isinstance(r, dict) and all(r.get(k) == v for k, v in want.items())


r, seen = drive()
check("the run with stand-ins ends well", told(r, failed=False), r)
at = [n for n, _ in seen]
check("no other installation runs beside it", at[0] == "alone", at[:5])
check("the lock is taken before the disk is described", "lock" in at and at.index("lock") < at.index("describe"), at[:5])

# What Windows encrypted on the disks that stay is looked at once more (task
# T2185): 7 is the disk to erase.
check("the other disks are looked at under the lock, before the first write", "windows" in at
      and at.index("lock") < at.index("windows") < at.index("describe"), at[:6])
for what, there, asked in (("a disk with one came since the question", {8: "active"}, []),
                           ("another than the one confirmed", {9: "active"}, [[8, "windows_active"]]),
                           ("a paused one is on again", {8: "active paused"}, []),
                           ("one that has lost its recovery key", {8: "no_key"}, [[8, "windows_active"]]),
                           ("a disk that does not answer any more", {8: "unknown"}, [])):
    r, seen = drive(windows=there, asked=asked)
    check(f"Windows, {what}: nothing is written", told(r, failed=True, nothing_written=True, code="disk_changed")
          and "begin again" in r["why"] and not any(n in ("sfdisk", "wipefs", "mkfs.btrfs") for n, _ in seen), r)
for what, there, asked in (("what was confirmed", {8: "active"}, [[8, "windows_active"]]),
                           ("the confirmed disk was taken away", {}, [[8, "windows_active"]]),
                           ("a new disk without one, and one that is paused", {8: "", 9: "paused"}, []),
                           ("one on the disk to erase", {7: "active"}, [])):
    r, _ = drive(windows=there, asked=asked)
    check(f"Windows, {what}: it goes on", told(r, failed=False), r)

mkfs = (lambda n, a: n == "mkfs.btrfs", ri.ToolFailed("mkfs.btrfs failed"))
r, seen = drive(failing(mkfs))
check("a failure after the erase is not told as an untouched disk", told(r, failed=True, nothing_written=False), r)
for what, error in (("hangs", ri.ToolHung("umount did not end")), ("is stopped", ri.Stopped())):
    r, seen = drive(failing((lambda n, a: n == "btrfs" and "create" in a, ri.ToolFailed("btrfs failed")),
                            (lambda n, a: n == "umount", error)))
    check(f"nor when the clean-up {what}", told(r, failed=True, nothing_written=False), r)
r, seen = drive(failing((lambda n, a: n == "sfdisk" and "--wipe" in a, ri.ToolFailed("sfdisk failed"))))
check("the first write itself counts as begun", told(r, failed=True, nothing_written=False), r)

lost = (lambda n, a: n == "sfdisk" and "--wipe" in a)


def rename_fails():
    count = []

    def tool(name, args):
        if lost(name, args):
            count.append(1)
            if len(count) == 2:
                raise ri.ToolFailed("sfdisk failed")
    return tool


def no_flush(named):
    if named:
        raise OSError(5, "Input/output error")


r, seen = drive(rename_fails())
check("sfdisk failing after the name is on the disk is a whole installation", told(r, failed=False), r)
r, seen = drive(rename_fails(), flush=no_flush)
check("but not where that name cannot be flushed", told(r, failed=True, nothing_written=False), r)

r, seen = drive(patches=[("wipe_signatures", lambda self: None)])
args = next(a for n, a in seen if n == "mkfs.btrfs")
check("mkfs.btrfs discards nothing of its own", "--nodiscard" in args, args)


class Discarding:
    t = {"name": "sdb"}

    def same(self):
        pass


def discard(still):
    hung = ri.ToolHung("blkdiscard did not end")
    hung.still_there = still

    def sh(*a, **kw):
        raise hung
    kept = ri.sh, ri.read, ri.journal, ri.REPORT
    ri.sh, ri.read, ri.journal, ri.REPORT = sh, lambda p: "4096", lambda msg: None, Heard()
    try:
        kept_install.discard(Discarding(), ["/dev/x1", "/dev/x2"])
        return None
    except ri.Refuse as e:
        return str(e)
    finally:
        ri.sh, ri.read, ri.journal, ri.REPORT = kept


check("a discard that was ended: the installation goes on", discard(False) is None, discard(False))
check("a discard that cannot be ended fails the installation", "discard" in (discard(True) or ""), discard(True))
check("why before the first write: own", ri.why_refused(ri.Refuse("no", detail="d"), "/dev/x") == ("no", "d"))
check("why: no such disk", ri.why_refused(FileNotFoundError(2, "x", "/dev/x"), "/dev/x")[0].startswith("there is no /dev/x"))
check("why: anything else is one sentence", ri.why_refused(ri.ToolFailed("t", detail="d"), "/dev/x")[0]
      .startswith("the computer or the disk could not be checked"))
src = open(path).read()
for step in ("erasing", "formatting", "copying", "installing", "verifying", "finishing"):
    # Twice in the code: on a whole disk, and in given partitions.
    check(f"the run says it is {step}", src.count(f'REPORT.step("{step}")') == {"formatting": 2}.get(step, 1))

# -- into given partitions (task T1876) --------------------------------------------
E_ID, R_ID, S_ID, B_ID = (f"{n}0000000-aaaa-bbbb-cccc-0123456789ab" for n in "1234")
INTO = ["--follow", GOOD, "--into-esp", E_ID, "--into-root", R_ID, "/dev/sdb"]
check("the partitions given, by role", ri.parse_args(INTO)["into"] == {"esp": E_ID.upper(), "root": R_ID.upper()})
check("and one for swap", ri.parse_args(["--into-swap", S_ID, *INTO])["into"]["swap"] == S_ID.upper())
check("and one for the boot images", ri.parse_args(["--into-boot", S_ID, *INTO])["into"]["boot"] == S_ID.upper())
refused("given partitions: a boot partition alone", lambda: ri.parse_args(["--into-boot", S_ID, "--follow", GOOD, "/dev/sdb"]),
        "given together")
check("none given: the whole disk", ri.parse_args(["--follow", GOOD, "/dev/sdb"])["into"] is None)
for what, args, want in (("only the root", INTO[:2] + INTO[4:], "given together"),
                         ("only the start-up partition", INTO[:4] + INTO[6:], "given together"),
                         ("a swap partition alone", ["--into-swap", S_ID, "--follow", GOOD, "/dev/sdb"], "given together"),
                         ("one partition twice", INTO[:5] + [E_ID, "/dev/sdb"], "given twice"),
                         ("a role twice", ["--into-root", S_ID, *INTO], "--into-root given twice"),
                         ("a partition's name for its id", INTO[:5] + ["sdb2", "/dev/sdb"], "unique id"),
                         ("a size of swap", ["--swap", "4", *INTO], "--into-swap")):
    refused(f"given partitions: {what}", lambda args=args: ri.parse_args(args), want)


def given(esp=None, root=None, swap=None, types=None, arch="x86_64", sector=512, boot=None):
    """A disk that holds another system beside the given partitions 1
    (start-up), 6 (root), 7 (swap) and 8 (boot), as the facts differ, looked
    into."""
    t = {"name": "sdb", "sector": sector, "partitions": {}, "btrfs_devices": {"sdb6": 1}, "given": {
        "esp": {"id": E_ID, "name": "sdb1", "number": 1, "size": ri.ESP_BYTES, "type": ri.ESP_TYPE, "holds": ["vfat"],
                "held_back": False, "label": None, "version": "FAT32", "blank": None, "damage": None, "strange": [],
                "there": [], "room": 900 << 20, "anew": False, **(esp or {})},
        "root": {"id": R_ID, "name": "sdb6", "number": 6, "size": 23 * GIB, "type": ri.ROOT_TYPES[arch], "holds": [],
                 "held_back": False, "label": None, "version": None, "blank": True, "has_os": None, "note": None,
                 **(root or {})}}}
    types = {1: ri.ESP_TYPE, 2: "E3C9E316-0B5C-4DB8-817D-F92DF00215AE", 3: "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7",
             6: ri.ROOT_TYPES[arch], **(types or {})}
    if swap is not None:
        types[7] = ri.SWAP_TYPE
        t["given"]["swap"] = {"id": S_ID, "name": "sdb7", "number": 7, "size": 4 * GIB, "type": ri.SWAP_TYPE,
                              "holds": [], "held_back": False, "label": None, "version": None, **swap}
    if boot is not None:
        types[8] = ri.BOOT_TYPE
        t["given"]["boot"] = {"id": B_ID, "name": "sdb8", "number": 8, "size": 1 * GIB, "type": ri.BOOT_TYPE, "holds": [],
                              "held_back": False, "label": None, "version": None, "blank": True, "damage": None,
                              "strange": [], "there": [], "room": 1 * GIB - ri.FAT_ITSELF, "anew": False, **boot}
        t["given"]["esp"].update({"size": 100 << 20, "room": 60 << 20, **(esp or {})})
    # Out of order and with gaps, as a disk that was divided again can be.
    at, rows = 1 << 20, []
    for n in sorted(types, reverse=True):
        size = {1: ri.ESP_BYTES, 6: 23 * GIB, 7: 4 * GIB, 8: GIB}.get(n, 16 << 20)
        ident = {1: E_ID, 6: R_ID, 7: S_ID, 8: B_ID}.get(n, f"{n:08}-0000-0000-0000-000000000000")
        rows.append({"number": n, "start": at // sector, "size": size // sector, "type": types[n], "uuid": ident, "attrs": ""})
        t["partitions"][f"sdb{n}"] = {"number": n, "start": at // 512, "size": size // 512}
        at += size + (1 << 20)
    if t["given"]["esp"]["holds"] == []:
        t["given"]["esp"].update({"blank": True, **(esp or {})})
    for p in t["given"].values():
        p.setdefault("start", next(r["start"] * sector for r in rows if r["number"] == p["number"]))
    t["table"] = {"label": "gpt", "sectorsize": sector, "partitions": rows}
    t["types"] = {r["number"]: r["type"] for r in rows}
    return t


def allowed(t, arch="x86_64", lost=()):
    ok, why = ri.check_given(t, arch)
    return ri.check_inside(t["given"], lost) if ok else (ok, why)


LEFT = {"holds": ["btrfs"], "label": ri.UNFINISHED, "has_os": False, "note": E_ID}
WHOLE = {"holds": ["btrfs"], "label": "root", "has_os": True}
OURS = list(ri.ESP_PLACES)
THEIR_LOADER = {"there": ["EFI/BOOT/BOOTX64.EFI"], "strange": ["EFI/BOOT/BOOTX64.EFI"]}
# Beside a start-up partition that stays another system's (task T1619).
LEFT_BESIDE = {**LEFT, "note": B_ID}
FAT = {"holds": ["vfat"], "version": "FAT32", "blank": None, "room": 900 << 20}
for what, facts in (("an empty root beside another system's files", {}),
                    ("an empty start-up partition", {"esp": {"holds": [], "version": None}}),
                    ("a swap partition too", {"swap": {}}),
                    ("on aarch64", {"arch": "aarch64"}),
                    ("/home and /var of another system on the disk", {"types": {4: "933AC7E1-2EB4-4F13-B844-0E14E2AEF915",
                                                                               5: "4D21B016-B534-45C2-A9FB-5C16E091FD2D"}}),
                    ("another architecture's root on the disk", {"types": {4: ri.ROOT_TYPES["aarch64"]}}),
                    ("a root whose installation did not finish", {"root": LEFT}),
                    ("the same with our loader there", {"root": LEFT, "esp": {"there": OURS[:3]}}),
                    ("an unfinished root that names no start-up partition yet", {"root": {**LEFT, "note": None}}),
                    ("a disk with 4096-byte sectors", {"sector": 4096}),
                    ("an empty root, and what says that it is ours", {"esp": {"there": OURS}}),
                    ("a boot partition beside a shared start-up partition of 100 MB", {"boot": {}}),
                    ("the same with 5 MiB free on that", {"boot": {}, "esp": {"room": 5 << 20}}),
                    ("a boot partition that holds files", {"boot": FAT}),
                    ("a boot partition with an earlier system of ours", {"boot": {**FAT, "there": OURS[-2:]}}),
                    ("an installation beside another system that did not finish", {
                        "root": LEFT_BESIDE, "boot": {**FAT, "there": OURS[-2:]}}),
                    ("an unfinished root that names another partition", {"root": {**LEFT, "note": S_ID}, "boot": FAT})):
    ok, why = allowed(given(**facts), facts.get("arch", "x86_64"))
    check(f"given partitions: {what}", ok, why)
for what, facts, code in (
        ("no such partition", {"root": {"name": None}}, "no_partition"),
        ("a root of another type", {"root": {"type": ri.ROOT_TYPES["aarch64"]}}, "wrong_type"),
        ("a start-up partition of another type", {"esp": {"type": ri.ROOT_TYPES["x86_64"]}}, "wrong_type"),
        ("another system's swap", {"swap": {"type": "0657FD6D-A4AB-43C4-84E5-0933C84B4F4F"}}, "wrong_type"),
        ("one that cannot be read", {"root": {"holds": None}}, "unreadable"),
        ("a second start-up partition", {"types": {4: ri.ESP_TYPE}}, "found_by_type"),
        ("a second root", {"types": {4: ri.ROOT_TYPES["x86_64"]}}, "found_by_type"),
        *((f"on the disk, {name}", {"types": {4: kind}}, "found_by_type") for kind, name in ri.FOUND_BY_TYPE.items()),
        ("a small root", {"root": {"size": 23 * GIB - 512}}, "too_small"),
        ("a root that no start would find", {"root": {"held_back": True}}, "no_auto"),
        ("a start-up partition like that", {"esp": {"held_back": True}}, "no_auto"),
        ("an installed system", {"root": WHOLE}, "installed"),
        ("the state between the two last writes: a whole system", {"root": {**LEFT, "has_os": True}}, "installed"),
        ("another btrfs", {"root": {"holds": ["btrfs"], "label": "fedora"}}, "not_empty"),
        ("another file system", {"root": {"holds": ["ntfs"]}}, "not_empty"),
        ("a second signature beside ours", {"root": {**LEFT, "holds": ["btrfs", "ext4"], "has_os": None}}, "not_empty"),
        ("another file system by our unfinished name", {"root": {**LEFT, "holds": ["ext4"], "has_os": None}}, "not_empty"),
        ("a root that says nothing and cannot be read", {"root": {"blank": None}}, "unreadable"),
        ("an unfinished root that cannot be read", {"root": {**LEFT, "has_os": None}}, "unreadable"),
        ("a swap partition in use as one", {"swap": {"holds": ["swap"]}}, "not_empty"),
        ("a start-up partition in FAT16", {"esp": {"version": "FAT16"}}, "not_fat32"),
        ("one that is not FAT", {"esp": {"holds": ["ext4"], "version": "1.0"}}, "not_fat32"),
        ("one that cannot be mounted", {"esp": {"room": None}}, "unreadable"),
        ("one that is damaged", {"esp": {"damage": "/vendorfw/firmware.tar"}}, "damaged"),
        ("one with little room", {"esp": {"room": ri.ESP_ROOM - 1}}, "esp_room"),
        ("another system's loader", {"esp": THEIR_LOADER}, "other_loader"),
        ("the same, although an unfinished root names the partition", {"root": LEFT, "esp": THEIR_LOADER}, "other_loader"),
        ("a root with unknown contents", {"root": {"blank": False}}, "not_blank"),
        ("  also where files of ours are on the start-up partition", {"root": {"blank": False}, "esp": {"there": OURS}}, "not_blank"),
        ("a start-up partition with unknown contents", {"esp": {"holds": [], "version": None, "blank": False}}, "not_blank"),
        ("  also beside a root that names it", {"root": LEFT, "esp": {"holds": [], "version": None, "blank": False}}, "not_blank"),
        ("a boot partition with unknown contents", {"boot": {"blank": False}}, "not_blank"),
        ("a boot partition beside an empty start-up partition", {"boot": {}, "esp": {"holds": [], "version": None}}, "not_shared"),
        ("a boot partition of another type", {"boot": {"type": ri.ESP_TYPE}}, "wrong_type"),
        ("a second boot partition", {"boot": {}, "types": {4: ri.BOOT_TYPE}}, "found_by_type"),
        ("a boot partition that no start would find", {"boot": {"held_back": True}}, "no_auto"),
        ("one that is not FAT", {"boot": {"holds": ["ext4"], "version": "1.0"}}, "not_fat32"),
        ("one with little room", {"boot": {**FAT, "room": ri.ESP_ROOM - 1}}, "esp_room"),
        ("one that cannot be read", {"boot": {"blank": None}}, "unreadable"),
        ("one with another system's boot images", {"boot": {**FAT, "there": OURS[-1:], "strange": OURS[-1:]}}, "other_loader"),
        ("a shared start-up partition in FAT16", {"boot": {}, "esp": {"version": "FAT16"}}, "not_fat32"),
        ("one that is damaged", {"boot": {}, "esp": {"damage": "/EFI/Microsoft/Boot/BCD"}}, "damaged"),
        ("one that cannot be mounted", {"boot": {}, "esp": {"room": None}}, "unreadable"),
        ("one with less than 5 MiB free", {"boot": {}, "esp": {"room": (5 << 20) - 1}}, "esp_room"),
        ("the same after a cut, without what is ours", {"boot": {}, "root": LEFT_BESIDE, "esp": {"room": (5 << 20) - 1}}, "esp_room"),
        ("one that no start would find", {"boot": {}, "esp": {"held_back": True}}, "no_auto"),
        ("one with a third system's loader", {"boot": {}, "esp": {"strange": ["EFI/systemd/x"]}}, "other_loader"),
        ("a file where a loader like ours reads, although an unfinished root names the boot partition", {
            "boot": {}, "root": LEFT_BESIDE, "esp": {"strange": ["loader/entries/theirs.conf"]}}, "other_loader"),
        ("a boot partition with such a file, and a root that names it", {
            "boot": {**FAT, "there": OURS[:1], "strange": ["loader/entries/other.conf"]}, "root": LEFT_BESIDE}, "other_loader"),
        ("another system's loader, beside a system of ours", {"root": WHOLE, "esp": THEIR_LOADER}, "installed")):
    t = given(**facts)
    ok, why = allowed(t)
    check(f"given partitions, refused: {what}", not ok and why.code == code, why)
    if code == "installed":
        check("  and no command is given for it", "wipefs" not in why and "anew" in why, why)
# Whatever is wrong with a start-up partition that stays another system's, no
# refusal tells anybody to erase it, to make it anew, or to repair it by hand.
told_of = {}
for held in (False, True):
    for kind in ri.ESP_TYPE, ri.ROOT_TYPES["x86_64"]:
        for holds_, version in (None, None), ([], None), (["ext4"], "1.0"), (["vfat"], "FAT16"), (["vfat"], "FAT32"), (["vfat", "ntfs"], None):
            for blank in None, False, True:
                for damage in None, "/EFI/Microsoft/Boot/BCD":
                    for room in None, 0, 60 << 20:
                        for strange in [], ["EFI/systemd/x"]:
                            for root in {}, LEFT_BESIDE:
                                ok, why = allowed(given(boot={}, root=root, esp={
                                    "held_back": held, "type": kind, "holds": holds_, "version": version, "blank": blank,
                                    "damage": damage, "room": room, "strange": strange}))
                                if not ok:
                                    told_of.setdefault(why.code, set()).add(str(why))
check("each refusal of a shared start-up partition is met", set(told_of) == {
    "no_auto", "wrong_type", "unreadable", "not_shared", "not_fat32", "damaged", "esp_room", "other_loader"}, sorted(told_of))
bad = [w for ws in told_of.values() for w in ws if "sdb1" not in w or re.search(
    r"anew|empty|mkfs|fsck|wipefs|eras|alone|format", w.replace("without --into-boot", ""))]
check("  names it, and never says to make it anew", not bad, bad)
for what, more, want in (("nothing", {"note": None}, False), ("the boot partition", {}, True), ("another one", {"note": S_ID}, False),
                         ("it, and something else", {"note": f"{B_ID}\n{E_ID}"}, False), ("it, in a whole system", {"has_os": True}, False),
                         ("it, by another name of the file system", {"label": "root"}, False)):
    got = ri.left_there(given(boot={}, root={**LEFT_BESIDE, **more})["given"])
    check(f"an installation was cut there, by a root that names {what}: {want}", got == want, got)
# A file in the folder of our own loader there: the refusal says which, and what
# to do about it.
for names in ["EFI/ROUGE/BOOTX64.NEW"], ["EFI/ROUGE/BOOTX64.EFI", "EFI/ROUGE/x"]:
    why = allowed(given(boot={}, esp={"strange": names}))[1]
    check(f"  refused with its name and a way on: {names}", why.code == "other_loader" and ", ".join(names) in why
          and "delete them in the system that uses the partition (Windows: " in why and "mountvol S: /s" in why
          and "not supported" not in why, why)
why = allowed(given(boot={}, esp={"strange": ["EFI/ROUGE/x", "loader/loader.conf"]}))[1]
check("  not where another system's loader is there too", "not supported yet" in why and "delete" not in why, why)
why = allowed(given(boot={}, esp={"damage": "x"}))[1]
check("  one that is damaged: how Windows checks it", all(x in why for x in ("mountvol S: /s", "chkdsk S: /f", "mountvol S: /d")), why)
# Unknown contents: only a person's own answer passes them, for one partition.
for what, facts, ids_, want in (
        ("the root", {"root": {"blank": False}}, [R_ID], None),
        ("the root, by the answer for another", {"root": {"blank": False}}, [E_ID], "not_blank"),
        ("both, by the answer for one", {"root": {"blank": False}, "boot": {"blank": False}}, [R_ID], "not_blank"),
        ("both, by both answers", {"root": {"blank": False}, "boot": {"blank": False}}, [R_ID, B_ID], None),
        ("one that cannot be read, whatever was answered", {"root": {"blank": None}}, [R_ID], "unreadable"),
        ("a start-up partition that stays another system's", {"boot": {}, "esp": {"holds": [], "version": None, "blank": False}},
         [E_ID], "not_shared")):
    ok, why = allowed(given(**facts), lost=ids_)
    check(f"unknown contents given up: {what}: {want or 'taken'}", (None if ok else why.code) == want, why)
why = allowed(given(root={"blank": False}))[1]
check("  the refusal names the partition, and no command", "sdb6" in why and not re.search("wipefs|mkfs|dd ", why), why)


def asked_for(answers, facts, ask=True, given_ids=()):
    """plan_for() of a disk with these partitions, where a person gives these
    answers -> (what was given up, or why it was refused, what was printed)."""
    kept = ri.describe, ri.check_target, ri.take_given, ri.check_image, ri.running_disks, ri.own_mounts, ri.journal
    t, said, answers = given(**facts), io.StringIO(), list(answers)
    ri.describe, ri.check_target = (lambda disk: t), (lambda *a: (True, None))
    ri.take_given = lambda t, into, arch, lost: allowed(t, arch, lost)
    ri.check_image, ri.running_disks, ri.own_mounts, ri.journal = (lambda o, arch: "image"), set, (lambda how: None), (lambda m: None)
    ri.input = lambda question: (print(question), answers.pop(0))[1]
    o = {"disk": "sdb", "into": {"root": R_ID}, "swap": None, "lost": list(given_ids)}
    try:
        with contextlib.redirect_stdout(said):
            got = ri.plan_for(o, "x86_64", ri.confirm_lost if ask else None)
        return (o["lost"] if got == (t, "image") else got), said.getvalue()
    except ri.Refuse as e:
        return str(e), said.getvalue()
    finally:
        ri.describe, ri.check_target, ri.take_given, ri.check_image, ri.running_disks, ri.own_mounts, ri.journal = kept
        del ri.input


UNKNOWN = {"root": {"blank": False, "start": 3 * GIB}}
got, said = asked_for(["lose 23.0 GiB at 3.0 GiB"], UNKNOWN)
check("a person gives up unknown contents by the partition's size and place", got == [R_ID], (got, said))
check("  the question names it, and says that what is in it will be lost", all(w in said for w in (
    "/dev/sdb6", R_ID, "size 23.0 GiB, from 3.0 GiB on", "is lost, for good", "'lose 23.0 GiB at 3.0 GiB'")), said)
for what, words in (("a yes", "yes"), ("its name", "sdb6"), ("another place", "lose 23.0 GiB at 1.0 GiB"), ("nothing", "")):
    got, _ = asked_for([words], UNKNOWN)
    check(f"  not by {what}", got == "stopped for what is in sdb6", got)
got, said = asked_for([], UNKNOWN, ask=False)
check("  and without a person at a terminal it refuses, and asks nothing", "sdb6 is not empty" in got and said == "", (got, said))
got, _ = asked_for(["lose 23.0 GiB at 3.0 GiB", "lose 1.0 GiB at 2.0 GiB"], {**UNKNOWN, "boot": {"blank": False, "start": 2 * GIB}})
check("  each partition has its own question", got == [R_ID, B_ID], got)
check("  and one without such contents has none", asked_for([], {})[0] == [], got)
BROKEN = {"boot": {**FAT, "damage": "/EFI/x", "anew": True, "start": 2 * GIB}}
for what, root in (("", {}), (", also after a cut of ours", {"root": LEFT_BESIDE})):
    got, said = asked_for(["lose 1.0 GiB at 2.0 GiB"], {**BROKEN, **root})
    check(f"a damaged boot partition is given up by the same words{what}", got == [B_ID] and all(w in said for w in (
        "/dev/sdb8 has a damaged file system (/EFI/x)", "there can be some that it does not show", "fsck.vfat -a /dev/sdb8", B_ID,
        "is lost, for good")) and "not recognised" not in said, (got, said))
    got, _ = asked_for(["yes"], {**BROKEN, **root})
    check("  and by no others", got == "stopped for what is in sdb8", got)
    got, said = asked_for([], {**BROKEN, **root}, ask=False)
    check("  without a person at a terminal it refuses, and says what to do", "sdb8 is damaged (/EFI/x)" in got and "fsck.vfat -a" in got
          and said == "", (got, said))
got, said = asked_for([], {"boot": {**BROKEN["boot"], "anew": False}})
check("  one where files of others are seen is not asked about", "sdb8 is damaged" in got and "copy its files elsewhere" in got and said == "", (got, said))
got, said = asked_for([], {**BROKEN, "esp": {"damage": "/EFI/Microsoft"}})
check("  nor while the other system's is damaged too", "sdb1 is damaged" in got and said == "", (got, said))
for option in ("--lost", "--lose", "--force", "--yes"):
    refused(f"  no option gives the answer: {option}", lambda: ri.parse_args([option, *INTO]), "unknown option")
check("  nor does anything else on the command line", ri.parse_args(INTO)["lost"] == [])
check("the attributes that keep a partition from its use, as sfdisk writes them",
      all(map(ri.held_back, ("GUID:63", "GUID:60", "GUID:60,63", "LegacyBIOSBootable GUID:63")))
      and not any(map(ri.held_back, ("", "GUID:59", "RequiredPartition"))))

# The table on the disk is the one that the kernel's partitions come from.
for sector in (512, 4096):
    def changed(what, code, change, sector=sector):
        t = given(sector=sector)
        rows = {p["number"]: p for p in t["table"]["partitions"]}
        change(t, rows)
        ok, why = ri.check_given(t, "x86_64")
        check(f"given partitions, refused ({sector}-byte sectors): {what}", not ok and why.code == code, why)

    changed("the root starts elsewhere in the table", "table_differs", lambda t, r: r[6].update(start=r[6]["start"] + 8))
    changed("it has another size there", "table_differs", lambda t, r: r[6].update(size=r[6]["size"] - 8))
    changed("two partitions have changed numbers", "table_differs", lambda t, r: (r[6].update(number=3), r[3].update(number=6)))
    changed("another partition starts elsewhere", "table_differs", lambda t, r: r[2].update(start=r[2]["start"] + 1))
    changed("one more in the table", "table_differs", lambda t, r: t["partitions"].pop("sdb2"))
    changed("one more in the kernel", "table_differs", lambda t, r: t["table"]["partitions"].remove(r[2]))
    changed("one number twice", "table_differs", lambda t, r: r[3].update(number=2))
    changed("sectors of another size", "table_differs", lambda t, r: t["table"].update(sectorsize=4608 - sector))
    changed("an id twice", "id_twice", lambda t, r: r[2].update(uuid=R_ID))
    changed("no table that can be read", "unreadable", lambda t, r: t.update(table=None, types=None))
    changed("a table that is not GPT", "not_gpt", lambda t, r: t["table"].update(label="dos"))

    def overlap(t, r):
        # The kernel has it so too: every partition of a pair is where the table says.
        r[3]["start"] = r[2]["start"] + 1
        t["partitions"]["sdb3"]["start"] = r[3]["start"] * sector // 512
    changed("two that overlap", "overlap", overlap)

# The wrong disk: it says which partitions it has not, whether it has others,
# an empty table or none. Only one that cannot be read asks for its connection.
OTHERS = given(swap={})["table"]
OTHERS["partitions"] = [r for r in OTHERS["partitions"] if r["number"] in (2, 3)]
for what, table, known in (("no table", None, {}), ("an empty table", {**OTHERS, "partitions": []}, {}),
                           ("other partitions", OTHERS, {r["number"]: r["type"] for r in OTHERS["partitions"]}),
                           ("a table that cannot be read", None, None)):
    t = {**given(swap={}), "table": table, "types": known}
    t["partitions"] = {n: p for n, p in t["partitions"].items() if table and p["number"] in known}
    kept_sh, ri.sh = ri.sh, lambda *a, **kw: ri.Ran(2, "", "")
    t["given"] = ri.describe_given({**t, "diskseq": 7, "signatures": {}}, {"esp": E_ID, "root": R_ID, "swap": S_ID})
    ri.sh = kept_sh
    ok, why = ri.check_given(t, "x86_64")
    check(f"given partitions, a disk with {what}", not ok and (
        why.code == "unreadable" and "check the disk's connection" in why if known is None else
        why.code == "no_partition" and "does not hold these partitions" in why and "connection" not in why
        and all(i in why for i in (E_ID, R_ID, S_ID))), why)
t = given()
t["given"]["root"]["name"] = None
why = ri.check_given(t, "x86_64")[1]
check("only the partitions that are missing are named", R_ID in why and E_ID not in why, why)
t = given()
t["table"]["partitions"][-1]["uuid"] = t["table"]["partitions"][-2]["uuid"] = ""
check("partitions without an id are not one id twice", ri.table_fault(t) is None, ri.table_fault(t))
for count in (2, None):
    t = given(root=LEFT)
    t["btrfs_devices"] = {"sdb6": count}
    ok, why = ri.check_given(t, "x86_64")
    check(f"given partitions, refused before any mount: a btrfs of {count} devices", not ok and why.code == "member", why)

# The table as sfdisk writes it: no word of partitions where there are none,
# and nothing for what a partition does not have.
SFDISK = {"label": "gpt", "sectorsize": 4096, "partitions": [
    {"node": "/dev/disk/by-diskseq/9-part12", "start": 256, "size": 512, "type": ri.ESP_TYPE.lower(), "uuid": None, "attrs": None},
    {"node": "/dev/disk/by-diskseq/9-part3", "start": 768, "size": 512, "type": ri.SWAP_TYPE, "uuid": S_ID.lower(),
     "attrs": "GUID:63"}]}
kept_sh = ri.sh
try:
    ri.sh = lambda *a, **kw: ri.Ran(0, json.dumps({"partitiontable": SFDISK}), "")
    got = ri.read_table("/dev/x")
    ri.sh = lambda *a, **kw: ri.Ran(0, '{"partitiontable": {"label": "gpt", "sectorsize": 512}}', "")
    empty = ri.read_table("/dev/x")
finally:
    ri.sh = kept_sh
check("a table as sfdisk writes it, nulls too", [(p["number"], p["type"], p["uuid"], p["attrs"]) for p in got["partitions"]] == [
    (12, ri.ESP_TYPE, "", ""), (3, ri.SWAP_TYPE, S_ID.upper(), "GUID:63")], got)
check("a table with no partitions is one that was read", empty == {"label": "gpt", "sectorsize": 512, "partitions": []}, empty)

before = given()
now = {**before, "partitions": {n: dict(p) for n, p in before["partitions"].items()}}
check("the same partitions in the same places: the same disk", ri.same_disk(before, now)[0], ri.same_disk(before, now))
for what, part_, key, other in (("the root has another id", 6, "uuid", S_ID), ("the start-up partition has another type", 1, "type", ri.BOOT_TYPE),
                                ("the root is gone from the table", 6, "number", 9)):
    table_ = {**before["table"], "partitions": [dict(p, **({key: other} if p["number"] == part_ else {})) for p in before["table"]["partitions"]]}
    check(f"another disk where {what}, in its old place", not ri.same_disk(before, {**now, "table": table_})[0])
check("  and where the table cannot be read", not ri.same_disk(before, {**now, "table": None})[0])


def same_now(read):
    """Install.same() with given partitions, where the disk's table is read so -> what it raised."""
    inst, kept_ = ri.Install.__new__(ri.Install), (ri.describe_min, ri.read_table)
    inst.t, inst.given, inst.seq = before, before["given"], "x"
    ri.describe_min, ri.read_table = lambda seq, parts: {k: v for k, v in now.items() if k != "table"}, read
    try:
        inst.same()
    except ri.Refuse as e:
        return str(e)
    finally:
        ri.describe_min, ri.read_table = kept_


got = same_now(lambda seq: before["table"]), same_now(lambda seq: table_), same_now(lambda seq: open(f"{os.devnull}/x"))
check("  the installer reads the table again each time", got[0] is None and "the disk changed" in got[1] and got[2], got)
table_ = {**before["table"], "partitions": [dict(p, **({"uuid": S_ID} if p["number"] == 3 else {})) for p in before["table"]["partitions"]]}
check("  the other partitions are not ours to compare", ri.same_disk(before, {**now, "table": table_})[0])
now["partitions"]["sdb6"]["start"] += 8
check("a given partition elsewhere: another disk", not ri.same_disk(before, now)[0])
del now["partitions"]["sdb6"]
check("and one that is gone", not ri.same_disk(before, now)[0])
plain = disk(trees["sdb"], signatures={"sdb": ["gpt"], "sdb3": None}, btrfs_devices={"sdb4": 2}, size=20 * GIB)
check("what other partitions hold is no reason where only given ones are written",
      ri.check_target(plain, RUN, 0, False, True)[0] and not ri.check_target(plain, RUN)[0])
for sig, code in ((["isw_raid_member"], "member"), (["LVM2_member"], "member"), (None, "unreadable")):
    ok, why = ri.check_target({**plain, "signatures": {"sdb": sig}}, RUN, 0, False, True)
    check(f"but what the disk itself is part of is ({sig})", not ok and why.code == code, why)
plain["mounted"] = {"sdb3 on /mnt"}
check("and one of them in use", not ri.check_target(plain, RUN, 0, False, True)[0])

# What is on a start-up partition, and what an installation of ours leaves of
# it. FAT tells no upper case from lower.
card = tempfile.mkdtemp(prefix="ri-esp-")


def on_esp(*names):
    shutil.rmtree(card)
    for name in names:
        os.makedirs(os.path.dirname(f"{card}/{name}"), exist_ok=True)
        with open(f"{card}/{name}", "wb") as f:
            f.write(name.encode() * 1000)


def boot_image(ident, more=b""):
    """The head of a PE file with an .osrel section of a system called ident."""
    text = f'NAME="x"\nID={ident}\nVERSION_ID=1\n'.encode()
    head = bytearray(b"MZ" + bytes(0x3a) + (0x80).to_bytes(4, "little") + bytes(0x40))
    head += b"PE\0\0" + bytes(2) + (2).to_bytes(2, "little") + bytes(12) + (0xf0).to_bytes(2, "little") + bytes(2 + 0xf0)
    for name, size, at in ((b".text", 9, 0x400), (b".osrel", len(text), 0x600)):
        head += name.ljust(8, b"\0") + size.to_bytes(4, "little") + bytes(8) + at.to_bytes(4, "little") + bytes(16)
    return bytes(head.ljust(0x600, b"\0")) + text + more


# The keys are made up, and so are the programs that they signed (rouge_signer).
MINE, OTHERS = b"key1", b"key2"
LOADER_ = ri.rouge_signer.made_program(b"loader", key=MINE, boot=True)
ri.SIGNED_LOADERS = tempfile.mkdtemp(prefix="ri-signed-")
for n_ in "x64", "aa64":
    with open(f"{ri.SIGNED_LOADERS}/systemd-boot{n_}.efi.signed", "wb") as f:
        f.write(ri.rouge_signer.made_program(b"this system's", key=MINE, boot=True))


def signed_image(ident, key):
    """boot_image, with a signature."""
    return ri.rouge_signer.made_program(b"image", key=key, verity=f"\nID={ident}\n").replace(b".cmdline", b".osrel\0\0")


THEIRS = ("vendorfw/firmware.tar", "EFI/Other/boot.efi", "loaders.txt")
IMAGE = "EFI/Linux/bootc/bootc_composefs-0a.efi"
# What an installation of ours leaves: file -> what is in it.
LEAVES = {"loader/loader.conf": b"#timeout 3\n#console-mode keep\n", "loader/entries/bootc_x-1.conf": f"title x\nuki /{IMAGE}\n".encode(),
          "loader/entries.srel": b"type1\n", "EFI/systemd/systemd-bootx64.efi": LOADER_, "EFI/BOOT/BOOTX64.EFI": LOADER_,
          "loader/rouge/setup.json": b"{}", "loader/random-seed": bytes(32), "loader/credentials/rouge.dev.authorized_keys.cred": b"ssh",
          IMAGE: boot_image("rouge")}
# And what goes with the screen of a computer that cannot start (T1540): the
# program as each start keeps it, a copy that was cut, an installation's words.
SCREENS = {ri.SCREEN_AT: boot_image(ri.SCREEN_ID), f"{ri.SCREEN_AT}.new": b"MZ", ri.SCREEN_WORDS: b"installation\n"}
LEAVES.update(SCREENS)


def on_card(files):
    on_esp(*THEIRS)
    for name, data in files.items():
        os.makedirs(os.path.dirname(f"{card}/{name}"), exist_ok=True)
        with open(f"{card}/{name}", "wb") as f:
            f.write(data)


ri.OS_RELEASE = os.path.join(tempfile.mkdtemp(prefix="ri-os-"), "os-release")
with open(ri.OS_RELEASE, "w") as f:
    f.write('NAME="Rouge"\nID=rouge\n')
on_card(LEAVES)
at, rest = ri.under(card, ri.ESP_PLACES)
check("our places on a start-up partition, and the rest", len(at) == len(LEAVES)
      and sorted(os.path.relpath(f, card) for f in rest) == sorted(THEIRS), (at, rest))
check("in any case of letters", len(ri.under(card, [p.upper() for p in ri.ESP_PLACES])[0]) == len(LEAVES))


def seen_esp(left=False):
    """What see_esp says of card; left: whether an installation of ours was cut
    there, by our own record."""
    return ri.see_esp(card, "x86_64", left)


seen_ = seen_esp()
s_ = os.statvfs(card)
check("the room counts what is ours as gone", seen_["room"] > s_.f_bavail * s_.f_frsize - (64 << 20)
      and seen_["there"] == sorted(LEAVES) and seen_["others"] is True, seen_)
check("a boot image says whose it is", ri.boot_image_id(f"{card}/{IMAGE}") == "rouge", ri.boot_image_id(f"{card}/{IMAGE}"))
check("another file says nothing", ri.boot_image_id(f"{card}/loaders.txt") is None)
THEIR_IMAGE, UNNAMED = "EFI/Linux/other.efi", "EFI/Linux/bootc/6f1c1d1e-0a0b-4c0d-8e0f-0123456789ab"
ENTRY, HALF_LOADER = "loader/entries/bootc_x-1.conf", "EFI/systemd/.#systemd-bootx64.efi0123456789abcdef"
BY_OTHERS = ri.rouge_signer.made_program(b"theirs", key=OTHERS, boot=True)
NO_IMAGE = {n: d for n, d in LEAVES.items() if n != IMAGE}
# files -> those that are not ours: in the ordinary way, and where our own record
# says that an installation of ours was cut there ("same": the same ones).
for what, files, want, cut_ in (
        ("what an installation of ours left", LEAVES, [], "same"),
        ("its boot images alone, as a cut in the clearing leaves them", {IMAGE: LEAVES[IMAGE]}, [], "same"),
        ("nothing", {}, [], "same"),
        ("another system's image in the same folder", {**LEAVES, IMAGE: boot_image("other")},
         [ENTRY, "loader/entries.srel", "loader/loader.conf", "loader/random-seed", IMAGE], [ENTRY, IMAGE]),
        ("a second image there of another system", {**LEAVES, "EFI/Linux/bootc/bootc_composefs-0b.efi": boot_image("other")},
         ["EFI/Linux/bootc/bootc_composefs-0b.efi"], "same"),
        ("one of ours by another name", {**LEAVES, "EFI/Linux/bootc/b.efi": boot_image("rouge")}, ["EFI/Linux/bootc/b.efi"], "same"),
        ("another file among our boot images", {**LEAVES, "EFI/Linux/bootc/note.txt": b"x"}, ["EFI/Linux/bootc/note.txt"], "same"),
        ("another system's image beside our folder", {**LEAVES, THEIR_IMAGE: boot_image("rouge")}, [THEIR_IMAGE], "same"),
        ("  and nothing at our places: our loader would start it too", {THEIR_IMAGE: boot_image("other")}, [THEIR_IMAGE], "same"),
        ("a file by the name of the folder of all boot images", {"EFI/Linux": b"x"}, ["EFI/Linux"], "same"),
        ("an entry of another system", {**LEAVES, "loader/entries/other.conf": b"linux /vmlinuz\n"}, ["loader/entries/other.conf"], "same"),
        ("  whose name is in capitals", {**LEAVES, "loader/entries/OTHER.CONF": b"linux /vmlinuz\n"}, ["loader/entries/OTHER.CONF"], "same"),
        ("  by a name like ours", {**LEAVES, "loader/entries/bootc_y-1.conf": b"linux /vmlinuz\n"}, ["loader/entries/bootc_y-1.conf"], "same"),
        ("  that names our image", {**LEAVES, "loader/entries/other.conf": LEAVES[ENTRY]}, ["loader/entries/other.conf"], "same"),
        ("an entry for no image", {**LEAVES, "loader/entries/bootc_y-1.conf": b"title x\n"}, ["loader/entries/bootc_y-1.conf"], "same"),
        ("an entry for an image that is not there", {**LEAVES, "loader/entries/bootc_y-1.conf": LEAVES[ENTRY].replace(b"-0a", b"-0b")},
         ["loader/entries/bootc_y-1.conf"], []),
        ("a counted entry of ours, and a staged one", {**LEAVES, "loader/entries/bootc_y+2-1.conf": LEAVES[ENTRY],
                                                       "loader/entries.staged/bootc_z-1.conf": LEAVES[ENTRY]}, [], "same"),
        ("a staged entry of another system", {**LEAVES, "loader/entries.staged/other.conf": b"linux /vmlinuz\n"},
         ["loader/entries.staged/other.conf"], "same"),
        ("another file of a loader's", {**LEAVES, "loader/addons/x.efi": b"MZ", "loader/keys/auto/PK.auth": b"x"},
         ["loader/addons/x.efi", "loader/keys/auto/PK.auth"], "same"),
        ("settings of a loader", {**LEAVES, "loader/loader.conf": b"#timeout 3\ndefault other.conf\n"}, ["loader/loader.conf"], "same"),
        ("another loader's kind of entries", {**LEAVES, "loader/entries.srel": b"type2\n"}, ["loader/entries.srel"], "same"),
        ("another loader where the firmware looks", {**LEAVES, "EFI/BOOT/BOOTX64.EFI": b"another"}, ["EFI/BOOT/BOOTX64.EFI"], "same"),
        ("the same loader, signed by somebody else", {**LEAVES, "EFI/systemd/systemd-bootx64.efi": BY_OTHERS},
         ["EFI/systemd/systemd-bootx64.efi"], "same"),
        ("  who signed the boot image too", {**LEAVES, "EFI/systemd/systemd-bootx64.efi": BY_OTHERS, IMAGE: signed_image("rouge", OTHERS)},
         [], "same"),
        ("  who signed another system's image", {**LEAVES, "EFI/systemd/systemd-bootx64.efi": BY_OTHERS,
                                                 "EFI/Linux/bootc/bootc_composefs-0b.efi": signed_image("other", OTHERS)},
         ["EFI/Linux/bootc/bootc_composefs-0b.efi", "EFI/systemd/systemd-bootx64.efi"], "same"),
        ("a program of ours that is no loader", {**LEAVES, "EFI/BOOT/BOOTX64.EFI": ri.rouge_signer.made_program(b"x", key=MINE)},
         ["EFI/BOOT/BOOTX64.EFI"], "same"),
        ("no boot image", NO_IMAGE, [ENTRY, "loader/entries.srel", "loader/loader.conf", "loader/random-seed"], []),
        ("an installation from before the screen", {n: d for n, d in LEAVES.items() if n not in SCREENS}, [], "same"),
        ("the screen and its words, as a cut before the image leaves them", SCREENS, [], "same"),
        ("a loader beside them that names nothing", {**SCREENS, "EFI/systemd/systemd-bootx64.efi": LOADER_,
                                                     "EFI/BOOT/BOOTX64.EFI": LOADER_}, [], "same"),
        ("the words alone", {ri.SCREEN_WORDS: b"installation\n"}, [], "same"),
        ("a cut copy of the screen alone", {f"{ri.SCREEN_AT}.new": b""}, [], "same"),
        ("a loader's settings beside those two", {ri.SCREEN_WORDS: b"", f"{ri.SCREEN_AT}.new": b"", "loader/loader.conf": b""},
         ["loader/loader.conf"], []),
        ("another program by the screen's name", {**LEAVES, ri.SCREEN_AT: boot_image("other")}, [ri.SCREEN_AT], "same"),
        ("our own image by the screen's name", {**LEAVES, ri.SCREEN_AT: boot_image("rouge")}, [ri.SCREEN_AT], "same"),
        ("another file beside the words", {**LEAVES, "EFI/rouge/grubx64.efi": b"MZ"}, ["EFI/rouge/grubx64.efi"], "same"),
        ("another file in that folder, and nothing else", {"EFI/rouge/grubx64.efi": b"MZ"}, ["EFI/rouge/grubx64.efi"], "same"),
        ("an entry for the screen", {**LEAVES, "loader/entries/bootc_s.conf": f"efi /{ri.SCREEN_AT}\n".encode()},
         ["loader/entries/bootc_s.conf"], "same"),
        ("a boot image that is empty, as a cut leaves it", {**LEAVES, IMAGE: b""},
         [ENTRY, "loader/entries.srel", "loader/loader.conf", "loader/random-seed", IMAGE], []),
        ("one that says nothing and is not empty", {**LEAVES, IMAGE: b"MZ" * 99}, None, [IMAGE, ENTRY]),
        ("files by the names they have until they are whole", {
            **LEAVES, UNNAMED: b"MZ", HALF_LOADER: b"MZ", "loader/entries/6f1c1d1e-0a0b-4c0d-8e0f-0123456789ab": b"title"},
         [HALF_LOADER, "loader/entries/6f1c1d1e-0a0b-4c0d-8e0f-0123456789ab", UNNAMED], []),
        ("  one of them another system's whole image", {**LEAVES, UNNAMED: boot_image("other")}, [UNNAMED], "same"),
        ("a file by a name like that somewhere else", {**LEAVES, "loader/6f1c1d1e-0a0b-4c0d-8e0f-0123456789ab": b""},
         ["loader/6f1c1d1e-0a0b-4c0d-8e0f-0123456789ab"], "same"),
        ("a file in the place of a folder", {"EFI": b"x"}, ["EFI"], "same"),
        ("  and of the next one", {"EFI/BOOT": b"x"}, ["EFI/BOOT"], "same"),
        ("  and of the loader's", {"loader": b"x"}, ["loader"], "same")):
    on_card({n: d for n, d in files.items()} if "EFI" not in files else {})
    if "EFI" in files:
        shutil.rmtree(f"{card}/EFI")
        with open(f"{card}/EFI", "wb") as f:
            f.write(b"x")
    for left_, wanted in ((False, want), (True, want if cut_ == "same" else cut_)):
        got = seen_esp(left_)["strange"]
        check(f"not known for ours{', after a cut' if left_ else ''}: {what}", wanted is None and IMAGE in got or got == sorted(wanted or []), got)
# A cut in the clearing, at each place: what is left is known by what it says,
# also where the root was made anew since and names nothing.
for what, files in (("a whole installation", LEAVES), ("the screen alone", SCREENS)):
    for n in range(len(ri.ESP_PLACES) + 1):
        on_card(files)
        for place in ri.ESP_PLACES[:n]:
            shutil.rmtree(f"{card}/{place}") if os.path.isdir(f"{card}/{place}") else os.path.lexists(
                f"{card}/{place}") and os.unlink(f"{card}/{place}")
        got = seen_esp()
        check(f"ours after a cut in the clearing of {what}, {n} places gone", not got["strange"], got)
# A file that a cut left with a broken chain cannot be read to its end.
on_card(LEAVES)
real_open = open


def broken_file(name, error=errno.EIO):
    def opened(f, *a, **kw):
        if str(f).endswith(name):
            raise OSError(error, "x", f)
        return real_open(f, *a, **kw)
    ri.open = opened
    try:
        return [seen_esp(True)["strange"], raises(lambda: seen_esp())]
    finally:
        del ri.open


def raises(ask):
    try:
        ask()
    except OSError as e:
        return e.errno
    return None


for name_ in IMAGE, ENTRY, "loader/loader.conf", ri.SCREEN_AT:
    got = broken_file(name_)
    check(f"a file that cannot be read is a piece after a cut, and else an error: {name_}", got == [[], errno.EIO], got)
got = raises(lambda: broken_file(IMAGE, errno.EACCES))
check("  another error is one after a cut too", got == errno.EACCES, got)
check("a computer's own boot pieces are none of ours", not [
    n for n in ("m1n1/boot.bin", "m1n1/boot-7-0011223344556677.bin", "vendorfw/firmware.cpio")
    for p_ in ri.ESP_PLACES if (n.lower() + "/").startswith(p_.lower() + "/")])
on_card(LEAVES)
X64, AA64 = ri.FALLBACK["x86_64"], ri.FALLBACK["aarch64"]
top_ = tempfile.mkdtemp(prefix="ri-store-")


def store(*contents):
    """The top of a root whose system, finished or not, has these files."""
    for data in contents:
        with open(f"{top_}/file", "wb") as f:
            f.write(data)
        digest = ri.verity(f"{top_}/file")
        for subvol in (ri.OS_SUBVOL, ri.UNFINISHED_SUBVOL):
            os.makedirs(f"{top_}/{subvol}/composefs/objects/{digest[:2]}", exist_ok=True)
            open(f"{top_}/{subvol}/composefs/objects/{digest[:2]}/{digest[2:]}", "w").close()
    return f"{top_}/{ri.OS_SUBVOL}/composefs"


HERE = store(LOADER_, LEAVES[IMAGE])
for size, want in ((0, "ccf9e5aea1c2a64efa2f2354a6024b90"), (1, "9fcf5172b085b1c8f9365eecb37a1869"),
                   (4096, "7bf994782b368ecc4e20ce9144701b1a"), (4097, "97a1e45daaa69bd7b31908cf835318ba"),
                   (262144, "f3d1adb48d9e641487f0674034e494b8"), (262145, "db774f463acc1e672e4da91d045eb146")):
    with open(f"{top_}/file", "wb") as f:
        f.write((bytes(range(251)) * (size // 251 + 1))[:size])
    check(f"the fs-verity digest of {size} bytes, as `fsverity digest --hash-alg=sha512` has it",
          ri.verity(f"{top_}/file").startswith(want), ri.verity(f"{top_}/file"))
check("a start-up partition that a start goes through", ri.can_start(card, X64, HERE))
check("not on another architecture", not ri.can_start(card, AA64, HERE))
for gone in ("EFI/BOOT/BOOTX64.EFI", "loader/entries/bootc_x-1.conf", IMAGE):
    on_card({n: d for n, d in LEAVES.items() if n != gone})
    check(f"nor without {gone}, whatever else is there", not ri.can_start(card, X64, HERE))
    check("  a boot partition: the same, but for the loader, which is not on it", ri.can_start(card, None, HERE) is (gone == X64))
for bad in ("EFI/BOOT/BOOTX64.EFI", IMAGE):
    for what, data in (("empty", b""), ("cut short", LEAVES[bad][:-1]), ("of its length, with other bytes", b"x" * len(LEAVES[bad]))):
        on_card({**LEAVES, bad: data})
        check(f"nor with {bad} {what}", not ri.can_start(card, X64, HERE))
on_card(LEAVES)
if os.geteuid():
    os.chmod(f"{card}/vendorfw", 0)
    for what, ask in (("the files that stay", lambda: ri.under(card, ())), ("the boot files", lambda: ri.boot_files(card))):
        try:
            ask()
            raised = False
        except OSError:
            raised = True
        check(f"a folder that cannot be read is an error: {what}", raised)
    os.chmod(f"{card}/vendorfw", 0o755)

# On a start-up partition that stays another system's (task T1619).
WIN = "EFI/Microsoft/Boot/bootmgfw.efi"
WINDOWS = {WIN: boot_image("w", b"windows" * 99), "EFI/Boot/bootx64.efi": boot_image("w", b"fallback" * 99),
           "EFI/Microsoft/Boot/BCD": b"list"}
OURS_THERE, HALF = "EFI/ROUGE/BOOTX64.EFI", "EFI/ROUGE/BOOTX64.NEW"
check("our loader on a shared start-up partition has a short name in capitals: FAT keeps no second one of it",
      ri.OWN_LOADER == {"x86_64": OURS_THERE, "aarch64": "EFI/ROUGE/BOOTAA64.EFI"} and all(
          re.fullmatch(r"[A-Z0-9]{1,8}(\.[A-Z0-9]{1,3})?", part) for f in (*ri.OWN_LOADER.values(), HALF) for part in f.split("/")))
SD_BOOT = ri.rouge_signer.made_program(b"the image's", bytes(range(1, 256)) * 20, key=MINE, boot=True)
store(SD_BOOT)


def fill(folder, files):
    shutil.rmtree(folder, ignore_errors=True)
    for name, data in files.items():
        os.makedirs(os.path.dirname(f"{folder}/{name}"), exist_ok=True)
        with open(f"{folder}/{name}", "wb") as f:
            f.write(data)


def holds(folder):
    """What fill() would make it from."""
    found = {}
    for f in ri.under(folder, ())[1]:
        with open(f, "rb") as s:
            found[os.path.relpath(f, folder)] = s.read()
    return found




def seen_shared(files, signed=None):
    """What is not ours there. signed: who signed our boot images, where that is
    not who signed the installing system's loader."""
    fill(card, files)
    return ri.see_shared(card, "x86_64", signed or ri.own_signers("x86_64"))["strange"]


check("the other system's own files are not where a loader like ours reads", seen_shared(WINDOWS) == [])
got = seen_shared({**WINDOWS, "loader/loader.conf": b"", "EFI/systemd/systemd-bootx64.efi": SD_BOOT, IMAGE: b"", "loader/a\x1bb": b""})
check("  what is there counts, each file of it", len(got) == 4 and {
    "loader/loader.conf", "EFI/systemd/systemd-bootx64.efi", IMAGE} < set(got) and not any("\x1b" in f for f in got), got)
WHOLE_ = open(f"{ri.SIGNED_LOADERS}/systemd-bootx64.efi.signed", "rb").read()
for what, files, want in (
        ("our loader, by its signature", {OURS_THERE: SD_BOOT}, []),
        ("both its names", {OURS_THERE: SD_BOOT, HALF: LOADER_}, []),
        ("what a cut leaves of a copy", {HALF: WHOLE_[:900]}, []),
        ("  the whole of it", {HALF: WHOLE_}, []),
        ("  nothing of it yet", {HALF: b""}, []),
        ("  with something behind it", {HALF: WHOLE_ + b"x" * 9}, [HALF]),
        ("  with another byte in it", {HALF: WHOLE_[:899] + bytes([WHOLE_[899] ^ 1])}, [HALF]),
        ("  by our loader's own name, which it gets once it is whole", {OURS_THERE: WHOLE_[:900]}, [OURS_THERE]),
        ("  an empty file by that", {OURS_THERE: b""}, [OURS_THERE]),
        ("a half of somebody else's", {HALF: BY_OTHERS[:900]}, [HALF]),
        ("the whole of it", {HALF: BY_OTHERS}, [HALF]),
        ("a loader that somebody else signed", {OURS_THERE: BY_OTHERS}, [OURS_THERE]),
        ("one that nobody signed", {OURS_THERE: ri.rouge_signer.made_program(b"x", boot=True)}, [OURS_THERE]),
        ("another program of ours", {OURS_THERE: ri.rouge_signer.made_program(b"x", key=MINE)}, [OURS_THERE]),
        ("another file beside our loader", {OURS_THERE: SD_BOOT, "EFI/ROUGE/notes.txt": b"x"}, ["EFI/ROUGE/notes.txt"]),
        ("another computer's loader", {"EFI/ROUGE/BOOTAA64.EFI": SD_BOOT}, ["EFI/ROUGE/BOOTAA64.EFI"]),
        ("a folder there", {"EFI/ROUGE/more/x": b"x"}, ["EFI/ROUGE/more"]),
        ("a folder by our loader's name", {f"{OURS_THERE}/x": b"x"}, [OURS_THERE]),
        ("a file by our folder's name", {"EFI/ROUGE": b"x"}, ["EFI/ROUGE"])):
    got = seen_shared({**WINDOWS, **files})
    check(f"on a shared start-up partition, {what}: {want or 'taken'}", got == want, got)
kept_at, ri.KEPT_LOADER = ri.KEPT_LOADER, tempfile.mkdtemp(prefix="ri-kept-")
kept_ = ri.rouge_signer.made_program(b"kept", b"of the image", key=MINE, boot=True)
got = [seen_shared({**WINDOWS, HALF: kept_[:1100]})]
fill(ri.KEPT_LOADER, {"systemd-bootx64.efi": kept_})
got.append(seen_shared({**WINDOWS, HALF: kept_[:1100]}))
shutil.rmtree(ri.KEPT_LOADER)
ri.KEPT_LOADER = kept_at
check("  a half of the loader that the image brings, once that is known", got == [[HALF], []], got)
got = [seen_shared({**WINDOWS, n: BY_OTHERS}, ri.signers(f"{card}/{OURS_THERE}") if n == OURS_THERE and os.path.exists(f"{card}/{OURS_THERE}")
                   else ri.rouge_signer.signers(BY_OTHERS)) for n in (OURS_THERE, HALF)]
check("  a loader by who signed our boot images on the boot partition", got == [[], []], got)

# FAT finds a file by its short name too, and the folder's list has the long one.
real_listdir = os.listdir


def listed_as(files, shown, see):
    """see(card) with these files, where one name of a list is another, or there twice."""
    fill(card, files)
    os.listdir = lambda p: [x for n in real_listdir(p) for x in ([n] * 2 if shown.get(n) == "twice" else [shown.get(n, n)])]
    try:
        return see(card)
    finally:
        os.listdir = real_listdir


for what, files, shown, want in (
        ("the loader's folder", {"loader/x": b"x"}, {"loader": "loader-of-somebody"}, {"loader"}),
        ("the folder of all loaders", {"EFI/BOOT/BOOTX64.EFI": b"x"}, {"EFI": "EFI folder"}, {"EFI"}),
        ("one of our boot images", {IMAGE: b"x"}, {"bootc": "bootc-of-somebody"}, {"EFI/Linux/bootc"}),
        ("the fallback file", {"EFI/BOOT/BOOTX64.EFI": b"x"}, {"BOOTX64.EFI": "bootx64 of somebody.efi"}, {"EFI/BOOT/BOOTX64.EFI"}),
        ("it is there twice", {"EFI/BOOT/BOOTX64.EFI": SD_BOOT}, {"BOOTX64.EFI": "twice"}, {"EFI/BOOT/BOOTX64.EFI"}),
        ("the folder of all loaders is", {"EFI/BOOT/BOOTX64.EFI": SD_BOOT}, {"EFI": "twice"}, {"EFI"})):
    got = listed_as(files, shown, lambda folder: ri.by_other_names(folder, ri.ESP_PLACES))
    check(f"a path of ours that leads to something with another name: {what}", got == want, got)
    got = listed_as(files, shown, lambda folder: ri.strangers(folder, "x86_64", True)[0])
    check("  refused on the boot partition, also after a cut", want <= set(got), got)
got = listed_as({**WINDOWS, OURS_THERE: SD_BOOT}, {"ROUGE": "Rouge of somebody"}, lambda folder: ri.see_shared(folder, "x86_64", ri.own_signers("x86_64")))
check("  and our folder on a shared start-up partition", "EFI/ROUGE" in got["strange"], got)
for n in "EFI", "ROUGE", "BOOTX64.EFI", "BOOTX64.NEW":
    got = listed_as({**WINDOWS, OURS_THERE: SD_BOOT, HALF: SD_BOOT}, {n: "twice"}, lambda folder: ri.see_shared(folder, "x86_64", ri.own_signers("x86_64")))
    check(f"  and {n} there twice, of which one can be somebody's", [f for f in got["strange"] if f.endswith(n)], got)
got = listed_as({n: d for n, d in LEAVES.items()}, {"loader": "LOADER", "EFI": "efi", "BOOT": "Boot"},
                lambda folder: ri.by_other_names(folder, ri.ESP_PLACES))
check("  another case of letters is the same name", got == set(), got)
check("  a file by the name of the folder of all loaders", seen_shared({"EFI": b"x"}) == ["EFI"])
fill(card, {**WINDOWS, OURS_THERE: b"M" * (1 << 20), HALF: b"M" * (1 << 20), "EFI/ROUGE/x": b"M"})
kept_statvfs, os.statvfs = os.statvfs, lambda f: types.SimpleNamespace(f_bavail=7, f_frsize=4096)
got = ri.see_shared(card, "x86_64", ri.own_signers("x86_64"))
os.statvfs = kept_statvfs
check("  the room counts our two names as gone, and nothing else", got == {"strange": [OURS_THERE, HALF, "EFI/ROUGE/x"], "room": (7 + 256 + 256) * 4096}, got)

# What fsck.vfat says: a mark, and damage. What each answer means is tried in
# rouge_signer's self-test: one rule for this program and shared-efi.
DIRTY = """fsck.fat 4.2 (2021-01-31)
There are differences between boot sector and its backup.
This is mostly harmless. Differences: (offset:original/backup)
  65:01/00
  Not automatically fixing this.
Dirty bit is set. Fs was not properly unmounted and some data may be corrupt.
 Automatically removing dirty bit.
%s
Leaving filesystem unchanged.
/dev/disk/by-diskseq/7-part1: 6 files, 1029/130811 clusters
"""


# A root, from its top.
top = tempfile.mkdtemp(prefix="ri-top-")
check("no system in a root", ri.see_root(top) == {"has_os": False, "note": None}, ri.see_root(top))
os.mkdir(f"{top}/{ri.OS_SUBVOL}")
with open(f"{top}/{ri.ESP_NOTE}", "w") as f:
    f.write(E_ID + "\n")
check("a system, and the start-up partition named", ri.see_root(top) == {"has_os": True, "note": E_ID}, ri.see_root(top))


def looked(answer=None, mounts=None, holds=("btrfs",)):
    """The root's facts after look_into, with a lookup that answers so."""
    kept = ri.sh, ri.journal, ri.mounted_at, ri.zeros, os.lstat
    asked = []

    def mounted(node, fstype, options, see):
        asked.append((node, fstype, options))
        if mounts:
            raise mounts
        return see(top)

    def lstat(p, *a, **kw):
        if answer and str(p).endswith(ri.OS_SUBVOL):
            raise answer
        return kept[4](p, *a, **kw)
    ri.sh, ri.journal, ri.mounted_at, ri.zeros, os.lstat = (lambda *a, **kw: ri.Ran(0, "", "")), (lambda m: None), mounted, (
        lambda *a, **kw: True), lstat
    try:
        t = {**given(root={"holds": list(holds), "label": ri.UNFINISHED}, esp={"holds": []}), "diskseq": 7}
        ri.look_into(t, "x86_64")
        return t, asked
    finally:
        ri.sh, ri.journal, ri.mounted_at, ri.zeros, os.lstat = kept


t, asked = looked()
check("a root is looked into from its own top, without its log", asked == [
    ("/dev/disk/by-diskseq/7-part6", "btrfs", "ro,subvolid=5,rescue=nologreplay")], asked)
check("a system there is seen", t["given"]["root"]["has_os"] is True, t["given"]["root"])
t, _ = looked(FileNotFoundError(2, "x"))
check("no such file: there is none", t["given"]["root"]["has_os"] is False)
for what, error in (("a lookup that fails", {"answer": OSError(5, "Input/output error")}),
                    ("a mount that fails", {"mounts": ri.ToolFailed("mount failed")})):
    t, _ = looked(**error)
    ok, why = ri.check_inside(t["given"])
    check(f"{what} never says that there is none", t["given"]["root"]["has_os"] is None and not ok and why.code == "unreadable", why)
t, _ = looked(holds=())
check("an empty start-up partition has room for its own file system taken off",
      t["given"]["esp"]["room"] == ri.ESP_BYTES - ri.FAT_ITSELF and t["given"]["esp"]["blank"] is True, t["given"]["esp"])
t["given"]["esp"]["room"] = ri.ESP_ROOM - ri.FAT_ITSELF
check("so one of 512 MiB is refused at once, not after a cut", ri.check_inside(t["given"])[1].code == "esp_room")


def looked_damaged(note, theirs=WINDOWS, ours=LEAVES, said=(CLEAN, CLEAN), status=1, lost=()):
    """A start-up partition that stays another system's with the files `theirs`,
    a boot partition with `ours`, what the check says of each (ending with
    status where that is not CLEAN), and an unfinished root with this note,
    looked into, with the unknown contents of `lost` given up -> (allowed or the
    refusal's code, whether the boot partition may be made anew, the refusal)."""
    kept = ri.sh, ri.journal, ri.mounted_at, ri.zeros, ri.see_root
    folders = {n: tempfile.mkdtemp(prefix="ri-damaged-") for n in ("part1", "part8")}
    fill(folders["part1"], theirs)
    fill(folders["part8"], ours)
    os.makedirs(folders["part8"], exist_ok=True)
    says = dict(zip(("part1", "part8"), said))
    ri.sh = lambda tool, *a, **kw: ri.Ran(status if says[a[-1][-5:]] != CLEAN else 0, says[a[-1][-5:]], "")
    ri.journal, ri.zeros, ri.see_root = (lambda m: None), (lambda *a, **kw: True), (lambda f: {"has_os": False, "note": note})
    ri.mounted_at = lambda node, fstype, options, see: see(folders.get(node[-5:], top))
    try:
        t = {**given(root=LEFT, boot=FAT), "diskseq": 7}
        ri.look_into(t, "x86_64")
        ok, why = ri.check_inside(t["given"], lost)
        return ok or why.code, t["given"]["boot"]["anew"], why
    finally:
        ri.sh, ri.journal, ri.mounted_at, ri.zeros, ri.see_root = kept
        for folder in folders.values():
            shutil.rmtree(folder)


CHAIN = DIRTY % "/x\n  Contains a free cluster (595). Assuming EOF."
ONLY_OURS = {n: d for n, d in LEAVES.items() if n not in THEIRS}
OURS_BROKEN = {"note": B_ID, "ours": ONLY_OURS, "said": (CLEAN, CHAIN)}
for what, args, want in (
        ("nothing", {"note": B_ID}, (True, False)),
        ("the shared one, also after a cut of ours", {"note": B_ID, "said": (CHAIN, CLEAN)}, ("damaged", False)),
        ("  with our loader there", {"note": B_ID, "theirs": {**WINDOWS, OURS_THERE: SD_BOOT}, "said": (CHAIN, CLEAN)}, ("damaged", False)),
        ("  whatever a person gives up", {"note": B_ID, "said": (CHAIN, CLEAN), "lost": [E_ID, B_ID]}, ("damaged", False)),
        ("ours, after a cut, where only our files are seen", OURS_BROKEN, ("not_blank", True)),
        ("  given up by a person", {**OURS_BROKEN, "lost": [B_ID]}, (True, True)),
        ("  another one given up", {**OURS_BROKEN, "lost": [R_ID, E_ID]}, ("not_blank", True)),
        ("  the same with nothing in it", {**OURS_BROKEN, "ours": {}}, ("not_blank", True)),
        ("  where others' files are", {**OURS_BROKEN, "ours": {**ONLY_OURS, "m1n1/boot.bin": b"x"}, "lost": [B_ID]}, ("damaged", False)),
        ("  where a boot image of another system is", {**OURS_BROKEN, "ours": {**ONLY_OURS, THEIR_IMAGE: boot_image("other")},
                                                       "lost": [B_ID]}, ("damaged", False)),
        ("  where a file of others is at our places", {**OURS_BROKEN, "ours": {**ONLY_OURS, "loader/entries/other.conf": b"x"},
                                                       "lost": [B_ID]}, ("damaged", False)),
        ("  where the root names none", {**OURS_BROKEN, "note": None}, ("not_blank", True)),
        ("ours, by a check that ends as if all were well", {**OURS_BROKEN, "status": 0}, ("not_blank", True)),
        ("the shared one, by the same", {"note": B_ID, "said": (CHAIN, CLEAN), "status": 0}, ("damaged", False)),
        ("both", {**OURS_BROKEN, "said": (CHAIN, CHAIN)}, ("damaged", True))):
    got = looked_damaged(**args)
    check(f"damage on {what}: {want}", got[:2] == want, got)
SIGNED_SO = {**ONLY_OURS, IMAGE: signed_image("rouge", OTHERS)}
got = [looked_damaged(None, {**WINDOWS, OURS_THERE: BY_OTHERS}, x)[0] for x in (SIGNED_SO, ONLY_OURS, {})]
check("a loader there counts as ours by who signed our boot images beside it", got == [True, "other_loader", "other_loader"], got)
got = looked_damaged(B_ID, said=(CLEAN.replace("\n/dev", "\n   \n/dev"), CLEAN))
check("  a line of spaces is an answer that is not known", got[0] == "damaged" and "None" not in got[2], got)
shutil.rmtree(top)


# A mount for a look: the first error is told, and nothing is lost.
def mounting(see=lambda f: "seen", **fails):
    """mounted_at() with programs that fail as told -> (result or error, journal, folder left)."""
    folder, lines = tempfile.mkdtemp(prefix="ri-mount-"), []
    kept = ri.sh, ri.journal, tempfile.mkdtemp

    def sh(name, *args, check=True, **kw):
        if name in fails:
            if name == "umount":
                open(f"{folder}/busy", "w").close()
            if check:
                raise fails[name]
        return ri.Ran(1 if name in fails else 0, "", "")
    ri.sh, ri.journal, tempfile.mkdtemp = sh, lines.append, lambda **kw: folder
    try:
        r = ri.mounted_at("/dev/x", "vfat", "ro", see)
    except BaseException as e:  # noqa: BLE001
        r = e
    finally:
        ri.sh, ri.journal, tempfile.mkdtemp = kept
    left = os.path.isdir(folder)
    shutil.rmtree(folder, ignore_errors=True)
    return r, lines, left


def broken(folder):
    raise OSError(5, "Input/output error")


r, lines, left = mounting()
check("a look at a mounted file system", r == "seen" and not lines and not left, (r, lines, left))
r, lines, left = mounting(broken)
check("its error is told, and nothing stays", isinstance(r, OSError) and r.errno == 5 and not left, (r, lines, left))
r, lines, left = mounting(broken, umount=ri.ToolFailed("busy"))
check("the first error is told, and what stays mounted noted", isinstance(r, OSError) and r.errno == 5 and lines and left, (r, lines))
r, lines, left = mounting(umount=ri.ToolFailed("busy"))
check("one that stays mounted after a good look is an error", isinstance(r, ri.ToolFailed) and lines, (r, lines))
r, lines, left = mounting(mount=ri.ToolFailed("mount failed"))
check("a mount that fails leaves no folder", isinstance(r, ri.ToolFailed) and not left and not lines, (r, lines, left))
two_ = kept_install.__new__(kept_install)
two_.mounts, kept_sh = ["/a", "/b", "/c"], ri.sh
ri.sh = lambda name, *a, **kw: ri.Ran(1 if a[-1] == "/b" else 0, "", "busy")
errors = two_.unmount_all()
check("a mount that stays is kept, to be tried again", len(errors) == 1 and two_.mounts == ["/b"], (errors, two_.mounts))
ri.sh = kept_sh

# One installation at a time.
one = ri.only_one()
refused("a second installation on this computer", ri.only_one, "another installation is running")
os.close(one)
one = ri.only_one()
os.close(one)

# The question.
import contextlib
import re
import io


LISTED = "NAME SIZE TYPE FSTYPE LABEL\nsdb 64G disk\nsdb1 1G part vfat\nsdb2 16M part\nsdb6 23G part\nsdb7 4G part\n"


def question(listed=LISTED, **facts):
    t = {**given(**facts), "size": 64 << 30, "diskseq": 7, "model": "", "serial": "", "wwn": "", "transport": "", "links": []}
    text, kept_sh = io.StringIO(), ri.sh
    ri.sh = lambda *a, **kw: ri.Ran(0, listed, "")
    try:
        with contextlib.redirect_stdout(text):
            ri.show(t, {"shown": "x"}, "y", [])
    finally:
        ri.sh = kept_sh
    return t, text.getvalue()


t, text = question(swap={})
check("the question says that little room is left (D463)", "NOTE:     This is less than 100 GB: about 4 GB are left" in text, text)
for size, swap, want in ((64 * 10 ** 9, 0, "43"), (64 * 10 ** 9, 16 << 30, "25"), (99 * 10 ** 9, 0, "78"),
                         (100 * 10 ** 9, 0, None), (20 * 10 ** 9, 0, "0")):
    why = ri.little_room(size, swap)
    check(f"  a disk of {size // 10 ** 9} GB with {swap >> 30} GiB of swap: {want}", (why and why.code) == (want and "little_room")
          and (not want or f"about {want} GB are left" in why and why.names["size_bytes"] == str(size)), why)
check("the question names each partition, by name and id", all(w in text for w in (
    "/dev/sdb6", R_ID, "/dev/sdb1", E_ID, "/dev/sdb7", S_ID, "leaves the rest", "its files stay",
    "for swap; nothing is written to it now, and a later version of this system writes over whatever it holds"))
      and "whole disk" not in text, text)
check("and lists the disk's others as what stays", re.search(r"STAYS as it is:\n +NAME.*\n +sdb2 .*\n  the image", text), text)
check("or says that there is none", "(no other partition)" in question(LISTED.replace("sdb2 16M part\n", ""), swap={})[1])
check("and takes the root partition's name for a yes", ri.target_name(t) == "sdb6" and ri.target_name({"name": "sdb"}) == "sdb")
check("nothing recognised, and nothing there", "recognised in it, and whatever" in text and "not empty" not in text, text)
check("nothing recognised, but not empty", "recognised in it, but it is not empty, and whatever it holds is erased"
      in question(root={"blank": False})[1])
check("where the partition is", "from 0.0 GiB on" in text and re.search(r"sdb6, 23.0 GiB, from \d+\.\d GiB on", text), text)
t, text = question(root=LEFT, esp={"there": ["loader", ri.ESP_OURS]})
check("the question names what is replaced on the start-up partition",
      "which an earlier installation left and which are replaced:\n              loader\n              EFI/Linux/bootc\n" in text
      and "did not finish" in text
      and "the system goes here; what an installation left is erased, and whatever was put there since is lost too\n" in text, text)
_, text = question(root=LEFT, esp={"anew": True, "damage": "x"})
check("  and a damaged one that was given up as erased", re.search(
    r"ERASED: +/dev/sdb1, .*\n.*its file system is damaged, and whatever it holds is erased\n", text)
    and "ADDED TO" not in text, text)
_, text = question(esp={"there": ["loader", ri.ESP_OURS]})
check("beside an empty root, it says that a system may still start from there",
      "but these are replaced, and a system that starts from them no longer does; if one still in use starts from this partition, "
      "stop here:\n              loader\n              EFI/Linux/bootc\n" in text and "earlier installation" not in text and "did not finish" not in text, text)
check("and nothing of it where our places are free", "stop here" not in question()[1])
check("the same beside a root whose installation had another start-up partition",
      "stop here" in question(root={**LEFT, "note": S_ID}, esp={"there": ["loader"]})[1])

# The run.
two = given()["given"]
on_card(LEAVES)
steps = []


def watch(name, args):
    if name == "btrfs" and args[:2] in (("filesystem", "sync"), ("filesystem", "label")):
        steps.append((args[1], sorted(os.listdir(args[2]))))
    elif name in ("wipefs", "blkdiscard", "mkfs.btrfs", "unshare"):
        steps.append((name, []))


r, seen = drive(watch, given=two, esp=card, flush=lambda named: steps.append(("flush", [])),
                patches=[("discard", lambda self, parts: steps.append(("discard", [])))])
check("the run into given partitions ends well", told(r, failed=False), r)
check("it never writes a table, nor signatures or a discard on the disk", not [
    a for n, a in seen if n == "sfdisk" or a and n in ("wipefs", "blkdiscard", "mkfs.btrfs", "mkfs.vfat")
    and not a[-1].endswith(("/part1", "/part6"))], seen)
check("a start-up partition that holds files is not made anew", "mkfs.vfat" not in [n for n, _ in seen])
check("only what is ours is gone from it", holds(card) == {n: n.encode() * 1000 for n in THEIRS}, sorted(holds(card)))
args = next(a for n, a in seen if n == "mkfs.btrfs")
check("the root says from its first write that it is unfinished", args[args.index("-L") + 1] == ri.UNFINISHED, args)
names = [n for n, _ in steps]
at = names.index("wipefs")
check("the root's mark goes first, is flushed, and then the disk is told", names[at:at + 4] == ["wipefs", "flush", "discard", "mkfs.btrfs"], names)
check("then it names its start-up partition, before anything is installed",
      steps[at + 4] == ("sync", [ri.ESP_NOTE]) and names[at + 5] == "flush" and at + 5 < names.index("unshare"), steps)
check("the system gets its name, then the label changes, then a flush", names[-4:] == ["sync", "label", "sync", "flush"]
      and ri.OS_SUBVOL in steps[-4][1] and ri.UNFINISHED_SUBVOL not in steps[-4][1] and ri.ESP_NOTE in steps[-3][1]
      and ri.ESP_NOTE not in steps[-2][1], steps[-5:])
check("nothing before that has the name", not [t for n, t in steps[:-4] if ri.OS_SUBVOL in t])
esp_gone = next(i for i, (n, a) in enumerate(seen) if n == "look")
check("the start-up partition is cleared before the root is erased",
      esp_gone < next(i for i, (n, a) in enumerate(seen) if n == "wipefs"))

r, seen = drive(given={**two, "esp": {**two["esp"], "holds": ["vfat"], "version": "FAT32", "anew": True}}, esp=card)
check("a damaged one that was given up is made anew", told(r, failed=False) and [
    a[-1][-6:] for n, a in seen if n == "mkfs.vfat"] == ["/part1"], seen)


def clearing(files, node="card"):
    """clear_esp() over these files -> (what stays, or why it refused, what the
    partition held at each sync, in order)."""
    inst, states = ri.Install({"name": "sdb", "diskseq": 7, "given": two}, {}, [], "x86_64", {}), []
    inst.flush, kept_sh = (lambda: None), ri.sh
    ri.sh = lambda name, *a, **kw: (states.append(set(holds(card))), ri.Ran(0, "", ""))[1]
    on_card(files)
    try:
        inst.clear_esp(card)
    except ri.Refuse as e:
        return e, states
    finally:
        ri.sh = kept_sh
    return inst.kept, states


kept_files, states = clearing(LEAVES)
check("what stays is noted before anything goes", sorted(kept_files) == sorted(THEIRS), kept_files)
check("only what is ours goes, and all of it", states[-1] == set(THEIRS), states)
for name_ in "loader/entries/theirs.conf", "loader/theirs/x", "EFI/rouge/x", THEIR_IMAGE:
    why, states = clearing({**LEAVES, name_: boot_image("other")})
    check(f"somebody's file came there since the look ({name_}): nothing goes, and it is named", isinstance(why, ri.Refuse)
          and "nothing was removed" in str(why) and name_ in why.detail and states == []
          and {*LEAVES, *THEIRS, name_} == set(holds(card)), (why, states, sorted(holds(card))))
on_card(LEAVES)
kept_files, states = clearing(LEAVES)
check("  the boot image goes last", [IMAGE in now for now in states] == [True] * (len(states) - 1) + [False], states)
r, seen = drive(failing((lambda n, a: n == "sync" and a[0] == "--file-system", OSError(errno.EROFS, "Read-only file system"))),
                given=two, esp=card)
check("a broken file that shuts the partition for writing: told as begun, so the command says to run it again", told(
    r, failed=True, nothing_written=False, why="it could not make the file systems") and "wipefs" not in [n for n, _ in seen], (r, seen))

# The screen of a computer that cannot start, and its words.
signed = os.path.join(tempfile.mkdtemp(prefix="ri-screen-"), "signed")
with open(signed, "wb") as f:
    f.write(SCREENS[ri.SCREEN_AT])


def with_screen(**kw):
    """drive(), with a signed screen -> (result, what happened, and when the
    screen was written: what stood in the root's top)."""
    kept, tops = ri.write_screen, []

    def write(esp):
        tops.append(sorted(os.listdir(f"{os.path.dirname(esp)}/top")))
        kept(esp, signed)
        check("the screen is whole under its name, with its words", sorted(
            os.path.relpath(f, esp) for f in ri.under(esp, ())[1]) == [ri.SCREEN_AT, ri.SCREEN_WORDS])
    ri.write_screen = write
    try:
        r, seen = drive(**kw)
    finally:
        ri.write_screen = kept
    return r, seen, tops


def mounts_of(seen, part):
    return [a for n, a in seen if n == "mount" and a[-2].endswith(part)]


on_card(LEAVES)
r, seen, tops = with_screen(given=two, esp=card)
check("in given partitions the screen is written once the root names its start-up partition", told(r, failed=False)
      and tops == [[ri.ESP_NOTE]], (r, tops))
names = [n + " " + " ".join(a[:2]) for n, a in seen]
check("  and that name is on the disk by then", names.index("btrfs filesystem sync") < names.index("mount -t vfat"), names)
check("every mount of the start-up partition is one of a stranger's", mounts_of(seen, "/part1") and all(
    a[:3] == ("-t", "vfat", "-o") and ri.STRANGE in a[3] for a in mounts_of(seen, "/part1")), seen)
r, seen, tops = with_screen()
check("on a whole disk it is written before anything is on the root", told(r, failed=False) and tops == [[]]
      and [a[-2][-6:] for n, a in seen if n == "mount" and "/part" in a[-2]][:2] == ["/part1", "/part2"], (r, tops))
check("  and its words go after the last write", [n for n, a in seen if n == "sfdisk" or n == "mount" and
                                                    a[-2].endswith("/part1")][-2:] == ["sfdisk", "mount"], seen)
check("the start-up partition's mounts are the same there", all(ri.STRANGE in a[3] for a in mounts_of(seen, "/part1")), seen)


def read_back(given_, after=lambda: None, files=LEAVES):
    """written_back() on what stands in card -> (what it raised, the tools it ran)."""
    inst, ran = kept_install.__new__(kept_install), []
    inst.given, inst.arch, inst.mounts, inst.kept, inst.same = given_, "x86_64", [], {}, lambda: None
    inst.shared = None
    on_card(files)
    inst.kept = ri.digests(card, [f"{card}/{n}" for n in THEIRS])
    after()
    kept_sh = ri.sh
    ri.sh = lambda name, *a, **kw: (ran.append((name, a, os.path.exists(f"{card}/{ri.SCREEN_WORDS}"))),
                                    ri.Ran(0, "", ""))[1]
    try:
        inst.written_back(top_, card, "/dev/part1")
        return None, ran
    except (ri.Refuse, OSError) as e:
        return e, ran
    finally:
        ri.sh = kept_sh


e, ran = read_back(two)
gone_at = next(i for i, (n, a, words) in enumerate(ran) if n == "mount" and "ro" in a[3].split(","))
check("in given partitions the words go before the last look at what was written", e is None
      and not os.path.exists(f"{card}/{ri.SCREEN_WORDS}") and os.path.exists(f"{card}/{ri.SCREEN_AT}")
      and [w for n, a, w in ran if n == "sync"] == [False] and not ran[gone_at][2], (e, ran))
e, ran = read_back(None)
check("on a whole disk they stay until its name is written", e is None and os.path.exists(f"{card}/{ri.SCREEN_WORDS}"), e)
kept_drop, ri.drop_words = ri.drop_words, lambda esp: broken(None)
e, _ = read_back(two)
ri.drop_words = kept_drop
check("words that cannot be removed: never a finished system that says it did not finish", isinstance(e, OSError), e)
e, _ = read_back(two, lambda: os.unlink(f"{card}/{THEIRS[0]}"))
check("a file of the other system that is gone is told", isinstance(e, ri.Refuse) and "stay there" in str(e), e)
e, _ = read_back(two, files={n: d for n, d in LEAVES.items() if n not in SCREENS})
check("an image without a screen is installed all the same", e is None, e)
on_card(LEAVES)

label = (lambda n, a: n == "btrfs" and a[1] == "label", ri.ToolFailed("btrfs failed"))
r, seen = drive(failing(label), given=two, esp=card)
check("a label that does not change is no failed installation", told(r, failed=False), r)


def sync_fails(name, args):
    # The sync after the rename, not the ones before it.
    if name == "btrfs" and args[:2] == ("filesystem", "sync") and os.path.isdir(f"{args[2]}/{ri.OS_SUBVOL}"):
        raise ri.ToolFailed("btrfs failed")


def disk_says(answer):
    def named(self, p2):
        self.unmount_all()
        if isinstance(answer, Exception):
            raise answer
        return answer
    return [("named_os", named)]


r, seen = drive(sync_fails, given=two, esp=card, patches=disk_says(True))
check("a last sync that fails: whole, where the disk has the name", told(r, failed=False), r)
r, seen = drive(sync_fails, given=two, esp=card, patches=disk_says(False))
check("  not installed, where it has not", told(r, failed=True, code=None, why="it could not finish the installation"), r)
r, seen = drive(sync_fails, given=two, esp=card, patches=disk_says(ri.NotKnown("x")))
check("  not known, where the disk does not say", told(r, failed=True, code="not_known", why=ri.NotKnown.sentence), r)
r, seen = drive(sync_fails, given=two, esp=card)
check("  and the disk is asked for the name itself, with nothing of it mounted", told(r, failed=True, code=None)
      and [n for n, _ in seen if n in ("umount", "blockdev", "look")][-3:] == ["umount", "blockdev", "look"]
      and [a[1] for n, a in seen if n == "look"][-1] == ri.FROM_TOP, (r, seen[-6:]))
check("the screens are told no word that they have not", "not_known" not in ri.TOLD)
kept_rmdir = os.rmdir


def busy(p, *a, **kw):
    if str(p).endswith("/target"):
        raise OSError(16, "Device or resource busy", p)
    return kept_rmdir(p, *a, **kw)


try:
    os.rmdir = busy
    r, seen = drive(given=two, esp=card)
finally:
    os.rmdir = kept_rmdir
check("a folder that cannot be removed at the end is no failed installation", told(r, failed=False), r)
r, seen = drive(failing(mkfs), given=two, esp=card)
check("a failure in given partitions is not told as nothing written", told(r, failed=True, nothing_written=False), r)
r, seen = drive(given=two, esp=card, patches=[("make_ready", lambda self: broken(None))])
check("nor does anything say that the disk is erased", told(r, failed=True, why="it could not make the partitions ready"), r)
ri.SIGNALS.update(writing=True, held=[15])
r, seen = drive(given=two, esp=card, patches=[("same", lambda self: broken(None))])
check("what an earlier run in this process left is forgotten", told(r, failed=True, nothing_written=True)
      and ri.SIGNALS["held"] == [], (r, ri.SIGNALS))
two["esp"].update(holds=[], version=None)
fill(card, {})
os.makedirs(card)
r, seen = drive(given=two, esp=card)
names = [n for n, _ in seen]
check("an empty start-up partition gets its file system, and then names the root before that is erased", told(r, failed=False)
      and [a[-1][-6:] for n, a in seen if n == "mkfs.vfat"] == ["/part1"] and holds(card) == {}
      and names.index("mkfs.vfat") < names.index("look") < names.index("wipefs"), (r, seen))

# The run beside a start-up partition that stays another system's (task T1619):
# parts 1 (that one), 6 (the root) and 8 (the boot partition).
parts = {n: tempfile.mkdtemp(prefix=f"ri-{n}-") for n in ("part1", "part6", "part8")}
INSTALLED = {**WINDOWS, OURS_THERE: SD_BOOT}
KEEPS = {"systemd-bootx64.efi": SD_BOOT}
ri.KEPT_LOADER = os.path.join(tempfile.mkdtemp(prefix="ri-loader-"), "kept")


def beside(status=0, lsblk=f"vfat {ri.BOOT_TYPE.lower()}\n", keeps=KEEPS, tool=lambda name, args: None, facts=None, before=WINDOWS,
           meanwhile=None, moved=False, options=(), patches=()):
    """The run with a boot partition; bootc's step keeps `keeps`, and the last
    one is add_loader alone. meanwhile: files that come onto the shared one
    during bootc's step; moved: from then on the disk is another -> (result, what happened, [(what ran, the root's note,
    what the shared one holds)] whenever a file system was synced or a program
    ran that counts here)."""
    fill(parts["part1"], before)
    fill(parts["part8"], {})
    os.makedirs(parts["part8"], exist_ok=True)
    fill(ri.KEPT_LOADER, {"systemd-bootx64.efi": b"of an earlier run"})
    tops = []

    def does(name, args):
        said = tool(name, args)
        if name == "btrfs" and args[:2] == ("filesystem", "sync"):
            note = f"{args[2]}/{ri.ESP_NOTE}"
            tops.append((name, open(note).read() if os.path.exists(note) else None, holds(parts["part1"])))
        if name == "lsblk":
            return lsblk if said is None else said
        if name in ("unshare", "wipefs", "fsck.vfat"):
            tops.append((name, None, holds(parts["part1"])))
        if name == "unshare":
            if keeps:
                fill(ri.KEPT_LOADER, keeps)
            if meanwhile:
                fill(parts["part1"], {**before, **meanwhile})
            if status:
                raise ri.ToolFailed("bootc install failed")
        return said
    def same(self):
        if moved and "unshare" in [n for n, *_ in tops]:
            raise ri.Refuse("the disk changed")
    r, seen = drive(does, given=given(**{"boot": {}, **(facts or {})})["given"], esp=parts, options=options,
                    patches=[("written_back", lambda self, top, esp, p1: self.add_loader(HERE)), ("same", same), *patches])
    return r, seen, tops


r, seen, tops = beside()
names = [n for n, *_ in tops]
check("beside another system: ends well", told(r, failed=False), r)
check("  its files are as they were, and our loader is all that came", holds(parts["part1"]) == INSTALLED, sorted(holds(parts["part1"])))
check("  the boot partition gets its file system, and the shared one none", [
    a[-1][-6:] for n, a in seen if n == "mkfs.vfat"] == ["/part8"], seen)
check("  the root names the boot partition", {
    t[1] for t in tops if t[0] == "btrfs"} == {None, f"{B_ID}\n"}, [t[:2] for t in tops])
check("  nothing of ours is left on the boot partition by a record", holds(parts["part8"]) == {}, holds(parts["part8"]))
looks_ = [(n, a) for n, a in seen if n == "fsck.vfat" or n == "look" and a[0].endswith("/part1")]
check("  it is looked at right before it is opened, and once it is closed", [n for n, _ in looks_] == [
    "look", "look", "fsck.vfat", "look", "fsck.vfat"] and all(a[0] == "-n" and a[1].endswith("/part1") for n, a in looks_ if n == "fsck.vfat"), looks_)
check("  nothing is written there before that", all(w == WINDOWS for *_, w in tops[:names.index("fsck.vfat") + 1]), names)
check("  it is opened once, and never left mounted", [a[1] for n, a in seen if n == "look" and a[0].endswith("/part1")] == [
    "ro", "ro", "rw,noatime"] and not mounts_of(seen, "/part1"), seen)
check("  the note goes at the end", tops[-1][:2] == ("btrfs", None), tops[-1])
binds = [i for i, (n, a) in enumerate(seen) if n == "mount" and "--bind" in a and a[-1] == "/usr/bin/bootctl"]
first = next(i for i, (n, a) in enumerate(seen) if n in ("wipefs", "mkfs.btrfs", "mkfs.vfat", "blkdiscard", "fsck.vfat", "look"))
check("  systemd's bootctl is out of bootc's reach before the first write", len(binds) == 1 and binds[0] < first
      and seen[binds[0]][1] == ("--bind", "/usr/libexec/rouge/into-boot/bootctl", "/usr/bin/bootctl"), (binds, first))
r, seen, tops = beside(tool=failing((lambda n, a: n == "mount" and a[-1] == "/usr/bin/bootctl", ri.ToolFailed("mount failed"))))
check("  where that fails nothing is written", told(r, failed=True) and not {n for n, _ in seen} & {
    "wipefs", "mkfs.btrfs", "mkfs.vfat", "blkdiscard", "unshare"}, (r, seen))
r, seen = drive(given={**two, "esp": {**two["esp"], "holds": ["vfat"], "version": "FAT32"}}, esp=card)
check("  on a start-up partition of our own it is systemd's", told(r, failed=False)
      and not [a for n, a in seen if n == "mount" and "/usr/bin/bootctl" in a], seen)
r, seen, tops = beside(before={**WINDOWS, OURS_THERE: LOADER_, HALF: SD_BOOT})
check("  a loader that our signer signed is replaced", told(r, failed=False) and holds(parts["part1"]) == INSTALLED,
      (r, sorted(holds(parts["part1"]))))
by_ = {"boot": {"signed": ri.rouge_signer.signers(BY_OTHERS)}}
r, seen, tops = beside(before={**WINDOWS, OURS_THERE: BY_OTHERS}, facts=by_)
check("  and one that the signer of our boot images there signed", told(r, failed=False) and holds(parts["part1"]) == INSTALLED, r)
r, seen, tops = beside(moved=True)
check("another disk is in its place by then: told, and the shared one is not opened", r["why"] == "the disk changed"
      and "rw,noatime" not in [a[1] for n, a in seen if n == "look"] and holds(parts["part1"]) == WINDOWS, (r, seen))
r, seen, tops = beside(status=1)
check("bootc's step fails: told, and the shared one is untouched", told(r, failed=True) and holds(parts["part1"]) == WINDOWS, (r, tops))
for what, more in (("no loader is kept", {"keeps": None}), ("none by its name", {"keeps": {"systemd-bootia32.efi": SD_BOOT}}),
                   ("one that is not the image's", {"keeps": {"systemd-bootx64.efi": SD_BOOT + b"x"}}),
                   ("a file where a loader like ours reads, there since the look", {"meanwhile": {"EFI/systemd/x": b""}}),
                   ("another file in our folder since the look", {"meanwhile": {"EFI/ROUGE/x": b""}}),
                   ("a loader there since that somebody else signed", {"meanwhile": {OURS_THERE: BY_OTHERS}}),
                   ("a file by our folder's name since the look", {"meanwhile": {"EFI/ROUGE": b"x"}})):
    r, seen, tops = beside(**more)
    check(f"{what}: told, and nothing is written on the shared one", told(r, failed=True)
          and holds(parts["part1"]) == {**WINDOWS, **more.get("meanwhile", {})}
          and "rw,noatime" not in [a[1] for n, a in seen if n == "look"], (r, sorted(holds(parts["part1"]))))
for what, says_ in (("not known for one yet", f"\n{ri.BOOT_TYPE.lower()}\n"), ("of another type", f"vfat {ri.ESP_TYPE.lower()}\n")):
    r, seen, tops = beside(lsblk=says_)
    check(f"a boot partition that is {what}: bootc is not started, and the shared one is untouched", told(r, failed=True)
          and "unshare" not in [n for n, _ in seen] and holds(parts["part1"]) == WINDOWS, r)

# A run after a cut: what is ours goes when our loader is written. Nothing is
# repaired there, whatever the check finds.
CUT = {"root": LEFT_BESIDE}
for what, more, theirs in (
        ("once our loader was there", {OURS_THERE: SD_BOOT}, {}), ("while it was written", {HALF: WHOLE_[:900]}, {}),
        ("before anything of it was", {HALF: b""}, {}), ("before that", {}, {}),
        ("and a file of theirs that has changed since", {OURS_THERE: SD_BOOT}, {"EFI/Boot/bootx64.efi": b"newer"})):
    want = {**WINDOWS, **theirs}
    r, seen, tops = beside(facts=CUT, before={**want, **more})
    check(f"a run after a cut {what}: ends well, with our loader alone there", told(r, failed=False)
          and holds(parts["part1"]) == {**want, OURS_THERE: SD_BOOT}, (r, sorted(holds(parts["part1"]))))
    check("  not written before that, and never repaired", all(w == {**want, **more} for n, *_, w in tops if n in ("wipefs", "unshare"))
          and {a[0] for n, a in seen if n == "fsck.vfat"} == {"-n"}, seen)
for runs, want, ends_ in ((1, WINDOWS, 1), (2, INSTALLED, 1), (1, WINDOWS, 0), (2, INSTALLED, 0)):
    asked = []

    def finds(name, args):
        if name == "fsck.vfat":
            asked.append(args[0])
            if len(asked) == runs:
                return ri.Ran(ends_, CHAIN, "")
    r, seen, tops = beside(tool=finds)
    check(f"damage there {'right before it is opened: not opened' if runs == 1 else 'once it is closed: told, never as installed'}, status {ends_}",
          r["failed"] is True and "(Windows) and let it check this partition first" in r["why"] and "chkdsk S: /f" in r["why"]
          and asked == ["-n"] * runs and holds(parts["part1"]) == want, (r, asked))
for name_, data in ((OURS_THERE, b"M"), (OURS_THERE, b""), (HALF, BY_OTHERS), (HALF, b"theirs")):
    for note in None, B_ID:
        r, seen, tops = beside(facts={"root": {**LEFT, "note": note}}, meanwhile={name_: data})
        check(f"{name_} with {data[:6]!r} there, which nobody's signature makes ours, and a root that names {note and note[-5:]}: it stays",
              told(r, failed=True) and holds(parts["part1"]) == {**WINDOWS, name_: data}
              and "rw,noatime" not in [a[1] for n, a in seen if n == "look"], r)

# The start-up keys beside Windows (task T2625).
def beside_keys(windows=True, entry="added", listed='{"blockdevices": []}', broken=False):
    """A run into given partitions that asked for the keys -> (result,
    rouge-enroll's calls, what happened)."""
    def tool(name, args):
        if name == "mount" and args[-1].endswith("/other") and windows:
            fill(args[-1], {ri.WINDOWS_LOADER: b"Windows"})
        if name == "lsblk" and args[-1].startswith("NAME,PKNAME,PARTTYPE"):
            return ri.Ran(0, listed, "")
        if name == "mount" and args[-1].endswith("/stays"):
            fill(args[-1], {ri.WINDOWS_LOADER: b"the second"})
        if name == "rouge-enroll":
            said = answer("setup", True) if args[0] == "look" else answer("ours_off", wrote=["db", "KEK", "PK"])
            return ri.Ran(0, json.dumps(said), "")

    real = ri.protection_offered, ri.start_files, ri.running_disks
    ri.protection_offered = lambda given_: "boot" in given_
    ri.start_files = lambda image_, folder: [f"{folder}/0.efi"]
    ri.running_disks = lambda: set()
    real_stat = os.stat

    def stat_(path, *a, **kw):
        if broken and str(path).endswith("/other/" + ri.WINDOWS_LOADER):
            raise OSError(5, "Input/output error")
        return real_stat(path, *a, **kw)

    os.stat = stat_
    try:
        r, seen, _ = beside(tool=tool, options=(("protect", True), ("self", True)),
                            patches=[("start_entry", lambda self: entry)])
    finally:
        os.stat = real_stat
        ri.protection_offered, ri.start_files, ri.running_disks = real
    return r, [a for n, a in seen if n == "rouge-enroll"], seen


order_ = []
both_ = [("start_entry", lambda self: order_.append("entry") or "added"),
         ("protect", lambda self, p1, p2: order_.append("keys") or ri.protection())]
beside(options=(("protect", True),), patches=both_)
drive(options=(("protect", True),), patches=both_)
check("our entry is in the start list before the first write of the keys, both ways",
      order_ == ["entry", "keys"] * 2, order_)
r, calls, seen = beside_keys()
write_ = calls[-1] if calls else ()
check("beside Windows: the keys are looked at and written, told that another system stays",
      told(r, failed=False) and [c[:3] for c in calls] == [("look", "--keep-held", "--beside"),
                                                           ("write", "--keep-held", "--beside")]
      and r["protection"]["wrote"] == ["db", "KEK", "PK"], (r, calls))
opened = {a[-1]: a for n, a in seen if n == "mount" and a[-1].endswith(("/esp", "/other")) and "-o" in a and "ro," in a[a.index("-o") + 1]}
check("  from both start-up partitions, each opened to read",
      "--beside-esp" in write_ and write_[write_.index("--esp") + 1] in opened
      and write_[write_.index("--beside-esp") + 1] in opened
      and all("ro,nosuid,nodev,noexec" in a for a in opened.values()) and len(opened) == 2, (write_, opened))
closed = {a[-1] for n, a in seen if n == "umount" and a[-1].endswith(("/esp", "/other"))}
check("  and closed again", closed == set(opened), (opened, closed))
r, calls, _ = beside_keys(windows=False)
check("no boot manager of Windows on the other start-up partition: nothing is written",
      told(r, failed=False) and [c[0] for c in calls] == ["look"] and r["protection"]["why"] == "not_offered", (r, calls))


r, calls, _ = beside_keys(entry="not_added")
check("our entry not in the start list, beside a shared partition: no keys",
      told(r, failed=False) and calls == [] and r["protection"]["why"] == "no_start_entry", (r, calls))
second = json.dumps({"blockdevices": [{"name": "/dev/sdb9", "pkname": "/dev/sdb", "parttype": ri.ESP_TYPE}]})
r, calls, seen = beside_keys(listed=second)
check("given partitions: a second start-up partition of the same disk is read too",
      [c[0] for c in calls] == ["look", "write"] and "--other-loader" in calls[1], (r, calls))
r, calls, _ = beside_keys(listed="{}")
check("a listing of the disks that says nothing: no keys",
      [c[0] for c in calls] == ["look"] and r["protection"]["why"] == "other_unreadable", (r, calls))
r, calls, _ = beside_keys(broken=True)
check("an input error where Windows' boot manager is looked for: no keys",
      told(r, failed=False) and [c[0] for c in calls] == ["look"] and r["protection"]["why"] == "other_unreadable",
      (r, calls))


def read_beside(boot=LEAVES, theirs=WINDOWS, keeps=KEEPS, spoil=lambda files: None):
    """written_back() with a boot partition; a mount lays out what a partition
    holds, an unmount takes it in again. spoil(files): what becomes of the
    shared one's before they are read back -> what it raised."""
    inst, box, disk = kept_install.__new__(kept_install), tempfile.mkdtemp(prefix="ri-back-"), {
        "/dev/part8": {n: d for n, d in boot.items() if n not in ("EFI/systemd/systemd-bootx64.efi", "EFI/BOOT/BOOTX64.EFI")},
        "/dev/part1": dict(theirs)}
    inst.given, inst.arch, inst.mounts, inst.kept = given(boot={})["given"], "x86_64", [], {}
    inst.same = inst.flush = lambda: None
    inst.shared, on = "/dev/part1", []
    fill(ri.KEPT_LOADER, keeps)
    fill(box, theirs)
    inst.theirs = ri.digests(box, ri.under(box, ())[1])
    fill(box, {})
    os.makedirs(box, exist_ok=True)

    def sh(name, *a, **kw):
        if name == "mount":
            if a[-2] == "/dev/part1" and not [p for p, _ in on if p == "/dev/part1"]:
                spoil(disk["/dev/part1"])
            fill(box, disk[a[-2]])
            on.append((a[-2], a[3]))
        elif name == "umount":
            if "ro" not in on[-1][1].split(","):
                disk[on[-1][0]] = holds(box)
            fill(box, {})
            os.makedirs(box, exist_ok=True)
        return ri.Ran(0, CLEAN if name == "fsck.vfat" else "", "")

    def mounted(node, fstype, options, see):
        folder = tempfile.mkdtemp(prefix="ri-look-")
        fill(folder, disk[node])
        os.makedirs(folder, exist_ok=True)
        try:
            return see(folder)
        finally:
            if "rw" in options.split(","):
                disk[node] = holds(folder)
            shutil.rmtree(folder)
    kept = ri.sh, ri.mounted_at
    ri.sh, ri.mounted_at = sh, mounted
    try:
        inst.written_back(top_, box, "/dev/part8")
        return None, on, disk
    except (ri.Refuse, OSError) as e:
        return e, on, disk
    finally:
        ri.sh, ri.mounted_at = kept
        shutil.rmtree(box, ignore_errors=True)
        if os.path.exists(f"{top_}/{ri.ESP_NOTE}"):
            os.unlink(f"{top_}/{ri.ESP_NOTE}")


e, on, disk_ = read_beside()
check("beside another system both partitions are read back", e is None and [p for p, _ in on] == [
    "/dev/part8", "/dev/part8", "/dev/part1", "/dev/part1"], (e, on))
check("  our loader is all that came onto the shared one", disk_["/dev/part1"] == INSTALLED, sorted(disk_["/dev/part1"]))
check("  and that is only read then", all("ro" in o.split(",") for p, o in on if p == "/dev/part1"), on)
check("  and the words go from the boot partition", ri.SCREEN_WORDS not in disk_["/dev/part8"])
e, *_ = read_beside(spoil=lambda f: f.update({"efi/Rouge/bootx64.efi": f.pop(OURS_THERE)}))
check("a folder that the other system named in other letters is the same", e is None, e)
no_fallback = {n: d for n, d in WINDOWS.items() if n != "EFI/Boot/bootx64.efi"}
e, *_ = read_beside(theirs=no_fallback)
check("where there was no fallback file there is none, and that is right", e is None, e)
store(ELSE := SD_BOOT + b" another of the image's")


def adds(name, data=b""):
    return {"spoil": lambda f: f.update({name: data})}


for what, more, want in (
        ("its fallback file is ours, as systemd's bootctl leaves it", adds("EFI/Boot/bootx64.efi", SD_BOOT), "not as they were"),
        ("the same where it had none", {"theirs": no_fallback, **adds("EFI/Boot/bootx64.efi", SD_BOOT)}, "our boot loader alone"),
        ("a file of its is gone", {"spoil": lambda f: f.pop(WIN)}, "not as they were"),
        ("our loader is not there", {"spoil": lambda f: f.pop(OURS_THERE)}, "our boot loader alone"),
        ("our loader is empty", adds(OURS_THERE), "our boot loader alone"),
        ("our loader is another file of the image", adds(OURS_THERE, ELSE), "our boot loader alone"),
        ("its other name is there too", adds(HALF, SD_BOOT), "our boot loader alone"),
        ("settings of the loader came too", adds("loader/loader.conf"), "our boot loader alone"),
        ("a boot image landed there", adds(IMAGE, LEAVES[IMAGE]), "our boot loader alone"),
        ("no loader was kept", {"keeps": {}}, "was not kept"),
        ("the boot partition has no image", {"boot": {n: d for n, d in LEAVES.items() if n != IMAGE}}, "needs"),
        ("its image is empty", {"boot": {**LEAVES, IMAGE: b""}}, "needs")):
    e, *_ = read_beside(**more)
    check(f"beside another system, never told as installed: {what}", isinstance(e, ri.Refuse) and want in str(e), e)
_, text = question(boot={}, listed=LISTED + "sdb8 1G part\n")
check("the question names the boot partition as erased and the start-up one as the other system's", re.search(
    r"ERASED: +/dev/sdb8, .*\n +the boot partition; nothing was recognised", text) and re.search(
    r"ADDED TO: +/dev/sdb1, .*\n +the start-up partition of the other system, which stays its own", text)
    and f"or replaced where it is there already ({ri.OWN_FOLDER}), and every other file stays as it is" in text
    and "for tests" in text and "sdb8 1G" not in text, text)

# -- the service's verdicts ------------------------------------------------------
import json
import time as clock


def disk(sigs=None, parts=None, btrfs=None, labels=None, **more):
    """A description of a plain 64 GiB disk. sigs: node -> signature types."""
    sigs = sigs or {}
    names = [n for n in sigs if n != "sdb"] or []
    t = {"name": "sdb", "is_partition": False, "plain": True, "kind": "disk", "sector": 512, "diskseq": 7,
         "size": 64 << 30, "holders": set(), "mounted": set(), "swap": set(), "btrfs_members": set(),
         "loop_backing": set(), "signatures": dict(sigs), "btrfs_devices": btrfs or {},
         "exclusive": {n: True for n in ["sdb", *names]},
         "partitions": {n: {"number": int(n[3:]), "label": (labels or {}).get(n, ""), "size": 2048} for n in names},
         "types": {i + 1: t for i, t in enumerate(TYPES)}}
    t.update(more)
    return t


kept = dict(ri.TOOL), ri.journal
heard = []
ri.journal = heard.append
tools = tempfile.mkdtemp(prefix="ri-verdict-")


def tool(name, body):
    p = os.path.join(tools, name)
    with open(p, "w") as f:
        f.write("#!/bin/sh\n" + body)
    os.chmod(p, 0o755)
    ri.TOOL[name] = p


TYPES = []


def table(*types):
    """The partition types the disks described from here on have."""
    TYPES[:] = types


def pvs(answers):
    """answers: the end of a node's path -> "vg|count"."""
    cases = "".join(f"*{n}) echo '  {a}' ;;\n" for n, a in answers.items())
    tool("lvm", f'for last; do :; done\ncase "$last" in\n{cases}*) exit 5 ;;\nesac\n')


real_super = ri.btrfs_super


def supers(answers):
    ri.btrfs_super = lambda node: next((v for n, v in answers.items() if node.endswith(n)), None)


def says(name, t, want, holds=None, code=None, sentence=None, kind=None):
    v, got_holds, why = ri.verdict(t, {"sda"})
    got = (v, got_holds, getattr(why, "code", None), str(why) if why else None, getattr(why, "names", None))
    good = v == want and (holds is None or got_holds == holds) and got[2] == code
    good = good and (sentence is None or got[3] == sentence) and (kind is None or got[4].get("kind") == kind)
    check(name, good, got)


# Which places read as zeros: a path's end -> false. Everything else is zeros.
written = set()
ends_asked = {}


def fake_zeros(path, size, ends=True):
    ends_asked[path] = ends
    return not any(path.endswith(w) for w in written)


real_zeros, ri.zeros = ri.zeros, fake_zeros
U1, U2 = "11111111-1111-1111-1111-111111111111", "22222222-2222-2222-2222-222222222222"
table()
says("an empty disk", disk({"sdb": []}), "erase", [])
check("with no signature the two ends are read too", ends_asked["/dev/disk/by-diskseq/7"] is True, ends_asked)
says("a table with no partition", disk({"sdb": ["gpt"]}), "erase", [])
check("where a table lives is not read", ends_asked["/dev/disk/by-diskseq/7"] is False, ends_asked)
says("a table with no partition whose types could not be read", disk({"sdb": ["gpt"]}, types=None),
     "not_offered", [], code="unreadable")
says("a write-protected disk", disk({"sdb": []}, ro=True), "not_offered", [], code="read_only")
says("a table that has never had one", disk({"sdb": ["gpt"]}, types={}), "erase", [])
written = {"/7"}
says("no signature, but something written", disk({"sdb": []}), "erase_named", ["unknown"])
says("a table with no partition, but something written", disk({"sdb": ["gpt"]}), "erase_named", ["unknown"])
written = set()
says("our unfinished installation", disk({"sdb": ["gpt"], "sdb1": [], "sdb2": ["btrfs"]}, **cut_table()), "erase", [])
says("a stranger's partition of our unfinished name hides nothing",
     disk({"sdb": ["gpt"], "sdb1": ["ntfs"], "sdb2": ["ext4"]}, labels={"sdb2": ri.UNFINISHED}), "erase_named",
     ["windows", "linux"])
says("a table that cannot be read", disk({"sdb": ["gpt"], "sdb1": ["ext4"]}, types=None), "not_offered", [], "unreadable")
says("an empty partition", disk({"sdb": ["gpt"], "sdb1": []}), "erase", [])
written = {"part1"}
says("a partition with no signature but data", disk({"sdb": ["gpt"], "sdb1": []}), "erase_named", ["unknown"])
says("LUKS beside an unknown partition", disk({"sdb": ["gpt"], "sdb1": [], "sdb2": ["crypto_LUKS"]}), "erase_named",
     ["encrypted", "unknown"])
written = set()
table(ri.WINDOWS_RESERVED)
says("Windows", disk({"sdb": ["gpt"], "sdb1": ["vfat"], "sdb3": ["ntfs"]}), "erase_named", ["windows"])
says("BitLocker", disk({"sdb": ["gpt"], "sdb3": ["BitLocker"]}), "erase_named", ["windows"])
says("LUKS beside Windows", disk({"sdb": ["gpt"], "sdb3": ["ntfs"], "sdb4": ["crypto_LUKS"]}), "erase_named",
     ["windows", "encrypted"])
table()
says("Linux", disk({"sdb": ["gpt"], "sdb2": ["ext4"], "sdb3": ["swap"]}), "erase_named", ["linux"])
says("Windows beside Linux", disk({"sdb": ["gpt"], "sdb1": ["ntfs"], "sdb2": ["ext4"]}), "erase_named",
     ["windows", "linux"])
says("files", disk({"sdb": ["gpt"], "sdb1": ["exfat"]}), "erase_named", ["files"])
# An MBR disk with an extended partition, as blkid prints it (read on a loop
# device, 2026-12-25): the extended one's node is two sectors long and says
# "dos", the logical ones start at 5.
table("83", "5", "7")
for name, logical, want in (("NTFS", "ntfs", ["windows", "linux"]), ("a FAT", "vfat", ["linux"])):
    mbr = disk({"sdb": ["dos"], "sdb1": ["ext4"], "sdb2": ["dos"], "sdb5": [logical]})
    mbr["partitions"]["sdb2"]["size"] = 2
    ends_asked.clear()
    says(f"MBR with a logical partition holding {name}", mbr, "erase_named", want)
    check(f"the extended partition is not sampled ({name})", not ends_asked, ends_asked)
table()
says("Windows and files", disk({"sdb": ["gpt"], "sdb1": ["ntfs"], "sdb2": ["exfat"]}), "erase_named",
     ["windows", "files"])
says("only a FAT", disk({"sdb": ["gpt"], "sdb1": ["vfat"]}), "erase_named", ["files"])
says("closed LUKS", disk({"sdb": ["gpt"], "sdb2": ["ext4"], "sdb3": ["crypto_LUKS"]}), "erase_named",
     ["linux", "encrypted"])
check("the sentence names the first two", ri.holds_sentence(["windows", "linux", "files"])
      == "This disk holds Windows or files from Windows and Linux or files from Linux; all of it will be erased.",
      ri.holds_sentence(["windows", "linux", "files"]))
pvs({"part2": "abc|1"})
says("LVM, one volume", disk({"sdb": ["gpt"], "sdb2": ["LVM2_member"]}), "erase_named", ["lvm"])
pvs({"part2": "abc|2"})
says("LVM, one of two", disk({"sdb": ["gpt"], "sdb2": ["LVM2_member"]}), "erase_shared", ["lvm"], "set", ri.SHARED, "lvm")
pvs({"part2": "abc|2", "part3": "abc|2"})
says("LVM, both on this disk", disk({"sdb": ["gpt"], "sdb2": ["LVM2_member"], "sdb3": ["LVM2_member"]}),
     "erase_named", ["lvm"])
pvs({"part2": "|"})
says("an LVM volume in no group", disk({"sdb": ["gpt"], "sdb2": ["LVM2_member"]}), "erase_named", ["lvm"])
pvs({})
says("LVM that lvm cannot read", disk({"sdb": ["gpt"], "sdb2": ["LVM2_member"]}), "erase_shared", ["lvm"], "set",
     ri.SHARED, "lvm")
supers({"part1": (U1, 1)})
says("btrfs, one device", disk({"sdb": ["gpt"], "sdb1": ["btrfs"]}, btrfs={"sdb1": 1}), "erase_named", ["linux"])
supers({"part1": (U1, 2)})
says("btrfs, one of two", disk({"sdb": ["gpt"], "sdb1": ["btrfs"]}, btrfs={"sdb1": 2}), "erase_shared", ["linux"], "set",
     kind="btrfs")
supers({"part1": (U1, 2), "part2": (U1, 2)})
says("btrfs, both on this disk", disk({"sdb": ["gpt"], "sdb1": ["btrfs"], "sdb2": ["btrfs"]},
                                      btrfs={"sdb1": 2, "sdb2": 2}), "erase_named")
supers({"part1": (U1, 2), "part2": (U2, 2)})
says("two sets, one device of each", disk({"sdb": ["gpt"], "sdb1": ["btrfs"], "sdb2": ["btrfs"]},
                                          btrfs={"sdb1": 2, "sdb2": 2}), "erase_shared", ["linux"], "set")
for sig, kind in (("linux_raid_member", "raid"), ("zfs_member", "zfs"), ("bcache", "other"), ("x_member", "other")):
    says(f"{sig}: a set, not counted", disk({"sdb": ["gpt"], "sdb1": [sig]}), "erase_shared", [],
         "set_raid" if kind == "raid" else "set", ri.SHARED_UNCOUNTED if kind == "raid" else ri.SHARED, kind)
says("a set beside Windows", disk({"sdb": ["gpt"], "sdb1": ["ntfs"], "sdb2": ["linux_raid_member"]}), "erase_shared",
     ["windows"], "set_raid", kind="raid")
says("RAID on the disk itself", disk({"sdb": ["linux_raid_member"]}), "erase_shared", [], "set_raid", kind="raid")
for part_type in sorted(ri.WINDOWS_SETS):
    table(part_type)
    says(f"a Windows set by partition type {part_type}", disk({"sdb": ["gpt"], "sdb1": []}), "erase_shared", [],
         "set", ri.SHARED, "windows")
table()
for sig in ("isw_raid_member", "ddf_raid_member", "nvidia_raid_member"):
    says(f"firmware RAID ({sig})", disk({"sdb": [sig]}), "not_offered", [], "firmware_raid")
check("firmware RAID: the way out and its price", "take the set apart" in str(ri.verdict(
    disk({"sdb": ["isw_raid_member"]}), {"sda"})[2]) and "lost" in str(ri.verdict(disk({"sdb": ["isw_raid_member"]}),
                                                                                  {"sda"})[2]))
says("too small", disk({"sdb": []}, size=16 << 30), "not_offered", [], "too_small")
check("too small says the size needed", ri.verdict(disk({"sdb": []}, size=16 << 30), {"sda"})[2].names
      == {"needed_bytes": str(ri.MIN_BYTES), "size_bytes": str(16 << 30)})
check("the stick itself", ri.verdict(disk({"sdb": []}), {"sdb"})[2].code == "running")
says("in use", disk({"sdb": []}, holders={"md0"}), "not_offered", [], "in_use")
says("unreadable", disk({"sdb": None}), "not_offered", [], "unreadable")


def cannot_read(path, size, ends=True):
    raise OSError(5, "Input/output error")


ri.zeros = cannot_read
says("a disk that does not read", disk({"sdb": []}), "not_offered", [], "unreadable")
ri.zeros = real_zeros

# The samples themselves, on files.
sample = os.path.join(tools, "sample")


def written_at(offset, size=200 << 20, ends=True):
    with open(sample, "wb") as f:
        f.truncate(size)
        if offset is not None:
            f.seek(offset)
            f.write(b"x")
    return ri.zeros(sample, size, ends)


check("a file of zeros", written_at(None))
check("a byte at the start", not written_at(100))
check("a byte at the end", not written_at((200 << 20) - 1))
check("a byte at the first place between", not written_at(1 << 20))
check("the ends left out", written_at(100, ends=False) and written_at((200 << 20) - 1, ends=False))
check("a small file", not written_at(5000, size=1 << 20) and written_at(None, size=4096))
check("the command still refuses a set", ri.check_target(disk({"sdb": ["linux_raid_member"]}), {"sda"})[1].code == "member")
check("and a btrfs of two", ri.check_target(disk({"sdb": ["gpt"], "sdb1": ["btrfs"]}, btrfs={"sdb1": 2}),
                                            {"sda"})[1].code == "member")
ri.READ_SECONDS = 1
tool("lvm", "/bin/sleep 20\n")
began = clock.time()
says("a tool that hangs", disk({"sdb": ["gpt"], "sdb2": ["LVM2_member"]}), "not_offered", [], "unreadable",
     "This disk cannot be read.")
check("and does not hold the rest up", clock.time() - began < 10, clock.time() - began)
tool("blkid", "/bin/sleep 20\n")
try:
    ri.signatures("/dev/x")
    check("a hung blkid ends", False)
except ri.ToolHung:
    check("a hung blkid ends", True)
ri.READ_SECONDS = 30
ri.TOOL.clear()
ri.TOOL.update(kept[0])
ri.journal = kept[1]

# Too little memory: refused before anything else is looked at.
meminfo = os.path.join(tools, "meminfo")
ri.MEMINFO = meminfo
for kb, refused in ((500000, True), (956000, False)):
    with open(meminfo, "w") as f:
        f.write(f"MemTotal:    {kb} kB\n")
    try:
        ri.check_memory()
        got = None
    except ri.Refuse as e:
        got = str(e)
    check(f"{kb} kB of memory: {'refused' if refused else 'enough'}", got == (ri.LOW_MEMORY if refused else None), got)
kept_resolve, ri.resolve_tools = ri.resolve_tools, lambda names: (_ for _ in ()).throw(AssertionError("looked further"))
with open(meminfo, "w") as f:
    f.write("MemTotal:    500000 kB\n")
try:
    ri.check_computer({"keys": [], "without_chip": False})
    got = None
except (ri.Refuse, AssertionError) as e:
    got = str(e)
check("check_computer asks for the memory", got == ri.LOW_MEMORY, got)
ri.resolve_tools = kept_resolve

# -- the drives that Windows encrypted (task T2185) ---------------------------------
sys.path.insert(0, here)
from windows_drive import windows_drive

with tempfile.TemporaryDirectory() as d:
    def state_of(pieces, size=16 << 20):
        p = os.path.join(d, "drive")
        with open(p, "wb") as f:
            f.truncate(size)
            for at, data in pieces.items():
                f.seek(at)
                f.write(data)
        return ri.windows_state(p)

    CLEAR, CHIP, PIN, STARTUP, RECOVERY, PASSWORD = 0, 0x100, 0x500, 0x200, 0x800, 0x2000
    for what, ways, want in (
            ("its protection is on", (CHIP, RECOVERY), "active"), ("on, with a PIN", (PIN, RECOVERY), "active"),
            ("on, opened by a file on a stick", (STARTUP, RECOVERY), "active"),
            ("on, by something not known", (0x4000, RECOVERY), "active"),
            ("on, without a recovery key", (CHIP,), "no_key"),
            ("paused", (CHIP, RECOVERY, CLEAR), "paused"), ("encrypted and never armed", (CLEAR,), "paused"),
            ("opened by a password", (PASSWORD, RECOVERY), None),
            ("opened by a password or a file on a stick", (PASSWORD, STARTUP), None),
            ("a password beside a way that is not known", (PASSWORD, RECOVERY, 0x4000), "active"),
            ("the same, without a recovery key", (PASSWORD, 0x600), "no_key"),
            ("opened by nothing", (), "unknown")):
        got = state_of(windows_drive(*ways))
        check(f"a Windows drive: {what}", got == want, got)
    for n in range(3):
        got = state_of(windows_drive(CHIP, RECOVERY, CLEAR, damaged=(n,)))
        check(f"a Windows drive: copy {n + 1} of its header damaged", got == "unknown", got)
    on, off = windows_drive(CHIP, RECOVERY), windows_drive(CHIP, RECOVERY, CLEAR)
    check("a Windows drive: copies that disagree", state_of({**off, 2 << 20: on[2 << 20]}) == "unknown")
    check("a Windows drive that ends too early", state_of({at: on[at] for at in (0, 1 << 20)}, 2 << 20) == "unknown")
    got = [state_of(windows_drive(CHIP, RECOVERY, *more, to_go=to_go, second_id=second_id))
           for to_go in (False, True) for second_id in (False, True) for more in ((), (CLEAR,))]
    check("a Windows drive with a stick's kind of header (To Go), or with the second id: read the same",
          got == ["active", "paused"] * 4, got)
    check("and a damaged one is not passed over", state_of(windows_drive(CHIP, to_go=True, second_id=True, damaged=(0,))) == "unknown")
    togo = bytearray(windows_drive(CHIP, to_go=True)[0])
    togo[424] ^= 1
    for what, first in (("an ordinary FAT of an old Windows", bytes(togo)), ("NTFS", b"\xebR\x90NTFS    "), ("nothing", b"")):
        check(f"no Windows drive: {what}", state_of({0: first}) is None)
    check("an empty device", state_of({}, 0) is None)

    # What a stranger may have written: places, sizes and lengths that lie.
    def lies(at, data, seal=True):
        copy = bytearray(on[1 << 20])
        copy[at:at + len(data)] = data
        size = int.from_bytes(copy[8:10], "little") << 4
        if seal and size + 8 <= len(copy):
            copy[size + 4:size + 8] = ri.binascii.crc32(copy[:size]).to_bytes(4, "little")
        return {0: on[0], **{n << 20: bytes(copy) for n in (1, 2, 3)}}

    check("the made-up lies are sealed well", state_of(lies(0, b"")) == "active")
    for what, pieces in (
            ("a place beyond the end", {**on, 0: on[0][:176] + b"\xff" * 24 + on[0][200:]}),
            ("a place of zero", {**on, 0: on[0][:176] + bytes(24) + on[0][200:]}),
            ("a size of zero", lies(8, b"\0\0")), ("the largest size", lies(8, b"\xff\xff")),
            ("entries longer than the copy", lies(64, b"\xff\xff\xff\xff")), ("entries of no length", lies(64, b"\0\0\0\0")),
            ("an entry longer than the rest", lies(112, b"\xff\xff")), ("an entry too short", lies(112, b"\1\0")),
            ("a wrong checksum", lies(146, b"\0\0", seal=False)), ("another version", lies(10, b"\1\0"))):
        got = state_of(pieces)
        check(f"a Windows drive with {what}", got == "unknown", got)

    # The disk of a drive, from sysfs: the most pressing of its partitions.
    kept = ri.read, ri.windows_state, os.listdir, os.path.exists, ri.journal
    states, sizes = {}, {"size": "8"}
    ri.journal = lambda msg: None
    ri.read = lambda p: {"size": sizes["size"], "diskseq": "5", "partition": p[-11]}[p.rsplit("/", 1)[1]]
    os.listdir = lambda p: ["sdb1", "sdb2", "queue"]
    os.path.exists = lambda p: p.endswith(("sdb1/partition", "sdb2/partition"))

    def drive_state(node):
        asked.append(node)
        found = states.get(node.removeprefix("/dev/disk/by-diskseq/5"))
        if isinstance(found, OSError):
            raise found
        if found == "hangs":
            clock.sleep(1)
        return found

    ri.windows_state, asked, kept_seconds = drive_state, [], ri.READ_SECONDS
    try:
        got, one_unread = [], []
        for states in ({}, {"-part1": "paused"}, {"-part1": "paused", "-part2": "active"}, {"": "unknown", "-part2": "paused"},
                       {"-part1": "active", "-part2": "no_key"}, {"-part2": OSError(5, "a read error")}):
            got.append(ri.windows_on("sdb"))
        for states in ({"": "paused", "-part1": OSError(5, "a read error"), "-part2": "no_key"},
                       {"": OSError(2, "no such link"), "-part2": "paused"}):
            one_unread.append(ri.windows_on("sdb"))
        ri.READ_SECONDS = 0.2
        asked.clear()
        states = {"": "paused", "-part1": "hangs", "-part2": "active"}
        hanging = ri.windows_on("sdb"), list(asked)
        sizes["size"] = "0"
        got.append(ri.windows_on("sdb"))
    finally:
        ri.read, ri.windows_state, os.listdir, os.path.exists, ri.journal = kept
        ri.READ_SECONDS = kept_seconds
    check("one partition that cannot be read takes nothing from what the others said",
          one_unread == [["no_key", "unknown", "paused"], ["unknown", "paused"]], one_unread)
    check("a disk that does not answer: what was found before is kept, and nothing more is asked of it",
          hanging[0] == ["unknown", "paused"] and hanging[1][-1].endswith("-part1"), hanging)
    check("a disk's states: of all its drives, the most pressing first, and one that cannot be read is not passed over",
          got == [[], ["paused"], ["active", "paused"], ["unknown", "paused"], ["no_key", "active"], ["unknown"], []], got)

# Every disk by its sequence number; one that goes away meanwhile is none.
kept = os.listdir, ri.windows_on, ri.read, ri.journal
os.listdir, ri.journal = lambda p: ["loop0", "sda", "sdb", "sdc"], lambda msg: None
ri.windows_on = lambda n: {"sda": [], "sdb": ["unknown"], "sdc": ["active"]}[n]


def disk_numbers(p):
    if "/sdb/" in p:
        raise FileNotFoundError(2, "gone", p)
    return {"sda": "4", "sdc": "6"}[p.split("/")[4]]


ri.read = disk_numbers
try:
    got = ri.windows_here()
finally:
    os.listdir, ri.windows_on, ri.read, ri.journal = kept
check("the disks there are, by their numbers", got == {4: ("sda", []), 6: ("sdc", ["active"])}, got)

# The superblock of a btrfs, read from its own fields: the label, which whoever
# made the disk chose, says nothing.
import struct
import uuid as uuids


def superblock(devices, label=b"", magic=b"_BHRfS_M"):
    b = bytearray(4096)
    b[0x20:0x30] = uuids.UUID(U1).bytes
    b[0x40:0x48] = magic
    b[0x88:0x90] = struct.pack("<Q", devices)
    b[0x12b:0x12b + len(label)] = label
    with open(sample, "wb") as f:
        f.truncate(1 << 20)
        f.seek(64 << 10)
        f.write(b)
    return real_super(sample)


check("a btrfs of two devices, whatever its label says", superblock(2, b"\nnum_devices\t\t1\n") == (U1, 2),
      superblock(2, b"\nnum_devices\t\t1\n"))
check("not a btrfs superblock", superblock(1, magic=b"nothing!") is None)

# A reading that does not end is left behind and said to be, once.
import threading
release = threading.Event()
kept_seconds, ri.READ_SECONDS = ri.READ_SECONDS, 0.3
del ri.LEFT[:]
try:
    ri.limited("/x", release.wait)
    hung = False
except ri.ToolHung:
    hung = True
check("a reading that does not end is ended for the caller", hung and len(ri.LEFT) == 1 and ri.LEFT[0][1](), ri.LEFT)
release.set()
clock.sleep(0.2)
check("and known to be gone when it has", not ri.LEFT[0][1]())
ri.READ_SECONDS = 0.3
fd = os.open(sample, os.O_RDONLY)
other = os.open(sample, os.O_RDONLY)
ri.take_lock(fd, "x")
try:
    ri.take_lock(other, "x")
    waited = False
except ri.ToolHung:
    waited = True
check("a lock that stays taken is not waited for for ever", waited)
os.close(fd), os.close(other)
ri.READ_SECONDS = kept_seconds

with tempfile.TemporaryDirectory() as esp:
    os.makedirs(f"{esp}/EFI/Linux")
    with open(f"{esp}/EFI/Linux/a.efi", "wb") as f:
        f.write(b"image")
    before = ri.boot_files(esp)
    with open(f"{esp}/EFI/Linux/a.efi", "wb") as f:
        f.write(b"imagf")
    check("a boot file that reads back differently is seen", list(before) == ["EFI/Linux/a.efi"]
          and ri.boot_files(esp) != before, before)

# -- the metadata's room -----------------------------------------------------------
def room(code, out, err=""):
    ran, said, kept = [], [], (ri.sh, ri.say)
    ri.sh = lambda *a, **k: ran.append(a) or ri.Ran(code if a[0] == "rouge-metadata-room" else 0, out, err)
    ri.say = said.append
    try:
        ri.make_metadata_room("/top")
    finally:
        ri.sh, ri.say = kept
    return ran, " ".join(said)


ran, said = room(0, "metadata room: 512 of 512 MiB held, 512 MiB of it now")
check("the room is made after the deleted subvolume is cleaned",
      ran == [("btrfs", "subvolume", "sync", "/top"), ("rouge-metadata-room", "/top")], ran)
check("the room made", "512 of 512" in said and "not made" not in said, said)
try:
    room(3, "metadata room: 256 of 512 MiB held")
    short = None
except ri.RoomShort as e:
    short = e
check("a room not all there fails the installation", short and "bookkeeping" in str(short)
      and "256 of 512" in short.detail, short)
ran, said = room(1, "", "metadata room: no such thing")
check("any other failure is said and the installation goes on", "not made here" in said and "no such thing" in said, said)
r, seen = drive(patches=[("table", lambda self, *a: None)],
                tool=failing((lambda n, a: n == "rouge-metadata-room", ri.RoomShort("short"))))
check("and is told in its own words", told(r, failed=True, code="room_short", nothing_written=False)
      and r["why"] == ri.RoomShort.sentence, r)

# The systems of a stick (tasks T1759, T2016): taken from the stick's store, by
# the digests that hang on the signed command line, and by nothing else.
r, seen = drive()
check("a stick's system is installed from the folder made of the store's layers", told(r, failed=False)
      and any(n == "unshare" and "--source-imgref=oci:/var/tmp/stored" in a for n, a in seen)
      and [a for n, a in seen if n == "bootc" and "layer" in a] == [("layer", LAYER)], r)
r, _ = drive(image={**OWN, "verity": "w" * 64})
check("an installed system with another digest is a failure", told(r, failed=True, nothing_written=False, code=None), r)
wrong = json.dumps({"rootfs": {"diff_ids": ["sha256:" + "0" * 64]}}).encode()
for what, tool in (("a layer that is damaged", failing((lambda n, a: "layer" in a, ri.StickDamaged("EIO")))),
                   ("another config than the one checked", lambda n, a: wrong if n == "bootc" and "inspect" in a else None)):
    r, seen = drive(tool=tool)
    check(f"{what}: the stick is damaged, said as before the erase", told(r, failed=True, nothing_written=False, code="source")
          and r["why"].startswith(ri.STICK_DAMAGED) and not any(n == "unshare" for n, _ in seen), r)
for what, number, code in (("a full disk", errno.ENOSPC, "room_short"), ("a disk that fails", errno.EIO, None)):
    r, _ = drive(tool=failing((lambda n, a: "layer" in a, OSError(number, os.strerror(number)))))
    check(f"{what} is not told as a damaged stick", told(r, failed=True, nothing_written=False, code=code)
          and ri.STICK_DAMAGED not in r["why"], r)

with tempfile.TemporaryDirectory() as d:
    kept = ri.TOOL, ri.STICK_SECONDS, ri.READ_SECONDS
    big = bytes(range(256)) * (3 << 12)         # 3 MiB: more than one piece
    BIG = "sha256:" + hashlib.sha256(big).hexdigest()
    with open(os.path.join(d, "layer"), "wb") as f:
        f.write(big)

    def layer(script, name=BIG, out=None):
        """What stored_layer makes of a bootc that is this script: (the bytes
        told, or what it raised)."""
        ri.TOOL = {"bootc": os.path.join(d, "bootc")}
        with open(ri.TOOL["bootc"], "w") as f:
            f.write(f"#!/bin/sh\nPATH=/usr/bin:/bin\ncd {d}\n{script}\n")
        os.chmod(ri.TOOL["bootc"], 0o755)
        told = []
        try:
            ri.stored_layer(name, out, told.append)
        except Exception as e:  # noqa: BLE001
            return e
        return sum(told)

    check("a layer is read whole and counted", layer("cat layer") == len(big), layer("cat layer"))
    with open(os.path.join(d, "copy"), "w+b") as f:
        got = layer("cat layer", out=f)
        f.seek(0)
        check("and written where it is asked for", got == len(big) and f.read() == big, got)
    ri.STICK_SECONDS = ri.READ_SECONDS = 1
    TALK = "i=0; while [ $i -lt 4000 ]; do echo 'a warning that goes on for a while' >&2; i=$((i + 1)); done; "
    got = layer(TALK + "cat layer")
    check("a bootc that says a great deal is not stopped by it", got == len(big), got)
    got = layer(TALK + "echo EIO >&2; exit 1")
    check("and its last words are kept", isinstance(got, ri.StickDamaged) and got.detail.endswith("EIO") and len(got.detail) < 700, got)
    for what, script, name in (("that comes back changed", "cat layer", "sha256:" + "0" * 64),
                               ("that ends early", "head -c 1000 layer; echo EIO >&2; exit 1", BIG),
                               ("whose reading fails at its end", "cat layer; exit 1", BIG),
                               ("that stops coming", "head -c 1000 layer; sleep 30", BIG),
                               ("whose tool does not end", "cat layer; exec >&-; sleep 30", BIG)):
        got = layer(script, name)
        check(f"a layer {what} is the stick's fault", isinstance(got, ri.StickDamaged) and "not found" not in got.detail, got)
    got = layer("cat layer; kill -9 $$")
    check("a tool that was killed is not", isinstance(got, ri.ToolFailed) and not isinstance(got, ri.Told), got)
    kept_popen = subprocess.Popen
    for what, number, want in (("the stick does not give", errno.EIO, ri.StickDamaged), ("is gone", errno.ENOENT, ri.StickDamaged),
                               ("finds no memory", errno.ENOMEM, ri.ToolFailed)):
        subprocess.Popen = lambda *a, **kw: (_ for _ in ()).throw(OSError(number, os.strerror(number)))
        got = []
        for ask in (lambda: layer("cat layer"), lambda: ri.stored_data("config", "x", "0")[0]):
            try:
                got.append(ask())
            except (ri.Refuse, OSError) as e:
                got.append(e)
        subprocess.Popen = kept_popen
        check(f"a bootc that {what}: {want.__name__}", type(got[0]) is want
              and (type(got[1]) is want if want is ri.ToolFailed else got[1] is None), got)
    if os.path.exists("/dev/full"):
        with open("/dev/full", "wb", buffering=0) as f:
            got = layer("cat layer", out=f)
            check("nor is a disk that is full", isinstance(got, OSError) and got.errno == errno.ENOSPC, got)
    ri.TOOL, ri.STICK_SECONDS, ri.READ_SECONDS = kept


def read_stored(sizes=ri.Ran(0, '{"size": 7, "verity": "x"}', ""), damaged=None):
    """Two systems that share a layer, read: (what came out, the layers read,
    what was told)."""
    configs = {n: json.dumps({"rootfs": {"diff_ids": ds}}).encode() for n, ds in (("@own", ["a", "both"]), ("other", ["both", "b"]))}
    kept, read, told = (ri.sh, ri.stored_layer), [], []

    def layer(d, tell):
        read.append(d)
        if d == damaged:
            raise ri.StickDamaged(d)
        tell(3)
        tell(4)

    ri.sh = lambda *a, **kw: ri.Ran(0, configs[a[-1]] + b"\n", b"") if "inspect" in a else sizes
    ri.stored_layer = layer
    try:
        got = ri.read_stored([(n, "v", hashlib.sha256(c).hexdigest(), n) for n, c in configs.items()], lambda *a: told.append(a))
    except ri.Refuse as e:
        got = e
    finally:
        ri.sh, ri.stored_layer = kept
    return got, read, told


got, read, told_ = read_stored()
check("two systems are read whole, a layer that they share once", got == 21 and read == ["a", "both", "b"]
      and told_ == [(n, 21) for n in (0, 3, 7, 10, 14, 17, 21)], (got, read, told_))
got, read, _ = read_stored(damaged="both")
check("one damaged layer is enough", isinstance(got, ri.StickDamaged) and read == ["a", "both"], (got, read))
got, read, _ = read_stored(sizes=ri.Ran(1, "", "no such layer"))
check("so is one whose size cannot be told", isinstance(got, ri.StickDamaged) and "no such layer" in got.detail and not read, got)
got, read, _ = read_stored(sizes=ri.Ran(-9, "", ""))
check("but not where the kernel ended bootc", type(got) is ri.ToolFailed and not read, got)

with tempfile.TemporaryDirectory() as d:
    kept = ri.CMDLINE, ri.sh, ri.PCI, ri.journal
    ri.CMDLINE, D1, D2, asked = os.path.join(d, "cmdline"), "1" * 128, "2" * 128, []

    def second(line, verity=ri.Ran(0, "1" * 128 + "\n", ""), config=CONFIG, status=0, other="nvidia", booted=None,
               manifest=b""):
        def sh(name, *a, **kw):
            if a[0] == "status":
                return booted
            if "inspect" in a:
                return ri.Ran(status, (manifest if "--manifest" in a else config) + b"\n", b"none")
            asked.append(a[-1])
            return verity

        with open(ri.CMDLINE, "w") as f:
            f.write(line + "\n")
        ri.sh = sh
        try:
            return ri.check_image({"stored": other, "self": other is None}, "x86_64")
        except ri.Refuse as e:
            return str(e)

    def configured(**change):
        data = json.dumps({**json.loads(CONFIG), **change}).encode()
        return {"line": f"rouge.installer.nvidia={D1}:{hashlib.sha256(data).hexdigest()}", "config": data}

    WORD = f"rouge.installer.nvidia={D1}:{OWN['config']}"
    LINE = f"composefs.digest=v1-sha512-12:{D2} rouge.installer=1 {WORD}"
    got = second(LINE)
    check("the second system is known by the command line's two digests", got["verity"] == D1 and got["stored"] == "nvidia"
          and got["config"] == OWN["config"], got)
    for what, case in (("another system in the store", {"line": LINE, "verity": ri.Ran(0, D2 + "\n", "")}),
                       ("one that cannot be worked out", {"line": LINE, "verity": ri.Ran(1, "", "no such")}),
                       ("none in the store", {"line": LINE, "config": b"", "status": 1}),
                       ("another config in the store", {"line": LINE, "config": wrong}),
                       ("one for other computers", configured(architecture="arm64")),
                       ("no image of a system", configured(config={})),
                       ("none on the command line", {"line": "rouge.installer=1"}),
                       ("two on the command line", {"line": f"{LINE} {WORD}"}),
                       ("only one digest on the command line", {"line": f"rouge.installer.nvidia={D1}"}),
                       ("no digest on the command line", {"line": "rouge.installer.nvidia=x"})):
        got = second(**case)
        check(f"refused: {what}", got == ri.STICK_DAMAGED, got)

    # The system that runs: bootc names its manifest, which names the config,
    # and the signed command line gives the composefs digest.
    MANIFEST = json.dumps({"config": {"digest": f"sha256:{OWN['config']}"}}).encode()
    AT = f"sha256:{hashlib.sha256(MANIFEST).hexdigest()}"

    def status(image="ghcr.io/x/y:z", digest=AT, code=0):
        return ri.Ran(code, json.dumps({"status": {"booted": {"image": {"image": {"image": image}, "imageDigest": digest}}}}), "")

    own = {"line": f"composefs.digest=v1-sha512-12:{D1} rouge.installer=1", "other": None, "booted": status(), "manifest": MANIFEST}
    asked.clear()
    got = second(**own)
    check("the system that runs is known by the command line's digest and its manifest's", got["verity"] == D1
          and got["config"] == OWN["config"] and got["stored"] == f"localhost/bootc-{AT}" and asked == [got["stored"]]
          and "this system's own (ghcr.io/x/y:z)" in got["shown"], (got, asked))
    CANNOT = "this system's own image cannot be read"
    for what, change, want in (
            ("another system in the store", {"verity": ri.Ran(0, D2 + "\n", "")}, ri.STICK_DAMAGED),
            ("another manifest in the store", {"manifest": wrong}, ri.STICK_DAMAGED),
            ("another config in the store", {"config": wrong}, ri.STICK_DAMAGED),
            ("nothing in the store", {"status": 1}, ri.STICK_DAMAGED),
            ("no digest on the command line", {"line": "rouge.installer=1"}, CANNOT),
            ("two digests on the command line", {"line": f"{own['line']} composefs.digest=v1-sha512-12:{D2}"}, CANNOT),
            ("a digest of another kind", {"line": f"composefs.digest={D1}"}, CANNOT),
            ("a system without an image", {"booted": ri.Ran(0, '{"status": {"booted": null}}', "")}, CANNOT),
            ("a name for a digest", {"booted": status(digest="latest")}, CANNOT),
            ("bootc's failure", {"booted": status(code=1)}, CANNOT)):
        got = second(**{**own, **change})
        check(f"the system that runs, refused: {what}", str(got).startswith(want), got)

    said = []
    ri.PCI, ri.journal = os.path.join(d, "pci"), said.append
    check("no list of devices: no card, and it is said", ri.nvidia_card() is None and len(said) == 1, said)
    INTEL, OLD, NEW = ("0x030000", "0x8086", "0x9a49"), ("0x030000", "0x10de", "0x1df6"), ("0x030000", "0x10de", "0x1e02")
    for what, devices, want in (
            ("no graphics card", [("0x010802", "0x144d", "0xa80a")], None), ("Intel's", [INTEL], None),
            ("an old one of Nvidia's", [OLD], None), ("the first that the driver supports", [NEW], "1E02"),
            ("a laptop's second one", [INTEL, ("0x030200", "0x10de", "0x2820")], "2820"),
            ("an old and a new one", [OLD, NEW], "1E02"),
            ("the sound of a new one alone", [("0x040300", "0x10de", "0x22ba")], None),
            ("a new one after a device that cannot be read", [None, NEW], "1E02"),
            ("a number that is none", [("0x030000", "0x10de", "?")], None)):
        shutil.rmtree(ri.PCI, ignore_errors=True)
        said.clear()
        for n, values in enumerate(devices):
            os.makedirs(f"{ri.PCI}/0000:0{n}:00.0")
            for name, value in zip(("class", "vendor", "device"), values or ()):
                with open(f"{ri.PCI}/0000:0{n}:00.0/{name}", "w") as f:
                    f.write(value + "\n")
        got = ri.nvidia_card()
        check(f"the graphics card: {what}", got == want and len(said) == (None in devices or "?" in str(devices)), (got, said))
with open(os.path.join(here, "..", "elements", "nvidia", "userspace.bst")) as f:
    edge = re.findall(r'^ *edge="([0-9A-F]{4}) ([0-9A-F]{4})"$', f.read(), re.M)
check("the driver's list, as its build holds it, parts at this rule",
      len(edge) == 1 and int(edge[0][0], 16) < ri.NVIDIA_FIRST <= int(edge[0][1], 16), edge)
ri.CMDLINE, ri.sh, ri.PCI, ri.journal = kept

with tempfile.TemporaryDirectory() as d:
    signed, esp = os.path.join(d, "signed"), os.path.join(d, "esp")
    os.mkdir(esp)
    ri.write_screen(esp, signed)
    check("no signed screen, nothing written", os.listdir(esp) == [], os.listdir(esp))
    with open(signed, "wb") as f:
        f.write(b"MZ screen")
    ri.write_screen(esp, signed)
    with open(f"{esp}/EFI/Linux/rouge-cannot-start.efi", "rb") as f, open(f"{esp}/EFI/rouge/cannot-start.words") as w:
        check("the screen and the installation's words", f.read() == b"MZ screen" and w.read() == "installation\n")
    said = []
    kept, ri.journal = ri.journal, said.append
    try:
        ri.write_screen(signed, signed)
    finally:
        ri.journal = kept
    check("where it cannot be written it is said, and nothing else", "could not be written" in " ".join(said), said)

# -- an image the policy refuses (task T1783) --------------------------------------
# The whole command: what runs is recorded, and nothing of it may write.
ran, executed, said = [], [], Heard()
digest = "sha256:" + "a" * 64


def reading(name, *args, **kw):
    ran.append(name)
    if "--raw" in args:
        return ri.Ran(0, b'{"config": {}}', b"")
    return ri.Ran(0, json.dumps({"Digest": "sha256:" + hashlib.sha256(b'{"config": {}}').hexdigest(),
                                 "Architecture": "amd64", "Labels": {"containers.bootc": "1"}}), "")


names = ("sh", "describe", "running_disks", "check_computer", "policy_refusal", "execute", "confirm", "memory_bytes",
         "REPORT", "journal", "check_target", "TOOL", "windows_here", "on_terminal", "show")
kept = {n: getattr(ri, n) for n in names}
kept_os = os.geteuid, os.uname, {s: signal.getsignal(s) for s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)}
ri.sh, ri.REPORT, ri.journal = reading, said, lambda msg: None
ri.describe, ri.running_disks = lambda path: {"name": "sdb", "diskseq": 2, "size": 64 << 30}, lambda: {"sda"}
ri.check_target, ri.TOOL = lambda *a: (True, ""), {"skopeo": "skopeo"}
ri.check_computer, ri.memory_bytes = lambda o, windows: [], lambda: 16 << 30
ri.windows_here = lambda: {1: ("sda", []), 2: ("sdb", [])}
ri.confirm = ri.execute = lambda *a: executed.append(a)
ri.policy_refusal = lambda ref, proxy=None: "A signature was required, but no signature exists"
os.geteuid, os.uname = lambda: 0, lambda: types.SimpleNamespace(machine="x86_64")
asked, ends = [], {}
try:
    status = ri.main(["--follow", GOOD, "/dev/sdb"])
    first = status, set(ran), list(executed), list(said.lines)

    # Drives that Windows encrypted, on the disk to erase (sdb) or on another.
    def whole(windows, answer="yes", result=None, chip=True):
        """The command, on a computer with such drives: (its status, the last
        line it said, whether it came to the question about the disk, and to
        the installation)."""
        said.lines.clear(), executed.clear(), asked.clear()
        ri.windows_here = lambda: {n: (name, windows.get(name, "").split()) for n, name in enumerate(("sda", "sdb", "sdc", "sdd"), 1)}
        ri.policy_refusal = lambda ref, proxy=None: None
        ri.check_computer = lambda o, w: [] if chip else (_ for _ in ()).throw(ri.Refuse(ri.CHIP_OF_WINDOWS if w else ri.BAD_CHIP))
        ri.on_terminal, ri.show = lambda: None, lambda *a: None
        ri.confirm = lambda t: asked.append("the disk")
        ri.execute = lambda *a: executed.append(a) or {"seconds": 1, "image_seconds": 1, "install_seconds": 1, "verity": "v",
                                                       "code": None, "why": "it broke", "failed": False,
                                                       "nothing_written": False, **(result or {})}
        ri.input = lambda question: asked.append(question) or answer
        code = ri.main(["--follow", GOOD, "/dev/sdb"])
        return code, said.lines[-1], "the disk" in asked, bool(executed)

    kept_describe, ri.describe = ri.describe, lambda path: {"name": "sdb", "diskseq": 2, "size": 64 << 30, "serial": "S"}
    for state in ("active", "no_key", "unknown"):
        ends[state] = whole({"sdc": state}, "no"), list(asked), list(said.lines), whole({"sdc": state}), list(asked)
    ends["confirmed"] = [whole({"sdc": "active", "sdd": state}) and executed[0][1].get("windows") for state in ("no_key", "paused", "")]
    ends["erased"] = whole({"sdb": "active"}), list(asked)
    ends["two"] = whole({"sdc": "active", "sdd": "unknown"}), list(asked)
    ends["paused elsewhere"] = [whole({"sdc": "paused"}, **more)[:2] for more in (
        {}, {"chip": False}, {"result": {"failed": True}}, {"result": {"failed": True, "nothing_written": True}})]
    ends["one on, one paused"] = [whole(w, "no") for w in ({"sdc": "active", "sdd": "paused"}, {"sdc": "active paused"})]
    ends["paused here"] = [whole({"sdb": "paused"}, **more)[1] for more in (
        {}, {"chip": False}, {"result": {"failed": True}}, {"result": {"failed": True, "nothing_written": True}})]
    ends["chip"] = whole({"sdb": "active"}, chip=False)[1], whole({}, chip=False)[1]
    status, ran, executed, said.lines = first
    ri.describe = kept_describe
finally:
    vars(ri).pop("input", None)
    os.geteuid, os.uname = kept_os[0], kept_os[1]
    for s, h in kept_os[2].items():
        signal.signal(s, h)
    for n, f in kept.items():
        setattr(ri, n, f)
check("a refused image stops the command before the question and the disk is left untouched",
      status == 1 and not executed and set(ran) == {"skopeo"} and len(said.lines) == 1
      and "signature" in said.lines[0] and said.lines[0].endswith("nothing written"), (status, ran, executed, said.lines))

for state, ((code, last, disk_asked, installed), questions, lines, (_, _, _, went_on), again) in (
        (k, v) for k, v in ends.items() if k in ("active", "no_key", "unknown")):
    check(f"a Windows drive on another disk, {state}: stops with nothing written, and says what to do first",
          code == 1 and last.endswith("nothing written") and not disk_asked and not installed and len(questions) == 1
          and "sdc" in questions[0] and "unplug it" in "".join(lines) and "manage-bde -protectors -disable" in "".join(lines), (code, last, questions))
    check(f"and yes goes on, {state}", went_on and again[-1] == "the disk"
          and ("recovery key" in again[0]) == (state != "no_key"), again)
    words = "".join(lines)
    check(f"it speaks of every drive, and of a restart, {state}", "manage-bde -status" in words and "the same with D:" in words
          and "Restart" in words and ("-add -recoverypassword" in words) == (state == "no_key")
          and ("account.microsoft.com" in words) == (state != "no_key"), words)
check("the installation gets what was confirmed", ends["confirmed"] == [
    [[3, "windows_active"], [4, "windows_no_key"]], [[3, "windows_active"]], [[3, "windows_active"]]], ends["confirmed"])
check("a Windows drive on the disk to erase: no further question", ends["erased"][0][3] and ends["erased"][1] == ["the disk"], ends["erased"])
check("two such disks: a question for each", [q[-20:] for q in ends["two"][1]] == [q[-20:] for q in ends["two"][1][:2]] + ["the disk"]
      and "sdc" in ends["two"][1][0] and "sdd" in ends["two"][1][1], ends["two"])
check("a paused one on another disk: every ending says last to start Windows once",
      [e[1] for e in ends["paused elsewhere"]] == [ri.START_WINDOWS] * 4 and [e[0] for e in ends["paused elsewhere"]] == [0, 1, 1, 1],
      ends["paused elsewhere"])
check("the stop for one drive says it too, for the other, on another disk or the same",
      [e[:2] for e in ends["one on, one paused"]] == [(1, ri.START_WINDOWS)] * 2, ends["one on, one paused"])
check("a paused one on the disk to erase: only where nothing was written",
      [e == ri.START_WINDOWS for e in ends["paused here"]] == [False, True, False, True], ends["paused here"])
ri.input, asked_ = lambda q: asked_.append(q) or "", []
kept_report, ri.REPORT = ri.REPORT, Heard()
try:
    ri.confirm_windows({2: ("sdb", ["active"])}, {"name": "sdb", "diskseq": 2, "given": {"root": {}}})
    got = None
except ri.Refuse as e:
    got = str(e)
finally:
    del ri.input
    ri.REPORT = kept_report
check("into given partitions: the Windows drive on the same disk stays, so it stops", "/dev/sdb" in (got or "") and len(asked_) == 1, got)
check("the command's word on a chip that does not work", "Do not clear it" in ends["chip"][0] and "clear it in" in ends["chip"][1], ends["chip"])

# The question itself, with the real skopeo and a policy of the test's own.
# Before 1.14 its image proxy asks the system's policy only, never --policy's
# (skopeo's "Use globalOptions.getPolicyContext", 2023): Ubuntu 24.04's is
# 1.13. An installed image's refusal is I1's (updates.py).
version = (0, 0)
if sys.platform == "linux" and shutil.which("skopeo"):
    said_ = subprocess.run([shutil.which("skopeo"), "--version"], capture_output=True, text=True).stdout
    found = re.search(r"version (\d+)\.(\d+)", said_)
    version = (int(found[1]), int(found[2])) if found else (0, 0)
if version >= (1, 14):
    with tempfile.TemporaryDirectory() as d:
        config = b'{"architecture": "amd64", "os": "linux", "rootfs": {"type": "layers", "diff_ids": []}}'
        with open(os.path.join(d, hashlib.sha256(config).hexdigest()), "wb") as f:
            f.write(config)
        with open(os.path.join(d, "manifest.json"), "w") as f:
            json.dump({"schemaVersion": 2, "mediaType": "application/vnd.oci.image.manifest.v1+json", "layers": [],
                       "config": {"mediaType": "application/vnd.oci.image.config.v1+json", "size": len(config),
                                  "digest": "sha256:" + hashlib.sha256(config).hexdigest()}}, f)
        with open(os.path.join(d, "version"), "w") as f:
            f.write("Directory Transport Version: 1.1\n")
        kept_tool = dict(ri.TOOL)
        answers = {}
        for rule in ("reject", "insecureAcceptAnything"):
            with open(os.path.join(d, f"{rule}.json"), "w") as f:
                json.dump({"default": [{"type": rule}]}, f)
            tool = os.path.join(d, f"skopeo-{rule}")
            with open(tool, "w") as f:
                f.write(f'#!/bin/sh\nexec {shutil.which("skopeo")} --policy {d}/{rule}.json "$@"\n')
            os.chmod(tool, 0o755)
            ri.TOOL["skopeo"] = tool
            answers[rule] = ri.policy_refusal(f"dir:{d}")
        ri.TOOL.clear()
        ri.TOOL.update(kept_tool)
    check("skopeo's image proxy refuses what the policy refuses", "rejected" in str(answers["reject"]), answers)
    check("and takes what it accepts", answers["insecureAcceptAnything"] is None, answers)
else:
    print(f"skip  the policy asked of the real skopeo (Linux, 1.14 or later; here {version[0]}.{version[1]})")

# -- our entry in the firmware's start list (task T2624) ---------------------------
import struct
import uuid

LIST = tempfile.mkdtemp(prefix="ri-efivars-")
ri.COMPATIBLE = os.path.join(LIST, "no-such-compatible")
PART = {"number": 1, "start": 2048, "size": 2097152, "uuid": "11111111-AAAA-4BBB-8CCC-0123456789AB"}
OTHER_PART = {**PART, "uuid": "99999999-AAAA-4BBB-8CCC-0123456789AB"}
AT = "EFI/systemd/systemd-bootx64.efi"
OURS_OPTION = ri.load_option(PART, AT)


def windows_option(part):
    return ri.load_option(part, "EFI/Microsoft/Boot/bootmgfw.efi").replace(
        "Rouge\0".encode("utf-16-le"), "Windows Boot Manager\0".encode("utf-16-le"))


def numbers(*n):
    return struct.pack(f"<{len(n)}H", *n)


def variables(folder):
    out = {}
    for f in sorted(os.listdir(folder)):
        with open(f"{folder}/{f}", "rb") as h:
            data = h.read()
        out[f.split("-")[0]] = data[4:]
        if data[:4] != struct.pack("<I", 7):
            check(f"{f} has the attributes of a variable that stays", False, data[:4])
    return out


def firmware(**had):
    folder = tempfile.mkdtemp(dir=LIST)
    for name, data in had.items():
        with open(f"{folder}/{name}-{ri.FIRMWARE_GLOBAL}", "wb") as f:
            f.write(struct.pack("<I", 7) + data)
    return folder


# As UEFI writes a load option: active, a hard drive node by the partition's
# id (GPT), a file node, the end.
words = "\\EFI\\systemd\\systemd-bootx64.efi\0".encode("utf-16-le")
where = (b"\x04\x01" + struct.pack("<HIQQ", 42, 1, 2048, 2097152) + uuid.UUID(PART["uuid"]).bytes_le + b"\x02\x02"
         + b"\x04\x04" + struct.pack("<H", 4 + len(words)) + words + b"\x7f\xff\x04\x00")
check("the entry is as the firmware reads one", OURS_OPTION == struct.pack("<IH", 1, len(where))
      + "Rouge\0".encode("utf-16-le") + where, OURS_OPTION.hex())
check("its place is read back from it", ri.option_place(OURS_OPTION) == (uuid.UUID(PART["uuid"]).bytes_le,
      "\\efi\\systemd\\systemd-bootx64.efi"), ri.option_place(OURS_OPTION))
check("what is no such entry is nobody's place", [ri.option_place(x) for x in (b"", b"\1\0\0\0\4\0x\0\0\0ab",
      OURS_OPTION[:-7], windows_option(PART)[:20])] == [None] * 4)

had = {"Boot0000": windows_option(PART), "Boot0001": b"\1\0\0\0\0\0x\0\0\0", "Boot0003": ri.load_option(OTHER_PART, AT),
       "BootOrder": numbers(3, 0, 1), "BootNext": numbers(1)}
box = firmware(**had)
name = ri.add_start_entry(box, PART, AT)
now = variables(box)
check("a new entry takes a free number", name == "Boot0002" and now[name] == OURS_OPTION, (name, sorted(now)))
check("ours is first, and the others keep their order", now["BootOrder"] == numbers(2, 3, 0, 1), now["BootOrder"])
check("no other variable is changed or removed", {n: d for n, d in now.items() if n not in (name, "BootOrder")}
      == {n: d for n, d in had.items() if n != "BootOrder"}, sorted(now))
ri.add_start_entry(box, PART, AT)
check("again on the same partition: no second entry", variables(box) == now, sorted(variables(box)))
# A person, or the firmware, put another first and renamed and disabled ours.
box = firmware(**{**had, "Boot0007": b"\0\0\0\0" + OURS_OPTION[4:].replace("Rouge".encode("utf-16-le"), "My own system".encode("utf-16-le")),
                  "BootOrder": numbers(0, 7, 1)})
name = ri.add_start_entry(box, PART, AT)
now = variables(box)
check("our own entry keeps its number, is written anew and goes first", name == "Boot0007" and now[name] == OURS_OPTION
      and now["BootOrder"] == numbers(7, 0, 1) and "Boot0002" not in now, (name, now["BootOrder"], sorted(now)))
for what, option in (("another partition", ri.load_option(OTHER_PART, AT)),
                     ("another file", ri.load_option(PART, "EFI/BOOT/BOOTX64.EFI"))):
    box = firmware(Boot0000=option, BootOrder=numbers(0))
    ri.add_start_entry(box, PART, AT)
    now = variables(box)
    check(f"an entry for {what} is not ours: it stays", now["Boot0000"] == option and now["BootOrder"] == numbers(1, 0), now)
box = firmware(BootOrder=numbers(0, 1))
ri.add_start_entry(box, PART, AT)
check("a number that only the order names is not taken", variables(box)["BootOrder"] == numbers(2, 0, 1), variables(box))
box = firmware(Boot0000=windows_option(PART))
ri.add_start_entry(box, PART, AT)
check("with no order at all, the order is ours alone", variables(box)["BootOrder"] == numbers(1), variables(box))


def raised(fn):
    try:
        fn()
    except (OSError, ValueError) as e:
        return e
    return None


box = firmware(Boot0000=windows_option(PART), BootOrder=numbers(0))
real_write, wrote = ri.write_variable, []


def cut_at_order(folder, name, payload):
    wrote.append(name)
    if name == "BootOrder":
        raise OSError("the power went")
    real_write(folder, name, payload)


ri.write_variable = cut_at_order
raised(lambda: ri.add_start_entry(box, PART, AT))
ri.write_variable = real_write
check("the entry is written first, the order last", wrote == ["Boot0001", "BootOrder"], wrote)
check("a cut between the two leaves the order as it was", variables(box)["BootOrder"] == numbers(0))
ri.add_start_entry(box, PART, AT)
check("  and the next run takes that entry", sorted(variables(box)) == ["Boot0000", "Boot0001", "BootOrder"]
      and variables(box)["BootOrder"] == numbers(1, 0), variables(box))
# A firmware that answers a write with success and does not keep it.
box = firmware(Boot0000=windows_option(PART), BootOrder=numbers(0))
real_read = ri.rouge_signer.read
ri.rouge_signer.read = lambda path, limit: (real_read(path, limit) or b"")[:-1] if "Boot0001" in path else real_read(path, limit)
e = raised(lambda: ri.add_start_entry(box, PART, AT))
ri.rouge_signer.read = real_read
check("an entry that does not read back is told, and the order is not written", "read back" in str(e)
      and variables(box)["BootOrder"] == numbers(0), (e, variables(box)))
box = firmware(Boot0000=windows_option(PART), BootOrder=b"\0\0\1")
check("an order that is no list is left", raised(lambda: ri.add_start_entry(box, PART, AT)) is not None
      and sorted(variables(box)) == ["Boot0000", "BootOrder"])
check("no variables at all: nothing is written", raised(lambda: ri.add_start_entry(firmware(), PART, AT)) is not None)


def entry_of(given=None, shared=None, rows=(PART,), folder=None, write=None):
    """Install.start_entry on stand-ins -> (what it says, the variables)."""
    inst = ri.Install.__new__(ri.Install)
    inst.given, inst.shared, inst.arch, inst.seq = given, shared, "x86_64", "seq"
    inst.same = lambda: None
    box = folder or firmware(Boot0000=windows_option(PART), BootOrder=numbers(0))
    kept = ri.EFIVARS, ri.read_table, ri.journal, ri.write_variable
    ri.EFIVARS, ri.read_table, ri.journal = box, lambda seq: {"partitions": list(rows)}, lambda msg: None
    if write:
        ri.write_variable = write
    try:
        return inst.start_entry(), box
    finally:
        ri.EFIVARS, ri.read_table, ri.journal, ri.write_variable = kept


said, box = entry_of()
check("a whole disk: our loader on its first partition", said == "added"
      and ri.option_place(variables(box)["Boot0001"]) == ri.option_place(ri.load_option(PART, ri.LOADER["x86_64"])))
five = {**PART, "number": 5, "uuid": "55555555-AAAA-4BBB-8CCC-0123456789AB"}
said, box = entry_of(given={"esp": {"number": 5}, "root": {}}, rows=(PART, five))
check("a given start-up partition of ours: its own loader", said == "added"
      and ri.option_place(variables(box)["Boot0001"]) == ri.option_place(ri.load_option(five, ri.LOADER["x86_64"])))
said, box = entry_of(given={"esp": {"number": 1}, "boot": {"number": 5}, "root": {}}, shared="node", rows=(PART, five))
check("beside Windows: our own folder's loader on the shared partition", said == "added"
      and ri.option_place(variables(box)["Boot0001"]) == ri.option_place(ri.load_option(PART, ri.OWN_LOADER["x86_64"])),
      variables(box))
for what, number in (("a full variable store", errno.ENOSPC), ("read-only variables", errno.EROFS),
                     ("a firmware that refuses", errno.EIO)):
    def refuses(folder, name, payload, number=number):
        raise OSError(number, what)
    said, box = entry_of(write=refuses)
    check(f"{what}: not added, and nothing raised", said == "not_added" and variables(box)["BootOrder"] == numbers(0), said)
check("no folder of variables: not added", entry_of(folder=os.path.join(LIST, "none"))[0] == "not_added")
check("no table: not added", entry_of(rows=())[0] == "not_added")
mac = os.path.join(LIST, "compatible")
with open(mac, "wb") as f:
    f.write(b"apple,j314s\0apple,t6000\0apple,arm-platform\0")
ri.COMPATIBLE, kept_ = mac, ri.COMPATIBLE
said, box = entry_of()
ri.COMPATIBLE = kept_
check("a Mac's list is left alone", said is None and sorted(variables(box)) == ["Boot0000", "BootOrder"], said)

# The last step of each way of installing, and what the run says.
for what, more in (("a whole disk", {}), ("given partitions", {"given": two, "esp": card})):
    happened = []
    r, seen = drive(lambda n, a: happened.append(n) if n in ("btrfs", "umount", "sfdisk") else None,
                    flush=lambda named: happened.append("flush"),
                    patches=[("start_entry", lambda self: happened.append("ENTRY") or "not_added")], **more)
    check(f"{what}: the entry comes after all that makes the system whole", told(r, failed=False, start_entry="not_added")
          and happened[-1] == "ENTRY" and happened.count("ENTRY") == 1, (r, happened[-6:]))
    r, seen = drive(failing((lambda n, a: n == "unshare", ri.ToolFailed("bootc install failed"))),
                    patches=[("start_entry", lambda self: happened.append("LATE"))], **more)
    check(f"{what}: none where the installation failed", told(r, failed=True) and "LATE" not in happened, r)
shutil.rmtree(LIST)

print(f"{fails} failed")
sys.exit(1 if fails else 0)
