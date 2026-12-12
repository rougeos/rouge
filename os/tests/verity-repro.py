#!/usr/bin/env python3
"""Smallest reproduction of fs-verity mismatches on correct data (Q109).

Creates a small filesystem in a file on a loop device, writes files with
known content, enables fs-verity on them, then reads them back cold several
times and counts:

- kernel "FILE CORRUPTED" messages (a lower bound: the kernel rate-limits
  them);
- reads that failed with EIO;
- files whose content read back differs from what was written (must be 0
  whatever happens: fs-verity never hands out unverified data).

Needs root, losetup, mkfs.btrfs or mkfs.ext4, and a kernel with fs-verity.
Standard library only; fs-verity is enabled with the FS_IOC_ENABLE_VERITY
ioctl, so the fsverity tool is not needed.

    verity-repro.py --fs btrfs [--write-opts compress-force=zstd] [--files 64]
                    [--size-mib 4] [--passes 3] [--chunk-kib 64]
                    [--read-ahead-kb N] [--workdir /var/tmp]

Prints one JSON object per pass and a summary line.

Background: in Linux 7.2 to 7.3.7, btrfs reads data into large folios,
and btrfs_verify_folio() asked fs-verity to verify the whole folio when a
read had filled only part of it. The unfilled part (zeros, or stale memory)
fails verification; the folio is not marked up to date, and the next read
succeeds. Fixed upstream by "btrfs: fix the fsverity callback where
unexpected range is verified" (commit 254e15591ee4, in 7.4-rc and 7.3.8).
Compressed extents trigger it almost always; uncompressed files trigger it
where a large folio spans two extents (--chunk-kib makes many extents).
Folios grow with the readahead window, so the loop device's read_ahead_kb
matters: at the default 128 KiB a folio never spans two 128 KiB compressed
extents (--read-ahead-kb 4096 lets folios grow past that).
"""
import argparse
import errno
import fcntl
import hashlib
import json
import os
import struct
import subprocess
import sys
import tempfile
import time

FS_IOC_ENABLE_VERITY = 0x40806685  # _IOW('f', 133, struct fsverity_enable_arg)
HASH_SHA512 = 2


def sh(*cmd, check=True):
    r = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if check and r.returncode != 0:
        raise SystemExit(f"{' '.join(cmd)}: {r.stdout}")
    return r.stdout


def kmsg_count(dev=None):
    """FILE CORRUPTED messages so far: for one device ("fs-verity (loop3, ..."),
    or for any other device when dev is given as "!loop3"."""
    out = sh("dmesg", check=False)
    lines = [l for l in out.splitlines() if "FILE CORRUPTED" in l]
    if dev is None:
        return len(lines)
    if dev.startswith("!"):
        return sum(1 for l in lines if f"({dev[1:]}," not in l)
    return sum(1 for l in lines if f"({dev}," in l)


def drop_caches():
    os.sync()
    with open("/proc/sys/vm/drop_caches", "w") as f:
        f.write("3\n")


def content(i, size):
    """Deterministic, compressible content: pseudo-random 1 KiB pieces, each
    repeated a few times, so compression has work to do."""
    out = bytearray()
    n = 0
    while len(out) < size:
        piece = hashlib.sha512(f"{i}:{n}".encode()).digest() * 16  # 1 KiB
        out += piece * (1 + n % 4)
        n += 1
    return bytes(out[:size])


