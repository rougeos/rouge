"""Host side: a person's keyboard and pointer on the test VM (QMP), and what the guest shows.
A backend gives `guest(*words) -> stdout` and `qsock` (the path of the QMP socket)."""
import base64
import contextlib
import gzip
import json
import shlex
import socket
import struct
import time
import zlib


class Desk:
    def __init__(self, guest, qsock, out, base="/run/g7", log=None):
        self.guest, self.qsock, self.out, self.base = guest, qsock, out, base
        self.size = (1280, 800)
        self.last = None

    # -- the guest
    def call(self, *words, timeout=240):
        text = self.guest(f"python3 -I {self.base}/probe.py " + " ".join(shlex.quote(w) for w in words), timeout)
        lines = [l.strip() for l in text.replace("\r", "").splitlines()]
        if "@@<" in lines and ">@@" in lines:
            body = lines[lines.index("@@<") + 1:lines.index(">@@")]
            return json.loads(gzip.decompress(base64.b64decode("".join(body))))
        raise RuntimeError(f"no answer to {words[:1]}: {text[-1500:]}")

    def ui(self):
        self.last = self.call("ui")
        return self.last

    def disk(self):
        return self.call("disk")

    def sh(self, code):
        r = self.call("sh", code)
        if r["rc"]:
            raise RuntimeError(f"guest sh: {r['out']}")
        return r["out"]

    # -- input
    def qmp(self, commands, gap=0.0):
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(60)
        s.connect(self.qsock)
        replies = []
        with contextlib.closing(s), s.makefile("rw") as f:
            f.readline()
            for c in ({"execute": "qmp_capabilities"}, *commands):
                f.write(json.dumps(c) + "\n")
                f.flush()
                while True:
                    r = json.loads(f.readline())
                    if "return" in r or "error" in r:
                        break
                if "error" in r:
                    raise RuntimeError(r["error"])
                replies.append(r["return"])
                time.sleep(gap)
        return replies

    def events(self, groups, gap):
        self.qmp([{"execute": "input-send-event", "arguments": {"events": e}} for e in groups], gap)

    @staticmethod
    def key_events(chord):
        names = chord.split("+")
        ev = lambda n, down: [{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": n}}}]
        return [ev(n, True) for n in names] + [ev(n, False) for n in reversed(names)]

    def key(self, chord, gap=0.06):
        self.events(self.key_events(chord), gap)

    def keys(self, *chords, gap=0.06, between=0.0):
        """Several chords on one connection: as fast as the input takes them when gap is 0."""
        groups = []
        for c in chords:
            groups += self.key_events(c)
        self.events(groups, gap)

    def type(self, text):
        names = {":": "shift+semicolon", "/": "slash", " ": "spc", ".": "dot", "-": "minus", "\n": "ret", ">": "shift+dot"}
        for ch in text:
            self.key(("shift+" + ch.lower()) if ch.isupper() else names.get(ch, ch), 0.03)

    def pointer(self, x, y):
        return [{"type": "abs", "data": {"axis": a, "value": round(v * 32767 / (n - 1))}} for a, v, n in zip("xy", (x, y), self.size)]

    def click(self, x, y, button="left", count=1):
        b = lambda down: [{"type": "btn", "data": {"down": down, "button": button}}]
        self.events([self.pointer(x, y)], 0.12)
        groups = []
        for _ in range(count):
            groups += [b(True), b(False)]
        self.events(groups, 0.05)

    # -- the screen
    def shot(self, name):
        ppm = f"{self.out}/{name}.ppm"
        self.qmp([{"execute": "screendump", "arguments": {"filename": ppm}}])
        data = open(ppm, "rb").read()
        import os
        os.unlink(ppm)
        toks, pos = [], 0
        while len(toks) < 4:
            while data[pos] in b" \t\r\n":
                pos += 1
            if data[pos:pos + 1] == b"#":
                pos = data.index(b"\n", pos)
                continue
            end = pos
            while data[end] not in b" \t\r\n":
                end += 1
            toks.append(data[pos:end])
            pos = end
        w, h = int(toks[1]), int(toks[2])
        px = data[pos + 1:]
        raw = b"".join(b"\0" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))
        chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
        open(f"{self.out}/{name}.png", "wb").write(
            b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
