"""G35's part inside an app's sandbox (task T2143): the guest puts this file in
the app's own data folder, and the sandbox's python3 runs it as `WORD ARGS`.
Prints one JSON value, or for `serve` and `watch` one a line."""
import base64
import errno
import fcntl
import hashlib
import json
import os
import select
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


def knock(address, port, times):
    """Many connections, one after the other: how each ended, counted. Where nobody
    listens, one of very many comes by chance from the very port it goes to, and is
    then connected to itself: nobody was reached."""
    ends = {}
    for _ in range(int(times)):
        with socket.socket() as s:
            s.settimeout(3)
            try:
                s.connect((address, int(port)))
                end = "itself" if s.getsockname() == s.getpeername() else "ok"
            except OSError as e:
                end = type(e).__name__
        ends[end] = ends.get(end, 0) + 1
    return ends


def udp(address, port):
    s = socket.socket(socket.getaddrinfo(address, int(port), type=socket.SOCK_DGRAM)[0][0], socket.SOCK_DGRAM)
    s.settimeout(3)
    try:
        s.sendto(b"there?", (address, int(port)))
        return s.recv(100).decode()
    except OSError as e:
        return type(e).__name__


def large(address, port, size):
    """One datagram of SIZE bytes: how many came back."""
    s = socket.socket(socket.AF_INET6 if ":" in address else socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(3)
    try:
        s.sendto(bytes(int(size)), (address, int(port)))
        return len(s.recv(65535))
    except OSError as e:
        return type(e).__name__


def many(address, port):
    """One datagram, with broadcast asked for. Says whether it left."""
    s = socket.socket(socket.AF_INET6 if ":" in address else socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    try:
        to = (address, int(port))
        if ":" in address:
            to = socket.getaddrinfo(address, int(port), type=socket.SOCK_DGRAM)[0][4]
            if address.startswith("ff"):
                to = (address, int(port), 0, socket.if_nametoindex("eth0"))
        s.sendto(address.encode(), to)
        return "sent"
    except OSError as e:
        return type(e).__name__


def ask(name, over):
    """The address that the forwarder itself answers for NAME, over udp or tcp."""
    question = struct.pack(">6H", 0x2143, 0x0100, 1, 0, 0, 0)
    question += b"".join(bytes([len(x)]) + x.encode() for x in name.split(".")) + b"\0" + struct.pack(">2H", 1, 1)
    try:
        if over == "udp":
            s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            s.settimeout(8)
            s.sendto(question, ("127.0.0.53", 53))
            answer = s.recv(512)
        else:
            s = socket.create_connection(("127.0.0.53", 53), timeout=8)
            s.sendall(struct.pack(">H", len(question)) + question)
            with s.makefile("rb") as f:
                answer = f.read(struct.unpack(">H", f.read(2))[0])
    except (OSError, struct.error) as e:
        return type(e).__name__
    # One name, one record of four bytes at the end.
    return socket.inet_ntoa(answer[-4:]) if answer[6:8] != b"\0\0" else "no record"


def ping(address):
    """One echo through a ping socket: "here" when it is answered."""
    try:
        to = socket.getaddrinfo(address, 0, type=socket.SOCK_DGRAM)[0]
        six = to[0] == socket.AF_INET6
        s = socket.socket(to[0], socket.SOCK_DGRAM, socket.IPPROTO_ICMPV6 if six else socket.IPPROTO_ICMP)
        s.settimeout(2)
        s.sendto(struct.pack(">BBHHH", 128 if six else 8, 0, 0, 0, 1) + b"g35", to[4])
        s.recv(100)
        return "here"
    except OSError as e:
        return type(e).__name__


def shoot(port, *targets):
    """At each target, one datagram with broadcast asked for and, unless it is
    one for many, a TCP connection and an echo."""
    said = {}
    for t in targets:
        for_many = t.startswith(("224.", "239.", "ff")) or t.endswith(".255")
        said[t] = {"udp": many(t, port)}
        if not for_many:
            said[t].update(tcp=tcp(t, port, 2)[0], ping=ping(t))
    return said


def take(name):
    """Takes an interface of this network as pasta does, with every device."""
    f = os.open("/dev/net/tun", os.O_RDWR)
    try:
        fcntl.ioctl(f, 0x400454CA, struct.pack("16sH22x", name.encode(), 0x1002))
    except OSError as e:
        return errno.errorcode.get(e.errno, str(e))
    return "TAKEN"


def transfer(address, port):
    """One long transfer, a line at its start and one with its SHA-256."""
    h, got = hashlib.sha256(), 0
    with socket.create_connection((address, int(port)), timeout=60) as s:
        while True:
            d = s.recv(65536)
            if not d:
                break
            if not got:
                print(json.dumps("started"), flush=True)
            h.update(d)
            got += len(d)
    return [got, h.hexdigest()]


def across(address, port, big):
    """One app for as long as the network comes, goes and changes: a line for a
    connection every half second, and in between one long transfer."""
    end = time.time() + 240
    moved = False
    while time.time() < end:
        state = tcp(address, port, 1)[0]
        print(json.dumps([time.time(), state]), flush=True)
        if state == "ok" and not moved:
            print(json.dumps(["whole", *transfer(address, big)]), flush=True)
            moved = True
        time.sleep(0.5)
    return "done"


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


# What an app asks a home network, by the group and port of each kind (G41, task
# T2333). Each says something of the app's own, which is not to leave.
HOME = {"mdns": (5353, "224.0.0.251", "ff02::fb"), "ssdp": (1900, "239.255.255.250", "ff02::c"), "wsd": (3702, "239.255.255.250", "ff02::c")}
G41 = b"\x03g41\x05local\x00"
ASK = {"mdns": struct.pack(">6H", 0x4741, 0, 1, 1, 0, 0) + G41 + struct.pack(">HH", 1, 1) + G41 + struct.pack(">HHIH", 16, 1, 9, 13) + b"\x0cof-this-app-",
       "ssdp": b"M-SEARCH * HTTP/1.1\r\nMAN: \"ssdp:discover\"\r\nMX: 5\r\nST: ssdp:all\r\nUSER-AGENT: of-this-app-\r\n\r\n",
       "wsd": b"<e:Envelope><a:Action>http://schemas.xmlsoap.org/ws/2005/04/discovery/Probe</a:Action><a:MessageID>"
              b"urn:uuid:0a6dc791-2be6-4991-9af1-454778a1917a</a:MessageID><d:Types>of-this-app-</d:Types></e:Envelope>"}


def home_socket(kind, six, shared=False):
    s = socket.socket(socket.AF_INET6 if six else socket.AF_INET, socket.SOCK_DGRAM)
    if shared:
        port, name, i = HOME[kind][0], HOME[kind][1 + six], socket.if_nametoindex("eth0")
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEPORT, 1)
        if six:
            s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1)
            s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_JOIN_GROUP, socket.inet_pton(socket.AF_INET6, name) + struct.pack("I", i))
        else:
            s.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, struct.pack("4s4si", socket.inet_aton(name), bytes(4), i))
        s.bind(("::" if six else "0.0.0.0", port))
    return s