def enable_verity(path):
    fd = os.open(path, os.O_RDONLY)
    try:
        arg = struct.pack("<IIIIQII" + "Q" * 11 + "Q", 1, HASH_SHA512, 4096, 0, 0, 0, 0, *([0] * 11), 0)
        arg = arg[:128].ljust(128, b"\0")
        fcntl.ioctl(fd, FS_IOC_ENABLE_VERITY, arg)
    finally:
        os.close(fd)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--fs", choices=["btrfs", "ext4"], default="btrfs")
    p.add_argument("--write-opts", default="", help="mount options while writing (e.g. compress-force=zstd)")
    p.add_argument("--files", type=int, default=64)
    p.add_argument("--size-mib", type=int, default=4)
    p.add_argument("--passes", type=int, default=3)
    p.add_argument("--chunk-kib", type=int, default=0, help="write all files in interleaved chunks with fsync between (many extents)")
    p.add_argument("--read-ahead-kb", type=int, default=None)
    p.add_argument("--workdir", default="/var/tmp")
    p.add_argument("--label", default="")
    a = p.parse_args()

    size = a.size_mib << 20
    img_mib = max(512, a.files * a.size_mib * 2 + 256)
    work = tempfile.mkdtemp(prefix="verity-repro.", dir=a.workdir)
    img = os.path.join(work, "fs.img")
    mnt = os.path.join(work, "mnt")
    os.mkdir(mnt)
    with open(img, "wb") as f:
        f.truncate(img_mib << 20)
    dev = sh("losetup", "--find", "--show", img).strip()
    try:
        if a.fs == "btrfs":
            sh("mkfs.btrfs", "-q", "-f", dev)
        else:
            sh("mkfs.ext4", "-q", "-F", "-O", "verity", dev)
        sh("mount", *(["-o", a.write_opts] if a.write_opts else []), dev, mnt)
        expected = {}
        paths = [os.path.join(mnt, f"f{i:04d}") for i in range(a.files)]
        datas = [content(i, size) for i in range(a.files)]
        if a.chunk_kib:
            # Interleaved chunks, each made durable before the next, so that
            # every file is many separate extents, as an object written
            # piecewise by bootc can be.
            step = a.chunk_kib << 10
            files = [open(p, "wb") for p in paths]
            for off in range(0, size, step):
                for f, data in zip(files, datas):
                    f.write(data[off:off + step])
                    f.flush()
                    os.fsync(f.fileno())
            for f in files:
                f.close()
        else:
            for p, data in zip(paths, datas):
                with open(p, "wb") as f:
                    f.write(data)
        for p, data in zip(paths, datas):
            enable_verity(p)
            expected[p] = hashlib.sha256(data).hexdigest()
        extents = ""
        if os.path.exists("/usr/bin/filefrag") or os.path.exists("/usr/sbin/filefrag"):
            extents = sh("filefrag", os.path.join(mnt, "f0000"), check=False).strip()
        sh("umount", mnt)
        drop_caches()
        sh("mount", "-o", "ro", dev, mnt)
        if a.read_ahead_kb is not None:
            name = os.path.basename(dev)
            with open(f"/sys/block/{name}/queue/read_ahead_kb", "w") as f:
                f.write(f"{a.read_ahead_kb}\n")
        name = os.path.basename(dev)
        total = {"corrupted_messages": 0, "other_device_messages": 0, "eio_reads": 0, "wrong_content": 0}
        for n in range(a.passes):
            drop_caches()
            before, before_other = kmsg_count(name), kmsg_count("!" + name)
            eio = wrong = 0
            for path, want in expected.items():
                h = hashlib.sha256()
                try:
                    with open(path, "rb", buffering=0) as f:
                        while True:
                            b = f.read(1 << 20)
                            if not b:
                                break
                            h.update(b)
                except OSError as e:
                    if e.errno == errno.EIO:
                        eio += 1
                        continue
                    raise
                if h.hexdigest() != want:
                    wrong += 1
            time.sleep(0.5)
            msgs = kmsg_count(name) - before
            other = kmsg_count("!" + name) - before_other
            r = {"label": a.label, "kernel": os.uname().release, "fs": a.fs, "write_opts": a.write_opts,
                 "chunk_kib": a.chunk_kib, "read_ahead_kb": a.read_ahead_kb, "files": a.files,
                 "size_mib": a.size_mib, "pass": n + 1, "corrupted_messages": msgs, "other_device_messages": other,
                 "eio_reads": eio, "wrong_content": wrong}
            print(json.dumps(r), flush=True)
            total["corrupted_messages"] += msgs
            total["other_device_messages"] += other
            total["eio_reads"] += eio
            total["wrong_content"] += wrong
        print(f"SUMMARY label={a.label or '-'} kernel={os.uname().release} fs={a.fs} "
              f"write_opts={a.write_opts or '-'} chunk_kib={a.chunk_kib} read_ahead_kb={a.read_ahead_kb} "
              f"passes={a.passes} files={a.files}x{a.size_mib}MiB "
              f"corrupted_messages={total['corrupted_messages']} other_device_messages={total['other_device_messages']} eio_reads={total['eio_reads']} "
              f"wrong_content={total['wrong_content']}", flush=True)
        if extents:
            print(f"EXTENTS {extents}", flush=True)
    finally:
        sh("umount", mnt, check=False)
        sh("losetup", "-d", dev, check=False)
        try:
            os.unlink(img)
            os.rmdir(mnt)
            os.rmdir(work)
        except OSError:
            pass
    sys.exit(1 if total["wrong_content"] else 0)


if __name__ == "__main__":
    main()
