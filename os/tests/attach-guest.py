#!/usr/bin/env python3
"""Only a parent may attach to a running program (os/files/hardening).

Run in the TEST image as a user that is not root. Prints key=value lines:

    uid      who it ran as
    other    a program attaching to another running program of the same user,
             of which it is not the parent: must be EPERM
    parent   the same program's parent attaching to it: ok, so that the
             refusal is about who asks and nothing else
    traced   a program started under a tracer: ok when it stopped for the
             tracer at its start and then ran to its end

With the argument "attach PID", it only tries to attach to PID and prints the
result.
"""
import ctypes
import errno
import os
import signal
import subprocess
import sys

PTRACE_TRACEME, PTRACE_CONT, PTRACE_ATTACH, PTRACE_DETACH = 0, 7, 16, 17
libc = ctypes.CDLL(None, use_errno=True)
libc.ptrace.argtypes = [ctypes.c_long, ctypes.c_int, ctypes.c_void_p, ctypes.c_void_p]
libc.ptrace.restype = ctypes.c_long


def ptrace(request, pid=0):
    ctypes.set_errno(0)
    if libc.ptrace(request, pid, None, None) == -1:
        return errno.errorcode.get(ctypes.get_errno(), str(ctypes.get_errno()))
    return "ok"


def attach(pid):
    """Attach to pid and let it go again."""
    result = ptrace(PTRACE_ATTACH, pid)
    if result == "ok":
        os.waitpid(pid, 0)
        result = ptrace(PTRACE_DETACH, pid)
    return result


def traced():
    """Start a program with this one as its tracer."""
    pid = os.fork()
    if pid == 0:
        if ptrace(PTRACE_TRACEME) == "ok":
            os.execv("/usr/bin/true", ["true"])
        os._exit(1)
    _, status = os.waitpid(pid, 0)
    if not (os.WIFSTOPPED(status) and os.WSTOPSIG(status) == signal.SIGTRAP):
        return f"no stop at its start (status {status})"
    result = ptrace(PTRACE_CONT, pid)
    if result != "ok":
        os.kill(pid, signal.SIGKILL)
        return result
    _, status = os.waitpid(pid, 0)
    return "ok" if os.WIFEXITED(status) and os.WEXITSTATUS(status) == 0 else f"status {status}"


if sys.argv[1:2] == ["attach"]:
    print(attach(int(sys.argv[2])))
    sys.exit(0)

print(f"uid={os.getuid()}")
target = subprocess.Popen(["/usr/bin/sleep", "60"])
try:
    other = subprocess.run([sys.executable, "-I", os.path.abspath(__file__), "attach", str(target.pid)],
                           capture_output=True, text=True, timeout=30)
    print(f"other={other.stdout.strip() or other.stderr.strip()[-200:]}")
    print(f"parent={attach(target.pid)}")
finally:
    target.kill()
    target.wait()
print(f"traced={traced()}")
