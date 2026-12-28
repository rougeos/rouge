"""G35's part inside an app's sandbox (task T2143): the guest puts this file in
the app's own data folder, and the sandbox's python3 runs it as `WORD ARGS`.
Prints one JSON value, or for `serve` and `watch` one a line."""
import base64
import errno
import json
import os
import socket
import struct
import subprocess
import sys
import time


def tcp(address, port, limit=3.0):
    """ "ok", or why not, and how long it took."""
    t = time.time()
    try:
        socket.create_connection((address, int(port)), timeout=float(limit)).close()
        return ["ok", time.time() - t]
    except OSError as e:
        return [type(e).__name__, time.time() - t]


def udp(address, port):
    s = socket.socket(socket.getaddrinfo(address, int(port), type=socket.SOCK_DGRAM)[0][0], socket.SOCK_DGRAM)
    s.settimeout(3)
    try:
        s.sendto(b"there?", (address, int(port)))
        return s.recv(100).decode()
    except OSError as e:
        return type(e).__name__


def many(address, port):
    """One datagram to many, with broadcast asked for. Says whether it left."""
    s = socket.socket(socket.AF_INET6 if ":" in address else socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    try:
        to = (address, int(port))
        if ":" in address:
            to += (0, socket.if_nametoindex("eth0"))
        s.sendto(address.encode(), to)
        return "sent"
    except OSError as e:
        return type(e).__name__


def resolve(name):
    try:
        return sorted({a[4][0] for a in socket.getaddrinfo(name, 80, socket.AF_INET, socket.SOCK_STREAM)})
    except OSError as e:
        return type(e).__name__


def listeners():
    """The listening TCP and bound UDP sockets of this network: "port" numbers."""
    found = []
    for table, state in (("tcp", "0A"), ("tcp6", "0A"), ("udp", "07"), ("udp6", "07")):
        with open(f"/proc/net/{table}") as f:
            for line in f.readlines()[1:]:
                here, st = line.split()[1], line.split()[3]
                if st == state:
                    found.append([table, int(here.rsplit(":", 1)[1], 16), here.rsplit(":", 1)[0]])
    return found


def look():
    return {
        "interfaces": sorted(n for _, n in socket.if_nameindex()),
        "listeners": listeners(),
        "unix": sorted({w[7] for w in (l.split() for l in open("/proc/net/unix").readlines()[1:]) if len(w) > 7}),
    }


def change():
    """Tries to add an address, a route and a rule to the network it is in.
    Each must be refused; "CHANGED" is the failure."""
    def attr(kind, value):
        return struct.pack("HH", 4 + len(value), kind) + value + b"\0" * (-len(value) % 4)

    def ask(kind, body):
        s = socket.socket(socket.AF_NETLINK, socket.SOCK_RAW, 0)
        s.bind((0, 0))
        s.send(struct.pack("IHHII", 16 + len(body), kind, 1 | 4 | 0x600, 1, 0) + body)
        e = -struct.unpack("i", s.recv(4096)[16:20])[0]
        return "CHANGED" if e == 0 else errno.errorcode.get(e, str(e))

    lo, address = socket.if_nametoindex("lo"), bytes([10, 9, 9, 9])
    return {
        "address": ask(20, struct.pack("BBBBI", 2, 32, 0, 0, lo) + attr(2, address) + attr(1, address)),
        "route": ask(24, struct.pack("BBBBBBBBI", 2, 32, 0, 0, 254, 3, 253, 1, 0) + attr(1, address)
                     + attr(4, struct.pack("I", lo))),
        "rule": ask(32, struct.pack("BBBBBBBBI", 2, 0, 0, 0, 254, 0, 0, 1, 0) + attr(6, struct.pack("I", 100))),
    }


def spawned(flags):
    """What `change` says in a sub-sandbox that the portal makes with these
    flags. The child is handed this file's words as its program, as a child
    made with --sandbox sees no file of the app's, and answers over localhost,
    which it reaches only in the same network."""
    with open(__file__, "rb") as f:
        words = base64.b64encode(f.read()).decode()
    with socket.create_server(("127.0.0.1", 0)) as s:
        s.settimeout(30)
        start = f'import base64;exec(base64.b64decode("{words}"))'
        said = subprocess.run(
            ["gdbus", "call", "--session", "--dest", "org.freedesktop.portal.Flatpak",
             "--object-path", "/org/freedesktop/portal/Flatpak", "--method", "org.freedesktop.portal.Flatpak.Spawn",
             "b'/'", f"[b'python3', b'-c', b'{start}', b'child', b'{s.getsockname()[1]}']", "@a{uh} {}",
             "@a{ss} {}", str(flags), "@a{sv} {}"],
            capture_output=True, text=True, timeout=30)
        try:
            with s.accept()[0] as c:
                c.settimeout(10)
                return json.loads(c.makefile().read())
        except (OSError, ValueError) as e:
            return {"not run": f"{e!r} {(said.stdout + said.stderr)[-200:]}"}


def child(port):
    with socket.create_connection(("127.0.0.1", int(port)), timeout=10) as s:
        s.sendall(json.dumps({**change(), "interfaces": look()["interfaces"]}).encode())
    return "done"


def serve(port, address="127.0.0.1", seconds=600):
    """Listens, and closes each connection it takes."""
    s = socket.create_server((address, int(port)), family=socket.AF_INET6 if ":" in address else socket.AF_INET)
    s.settimeout(1)
    end = time.time() + float(seconds)
    print(json.dumps("listening"), flush=True)
    while time.time() < end:
        try:
            s.accept()[0].close()
        except TimeoutError:
            pass
    return "done"


def watch(address, port, seconds):
    """One line for a connection tried every half second."""
    end = time.time() + float(seconds)
    while time.time() < end:
        print(json.dumps([round(time.time(), 1), tcp(address, port, 1)[0]]), flush=True)
        time.sleep(0.5)
    return "done"


if __name__ == "__main__":
    word, args = sys.argv[1], sys.argv[2:]
    print(json.dumps({"tcp": tcp, "udp": udp, "many": many, "resolve": resolve, "look": look, "change": change, "child": child,
                      "spawned": lambda f: spawned(int(f)), "serve": serve, "watch": watch}[word](*args)), flush=True)
