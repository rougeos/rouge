#!/usr/bin/env python3
"""The decisions of rouge-install (task T214), from facts, with no disk:
os/files/test-install/rouge-install. Run by the lint jobs.

  python3 os/tests/rouge-install-unit.py [SCRIPT]
"""
import importlib.machinery
import importlib.util
import os
import sys

here = os.path.dirname(os.path.abspath(__file__))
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
for name in ("sdb", "nvme0n1", "nvme1n1", "vdb", "mmcblk0"):
    ok, why = ri.check_target(disk(trees[name]), RUN)
    check(f"a plain disk may be erased: {name}", ok, why)
for name, (s, want) in refuse_trees.items():
    ok, why = ri.check_target(disk(s), RUN)
    check(f"refused, not a plain disk: {name}", not ok and want in why, why)
ok, why = ri.check_target(disk(trees["4kn"]), RUN)
check("refused: 4096-byte logical sectors (not supported yet)", not ok and "4096-byte" in why and "not supported yet" in why, why)
ok, why = ri.check_target(disk(trees["sdb"], sector=None), RUN)
check("refused: the sector size cannot be read", not ok and "sector" in why, why)

SDB = trees["sdb"]
check("exactly 24 GiB may be erased", ri.check_target(disk(SDB, size=24 << 30), RUN)[0])
for name, t, running, want in (
        ("the running disk unknown: refused", disk(SDB), set(), "cannot be told"),
        ("the disk the system runs from", disk(SDB), {"sdb"}, "runs from"),
        ("no sequence number", disk(SDB, diskseq=None), RUN, "sequence"),
        ("one byte under 24 GiB", disk(SDB, size=(24 << 30) - 1), RUN, "T262"),
        ("a retail 24 GB disk", disk(SDB, size=24_000_000_000), RUN, "24 GiB"),
        ("held by device mapper", disk(SDB, holders={"dm-0"}), RUN, "in use by dm-0"),
        ("mounted", disk(SDB, mounted={"sdb1 on /mnt"}), RUN, "mounted"),
        ("swap", disk(SDB, swap={"/dev/sdb2"}), RUN, "swap"),
        ("a device of a mounted btrfs", disk(SDB, btrfs_members={"sdb2 (btrfs x)"}), RUN, "mounted btrfs"),
        ("backing a loop device", disk(SDB, loop_backing={"loop3"}), RUN, "loop"),
        ("signatures unreadable", disk(SDB, signatures={"sdb": ["gpt"], "sdb1": None}), RUN, "cannot be read"),
        ("signatures unreadable: names the command that clears them", disk(SDB, signatures={"sdb": ["gpt"], "sdb1": None},
                                                                            partitions={"sdb1": {"number": 1}}), RUN,
         "wipefs --all /dev/disk/by-diskseq/12-part1"),
        ("the disk's own signatures unreadable", disk(SDB, signatures={"sdb": None}), RUN,
         "wipefs --all /dev/disk/by-diskseq/12"),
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
plan = ri.plan_table("x86_64")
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
ran, said = room(3, "metadata room: 256 of 512 MiB held")
check("a room not all there is said", "the metadata's room was not made here" in said and "256 of 512" in said, said)

print(f"{fails} failed")
sys.exit(1 if fails else 0)
