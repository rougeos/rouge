"""In the test's machine, as root, once something has crashed (integrity.py,
`crashes`, task T1888): every crash of a person's program in this boot, with
its last journal lines (of one of ours that no test asked for, the last 200
of the process and of its unit since it started, task T2617; and where its main
thread has no stack, why), its stack as systemd-coredump made it and the build id,
or with none the file's SHA-256, of each module of ours it had mapped; and what
systemd-coredump itself said, which is why a stack or a core is missing. The cores of our programs that hold no key go to the drive given,
as a tar: the machine's data is made up, and the results are public.

    crash-guest.py DRIVE [PID_A_TEST_ASKED_TO_CRASH...]
"""
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tarfile

FRAMES, THREADS, REPORTS = 32, 40, 8
LINES = 200               # of the journal, for a crash nobody asked for
CORES_MAX = 256 << 20     # of compressed cores, in all


def text(value):
    return bytes(value).decode("utf-8", "replace") if isinstance(value, list) else value or ""


def build_id(path):
    """The GNU build id of a 64-bit little-endian ELF file, or None."""
    try:
        with open(path, "rb") as f:
            head = f.read(64)
            if head[:6] != b"\x7fELF\x02\x01":
                return None
            phoff, = struct.unpack_from("<Q", head, 32)
            size, count = struct.unpack_from("<HH", head, 54)
            for i in range(count):
                f.seek(phoff + i * size)
                kind, _, offset, _, _, length = struct.unpack("<IIQQQQ", f.read(40))
                if kind != 4:      # PT_NOTE
                    continue
                f.seek(offset)
                notes, at = f.read(length), 0
                while at + 12 <= len(notes):
                    name, desc, tag = struct.unpack_from("<III", notes, at)
                    start = at + 12 + (name + 3 & ~3)
                    if tag == 3 and notes[at + 12:at + 12 + name] == b"GNU\0":
                        return notes[start:start + desc].hex()
                    at = start + (desc + 3 & ~3)
    except (OSError, struct.error):
        pass
    return None


def identity(path):
    """What tells an ELF file from another build of it, or None for any other file."""
    try:
        with open(path, "rb") as f:
            if f.read(4) != b"\x7fELF":
                return None
            f.seek(0)
            found = build_id(path)
            return f"build id {found}" if found else f"no build id, sha256 {hashlib.file_digest(f, 'sha256').hexdigest()}"
    except OSError:
        return None


def faults(lines):
    """Of the kernel's lines, those that tell of a fault, each with the next "Code:" line after it."""
    out, told = [], False
    for line in lines:
        if re.search(r"segfault at|general protection|traps:", line):
            out.append(line[:400])
            told = True
        elif told and "Code:" in line:
            out.append(line[:400])
            told = False
    return out


def stacks(message):
    """The message without the frames past FRAMES of a thread and the threads past THREADS."""
    out, threads, frames = [], 0, 0
    for line in message.splitlines():
        if line.lstrip().startswith("Stack trace of thread"):
            threads, frames = threads + 1, 0
        elif re.match(r"\s*#\d", line):
            frames += 1
        if threads <= THREADS and frames <= FRAMES or line.lstrip().startswith("ELF object"):
            out.append(line.strip()[:240])
    return out + ([f"({threads - THREADS} more threads)"] if threads > THREADS else [])


def window(entries, start, end):
    """The last LINES of the journal's entries (as -o json gives them) from `start` to `end`, both in
    microseconds since the boot, as text."""
    out = []
    for e in entries:
        at = int(e.get("__MONOTONIC_TIMESTAMP") or 0)
        if start <= at <= end:
            who = f"{text(e.get('SYSLOG_IDENTIFIER') or e.get('_COMM'))}[{text(e.get('_PID'))}]"
            out += [f"{at / 1e6:.6f} {who}: {line[:400]}" for line in text(e.get("MESSAGE")).splitlines()]
    return out[-LINES:]


