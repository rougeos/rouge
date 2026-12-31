#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""The program itself, while another call has the volume: it waits 15 s and ends without an answer.

It answers the unit rouge-disks.service alone, so this runs as one, as root, and only where the
real one is not (.github/workflows/accounts-root.yml):

    sudo systemd-run --wait --pipe --collect --unit=rouge-disks.service python3 -I <this file> <the program>
"""

import fcntl
import os
import signal
import socket
import subprocess
import sys
import time

DISK = 2**63  # No disk has this number.
LOCKS = "/run/rouge-disk-views"
SOCKET = f"{LOCKS}/test"
USER = 1  # A system's user without any right, as a service has one. (65534 is nobody at all.)
ASKS = """
import socket, sys
call = socket.socket(socket.AF_UNIX)
call.connect(sys.argv[1])
call.sendall(sys.argv[2].encode())
call.shutdown(socket.SHUT_WR)
sys.stdout.buffer.write(call.makefile("rb").read())
"""


def ask(program, partition):
    """The answer, how the program ended, and after how many seconds."""
    line = f"take-away {DISK} {partition} 7\n"
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(SOCKET)
        os.chmod(SOCKET, 0o666)
        listener.listen()
        listener.settimeout(10)
        asker = subprocess.Popen([sys.executable, "-I", "-c", ASKS, SOCKET, line], user=USER, group=USER, extra_groups=[], stdout=subprocess.PIPE)
        call, _ = listener.accept()
    os.unlink(SOCKET)
    began = time.monotonic()
    with call:
        end = subprocess.run([program], stdin=call, timeout=60).returncode
        seconds = time.monotonic() - began
    return asker.communicate(timeout=5)[0], end, seconds


def main():
    program = sys.argv[1]
    for folder in (LOCKS, "/run/media"):
        os.makedirs(folder, exist_ok=True)
    files = [f"{LOCKS}/{DISK}-p{partition}" for partition in (1, 2)]
    try:
        with open(files[0], "w") as held, open(files[1], "w"):
            fcntl.flock(held, fcntl.LOCK_EX)
            answer, end, seconds = ask(program, 2)
            print(f"another volume: {answer} {end} after {seconds:.1f} s")
            assert (answer, end) == (b"done\n", 0) and seconds < 5
            answer, end, seconds = ask(program, 1)
            print(f"the volume that is held: {answer} {end} after {seconds:.1f} s")
            assert (answer, end) == (b"", -signal.SIGALRM) and 14 < seconds < 18
        answer, end, seconds = ask(program, 1)
        print(f"the same one, let go: {answer} {end} after {seconds:.1f} s")
        assert (answer, end) == (b"done\n", 0) and seconds < 5
    finally:
        for file in files:
            os.unlink(file)


if __name__ == "__main__":
    main()
