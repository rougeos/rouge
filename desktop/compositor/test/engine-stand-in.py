#!/usr/bin/python3 -I
"""Stands in for bubblewrap and fcitx5 in the step `engine` (T1922, piece 2; test/steps/engine.py), which
puts it in bubblewrap's place: the same arguments, no walls, and a child that speaks as fcitx5 does and types
as the checks' small method does (src/small_method.rs), or as pinyin, with a list of words. What it is to do
wrong is in the file `how` beside it, by the step: {"start": ..., "keys": ...}. It writes there what it was
started with (`starts`), each call that it heard with the time (`heard`), and that it ended for want of its line
(`ended`), a line each."""
import ctypes
import json
import os
import resource
import signal
import socket
import struct
import sys
import time

HERE = os.path.dirname(os.path.abspath(sys.argv[0]))
LINE = sys.argv[sys.argv.index("/line") - 1]
WORDS = os.open(sys.argv[sys.argv.index("--bind") + 1], os.O_DIRECTORY)  # its folder, whatever becomes of its name
CODES = {"y": "B", "b": "I", "u": "I", "i": "i", "t": "Q"}
CALL, RETURN, SIGNAL = 1, 2, 4


def note(file, what):
    with open(f"{HERE}/{file}", "a") as f:
        f.write(json.dumps(what) + "\n")


def learns(name):
    try:
        os.close(os.open(name, os.O_CREAT | os.O_WRONLY, 0o600, dir_fd=WORDS))
    except FileNotFoundError:  # The folder is removed.
        pass


def how(what):
    with open(f"{HERE}/how") as f:
        return json.load(f)[what]


# D-Bus's way of writing values, as far as it is spoken here.

def end(sig, i=0):
    """Where the first whole kind in it ends."""
    if sig[i] == "a":
        return end(sig, i + 1)
    if sig[i] == "(":
        i += 1
        while sig[i] != ")":
            i = end(sig, i)
    return i + 1


def kinds(sig):
    while sig:
        yield sig[:end(sig)]
        sig = sig[end(sig):]


def gap(at, sig):
    return -at % {"y": 1, "g": 1, "v": 1, "(": 8, "t": 8}.get(sig[0], 4)


def put(out, sig, value):
    out += bytes(gap(len(out), sig))
    if sig[0] in CODES:
        out += struct.pack("<" + CODES[sig[0]], value)
    elif sig[0] in "so":
        out += struct.pack("<I", len(value.encode())) + value.encode() + b"\0"
    elif sig[0] == "g":
        out += bytes([len(value)]) + value.encode() + b"\0"
    elif sig[0] == "v":
        put(out, "g", value[0])
        put(out, *value)
    elif sig[0] == "(":
        for kind, part in zip(kinds(sig[1:-1]), value):
            put(out, kind, part)
    else:
        length = len(out)
        out += bytes(4)
        out += bytes(gap(len(out), sig[1:]))
        begin = len(out)
        for part in value:
            put(out, sig[1:], part)
        out[length:length + 4] = struct.pack("<I", len(out) - begin)


def get(data, at, sig):
    at += gap(at, sig)
    if sig[0] in CODES:
        size = struct.calcsize(CODES[sig[0]])
        return struct.unpack_from("<" + CODES[sig[0]], data, at)[0], at + size
    if sig[0] in "sog":
        size, at = (data[at], at + 1) if sig[0] == "g" else (struct.unpack_from("<I", data, at)[0], at + 4)
        return data[at:at + size].decode(), at + size + 1
    if sig[0] == "v":
        kind, at = get(data, at, "g")
        return get(data, at, kind)
    values = []
    if sig[0] == "(":
        for kind in kinds(sig[1:-1]):
            value, at = get(data, at, kind)
            values.append(value)
        return values, at
    size, at = get(data, at, "u")
    at += gap(at, sig[1:])
    last = at + size
    while at < last:
        value, at = get(data, at, sig[1:])
        values.append(value)
    return values, at


