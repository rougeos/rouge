"""What stands in for the login service in the checks of an app's line in its list (lifetime.py,
`line`; T858): `Inhibit` on a system bus of its own, answered with one end of a pipe. A line is there
for as long as the app keeps that end open, as in the real service.

The messages are marshalled by hand: the container has no bus library for Python."""
import os, select, socket, struct, subprocess, threading, time

CALL, RETURN, ERROR = 1, 2, 3
PATH, INTERFACE, MEMBER, ERROR_NAME, REPLY_SERIAL, DESTINATION, SENDER, SIGNATURE, UNIX_FDS = range(1, 10)
BUS = "org.freedesktop.DBus"


def padded(b, n):
    return b + b"\0" * (-len(b) % n)


def text(s):
    return struct.pack("<I", len(s.encode())) + s.encode() + b"\0"


def message(kind, serial, fields, body=b""):
    """One message, little-endian; `fields` are (code, signature, value)."""
    head = b""
    for code, sig, value in fields:
        head = padded(head, 8) + bytes([code, 1]) + sig.encode() + b"\0"
        if sig == "g":
            head += bytes([len(value)]) + value.encode() + b"\0"
        else:
            head = padded(head, 4) + (struct.pack("<I", value) if sig == "u" else text(value))
    return padded(b"l" + bytes([kind, 0, 1]) + struct.pack("<III", len(body), serial, len(head)) + head, 8) + body


def strings(b, at=0):
    """The strings of a body that holds nothing else."""
    out = []
    while at < len(b):
        at += -at % 4
        n = struct.unpack_from("<I", b, at)[0]
        out.append(b[at + 4:at + 4 + n].decode())
        at += 5 + n
    return out


def fields_of(b):
    """A message's header fields, by code: strings and numbers."""
    out, at = {}, 0
    while at < len(b):
        at += -at % 8
        code, sig = b[at], chr(b[at + 2])
        at += 4
        if sig == "g":
            out[code] = b[at + 1:at + 1 + b[at]].decode()
            at += 2 + b[at]
            continue
        at += -at % 4
        n = struct.unpack_from("<I", b, at)[0]
        out[code] = n if sig == "u" else b[at + 4:at + 4 + n].decode()
        at += 4 if sig == "u" else 5 + n
    return out


class Login:
    def __init__(self, work, name):
        self.address = f"unix:path={os.path.join(work, name + '.bus')}"
        self.refuses = False
        # Each call: when, its four arguments, how many lines were open as it came, and our end.
        self.calls = []
        # How many calls have come. While `answers` is clear, none is answered (nor in `calls`).
        self.came = 0
        self.answers = threading.Event()
        self.answers.set()
        self.bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address=1", "--address=" + self.address],
                                    stdout=subprocess.PIPE, text=True)
        self.bus.stdout.readline()
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(self.address.split("=", 1)[1])
        self.sock.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
        self.sock.recv(256)
        self.sock.sendall(b"NEGOTIATE_UNIX_FD\r\n")
        self.sock.recv(256)
        self.sock.sendall(b"BEGIN\r\n")
        self.buffer, self.serial = b"", 0
        self.ask_bus("Hello")
        self.ask_bus("RequestName", "su", padded(text("org.freedesktop.login1"), 4) + struct.pack("<I", 0))
        threading.Thread(target=self.serve, daemon=True).start()

    def send(self, kind, fields, body=b"", fd=None):
        self.serial += 1
        out = message(kind, self.serial, fields, body)
        if fd is None:
            self.sock.sendall(out)
        else:
            socket.send_fds(self.sock, [out], [fd])

    def ask_bus(self, member, sig="", body=b""):
        fields = [(PATH, "o", "/org/freedesktop/DBus"), (INTERFACE, "s", BUS), (MEMBER, "s", member), (DESTINATION, "s", BUS)]
        self.send(CALL, fields + ([(SIGNATURE, "g", sig)] if sig else []), body)
        while True:
            m = self.read()
            if m is None or m[0] == ERROR:
                raise RuntimeError(f"the stand-in's bus refused {member}: {m}")
            if m[0] == RETURN:
                return

    def read(self):
        """The next message: its kind, fields, serial and body. None once the bus is gone."""
        def has(n):
            while len(self.buffer) < n:
                try:
                    chunk = self.sock.recv(65536)
                except OSError:
                    return False
                if not chunk:
                    return False
                self.buffer += chunk
            return True
        if not has(16):
            return None
        body, serial, head = struct.unpack_from("<III", self.buffer, 4)
        start = 16 + head + (-head % 8)
        if not has(start + body):
            return None
        whole, self.buffer = self.buffer[:start + body], self.buffer[start + body:]
        return whole[1], fields_of(whole[16:16 + head]), serial, whole[start:]

    def serve(self):
        while (m := self.read()) is not None:
            kind, fields, serial, body = m
            if kind != CALL or fields.get(MEMBER) != "Inhibit":
                continue
            to = [(REPLY_SERIAL, "u", serial), (DESTINATION, "s", fields[SENDER])]
            call = {"at": time.monotonic(), "args": strings(body), "open": len(self.lines()), "ours": None}
            self.came += 1
            self.answers.wait()
            if self.refuses:
                self.calls.append(call)
                self.send(ERROR, to + [(ERROR_NAME, "s", BUS + ".Error.AccessDenied"), (SIGNATURE, "g", "s")], text("not allowed here"))
                continue
            call["ours"], theirs = os.pipe()
            # Sent before it is counted: until then it is not the app's.
            self.send(RETURN, to + [(SIGNATURE, "g", "h"), (UNIX_FDS, "u", 1)], struct.pack("<I", 0), theirs)
            os.close(theirs)
            self.calls.append(call)

    def lines(self):
        """The lines that are there now: the four arguments of each."""
        def is_open(fd):
            p = select.poll()
            p.register(fd, 0)
            return not p.poll(0)
        return [c["args"] for c in list(self.calls) if c["ours"] is not None and is_open(c["ours"])]

    def stop(self):
        self.bus.terminate()
        self.bus.wait(5)
        for c in self.calls:
            if c["ours"] is not None:
                os.close(c["ours"])
