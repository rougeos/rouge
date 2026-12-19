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
for good in ("10.0.2.2:5000/rouge-test:follow", "ghcr.io/rougeos/rouge-lab@sha256:" + "a" * 64, "registry.example.org/a/b/c:1.0"):
    check(f"a registry name {good}", ri.check_ref(good) == good)

# -- the keys --------------------------------------------------------------------
K1 = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl"
K2 = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQC7"
check("keys kept as type and key", ri.parse_keys([("a", f"# mine\n{K1} me@host\n\n")]) == [K1])
check("two files, the first without a final newline", ri.parse_keys([("a", K1), ("b", K2 + "\n")]) == [K1, K2])
refused("a key with options", lambda: ri.parse_keys([("a", f'restrict,from="10.0.0.0/8" {K1}\n')]), "not a public key")
refused("a private key", lambda: ri.parse_keys([("a", "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n")]), "private key")
refused("a file with no key", lambda: ri.parse_keys([("a", "# nothing\n")]), "no public key")
refused("an unknown key type", lambda: ri.parse_keys([("a", "ssh-nonsense AAAAB3NzaC1yc2E\n")]), "not a public key")
refused("a line that is not a key", lambda: ri.parse_keys([("a", "root:x:0:0::/root:/bin/sh\n")]), "not a public key")

# -- the disk ------------------------------------------------------------------------
def disk(**kw):
    t = {"name": "sdb", "is_partition": False, "whole_disk": True, "kind": "a disk", "diskseq": 12,
         "size": 32 << 30, "holders": set(), "mounted": set(), "swap": set(), "btrfs_members": set(),
         "loop_backing": set(), "signatures": {"sdb": ["gpt"], "sdb1": ["vfat"]}, "btrfs_devices": {},
         "exclusive": {"sdb": True, "sdb1": True}}
    t.update(kw)
    return t


RUN = {"sda"}
ok, why = ri.check_target(disk(), RUN)
check("a free disk may be erased", ok, why)
check("exactly 24 GiB may be erased", ri.check_target(disk(size=24 << 30), RUN)[0])
for name, t, running, want in (
        ("the running disk unknown: refused", disk(), set(), "cannot be told"),
        ("the disk the system runs from", disk(name="sda"), RUN, "runs from"),
        ("a partition", disk(is_partition=True), RUN, "partition"),
        ("not a disk (a loop or dm device)", disk(whole_disk=False, kind="another device"), RUN, "not a disk"),
        ("no sequence number", disk(diskseq=None), RUN, "sequence"),
        ("one byte under 24 GiB", disk(size=(24 << 30) - 1), RUN, "T262"),
        ("a retail 24 GB disk", disk(size=24_000_000_000), RUN, "24 GiB"),
        ("held by device mapper", disk(holders={"dm-0"}), RUN, "in use by dm-0"),
        ("mounted", disk(mounted={"sdb1 on /mnt"}), RUN, "mounted"),
        ("swap", disk(swap={"/dev/sdb2"}), RUN, "swap"),
        ("a device of a mounted btrfs", disk(btrfs_members={"sdb2 (btrfs x)"}), RUN, "mounted btrfs"),
        ("backing a loop device", disk(loop_backing={"loop3"}), RUN, "loop"),
        ("signatures unreadable", disk(signatures={"sdb": ["gpt"], "sdb1": None}), RUN, "cannot be read"),
        ("an LVM physical volume", disk(signatures={"sdb": ["gpt"], "sdb1": ["LVM2_member"]}), RUN, "LVM"),
        ("a RAID member", disk(signatures={"sdb": ["linux_raid_member"]}), RUN, "RAID"),
        ("a LUKS volume", disk(signatures={"sdb1": ["crypto_LUKS"]}), RUN, "LUKS"),
        ("a btrfs of two devices", disk(btrfs_devices={"sdb1": 2}), RUN, "2 devices"),
        ("a btrfs that cannot be read", disk(btrfs_devices={"sdb1": None}), RUN, "cannot be read"),
        ("a partition held exclusively", disk(exclusive={"sdb": True, "sdb1": "Device or resource busy"}), RUN, "exclusively"),
        ("the disk held exclusively", disk(exclusive={"sdb": "Device or resource busy"}), RUN, "exclusively"),
        ("a node that is not the kernel's device", disk(exclusive={"sdb": "/dev/sdb is not the kernel's device 8:16"}), RUN,
         "exclusively")):
    ok, why = ri.check_target(t, running)
    check(f"refused: {name}", not ok and want in why, why)

# -- the same disk ------------------------------------------------------------------
A = {"diskseq": 12, "devnum": 2064, "size": 32 << 30, "serial": "S1", "wwn": "0x5", "name": "sdb"}
check("the same disk", ri.same_disk(A, dict(A))[0])
for k, v, name in (("diskseq", 13, "re-plugged: a new sequence number"), ("devnum", 2080, "another device number"),
                   ("serial", "S2", "another serial"), ("size", 16 << 30, "another size"), ("wwn", "0x6", "another WWN"),
                   ("name", "sdc", "another kernel name")):
    check(f"not the same disk: {name}", not ri.same_disk(A, dict(A, **{k: v}))[0])
check("not the same disk: gone", not ri.same_disk(A, None)[0])

# -- the new partitions -----------------------------------------------------------
plan = ri.plan_table(32 << 30, "x86_64")
table = {"label": "gpt", "sectorsize": 512, "partitions": [
    {"node": "/dev/sdb1", "start": 2048, "size": 2097152, "type": ri.ESP_TYPE, "name": "EFI-SYSTEM"},
    {"node": "/dev/sdb2", "start": 2099200, "size": 65009664, "type": ri.ROOT_TYPES["x86_64"], "name": "root"}]}
kernel = {1: {"number": 1, "start": 2048, "size": 2097152, "parent": "sdb"},
          2: {"number": 2, "start": 2099200, "size": 65009664, "parent": "sdb"}}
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
        ("the names swapped", lambda t, k: (t["partitions"][0].update(name="root"), t["partitions"][1].update(name="EFI-SYSTEM")))):
    t2, k2 = copy.deepcopy(table), copy.deepcopy(kernel)
    mut(t2, k2)
    ok, why = ri.check_new_table(plan, t2, k2, "sdb")
    check(f"not the partitions written: {name}", not ok, why)

# -- text from the disk -------------------------------------------------------------
check("bidi and control characters are not shown", ri.printable("disk\u202eevil\x1b[2J") == "disk?evil?[2J")

print(f"{fails} failed")
sys.exit(1 if fails else 0)