class Conn:
    """A connection of its own to the socket that it was given."""
    serials = 0

    def __init__(self):
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.connect(LINE)
        self.heard, self.tail = b"", b""  # `tail`: said in one with whatever is next
        self.socket.sendall(b"\0AUTH EXTERNAL\r\nDATA\r\nNEGOTIATE_UNIX_FD\r\nBEGIN\r\n")
        while self.heard.count(b"\r\n") < 3:
            self.hears()
        self.heard = self.heard.split(b"\r\n", 3)[3]
        self.name = self.asks("Hello")[0]

    def hears(self):
        got = self.socket.recv(1 << 16)
        if not got:
            time.sleep(0.03)  # fcitx5 writes down what it learned
            learns("learned")
            n = 0
            while how("keys") == "stays":
                n += 1
                learns(f"learned-{n % 100}")
            note("ended", os.getpid())
            os._exit(0)  # as fcitx5 without its bus
        self.heard += got

    def says(self, kind, fields, sig="", *values):
        Conn.serials += 1
        body, head = bytearray(), bytearray()
        for one, value in zip(kinds(sig), values):
            put(body, one, value)
        fields = [*fields, *([(8, ("g", sig))] if sig else [])]
        put(head, "(yyyyuua(yv))", (ord("l"), kind, 0, 1, len(body), Conn.serials, fields))
        self.socket.sendall(head + bytes(-len(head) % 8) + body + self.tail)
        return Conn.serials

    def next(self):
        while len(self.heard) < 16 or len(self.heard) < self.size():
            self.hears()
        size = self.size()
        data, self.heard = self.heard[:size], self.heard[size:]
        (_, kind, _, _, length, serial, fields), _ = get(data, 0, "(yyyyuua(yv))")
        fields, at, values = {code: value for code, value in fields}, size - length, []
        for one in kinds(fields.get(8, "")):
            value, at = get(data, at, one)
            values.append(value)
        return kind, serial, fields, values

    def size(self):
        body, _, fields = struct.unpack_from("<III", self.heard, 4)
        return 16 + fields + -fields % 8 + body

    def asks(self, member, sig="", *values):
        name = "org.freedesktop.DBus"
        asked = self.says(CALL, [(1, ("o", "/org/freedesktop/DBus")), (2, ("s", name)), (3, ("s", member)), (6, ("s", name))], sig, *values)
        while True:
            _, _, fields, values = self.next()
            if fields.get(5) == asked:
                return values

    def answers(self, serial, sig="", *values):
        self.says(RETURN, [(5, ("u", serial))], sig, *values)


class Pinyin:
    """`ni` has the words NI1 to NI9, and on two more pages NI10 to NI27. `w` has one as long as they may be, and
    one with a line break in it."""

    def __init__(self):
        self.word, self.at = "", 0

    def rows(self):
        if self.word == "\u3010":
            return ["\u3010", "\u300c"]
        if self.word == "w":
            return ["W" * 256, "W\nW"]
        return [f"{self.word.upper()}{n + 1}" for n in range(27)] if self.word else []

    def hears(self, sym):
        """The text that is finished, and whether the key is taken."""
        rows, begin = self.rows(), self.at - self.at % 9
        if ord("a") <= sym <= ord("z"):
            self.word, self.at = self.word + chr(sym), 0
        elif not rows and sym == ord("["):
            self.word = "\u3010"
        elif not rows:
            return "", False
        elif sym in (0xFF52, 0xFF54):  # Up and Down, on and on
            self.at = (self.at + (1 if sym == 0xFF54 else -1)) % len(rows)
        elif sym in (ord("-"), ord("=")):
            self.at = min(max(begin + (9 if sym == ord("=") else -9), 0), 18)
        elif sym == ord(" ") or ord("1") <= sym <= ord("9"):
            text = rows[self.at if sym == ord(" ") else begin + sym - ord("1")]
            self.word, self.at = "", 0
            return text, True
        elif sym == 0xFF1B:
            self.word, self.at = "", 0
        else:
            text, self.word, self.at = rows[0], "", 0
            return text, False
        return "", True

    def panel(self):
        rows, begin = self.rows(), self.at - self.at % 9
        page = [(f"{n + 1}. ", row) for n, row in enumerate(rows[begin:begin + 9])]
        return [], -1, [("a line of its own", 0)], [], page, self.at % 9, 0, begin > 0, begin + 9 < len(rows)


def third():
    try:
        Conn()
        return "taken"
    except OSError as e:
        return type(e).__name__


