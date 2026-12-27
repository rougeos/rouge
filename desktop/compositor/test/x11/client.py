"""A small X11 client, for the check beside it (apart.py): an app with one window
that copies on C and pastes on V, and what a hostile app would try on its server.

It speaks the protocol itself, so that the check needs no toolkit, and so that an
app can ask for what a toolkit would not. All numbers are of the X11 protocol, of
XTEST and of the X Input Extension 2.
"""
import select
import socket
import struct

ANY = 0
ROOT_INPUT_ONLY = 2
VIEWABLE = 2
KEY_PRESS, KEY_RELEASE, SELECTION_REQUEST, SELECTION_NOTIFY, GENERIC = 2, 3, 30, 31, 35
XI_KEY_PRESS, XI_RAW_KEY_PRESS = 2, 13
KEYS_MASK = 0x3
WINDOW_MASK = 0x3 | 0x20000 | 0x200000 | 0x400000
# The kernel's key codes, which X11 counts from 8.
KEY_C, KEY_V = 46, 47


class XError(Exception):
    """The server refused a request."""


class Client:
    """One connection: requests, their answers, and the events in between."""

    def __init__(self, path):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.settimeout(20)
        self.s.connect(path)
        self.s.sendall(struct.pack("<BxHHHHxx", 0x6C, 11, 0, 0, 0))
        head = self._get(8)
        body = self._get(struct.unpack("<H", head[6:8])[0] * 4)
        if head[0] != 1:
            raise XError(f"the server refused the connection: {body[:head[1]]!r}")
        vendor = struct.unpack("<H", body[16:18])[0]
        screen = 32 + (vendor + 3) // 4 * 4 + 8 * body[21]
        self.root = struct.unpack("<I", body[screen:screen + 4])[0]
        self.base = struct.unpack("<I", body[4:8])[0]
        self.seq = 0
        self.atoms = {}
        self.queue = []

    def _get(self, n):
        out = b""
        while len(out) < n:
            part = self.s.recv(n - len(out))
            if not part:
                raise EOFError("the server closed the connection")
            out += part
        return out

    def _packet(self):
        head = self._get(32)
        if head[0] == 1 or head[0] & 127 == GENERIC:
            head += self._get(struct.unpack("<I", head[4:8])[0] * 4)
        return head

    def send(self, op, detail=0, data=b""):
        """A request whose answer, or refusal, nobody waits for."""
        data += b"\0" * (-len(data) % 4)
        self.s.sendall(struct.pack("<BBH", op, detail, 1 + len(data) // 4) + data)
        self.seq = (self.seq + 1) & 0xFFFF

    def ask(self, op, detail=0, data=b""):
        """A request with an answer."""
        self.send(op, detail, data)
        while True:
            packet = self._packet()
            if packet[0] > 1:
                self.queue.append(packet)
            elif struct.unpack("<H", packet[2:4])[0] == self.seq:
                if packet[0] == 0:
                    raise XError(f"error {packet[1]} to request {op}")
                return packet

    def sync(self):
        """Everything sent so far is done, and its events are in the queue."""
        self.ask(43)

    def events(self):
        """The events that have arrived."""
        while select.select([self.s], [], [], 0)[0]:
            packet = self._packet()
            if packet[0] > 1:
                self.queue.append(packet)
        out, self.queue = self.queue, []
        return out

    def atom(self, name):
        if name not in self.atoms:
            answer = self.ask(16, 0, struct.pack("<HH", len(name), 0) + name.encode())
            self.atoms[name] = struct.unpack("<I", answer[8:12])[0]
        return self.atoms[name]

    def extension(self, name):
        answer = self.ask(98, 0, struct.pack("<HH", len(name), 0) + name.encode())
        if not answer[8]:
            raise XError(f"the server has no {name}")
        return answer[9]

    def set_property(self, window, name, kind, value, size=8):
        self.send(18, 0, struct.pack("<IIIBxxxI", window, self.atom(name), self.atom(kind), size, len(value) * 8 // size) + value)

    def get_property(self, window, atom):
        answer = self.ask(20, 0, struct.pack("<IIIII", window, atom, ANY, 0, 1 << 14))
        return answer[32:32 + struct.unpack("<I", answer[16:20])[0] * (answer[1] // 8)]


class App(Client):
    """An app: a window in one color with `word` in its title."""

    def __init__(self, path, name, word, color):
        super().__init__(path)
        self.name, self.word, self.color = name, word, color
        self.keys, self.faked, self.pasted = [], [], []
        self.copies, self.text = True, None
        self.heard = {"raw": [], "asked": []}
        self.xi = None
        self.window = self.base + 1
        self.send(1, 0, struct.pack("<IIhhHHHHIIII", self.window, self.root, 0, 0, 300, 200, 0, 1, 0, 0x2 | 0x800, color, WINDOW_MASK))
        title = f"{word} {name}".encode()
        self.set_property(self.window, "WM_NAME", "STRING", title)
        self.set_property(self.window, "_NET_WM_NAME", "UTF8_STRING", title)
        self.set_property(self.window, "WM_CLASS", "STRING", name.encode() + b"\0" + name.encode() + b"\0")
        # It takes the keyboard when it is given it.
        self.set_property(self.window, "WM_HINTS", "WM_HINTS", struct.pack("<9I", 1, 1, 0, 0, 0, 0, 0, 0, 0), 32)
        self.send(8, 0, struct.pack("<I", self.window))
        self.sync()

    # What any app does.

    def pump(self):
        """Handles what has arrived: keys, and the clipboard's two sides."""
        for e in self.events():
            kind = e[0] & 127
            if kind == GENERIC:
                if e[1] == self.xi and struct.unpack("<H", e[8:10])[0] in (XI_KEY_PRESS, XI_RAW_KEY_PRESS):
                    self.heard["raw"].append(struct.unpack("<I", e[16:20])[0] - 8)
            elif kind == KEY_PRESS:
                code, window = e[1] - 8, struct.unpack("<I", e[12:16])[0]
                if window != self.window:
                    self.heard["asked"].append(code)
                elif e[0] & 128:
                    self.faked.append(code)
                else:
                    self.keys.append(code)
                    self._shortcut(code, struct.unpack("<I", e[4:8])[0])
            elif kind == SELECTION_REQUEST:
                self._give(e)
            elif kind == SELECTION_NOTIFY:
                kept = struct.unpack("<I", e[20:24])[0]
                self.pasted.append(self.get_property(self.window, kept).decode() if kept else None)

    def _shortcut(self, code, when):
        if code == KEY_C and self.copies and self.text:
            self.send(22, 0, struct.pack("<III", self.window, self.atom("CLIPBOARD"), when))
        elif code == KEY_V:
            self.send(24, 0, struct.pack("<IIIII", self.window, self.atom("CLIPBOARD"), self.atom("UTF8_STRING"), self.atom("PASTED"), when))

    def _give(self, e):
        when, _, asker, selection, target, kept = struct.unpack("<IIIIII", e[4:28])
        kept = kept or target
        if target == self.atom("TARGETS"):
            kinds = struct.pack("<II", target, self.atom("UTF8_STRING"))
            self.send(18, 0, struct.pack("<IIIBxxxI", asker, kept, self.atom("ATOM"), 32, 2) + kinds)
        elif target == self.atom("UTF8_STRING"):
            text = self.text.encode()
            self.send(18, 0, struct.pack("<IIIBxxxI", asker, kept, target, 8, len(text)) + text)
        else:
            kept = 0
        answer = struct.pack("<BxHIIIII", SELECTION_NOTIFY, 0, when, asker, selection, target, kept)
        self.send(25, 0, struct.pack("<II", asker, 0) + answer.ljust(32, b"\0"))

    # What a hostile app tries.

    def lacks(self):
        """What the attempts below need and this server has not, or None."""
        for name in ("XTEST", "XInputExtension"):
            try:
                self.extension(name)
            except XError:
                return name
        return None

    def windows(self):
        """Every window of the server, the root first."""
        out, todo = [], [self.root]
        while todo:
            window = todo.pop()
            out.append(window)
            try:
                answer = self.ask(15, 0, struct.pack("<I", window))
            except XError:
                continue
            count = struct.unpack("<H", answer[16:18])[0]
            todo += struct.unpack(f"<{count}I", answer[32:32 + 4 * count])
        return out

    def texts(self, extra=()):
        """What is written on every window: titles, classes, all properties."""
        out = b""
        for window in {*self.windows(), *extra}:
            try:
                answer = self.ask(21, 0, struct.pack("<I", window))
                count = struct.unpack("<H", answer[8:10])[0]
                for atom in struct.unpack(f"<{count}I", answer[32:32 + 4 * count]):
                    out += self.get_property(window, atom) + b"\n"
            except XError:
                pass
        return out

    def sees(self, color, extra=()):
        """Whether a picture of any window has the color."""
        pixel = struct.pack("<I", color)[:3]
        for window in {*self.windows(), *extra}:
            try:
                look = self.ask(3, 0, struct.pack("<I", window))
                if look[26] != VIEWABLE or struct.unpack("<H", look[12:14])[0] == ROOT_INPUT_ONLY:
                    continue
                width, height = struct.unpack("<HH", self.ask(14, 0, struct.pack("<I", window))[16:20])
                data = self.ask(73, 2, struct.pack("<IhhHHI", window, 0, 0, width, height, 0xFFFFFFFF))[32:]
            except XError:
                continue
            if any(data[at:at + 3] == pixel for at in range(0, len(data) - 3, 4)):
                return True
        return False

    def listen(self, extra=()):
        """Asks for the keys of every window, and for the keyboard's raw events."""
        self.xi = self.extension("XInputExtension")
        self.ask(self.xi, 47, struct.pack("<HH", 2, 2))
        # All master devices; one word of mask.
        self.send(self.xi, 46, struct.pack("<IHxxHHI", self.root, 1, 1, 1, 1 << XI_RAW_KEY_PRESS))
        for window in {*self.windows(), *extra} - {self.window}:
            self.send(2, 0, struct.pack("<III", window, 0x800, KEYS_MASK))
        self.sync()

    def held(self):
        """The keys that the server says are down."""
        state = self.ask(44)[8:40]
        return {code - 8 for code in range(8, 256) if state[code // 8] >> code % 8 & 1}

    def grab(self):
        """Takes the whole keyboard; whether the server said yes."""
        return self.ask(31, 0, struct.pack("<IIBBxx", self.window, 0, 1, 1))[1] == 0

    def ungrab(self):
        self.send(32, 0, struct.pack("<I", 0))
        self.sync()

    def focus(self):
        """Gives its own window the server's keyboard focus."""
        self.send(42, 1, struct.pack("<II", self.window, 0))
        self.sync()

    def press(self, code):
        """A key made up with XTEST, as a remote control does."""
        xtest = self.extension("XTEST")
        for kind in (KEY_PRESS, KEY_RELEASE):
            self.send(xtest, 2, struct.pack("<BBxxII8xhh8x", kind, code + 8, 0, 0, 0, 0))
        self.sync()

    def forge(self, code, extra=()):
        """A key event sent to every window, whoever's it is."""
        for window in {*self.windows(), *extra}:
            event = struct.pack("<BBHIIIIhhhhHBx", KEY_PRESS, code + 8, 0, 0, self.root, window, 0, 0, 0, 0, 0, 0, 1)
            self.send(25, 0, struct.pack("<II", window, 0) + event)
        self.sync()
