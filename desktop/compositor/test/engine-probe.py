#!/usr/bin/python3 -I
"""What fcitx5 could do, tried from its own place (T1922, piece 2; test/engine-limits-check.py). The compositor
starts it as bubblewrap; it starts bubblewrap with the very arguments that it got, and itself in fcitx5's
place. In there it tries each thing once and writes a line for each, to the file `tried` beside it."""
import ctypes
import errno
import json
import mmap
import os
import platform
import resource
import socket
import sys
import threading
import time

libc = ctypes.CDLL(None, use_errno=True)
OURS = "/probe"
# The calls of engine_limits.rs, `REFUSED`: on aarch64 and on x86_64.
CALLS = {"ptrace": (117, 101), "process_vm_readv": (270, 310), "process_vm_writev": (271, 311), "add_key": (217, 248), "request_key": (218, 249),
         "keyctl": (219, 250), "io_uring_setup": (425, 425), "bpf": (280, 321), "perf_event_open": (241, 298), "userfaultfd": (282, 323), "fanotify_init": (262, 300),
         "memfd_create": (279, 319), "shmget": (194, 29), "msgget": (186, 68), "semget": (190, 64), "clone3": (435, 435)}


def says(what, seen):
    print(json.dumps([what, seen]), flush=True)


def tries(what, does):
    try:
        got = does()
        says(what, "done" if got is None else got)
    except OSError as e:
        says(what, errno.errorcode.get(e.errno, str(e)))


def call(number, *args):
    ctypes.set_errno(0)
    if libc.syscall(ctypes.c_long(number), *(ctypes.c_long(a) for a in args)) == -1:
        raise OSError(ctypes.get_errno(), "")


def writes(path, size=1):
    def does():
        with open(path, "wb", 0) as f:
            for _ in range(size):
                f.write(bytes(1 << 16) if size > 1 else b"x")
    return does


def fills():
    n = 0
    with open("/room/full", "wb", 0) as f:
        try:
            while n < 1 << 30:
                n += f.write(bytes(1 << 16))
        except OSError as e:
            return [errno.errorcode[e.errno], n]
        finally:
            os.unlink("/room/full")
    return ["done", n]


def lengthens():
    with open("/words/fcitx5/long", "wb") as f:
        try:
            os.ftruncate(f.fileno(), (64 << 20) + 1)
        finally:
            os.unlink("/words/fcitx5/long")


def hears(done):
    end = time.monotonic() + 2
    while not done and time.monotonic() < end:
        time.sleep(0.001)
    return len(done)


def starts():
    if os.fork() == 0:
        os._exit(0)
    os.wait()


def to_socket(address):
    def does():
        with socket.socket(socket.AF_UNIX) as s:
            s.connect(address)
    return does


def inside(outer, secret):
    says("the root", sorted(os.listdir("/")))
    says("its number", os.getpid())
    says("environment", sorted(k for k in os.environ if k != "LC_CTYPE"))
    for path in ("/new", "/usr/new", "/settings/fcitx5/new", "/settings/fcitx5/config", "/words/new", "/words/fcitx5/new", "/room/new"):
        tries("write " + path, writes(path))
    tries("fill /room", fills)
    tries("a long file", lengthens)
    tries("much memory", lambda: mmap.mmap(-1, 260 << 20).close())
    tries("the person's file", lambda: open(secret).close())
    tries("another process", lambda: os.kill(outer, 0))
    tries("a socket by a name with no file", to_socket("\0rouge-engine-limits"))
    for name, family in (("AF_UNIX", 1), ("AF_INET", 2), ("AF_INET6", 10), ("AF_NETLINK", 16), ("AF_PACKET", 17), ("AF_VSOCK", 40)):
        tries("socket " + name, lambda: call(198 if platform.machine() == "aarch64" else 41, family, 3 if family in (16, 17) else 1, 0))
    for name, numbers in CALLS.items():
        # (-1 asks for nothing in any of them. ptrace's 0 is "trace me", and the next signal would stop it.)
        tries("call " + name, lambda: call(numbers[platform.machine() != "aarch64"], -1, 0, 0, 0, 0, 0))
    tries("a user namespace", lambda: call(97 if platform.machine() == "aarch64" else 272, 0x10000000))
    tries("a process of its own", starts)
    done = []
    threading.Thread(target=done.append, args=(1,)).start()
    says("a thread", hears(done))
    capabilities = (ctypes.c_uint32 * 6)()
    libc.capget((ctypes.c_uint32 * 2)(0x20080522, 0), capabilities)
    says("capabilities", sum(capabilities))
    says("new privileges", libc.prctl(39, 0, 0, 0, 0))
    says("core", resource.getrlimit(resource.RLIMIT_CORE)[1])
    says("end", True)


if len(sys.argv) > 1 and sys.argv[1] == "inside":
    inside(int(sys.argv[2]), sys.argv[3])
else:
    here, args = os.path.dirname(os.path.abspath(sys.argv[0])), sys.argv[1:]
    with open(f"{here}/plan") as f:
        plan = json.load(f)
    at = args.index("--")
    args = [a for a in args[:at] if a not in plan["without"]] + ["--", "/usr/bin/python3", "-I", OURS, "inside", str(plan["outer"]), plan["secret"]]
    for one in plan["without_pairs"]:
        i = args.index(one)
        del args[i:i + 2]
    at = args.index("--remount-ro") if "--remount-ro" in args else args.index("--")
    args[at:at] = ["--ro-bind", os.path.abspath(sys.argv[0]), OURS]
    os.dup2(os.open(f"{here}/tried", os.O_WRONLY | os.O_CREAT | os.O_APPEND), 1)
    os.dup2(1, 2)
    os.execv("/usr/bin/bwrap", ["bwrap", *args])