def types():
    print("quokka, by itself", file=sys.stderr, flush=True)
    start, _, wait = how("start").partition(" ")
    if start == "after":
        time.sleep(int(wait) / 1000)
    line = Conn()
    if start == "never":
        time.sleep(60)
    line.asks("RequestName", "su", "org.fcitx.Fcitx5", 3)
    other = Conn()
    other.asks("RequestName", "su", "org.freedesktop.portal.Fcitx", 3)
    word, pinyin = "", None
    if start == "third":
        time.sleep(0.05)
        note("starts", {"third": third(), "is_there": os.path.exists(LINE)})
    while True:
        kind, serial, fields, values = line.next()
        if kind != CALL:
            continue
        member = fields[3]
        note("heard", [member, *values, time.monotonic()])
        if member == "CreateInputContext":
            line.answers(serial, "oay", "/field/1", bytes(16))
        elif member == "SetCurrentIM":
            pinyin = Pinyin() if values == ["pinyin"] else None
            line.answers(serial)
        elif member == "Reset":
            word, pinyin = "", pinyin and Pinyin()
        elif member == "ProcessKeyEventBatch" and pinyin:
            finished, is_taken = pinyin.hears(values[0])
            line.says(SIGNAL, [(1, ("o", "/field/1")), (2, ("s", "org.fcitx.Fcitx.InputContext1")), (3, ("s", "UpdateClientSideUI"))], "a(si)ia(si)a(si)a(ss)iibb", *pinyin.panel())
            shown = [(pinyin.word, 8)] if pinyin.word else []
            line.answers(serial, "a(uv)b", [(0, ("s", finished)), (1, ("(a(si)i)", (shown, len(pinyin.word.encode()))))], is_taken)
        elif member == "ProcessKeyEventBatch":
            does, _, more = how("keys").partition(" ")
            if does == "nothing":
                time.sleep(int(more) / 1000)
                line.answers(serial, "a(uv)b", [], True)
                continue
            finished, letter = "", chr(values[0])
            is_taken = letter.isascii() and letter.isalpha()
            if is_taken:
                if len(word) == 2:
                    finished, word = word, ""
                word += letter.upper()
            elif values[0] == 0xFF08 and word:
                word, is_taken = word[:-1], True
            else:
                finished, word = word, ""
            shown = ("(a(si)i)", ([(word, 8)] if word else [], len(word)))
            if does == "silent":
                continue
            if does == "ends":
                os._exit(0)
            if does == "deaf":  # What we are asked next can't be sent to us.
                line.socket.shutdown(socket.SHUT_RD)
                time.sleep(int(more) / 1000)
            if does == "after":
                time.sleep(int(more) / 1000)
            if does == "long":
                finished = "x" * int(more)
            if does == "unreadable":
                shown = ("s", more)
            if does == "bytes":
                line.socket.sendall(bytes(range(200)))
            if does == "another":
                serial += 1000
            if does == "noise":
                while True:
                    line.says(SIGNAL, [(1, ("o", "/field/1")), (2, ("s", "a.b")), (3, ("s", "C"))], "s", more * 100)
            if does == "last":  # Behind something longer than is read at once.
                time.sleep(0.02)
                line.says(SIGNAL, [(1, ("o", "/field/1")), (2, ("s", "a.b")), (3, ("s", "C"))], "s", "x" * 40000)
            if does == "then-bytes":
                line.tail = bytes(range(200))
            line.answers(serial, "a(uv)b", [(0, ("s", finished)), (1, shown)], is_taken)
            if does == "last":
                os._exit(0)


pid = os.fork()
if pid:
    os.waitpid(pid, 0)
else:
    ctypes.CDLL(None).prctl(1, signal.SIGKILL)  # as `--die-with-parent`
    limits = {name: resource.getrlimit(getattr(resource, "RLIMIT_" + name)) for name in ("AS", "FSIZE", "CORE", "NOFILE")}
    with open("/proc/self/oom_score_adj") as f:
        score = int(f.read())
    files = {}
    for i, arg in enumerate(sys.argv):
        if arg == "--ro-bind-data":
            with os.fdopen(int(sys.argv[i + 1])) as f:
                files[sys.argv[i + 2]] = f.read()
    note("starts", {"pid": os.getpid(), "args": sys.argv[1:], "env": dict(os.environ), "limits": limits, "score": score, "files": files})
    types()
