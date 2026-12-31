#!/usr/bin/env python3
"""The one switch of the translator for 32-bit programs, at work (integrity test
G40, task T2408; os/translate-32/README.md). Run as root in the TEST image.

The 32-bit program is a few instructions written here, run under a filter that
ends whoever makes a 32-bit request, as the sandboxes' filters do. Prints one
line `name value` for each fact, which the test judges."""
import ctypes
import os
import signal
import struct
import subprocess

FOLDER = "/run/translate-32-test"
PROGRAM = f"{FOLDER}/program"
KERNEL = "/proc/sys/fs/binfmt_misc"
ENTRY = f"{KERNEL}/rouge-translate-32"
UNIT = "rouge-translate-32.service"
# The folder of the file by which the unit knows a test image.
MARK = "/usr/libexec/rouge-test/dev"


def program():
    """A static 32-bit program: writes "ran32" and ends with 7."""
    base, headers = 0x08048000, 52 + 2 * 32
    say = b"ran32\n"
    code = lambda at: (b"\xb8" + struct.pack("<I", 4) + b"\xbb" + struct.pack("<I", 1) +     # write(1,
                       b"\xb9" + struct.pack("<I", at) + b"\xba" + struct.pack("<I", len(say)) +  # text, 6)
                       b"\xcd\x80" +
                       b"\xb8" + struct.pack("<I", 1) + b"\xbb" + struct.pack("<I", 7) + b"\xcd\x80")  # exit(7)
    start = base + headers
    text = code(start + len(code(0)))
    size = headers + len(text) + len(say)
    header = (b"\x7fELF\x01\x01\x01" + bytes(9) +
              struct.pack("<HHIIIIIHHHHHH", 2, 3, 1, start, 52, 0, 0, 52, 32, 2, 0, 0, 0))
    load = struct.pack("<IIIIIIII", 1, 0, base, base, size, size, 5, 0x1000)
    stack = struct.pack("<IIIIIIII", 0x6474E551, 0, 0, 0, 0, 0, 6, 16)
    return header + load + stack + text + say


def no_32_bit():
    """In the child, before the program: the process is ended at its first
    32-bit request (seccomp, the whole process)."""
    class Line(ctypes.Structure):
        _fields_ = [("code", ctypes.c_ushort), ("jt", ctypes.c_ubyte), ("jf", ctypes.c_ubyte), ("k", ctypes.c_uint)]

    class Filter(ctypes.Structure):
        _fields_ = [("len", ctypes.c_ushort), ("lines", ctypes.POINTER(Line))]

    lines = (Line * 4)(Line(0x20, 0, 0, 4),                    # the request's kind of machine
                       Line(0x15, 1, 0, 0xC000003E),           # x86_64: let through
                       Line(0x06, 0, 0, 0x80000000),           # kill the process
                       Line(0x06, 0, 0, 0x7FFF0000))           # allow
    whole = Filter(4, lines)
    libc = ctypes.CDLL(None, use_errno=True)
    # PR_SET_NO_NEW_PRIVS, PR_SET_SECCOMP with a filter.
    if libc.prctl(38, 1, 0, 0, 0) or libc.prctl(22, 2, ctypes.byref(whole)):
        os._exit(99)


def run(filtered):
    """How the program ended and what it wrote, as one word."""
    try:
        done = subprocess.run([PROGRAM], capture_output=True, timeout=10, preexec_fn=no_32_bit if filtered else None)
    except (OSError, subprocess.SubprocessError) as e:
        return f"not-started:{type(e).__name__}"
    if done.returncode < 0:
        return f"ended-by:{signal.Signals(-done.returncode).name}"
    return f"{done.stdout.decode(errors='replace').strip() or 'nothing'}:{done.returncode}"


def entry():
    """What the kernel holds of us: the interpreter, or "none"."""
    # Looking into the folder mounts it where it was not.
    if not os.path.exists(f"{KERNEL}/status"):
        return "no-binfmt_misc"
    try:
        with open(ENTRY, encoding="utf-8") as f:
            text = f.read().split()
    except FileNotFoundError:
        return "none"
    return ",".join([text[0], text[text.index("interpreter") + 1]])


def systemctl(*what):
    done = subprocess.run(["systemctl", *what], capture_output=True, text=True, timeout=30)
    return done.returncode, done.stdout.strip()


def said(name, value):
    print(name, value, flush=True)


def main():
    os.makedirs(FOLDER, exist_ok=True)
    with open(PROGRAM, "wb") as f:
        f.write(program())
    os.chmod(PROGRAM, 0o755)
    try:
        said("unit-file", systemctl("is-enabled", UNIT)[1])
        said("unit-before", systemctl("is-active", UNIT)[1])
        said("entry-before", entry())
        # The control: the program is a good one, which the kernel alone runs.
        said("kernel-alone", run(False))
        said("off-before", run(True))
        said("start", systemctl("start", UNIT)[0])
        said("entry-on", entry())
        said("on", run(True))
        said("stop", systemctl("stop", UNIT)[0])
        said("entry-after", entry())
        said("off-after", run(True))
        # As on an image without the test image's file.
        subprocess.run(["mount", "-t", "tmpfs", "none", MARK], check=True)
        try:
            said("product-start", systemctl("start", UNIT)[0])
            said("product-entry", entry())
            # The start has failed before its words are in the journal.
            subprocess.run(["journalctl", "--sync"], timeout=30, check=True)
            log = subprocess.run(["journalctl", "-u", UNIT, "-b", "-o", "cat", "--no-pager"],
                                 capture_output=True, text=True, timeout=30).stdout
            said("product-said", "yes" if "This is not a test image" in log else "no")
        finally:
            subprocess.run(["umount", MARK], check=True)
    finally:
        systemctl("stop", UNIT)
        systemctl("reset-failed", UNIT)
        os.unlink(PROGRAM)
        os.rmdir(FOLDER)


if __name__ == "__main__":
    main()
