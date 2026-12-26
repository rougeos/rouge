"""What a program asks the kernel about files, for the checks: each call seen before it is made, and
the ones about some paths never answered, as by a file system that hangs.

    calls = Calls(holds=lambda path: path.endswith("/stuck.desktop"))
    process = subprocess.Popen(…, preexec_fn=calls.watch_me)
    calls.seen      # [(the call, the path, its flags), …]

The kernel stops the program at each of these calls and asks here (a filter of the program's own
calls, `seccomp(2)`, "SECCOMP_RET_USER_NOTIF"). It needs no right that a user has not, and changes
nothing in the program. A call that is held ends when the program does.
"""
import ctypes, fcntl, os, platform, select, socket, struct, threading

# The machine's number for its kind, the call that sets the filter, and the calls that name a file,
# each with which of its arguments is the path. An open's flags are the argument after it.
# x86_64 has the older calls too, which take no folder: `open`, by which the helper's own library
# (rustix) opens a file there, `stat` and `lstat` (T937: without them nothing was held or seen).
KIND, SECCOMP, CALLS = {
    "x86_64": (0xC000003E, 317, {2: ("open", 0), 4: ("stat", 0), 6: ("stat", 0),
                                 257: ("open", 1), 262: ("stat", 1), 332: ("stat", 1), 254: ("watch", 1)}),
    "aarch64": (0xC00000B7, 277, {56: ("open", 1), 79: ("stat", 1), 291: ("stat", 1), 27: ("watch", 1)}),
}[platform.machine()]
RECEIVE, SEND = 0xC0502100, 0xC0182101
ALLOW, ASK = 0x7FFF0000, 0x7FC00000
O_PATH = 0o10000000
libc = ctypes.CDLL(None, use_errno=True)


class Program(ctypes.Structure):
    _fields_ = [("length", ctypes.c_ushort), ("filter", ctypes.c_char_p)]


def the_filter():
    """Asks for the calls of CALLS, and allows the rest."""
    one = lambda code, yes, no, value: struct.pack("=HBBI", code, yes, no, value)
    numbers = list(CALLS)
    lines = [one(0x20, 0, 0, 4), one(0x15, 0, len(numbers) + 1, KIND), one(0x20, 0, 0, 0)]
    lines += [one(0x15, len(numbers) - i, 0, number) for i, number in enumerate(numbers)]
    return b"".join([*lines, one(0x06, 0, 0, ALLOW), one(0x06, 0, 0, ASK)])


class Calls:
    def __init__(self, holds=lambda path: False):
        self.holds, self.seen, self.held = holds, [], []
        self.ours, self.theirs = socket.socketpair()
        self.code = the_filter()
        self.program = Program(len(self.code) // 8, self.code)
        threading.Thread(target=self.answer, daemon=True).start()

    def watch_me(self):
        """In the new process, before its program: sets the filter and hands its other end over."""
        if libc.prctl(38, 1, 0, 0, 0):
            raise OSError(ctypes.get_errno(), "prctl")
        listener = libc.syscall(SECCOMP, 1, 8, ctypes.byref(self.program))
        if listener < 0:
            raise OSError(ctypes.get_errno(), "seccomp")
        socket.send_fds(self.theirs, [b"."], [listener])
        os.close(listener)

    def answer(self):
        _, fds, _, _ = socket.recv_fds(self.ours, 1, 1)
        if not fds:
            return
        events = select.poll()
        events.register(fds[0], select.POLLIN)
        while True:
            if not events.poll()[0][1] & select.POLLIN:
                return  # the program has ended
            call = bytearray(80)
            try:
                fcntl.ioctl(fds[0], RECEIVE, call)
            except OSError:
                continue  # its thread ended meanwhile
            ident, pid, _, number, _, _, *arguments = struct.unpack_from("=QIIiIQQQQ", call)
            name, at = CALLS[number]
            path = self.real(pid, self.text(pid, arguments[at]))
            self.seen.append((name, path, arguments[at + 1]))
            if self.holds(path):
                self.held.append(path)
                continue
            try:
                fcntl.ioctl(fds[0], SEND, struct.pack("=QqiI", ident, 0, 0, 1))
            except OSError:
                pass  # the same

    def text(self, pid, at):
        """The text at an address of the program; none where there is no memory: Rust's library tries
        `statx` with no path at all, to learn whether the kernel has it."""
        out = b""
        try:
            with open(f"/proc/{pid}/mem", "rb", buffering=0) as memory:
                memory.seek(at)
                while b"\0" not in out and len(out) < 4096:
                    more = memory.read(min(256, 4096 - (at + len(out)) % 4096))
                    if not more:
                        break
                    out += more
        except OSError:
            pass
        return out.split(b"\0")[0].decode("utf-8", "surrogateescape")

    def real(self, pid, path):
        """What a path by a descriptor is."""
        if not path.startswith("/proc/self/fd/"):
            return path
        try:
            return os.readlink(f"/proc/{pid}/fd/{path.rsplit('/', 1)[1]}")
        except OSError:
            return path

    def opened(self):
        """What was opened, and not only named (O_PATH)."""
        return [path for call, path, flags in self.seen if call == "open" and not flags & O_PATH]