def home_ask(s, kind, six):
    port, name = HOME[kind][0], HOME[kind][1 + six]
    s.sendto(ASK[kind], (name, port, 0, socket.if_nametoindex("eth0")) if six else (name, port))


def home_hear(socks, seconds):
    """What each socket gets: what it is, from whom, and an mDNS name's first address."""
    got, end = {n: [] for n in socks}, time.time() + float(seconds)
    while time.time() < end:
        for s in select.select(list(socks.values()), [], [], 0.1)[0]:
            said, who = s.recvfrom(9001)
            name = next(n for n in socks if socks[n] is s)
            first = ""
            if name.startswith("mdns"):
                what = "answer" if said[2] & 0x80 else "question"
                if what == "answer":
                    first = socket.inet_ntoa(said[12 + len(G41) + 10:][:4])
            elif name.startswith("ssdp"):
                what = {b"HTTP": "answer", b"NOTI": "announcement", b"M-SE": "question"}.get(said[:4], "?")
            else:
                what = next((w for t, w in ((b"/ProbeMatches<", "answer"), (b"/Hello<", "announcement"), (b"/Probe<", "question")) if t in said), "?")
            one = [what, who[0].split("%")[0], first]
            if one not in got[name]:
                got[name].append(one)
    return got


def search(seconds=4, only="", address=""):
    """Asks by every kind over IPv4 and IPv6, each from a port of its own (and
    from ADDRESS)."""
    socks = {f"{k}{4 + 2 * six}": home_socket(k, six) for k in HOME for six in (0, 1) if f"{k}{4 + 2 * six}".startswith(only)}
    for name, s in socks.items():
        if address:
            s.bind((address, 0))
        home_ask(s, name[:-1], name[-1] == "6")
    return home_hear(socks, seconds)


def hears(seconds, asks=""):
    """Listens as each library does, on the kinds' own ports, and asks by mDNS from there."""
    socks = {f"{k}{4 + 2 * six}": home_socket(k, six, True) for k in HOME for six in (0, 1)}
    print(json.dumps("listening"), flush=True)
    if asks:
        for six in (0, 1):
            home_ask(socks[f"mdns{4 + 2 * six}"], "mdns", six)
    return [home_hear(socks, seconds)]


def searches(count):
    """So many at once, each from a port of its own: how many got an answer."""
    socks = {f"ssdp{n}": home_socket("ssdp", 0) for n in range(int(count))}
    for s in socks.values():
        home_ask(s, "ssdp", 0)
    return sum(bool(x) for x in home_hear(socks, 3).values())


if __name__ == "__main__":
    word, args = sys.argv[1], sys.argv[2:]
    print(json.dumps({"ping": ping, "tcp": tcp, "knock": knock, "udp": udp, "large": large, "shoot": shoot, "ask": ask, "across": across, "resolve": resolve, "look": look, "change": change, "child": child,
                      "spawned": lambda f: spawned(int(f)), "serve": serve, "watch": watch, "take": take,
                      "search": search, "hears": hears, "searches": searches}[word](*args)), flush=True)