def last_lines(e):
    """What the crashed process of coredump entry `e` and its unit wrote since the process started. A program
    of the desktop writes to a pipe that the compositor reads, so its own words are its unit's lines."""
    pid = text(e.get("COREDUMP_PID"))
    match = [f"_PID={pid}"]
    unit = text(e.get("COREDUMP_USER_UNIT"))
    if unit:
        match += ["+", f"_SYSTEMD_USER_UNIT={unit}", "+", f"USER_UNIT={unit}"]
    elif unit := text(e.get("COREDUMP_UNIT")):
        match += ["+", f"_SYSTEMD_UNIT={unit}", "+", f"UNIT={unit}"]
    said = subprocess.run(["journalctl", "-b", "-q", "--all", "-o", "json", *match], capture_output=True, text=True).stdout
    # The start, in ticks since the boot, is the 22nd field of /proc/PID/stat; the name before it may hold blanks.
    fields = text(e.get("COREDUMP_PROC_STAT")).rpartition(")")[2].split()
    start = int(fields[19]) * 1_000_000 // os.sysconf("SC_CLK_TCK") if len(fields) > 19 else 0
    # systemd-coredump's entry comes after the process ended; what its end made others say is just after it.
    end = int(e.get("__MONOTONIC_TIMESTAMP") or 0) + 2_000_000
    return window(map(json.loads, said.splitlines()), start, end)


def has_stack(message, pid):
    """Whether systemd-coredump's message has a stack of the main thread with a frame that says something."""
    block = re.search(rf"^\s*Stack trace of thread {pid}:\n((?:\s*#\d.*(?:\n|$))+)", message, re.M)
    return bool(block) and any("n/a (n/a + 0x0)" not in frame for frame in block[1].splitlines())


def sizes(stream):
    """(Bytes there are, bytes its headers say there are) of the core read from `stream`, or None for what is
    no 64-bit little-endian ELF core."""
    head = stream.read(64)
    if head[:6] != b"\x7fELF\x02\x01":
        return None
    phoff, = struct.unpack_from("<Q", head, 32)
    size, count = struct.unpack_from("<HH", head, 54)
    head += stream.read(phoff + size * count - len(head))
    if len(head) < phoff + size * count:
        return None
    whole = len(head)
    for i in range(count):
        _, _, offset, _, _, length = struct.unpack_from("<IIQQQQ", head, phoff + i * size)
        whole = max(whole, offset + length)
    kept = len(head)
    while part := stream.read(1 << 20):
        kept += len(part)
    return kept, whole


def why_no_stack(e, said):
    """Why the main thread of coredump entry `e` has no stack; `said` is systemd-coredump's other lines."""
    pid, core = text(e.get("COREDUMP_PID")), text(e.get("COREDUMP_FILENAME"))
    of_it = [line for line in said if re.search(rf"\b{pid}\b", line) and "processing" not in line]
    if not os.path.isfile(core):
        return "no core of it is kept. " + (" ".join(of_it)[:300] or "systemd-coredump says no more")
    try:
        with subprocess.Popen(["zstd", "-dcq", core] if core.endswith(".zst") else ["cat", core],
                              stdout=subprocess.PIPE) as reader:
            found = sizes(reader.stdout)
    except OSError as error:
        return f"its core could not be read ({error})"
    if not found:
        return "its core could not be read"
    kept, whole = found
    if kept >= whole:
        return "its core is whole, and systemd-coredump made no stack of it"
    by = ("systemd-coredump cut it: " + " ".join(of_it)[:300] if any("truncated" in line for line in of_it)
          else "systemd-coredump names no limit, so the kernel stopped writing it, as it does when the process "
               "is killed (SIGKILL) while its core is written")
    return f"its core is cut, {kept >> 20} of {whole >> 20} MiB are kept, and the stack lies past the cut. {by}"


def ours_of(e):
    """Whether the program of coredump entry `e` is ours."""
    exe, command = text(e.get("COREDUMP_EXE")), text(e.get("COREDUMP_CMDLINE"))
    return exe.startswith(("/usr/lib/rouge/", "/usr/libexec/rouge-")) or (
        exe == "/usr/bin/node" and " /usr/lib/rouge/" in command)


