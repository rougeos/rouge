#!/usr/bin/env python3
"""The power cut at every point of the step that marks a start good (task
T2433). Needs root, the nbd module and mkfs.vfat:

  sudo python3 -B os/tests/entry-cuts.py

A vfat file system stands on a network block device of this script's own,
which writes down every sector it is given and every flush. The step runs, and
then each state a drive could hold after a cut is made and mounted: every
prefix of the sectors, and, within what was written between two flushes, every
subset (a drive's cache writes in any order). A state is whole when the entry
is there under the old name or the new, with all of its text, and no entry is
empty. `theirs` is systemd-bless-boot 261's order (rename, fsync of the folder,
syncfs: src/bless-boot/bless-boot.c), `ours` is `rouge-update boot good`.
`entry-cuts.py ours` runs one of the two. It exits 1 where a state of `ours`
has an empty entry. The states with neither name are printed and do not fail
it: a FAT rename whose two names lie in different sectors can be cut between
them (test G8 is what a computer does then). A test by hand: it tests a file
system's driver, which does not change with each build. About 4 minutes."""
import ctypes
import fcntl
import importlib.machinery
import importlib.util
import itertools
import os
import socket
import struct
import subprocess
import sys
import tempfile
import threading

HERE = os.path.dirname(os.path.abspath(__file__))
loader = importlib.machinery.SourceFileLoader("ru", os.path.join(HERE, "..", "files", "update", "rouge-update"))
ru = importlib.util.module_from_spec(importlib.util.spec_from_loader("ru", loader))
sys.path.insert(0, os.path.join(HERE, "..", "files", "update"))
loader.exec_module(ru)

SIZE = 40 << 20
SECTOR = 512
OLD, NEW = "bootc_rouge-unversioned-1+2-1.conf", "bootc_rouge-unversioned-1.conf"
TEXT = ("title Rouge\nversion 1\nsort-key bootc-rouge-0\nuki /EFI/Linux/bootc/bootc_composefs-" + "a" * 128 + ".efi\n").encode()
libc = ctypes.CDLL(None, use_errno=True)


def serve(sock, image, log):
    def take(n):
        data = b""
        while len(data) < n:
            piece = sock.recv(n - len(data))
            if not piece:
                raise EOFError
            data += piece
        return data

    with contextlib_suppress():
        while True:
            _, _, kind, cookie, at, length = struct.unpack(">IHHQQI", take(28))
            data = b""
            if kind == 1:
                got = take(length)
                image[at:at + length] = got
                log.extend((at + i, got[i:i + SECTOR]) for i in range(0, length, SECTOR))
            elif kind == 0:
                data = bytes(image[at:at + length])
            elif kind == 3:
                log.append(None)
            elif kind == 2:
                return
            sock.sendall(struct.pack(">IIQ", 0x67446698, 0, cookie) + data)


class contextlib_suppress:
    def __enter__(self):
        pass

    def __exit__(self, kind, value, trace):
        return kind in (EOFError, OSError)


def free_device():
    """The first network block device that nobody uses."""
    for i in range(16):
        if os.path.exists(f"/dev/nbd{i}") and not os.path.exists(f"/sys/block/nbd{i}/pid"):
            return f"/dev/nbd{i}"
    raise SystemExit("no free network block device: modprobe nbd")


