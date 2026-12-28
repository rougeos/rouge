"""A session bus of a check's own, and programs on it: calls, what each is answered, and the signals
that reach one. The container has no bus library for Python, so the messages are written here, by the
types of their signature: numbers, texts, arrays, structures, tables and variants (a variant to send is
a pair, its signature and its value; one that was read is its value).

    with session_bus(work) as address:
        a = Program(address)
        a.call("org.example.App", "/org/example/App", "org.example.App", "Say", "sa{sv}", ("hello", {"loud": ("b", True)}))
        a.signals       # what reached it: a dict each, `sender`, `path`, `member`, `args`
"""
import contextlib, os, socket, struct, subprocess, threading, time

CALL, RETURN, ERROR, SIGNAL = 1, 2, 3, 4
PATH, INTERFACE, MEMBER, ERROR_NAME, REPLY_SERIAL, DESTINATION, SENDER, SIGNATURE = range(1, 9)
BUS = "org.freedesktop.DBus"
NUMBERS = {"y": "B", "n": "h", "q": "H", "i": "i", "u": "I", "x": "q", "t": "Q", "d": "d"}


class Refused(Exception):
    """An answer that is an error: its name, and what it says."""

    def __init__(self, name, text):
        super().__init__(f"{name}: {text}")
        self.name = name


def first_type(sig):
    """The first whole type of a signature, and the rest."""
    if sig[0] == "a":
        first, rest = first_type(sig[1:])
        return "a" + first, rest
    if sig[0] not in "({":
        return sig[0], sig[1:]
    depth = 0
    for i, c in enumerate(sig):
        depth += (c in "({") - (c in ")}")
        if depth == 0:
            return sig[:i + 1], sig[i + 1:]
    raise ValueError(sig)


def types(sig):
    while sig:
        first, sig = first_type(sig)
        yield first


def step(sig):
    """What the type begins at a multiple of."""
    return {"y": 1, "g": 1, "v": 1, "n": 2, "q": 2, "x": 8, "t": 8, "d": 8, "(": 8, "{": 8}.get(sig[0], 4)


def write(out, sig, value):
    out += b"\0" * (-len(out) % step(sig))
    kind = sig[0]
    if kind in NUMBERS:
        out += struct.pack("<" + NUMBERS[kind], value)
    elif kind == "b":
        out += struct.pack("<I", bool(value))
    elif kind in "so":
        out += struct.pack("<I", len(value.encode())) + value.encode() + b"\0"
    elif kind == "g":
        out += bytes([len(value)]) + value.encode() + b"\0"
    elif kind == "v":
        write(out, "g", value[0])
        write(out, *value)
    elif kind == "a":
        of = sig[1:]
        at = len(out)
        out += b"\0" * 4
        out += b"\0" * (-len(out) % step(of))
        start = len(out)
        for item in value.items() if of[0] == "{" else value:
            write(out, of, item)
        out[at:at + 4] = struct.pack("<I", len(out) - start)
    else:
        for part, item in zip(types(sig[1:-1]), value, strict=True):
            write(out, part, item)


def read(data, at, sig):
    """The value at a place, and the place after it."""
    at += -at % step(sig)
    kind = sig[0]
    if kind in NUMBERS:
        return struct.unpack_from("<" + NUMBERS[kind], data, at)[0], at + struct.calcsize(NUMBERS[kind])
    if kind == "b":
        return bool(struct.unpack_from("<I", data, at)[0]), at + 4
    if kind in "so":
        n = struct.unpack_from("<I", data, at)[0]
        return data[at + 4:at + 4 + n].decode(), at + 5 + n
    if kind == "g":
        return data[at + 1:at + 1 + data[at]].decode(), at + 2 + data[at]
    if kind == "v":
        of, at = read(data, at, "g")
        return read(data, at, of)
    if kind == "a":
        n, of = struct.unpack_from("<I", data, at)[0], sig[1:]
        at += 4
        at += -at % step(of)
        end, items = at + n, []
        while at < end:
            item, at = read(data, at, of)
            items.append(item)
        return (dict(items) if of[0] == "{" else items), at
    items = []
    for part in types(sig[1:-1]):
        item, at = read(data, at, part)
        items.append(item)
    return tuple(items), at


def body(sig, args):
    out = bytearray()
    for part, value in zip(types(sig), args, strict=True):
        write(out, part, value)
    return bytes(out)