def main():
    asked = set(sys.argv[2:])
    journal = subprocess.run(["journalctl", "-b", "-q", "--all", "-o", "json",
                              "MESSAGE_ID=fc2e22bc6ee647b6b90729ab34a250b1"], capture_output=True, text=True).stdout
    crashed = [e for e in map(json.loads, journal.splitlines())
               if 1000 <= int(text(e.get("COREDUMP_UID")) or 0) < 60000]
    # Those that nobody asked for first, so that the limit on reports leaves none of them out.
    crashed.sort(key=lambda e: not ours_of(e) or text(e.get("COREDUMP_PID")) in asked)
    said = subprocess.run(["journalctl", "-b", "-q", "-t", "systemd-coredump", "-o", "json"],
                          capture_output=True, text=True).stdout
    said = [text(e.get("MESSAGE")) for e in map(json.loads, said.splitlines())
            if e.get("MESSAGE_ID") != "fc2e22bc6ee647b6b90729ab34a250b1"]
    cores, size = [], 0
    for n, e in enumerate(crashed):
        pid, exe, command = (text(e.get(f"COREDUMP_{k}")) for k in ("PID", "EXE", "CMDLINE"))
        print(f"=== process {pid} ({text(e.get('COREDUMP_COMM'))}), {text(e.get('COREDUMP_SIGNAL_NAME'))}, "
              f"{text(e.get('COREDUMP_USER_UNIT'))}: {command[:240]}")
        print(*re.findall(r"^Max core file size.*$", text(e.get("COREDUMP_PROC_LIMITS")), re.M))
        # Ours, and of them those that hold no key: not the compositor, which holds the lock's password, nor the
        # secrets service. The account service and the machine area's keeper are root's, so not here at all.
        ours = ours_of(e)
        keyless = ours and exe != "/usr/libexec/rouge-compositor" and not exe.startswith("/usr/libexec/rouge-secrets/")
        if ours:
            print(f"ours: {pid}")
        core = text(e.get("COREDUMP_FILENAME"))
        if keyless and os.path.isfile(core):
            if size + os.path.getsize(core) <= CORES_MAX:
                size += os.path.getsize(core)
                cores.append((core, f"core-{pid}.zst"))
                print(f"its core is beside the results: cores/core-{pid}.zst, {os.path.getsize(core)} bytes")
            else:
                print(f"its core is left out: {os.path.getsize(core)} bytes, over the limit for all")
        if n >= REPORTS:
            continue
        # A panic's own words are here and in no stack.
        if ours and pid not in asked:
            lines = last_lines(e)
            print(f"--- the last {len(lines)} journal lines of the process and its unit since it started:")
            print(*lines, sep="\n")
            print("--- its stack:")
        else:
            last = subprocess.run(["journalctl", "-b", "-q", "-o", "cat", "-n", "8", f"_PID={pid}"],
                                  capture_output=True, text=True).stdout
            print(*[line[:240] for line in last.splitlines()], sep="\n")
        if not has_stack(text(e.get("MESSAGE")), pid):
            print(f"the main thread's stack is unreadable: {why_no_stack(e, said)}")
        print(*stacks(text(e.get("MESSAGE"))), sep="\n")
        paths = {fields[5] for fields in (line.split(None, 5) for line in text(e.get("COREDUMP_PROC_MAPS")).splitlines())
                 if len(fields) == 6}
        for path in sorted(p for p in paths if "rouge" in p or p == exe):
            found = identity(path)
            if found:
                print(f"{found} {path}")
    # The kernel names the module and the offset of a fault by itself, core or not,
    # under the number of the thread, which no line above is picked by.
    kernel = subprocess.run(["journalctl", "-b", "-k", "-q", "-o", "cat"], capture_output=True, text=True).stdout
    print("=== the kernel's lines on faults:", *faults(kernel.splitlines()), sep="\n")
    print("=== systemd-coredump's other lines:", *[line[:240] for line in said][-20:], sep="\n")
    disk = shutil.disk_usage("/var/lib/systemd/coredump")
    print(f"=== free where the cores are kept: {disk.free >> 20} of {disk.total >> 20} MiB")
    if cores:
        with tarfile.open(sys.argv[1], "w") as tar:
            for path, name in cores:
                tar.add(path, arcname=name)
        os.sync()


if __name__ == "__main__":
    main()