def disk(image, log):
    """(the device over `image`, what detaches it)."""
    ours, theirs = socket.socketpair()
    device = free_device()
    fd = os.open(device, os.O_RDWR)
    for request, value in ((0xab01, SECTOR), (0xab07, SIZE // SECTOR), (0xab0a, 1 | 4), (0xab00, theirs.fileno())):
        fcntl.ioctl(fd, request, value)
    threads = [threading.Thread(target=serve, args=(ours, image, log), daemon=True),
               threading.Thread(target=lambda: fcntl.ioctl(fd, 0xab03), daemon=True)]
    for t in threads:
        t.start()

    def detach():
        fcntl.ioctl(fd, 0xab08)
        threads[1].join(5)
        fcntl.ioctl(fd, 0xab04)
        os.close(fd)
        ours.close()
        theirs.close()

    return device, detach


def run(*command):
    subprocess.run(command, check=True, stdout=subprocess.DEVNULL)


def theirs(esp, vars_):
    folder = os.path.join(esp, "loader", "entries")
    fd = os.open(folder, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.rename(os.path.join(folder, OLD), os.path.join(folder, NEW))
        os.fsync(fd)
        if libc.syncfs(fd):
            raise OSError(ctypes.get_errno(), "syncfs")
    finally:
        os.close(fd)


def ours(esp, vars_):
    ru.boot_good(vars_, esp)


def whole(disk_file, point):
    run("mount", "-t", "vfat", "-o", "ro,loop", disk_file, point)
    try:
        folder = os.path.join(point, "loader", "entries")
        texts = {}
        for n in os.listdir(folder):
            if n.startswith("bootc_"):
                with open(os.path.join(folder, n), "rb") as f:
                    texts[n] = f.read()
    except OSError:
        return "unreadable"
    finally:
        run("umount", point)
    if not texts:
        return "no entry"
    if any(t != TEXT for t in texts.values()):
        return "empty or torn entry"
    return None


def states(log):
    """Every state a cut can leave, once: ({offset: sector} written by then,
    whether it is reached with the sectors written in the order given)."""
    seen, done = set(), {}
    epochs = [list(g) for is_flush, g in itertools.groupby(log, key=lambda w: w is None) if not is_flush]
    for epoch in epochs:
        # The prefixes first, so that a state both ways reach counts as one.
        chosen = [tuple(range(n)) for n in range(len(epoch) + 1)]
        if len(epoch) <= 8:
            chosen += [c for n in range(len(epoch)) for c in itertools.combinations(range(len(epoch)), n)
                       if c != tuple(range(n))]
        for c in chosen:
            state = dict(done)
            state.update(epoch[i] for i in c)
            key = tuple(sorted(state.items()))
            if key not in seen:
                seen.add(key)
                yield state, c == tuple(range(len(c)))
        done.update(epoch)


def trial(step, fillers, work):
    point = os.path.join(work, "esp")
    os.makedirs(point, exist_ok=True)
    plain = os.path.join(work, "plain")
    with open(plain, "wb") as f:
        f.truncate(SIZE)
    run("mkfs.vfat", "-F", "32", "-s", "1", plain)
    with open(plain, "rb") as f:
        image = bytearray(f.read())
    log = []
    device, detach = disk(image, log)
    try:
        run("mount", "-t", "vfat", device, point)
        try:
            folder = os.path.join(point, "loader", "entries")
            os.makedirs(folder)
            for i in range(fillers):
                with open(os.path.join(folder, f"f{i}.txt"), "w"):
                    pass
            with open(os.path.join(folder, OLD), "wb") as f:
                f.write(TEXT)
            os.sync()
            vars_ = os.path.join(work, "vars")
            os.makedirs(vars_, exist_ok=True)
            with open(os.path.join(vars_, f"LoaderBootCountPath-{ru.LOADER_GUID}"), "wb") as f:
                f.write(b"\x07\0\0\0" + f"\\loader\\entries\\{OLD}\0".encode("utf-16-le"))
            base = bytes(image)
            log.clear()
            step(point, vars_)
            written = list(log)
            print(f"  {step.__name__}, {fillers} before it: {len(written) - written.count(None)} sectors, "
                  f"{written.count(None)} flushes", flush=True)
        finally:
            run("umount", point)
    finally:
        detach()
    count, bad = 0, {}
    disk_file = os.path.join(work, "state")
    with open(disk_file, "wb") as f:
        f.write(base)
    for state, ordered in states(written):
        count += 1
        with open(disk_file, "r+b") as f:
            for at, data in state.items():
                f.seek(at)
                f.write(data)
        why = whole(disk_file, point)
        if why:
            why += "" if ordered else " (only with the sectors reordered)"
            bad[why] = bad.get(why, 0) + 1
        with open(disk_file, "r+b") as f:
            for at, data in state.items():
                f.seek(at)
                f.write(base[at:at + len(data)])
    return count, bad


def main():
    result = {}
    wanted = sys.argv[1:] or ["theirs", "ours"]
    with tempfile.TemporaryDirectory() as work:
        for name, step in (("theirs", theirs), ("ours", ours)):
            if name not in wanted:
                continue
            cuts, bad = 0, {}
            # The fillers move the two names across the folder's sectors.
            for fillers in range(0, 16):
                n, b = trial(step, fillers, work)
                cuts += n
                for why, many in b.items():
                    bad[why] = bad.get(why, 0) + many
            result[name] = bad
            print(f"{name}: {cuts} states after a cut, not whole: {bad or 'none'}", flush=True)
    if "theirs" in result and not any("empty" in why for why in result["theirs"]):
        print("FAIL: systemd's order was never caught: this test shows nothing")
        sys.exit(1)
    for name, bad in result.items():
        print(f"{name}: states with neither name: {sum(n for why, n in bad.items() if 'no entry' in why)}")
    sys.exit(1 if any("empty" in why or why.startswith("unreadable") for why in result.get("ours", ())) else 0)


if __name__ == "__main__":
    main()