class Program:
    """A connection of its own. Its calls come to `answers` (a function of the call, a dict), or are refused."""

    def __init__(self, address, answers=None):
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(address.split("path=", 1)[1].split(",")[0])
        self.sock.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
        self.sock.recv(256)
        self.sock.sendall(b"BEGIN\r\n")
        self.serial, self.replies, self.signals, self.answers = 0, {}, [], answers
        self.lock, self.came = threading.Lock(), threading.Condition()
        self.is_closed = False
        threading.Thread(target=self.listen, daemon=True).start()
        self.name = self.ask("Hello")[0]

    def send(self, kind, fields, sig="", args=(), flags=0):
        data = body(sig, args)
        fields = [(code, (of, value)) for code, of, value in fields + ([(SIGNATURE, "g", sig)] if sig else [])]
        with self.lock:
            self.serial += 1
            out = bytearray(b"l" + bytes([kind, flags, 1]))
            write(out, "u", len(data))
            write(out, "u", self.serial)
            write(out, "a(yv)", fields)
            out += b"\0" * (-len(out) % 8)
            self.sock.sendall(bytes(out) + data)
            return self.serial

    def call(self, to, path, interface, member, sig="", args=(), timeout=5.0):
        """What it is answered, a list. Raises Refused, or TimeoutError with no answer."""
        serial = self.send(CALL, [(PATH, "o", path), (INTERFACE, "s", interface), (MEMBER, "s", member), (DESTINATION, "s", to)], sig, args)
        with self.came:
            if not self.came.wait_for(lambda: serial in self.replies or self.is_closed, timeout) or serial not in self.replies:
                raise TimeoutError(f"no answer to {member}")
            kind, fields, args = self.replies.pop(serial)
        if kind == ERROR:
            raise Refused(fields[ERROR_NAME], args[0] if args else "")
        return args

    def ask(self, member, sig="", args=()):
        """Of the bus itself."""
        return self.call(BUS, "/org/freedesktop/DBus", BUS, member, sig, args)

    def take(self, name):
        """The name is this one's: whether it is now."""
        return self.ask("RequestName", "su", (name, 4))[0] == 1

    def hear_all(self):
        """Every signal that is sent to everyone comes here, whoever sends it."""
        self.ask("AddMatch", "s", ("type='signal'",))

    def emit(self, path, interface, member, sig="", args=(), to=None):
        fields = [(PATH, "o", path), (INTERFACE, "s", interface), (MEMBER, "s", member)]
        self.send(SIGNAL, fields + ([(DESTINATION, "s", to)] if to else []), sig, args)

    def listen(self):
        data = b""
        while True:
            try:
                more = self.sock.recv(1 << 20)
            except OSError:
                more = b""
            if not more:
                break
            data += more
            # (What the bus said before the messages began.)
            if data.startswith(b"OK") or data.startswith(b"ERROR"):
                data = data.partition(b"\r\n")[2]
            while len(data) >= 16:
                size, _, head = struct.unpack_from("<III", data, 4)
                start = 16 + head + (-head % 8)
                if len(data) < start + size:
                    break
                whole, data = data[:start + size], data[start + size:]
                self.hear(whole, start)
        with self.came:
            self.is_closed = True
            self.came.notify_all()

    def hear(self, whole, start):
        kind, serial = whole[1], struct.unpack_from("<I", whole, 8)[0]
        fields, at, args = dict(read(whole, 12, "a(yv)")[0]), 0, []
        for part in types(fields.get(SIGNATURE, "")):
            value, at = read(whole[start:], at, part)
            args.append(value)
        if kind in (RETURN, ERROR):
            with self.came:
                self.replies[fields[REPLY_SERIAL]] = (kind, fields, args)
                self.came.notify_all()
            return
        said = {"at": time.monotonic(), "sender": fields.get(SENDER), "path": fields.get(PATH), "interface": fields.get(INTERFACE),
                "member": fields.get(MEMBER), "args": args}
        if kind == SIGNAL:
            self.signals.append(said)
            return
        to = [(REPLY_SERIAL, "u", serial), (DESTINATION, "s", fields[SENDER])]
        answer = self.answers(said) if self.answers else None
        if answer is None:
            self.send(ERROR, to + [(ERROR_NAME, "s", BUS + ".Error.UnknownMethod")], "s", ("no such method here",))
        else:
            self.send(RETURN, to, *answer)

    def close(self):
        with contextlib.suppress(OSError):
            self.sock.shutdown(socket.SHUT_RDWR)
        self.sock.close()


@contextlib.contextmanager
def session_bus(work, name="session.bus"):
    """A bus for as long as the block runs: its address."""
    address = f"unix:path={os.path.join(work, name)}"
    bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address=1", "--address=" + address], stdout=subprocess.PIPE, text=True)
    try:
        bus.stdout.readline()
        yield address
    finally:
        bus.terminate()
        bus.wait(10)
