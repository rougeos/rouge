#!/usr/bin/env python3
"""Another app for test/clipboard.py, that is not ours and has no toolkit: a window that speaks Wayland
itself, so that it can put on the clipboard what any program may, and never answer. Linux only.

    clipboard_peer.py offer SPEC    copies as soon as it has the keyboard; SPEC is a JSON object of
                                    kind to a file with its bytes, or to null: never answered
                                    a kind to [file, release] is answered once the file `release` is there
    clipboard_peer.py later SPEC    the same, but copies at the first press of a key
    clipboard_peer.py read KIND...  at each press of a key, reads these kinds of what is copied

It says `window`, `copied`, `asked KIND` and `read KIND <hex>`, a line each."""
import array, json, mmap, os, select, socket, struct, sys, time

DISPLAY, REGISTRY, SYNC = 1, 2, 3


class Wire:
    def __init__(self):
        path = os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"])
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(path)
        self.last, self.buf, self.fds = SYNC, b"", []

    def new(self):
        self.last += 1
        return self.last

    def send(self, obj, op, *args, fd=None):
        body = b""
        for a in args:
            if isinstance(a, str):
                raw = a.encode() + b"\0"
                body += struct.pack("=I", len(raw)) + raw + b"\0" * (-len(raw) % 4)
            else:
                body += struct.pack("=I", a & 0xFFFFFFFF)
        msg = struct.pack("=II", obj, (8 + len(body)) << 16 | op) + body
        self.sock.sendmsg([msg], [] if fd is None else [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", [fd]))])

    def read(self):
        """The events that are here: (object, opcode, body)."""
        data, extra, _, _ = self.sock.recvmsg(65536, socket.CMSG_SPACE(16 * 4))
        if not data:
            sys.exit(0)
        for level, kind, raw in extra:
            if level == socket.SOL_SOCKET and kind == socket.SCM_RIGHTS:
                self.fds += array.array("i", raw[: len(raw) // 4 * 4])
        self.buf += data
        while len(self.buf) >= 8:
            obj, word = struct.unpack_from("=II", self.buf)
            size, op = word >> 16, word & 0xFFFF
            if len(self.buf) < size:
                break
            body, self.buf = self.buf[8:size], self.buf[size:]
            yield obj, op, body


def string(body, at=0):
    (n,) = struct.unpack_from("=I", body, at)
    return body[at + 4 : at + 4 + n - 1].decode(), at + 4 + (n + 3) // 4 * 4


def word(body, at=0):
    return struct.unpack_from("=I", body, at)[0]


def main(mode, args):
    offers = json.loads(args[0]) if mode in ("offer", "later") else {}
    wire = Wire()
    wire.send(DISPLAY, 1, REGISTRY)
    wire.send(DISPLAY, 0, SYNC)
    found, synced = {}, False
    while not synced:
        for obj, op, body in wire.read():
            if obj == REGISTRY and op == 0:
                interface, at = string(body, 4)
                found.setdefault(interface, (word(body), word(body, at)))
            synced = synced or obj == SYNC

    def bind(interface, version):
        name, offered = found[interface]
        new = wire.new()
        wire.send(REGISTRY, 0, name, interface, min(version, offered), new)
        return new

    compositor, shm, wm = bind("wl_compositor", 4), bind("wl_shm", 1), bind("xdg_wm_base", 1)
    seat, manager = bind("wl_seat", 5), bind("wl_data_device_manager", 3)
    # A new object's number is the next one: each is taken as it is first sent.
    keyboard = wire.new()
    wire.send(seat, 1, keyboard)
    device = wire.new()
    wire.send(manager, 1, device, seat)
    surface, xdg, top = wire.new(), wire.new(), wire.new()
    wire.send(compositor, 0, surface)
    wire.send(wm, 2, xdg, surface)
    wire.send(xdg, 1, top)
    wire.send(top, 2, "clipboard-peer")
    wire.send(surface, 6)
    wide, high = 120, 80
    memory = os.memfd_create("peer")
    os.ftruncate(memory, wide * high * 4)
    with mmap.mmap(memory, wide * high * 4) as pixels:
        pixels.write(b"\x80" * (wide * high * 4))
    pool, buffer = wire.new(), wire.new()
    wire.send(shm, 0, pool, wide * high * 4, fd=memory)
    wire.send(pool, 0, buffer, 0, wide, high, wide * 4, 0)

    source, selection, kinds, held, is_mapped = None, 0, {}, [], False
    while True:
        for obj, op, body in wire.read():
            if obj == DISPLAY and op == 0:
                sys.exit(f"error on object {word(body)}: {string(body, 8)[0]}")
            if obj == wm and op == 0:
                wire.send(wm, 3, word(body))
            elif obj == xdg and op == 0:
                wire.send(xdg, 4, word(body))
                if not is_mapped:
                    is_mapped = True
                    wire.send(surface, 1, buffer, 0, 0)
                    wire.send(surface, 6)
                    print("window", flush=True)
            elif obj == keyboard and op == 0:
                os.close(wire.fds.pop(0))
            elif obj == keyboard and source is None and (mode == "offer" and op == 1 or mode == "later" and op == 3 and word(body, 12) == 1):
                source = wire.new()
                wire.send(manager, 0, source)
                for kind in offers:
                    wire.send(source, 0, kind)
                wire.send(device, 1, source, word(body))
                wire.send(DISPLAY, 0, wire.new())
                print("copied", flush=True)
            elif obj == keyboard and op == 3 and word(body, 12) == 1 and mode == "read":
                for kind in args:
                    if selection and kind in kinds.get(selection, []):
                        read_end, write_end = os.pipe()
                        wire.send(selection, 1, kind, fd=write_end)
                        os.close(write_end)
                        got = b""
                        while select.select([read_end], [], [], 3)[0]:
                            piece = os.read(read_end, 65536)
                            if not piece:
                                break
                            got += piece
                        os.close(read_end)
                        print(f"read {kind} {got.hex()}", flush=True)
            elif obj == source and op == 1:
                kind, _ = string(body)
                fd = wire.fds.pop(0)
                print(f"asked {kind}", flush=True)
                if offers.get(kind) is None:
                    # Held open and never written: the reader's time limit ends it.
                    held.append(fd)
                else:
                    offer = offers[kind]
                    if isinstance(offer, list):
                        offer, release = offer
                        for _ in range(130):
                            if os.path.exists(release):
                                break
                            time.sleep(0.01)
                    with open(offer, "rb") as data:
                        left = data.read()
                    try:
                        while left:
                            left = left[os.write(fd, left) :]
                    except OSError:
                        pass  # The reader gave up.
                    os.close(fd)
            elif obj == device and op == 0:
                kinds[word(body)] = []
            elif obj == device and op == 5:
                selection = word(body)
            elif obj in kinds and op == 0:
                kinds[obj].append(string(body)[0])


if __name__ == "__main__":
    import signal
    signal.signal(signal.SIGPIPE, signal.SIG_IGN)
    main(sys.argv[1], sys.argv[2:])
