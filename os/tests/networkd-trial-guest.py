#!/usr/bin/env python3
"""A trial of systemd-networkd as the program that gets addresses and sets
routes, inside the test machine; run by integrity.py's NT1 to NT6 (T1901).
A trial, not a check of the image: it never lands.

    networkd-trial-guest.py PART ROUNDS
        slow     1. a cable whose switch opens its port 30 s late
        first    1. the same, where networkd has no earlier address
        again    2. the settings file written anew under traffic
        rank     3. two cables, and which one comes first
        moves    4. Wi-Fi: from one base station to another
        others   5. routes of other programs, over restarts
        helper   6. the Wi-Fi helper under a user of its own
    networkd-trial-guest.py serve N
        Inside network N: addresses, routers' announcements, answers, streams.

As root, with network-radios.py beside this file. NetworkManager is stopped,
networkd runs, and this script plays the program that decides: it writes the
settings files, has them read again, and calls the Wi-Fi helper.

A network is a network namespace with a bridge, a router's two addresses and,
behind the router, one far host with an address of each family. The far hosts
of all networks have the same addresses, and each says which network it is in.
A network knows no other network's addresses, as a home router does not.

Every change of an address or a route, every probe that got no answer and every
message of the address server is kept with its time (CLOCK_MONOTONIC, one clock
for all network namespaces) and printed relative to what was done.
"""
import importlib.util
import json
import os
import re
import socket
import struct
import subprocess
import sys
import threading
import time

ME = os.path.abspath(__file__)
RUN = "/run/networkd-trial"
FILES = "/run/systemd/network"
NETWORKD = ("org.freedesktop.network1", "/org/freedesktop/network1", "org.freedesktop.network1.Manager")
FAR4, FAR6 = "10.99.0.1", "2001:db8:99::1"
ECHO, STREAM = 7003, 7002
EVERY = 0.02       # one probe of each family
CHUNK, PACE = 1000, 0.005
PORT_STATES = ("disabled", "listening", "learning", "open", "blocking")
HELPER = "fi.w1.wpa_supplicant1"
HELPER_CARD = f"{HELPER}.Interface"
PASSWORD = "correct horse battery staple"
now = time.monotonic


def sh(*argv, check=True, timeout=60, stdin=None):
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", timeout=timeout, input=stdin)
    if check and r.returncode != 0:
        raise RuntimeError(f"{' '.join(argv)}: {r.returncode}: {r.stdout.strip()}")
    return r.stdout.strip()


def inside(n, *argv, **kw):
    return sh("ip", "netns", "exec", f"trial{n}", *argv, **kw)


def until(what, test, seconds, step=0.02):
    end = now() + seconds
    while True:
        got = test()
        if got:
            return got
        if now() >= end:
            if what:
                raise RuntimeError(f"not within {seconds} s: {what}")
            return None
        time.sleep(step)


# --- a network: what runs inside its namespace -------------------------------

def say(text):
    print(json.dumps([now(), text]), flush=True)


def settings(n):
    """Read at every message: {"offer": seconds, "nak": bool}."""
    try:
        with open(f"{RUN}/net{n}.json") as f:
            return json.load(f)
    except OSError:
        return {}


def serve(n):
    for target in (serve_addresses, serve_routers, serve_ports, *(lambda n, a=a: serve_echo(n, a) for a in (FAR4, FAR6)),
                   *(lambda n, a=a: serve_streams(n, a) for a in (FAR4, FAR6))):
        threading.Thread(target=target, args=(n,), daemon=True).start()
    say("serving")
    threading.Event().wait()


def serve_addresses(n):
    """A DHCP server (RFC 2131): 10.78.N.100 and up, for an hour."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, b"br0")
    s.bind(("", 67))
    ours, given, names = bytes([10, 78, n, 1]), {}, {1: "discover", 3: "request", 4: "decline", 7: "release"}
    while True:
        m = s.recv(4096)
        if len(m) < 241 or m[0] != 1 or m[236:240] != b"\x63\x82\x53\x63":
            continue
        options, at = {}, 240
        while at + 1 < len(m) and m[at] != 255:
            if m[at] == 0:
                at += 1
                continue
            options[m[at]] = m[at + 2:at + 2 + m[at + 1]]
            at += 2 + m[at + 1]
        kind, xid = options.get(53, b"\0")[0], m[4:8]
        theirs = given.setdefault(m[28:34], bytes([10, 78, n, 100 + len(given)]))
        wanted = options.get(50) or (m[12:16] if m[12:16] != b"\0" * 4 else b"")
        say(f"dhcp {names.get(kind, kind)} {xid.hex()} of {m[28:34].hex(':')}" + (f" wants {'.'.join(map(str, wanted))}" if wanted else ""))
        how = settings(n)
        if kind == 1:
            answer = 2
        elif kind == 3 and options.get(54, ours) == ours:
            answer = 5 if wanted == theirs else 6 if how.get("nak", True) else 0
        else:
            answer = 0
        if not answer:
            continue
        reply = (b"\x02\x01\x06\0" + xid + b"\0\0\x80\0" + b"\0" * 4 + (b"\0" * 4 if answer == 6 else theirs)
                 + b"\0" * 8 + m[28:44] + b"\0" * 192 + m[236:240] + bytes([53, 1, answer, 54, 4]) + ours)
        if answer != 6:
            reply += (b"\x33\x04" + struct.pack("!I", 3600) + b"\x01\x04\xff\xff\xff\0" + b"\x03\x04" + ours)

        def send(reply=reply, answer=answer, xid=xid, theirs=theirs):
            try:
                s.sendto(reply + b"\xff", ("255.255.255.255", 68))
                say(f"dhcp {({2: 'offer', 5: 'ack', 6: 'nak'})[answer]} {xid.hex()} {'.'.join(map(str, theirs))}")
            except OSError as e:
                say(f"dhcp answer not sent: {e}")
        if answer == 2 and how.get("offer"):
            threading.Timer(how["offer"], send).start()
        else:
            send()


def serve_routers(n):
    """A router's announcement (RFC 4861) for each question, and at no other
    time: on a real network it comes by itself once in some minutes."""
    index = socket.if_nametoindex("br0")
    s = socket.socket(socket.AF_INET6, socket.SOCK_RAW, socket.IPPROTO_ICMPV6)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, b"br0")
    for name in (socket.IPV6_MULTICAST_HOPS, socket.IPV6_UNICAST_HOPS):
        s.setsockopt(socket.IPPROTO_IPV6, name, 255)
    s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_IF, index)
    s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_JOIN_GROUP, socket.inet_pton(socket.AF_INET6, "ff02::2") + struct.pack("@I", index))
    prefix = socket.inet_pton(socket.AF_INET6, f"fd78:0:0:{n}::")
    announce = (struct.pack("!BBHBBHII", 134, 0, 0, 64, 0, 1800, 0, 0)
                + struct.pack("!BBBBIII", 3, 4, 64, 0xC0, 86400, 14400, 0) + prefix)
    while True:
        m, who = s.recvfrom(4096)
        if m[:1] != b"\x85":
            continue
        try:
            s.sendto(announce, ("ff02::1", 0, 0, index))
            say(f"router asked by {who[0]}, announced")
        except OSError as e:
            say(f"router asked by {who[0]}, not announced: {e}")


def serve_ports(n):
    """When a port of the switch opens and closes."""
    was = {}
    while True:
        for p in os.listdir("/sys/class/net/br0/brif"):
            try:
                with open(f"/sys/class/net/br0/brif/{p}/state") as f:
                    state = int(f.read())
            except OSError:
                continue
            if was.get(p) != state:
                was[p] = state
                say(f"port {p} {PORT_STATES[state]}")
        time.sleep(0.01)


def serve_echo(n, address):
    s = socket.socket(socket.AF_INET6 if ":" in address else socket.AF_INET, socket.SOCK_DGRAM)
    s.bind((address, ECHO))
    while True:
        try:
            data, who = s.recvfrom(100)
            s.sendto(bytes([n]) + data, who)
        except OSError:
            pass      # nobody there: another network's address


def serve_streams(n, address):
    s = socket.socket(socket.AF_INET6 if ":" in address else socket.AF_INET, socket.SOCK_STREAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind((address, STREAM))
    s.listen()

    def feed(c):
        with c:
            c.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            try:
                while True:
                    c.sendall(b"." * CHUNK)
                    time.sleep(PACE)
            except OSError:
                pass
    while True:
        c, _ = s.accept()
        threading.Thread(target=feed, args=(c,), daemon=True).start()


# --- a network, and cables to it, from outside -------------------------------

def network(n, late=False):
    """`late`: its switch has spanning tree on, and opens a port 30 s after
    the cable is in."""
    os.makedirs(RUN, exist_ok=True)
    sh("ip", "netns", "add", f"trial{n}")
    inside(n, "sh", "-ec", "for i in all default; do echo 0 > /proc/sys/net/ipv6/conf/$i/accept_dad; echo 0 > /proc/sys/net/ipv6/conf/$i/accept_ra; done; "
           # It is a router, and says so when it is asked for its hardware
           # address: networkd gives up a router that says it is none.
           "echo 1 > /proc/sys/net/ipv6/conf/all/forwarding")
    inside(n, "ip", "link", "set", "lo", "up")
    inside(n, "ip", "link", "add", "br0", "address", f"02:78:00:00:00:0{n}", "type", "bridge",
           *(["stp_state", "1", "forward_delay", "1500"] if late else ["stp_state", "0"]))
    inside(n, "ip", "address", "add", f"10.78.{n}.1/24", "dev", "br0")
    inside(n, "ip", "address", "add", f"fd78:0:0:{n}::1/64", "dev", "br0", "nodad")
    inside(n, "ip", "address", "add", f"{FAR4}/32", "dev", "lo")
    inside(n, "ip", "address", "add", f"{FAR6}/128", "dev", "lo", "nodad")
    inside(n, "ip", "link", "set", "br0", "up")
    sh("systemd-run", "--quiet", "--collect", f"--unit=trial-net{n}", f"--property=StandardOutput=append:{RUN}/net{n}.log",
       "ip", "netns", "exec", f"trial{n}", sys.executable, "-I", ME, "serve", str(n))
    until(f"network {n} serves", lambda: os.path.exists(f"{RUN}/net{n}.log") and "serving" in open(f"{RUN}/net{n}.log").read(), 15)


def tell(n, **how):
    with open(f"{RUN}/net{n}.new", "w") as f:
        json.dump(how, f)
    os.rename(f"{RUN}/net{n}.new", f"{RUN}/net{n}.json")


def cable(k, n):
    """Cable K to network N. It is not in the switch yet."""
    sh("ip", "link", "add", f"cable{k}", "address", f"02:79:00:00:00:0{k}", "type", "veth", "peer", "name", f"port{k}", "netns", f"trial{n}")
    inside(n, "ip", "link", "set", f"port{k}", "master", "br0")


def plug(k, n, is_in=True):
    inside(n, "ip", "link", "set", f"port{k}", "up" if is_in else "down")


# --- the program that decides ------------------------------------------------

def write(path, text):
    """Anew: another file under the same name."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(f"{path}~", "w") as f:
        f.write(text)
    os.rename(f"{path}~", path)


def base(card, more=""):
    """What the image would hold for a link."""
    write(f"{FILES}/50-{card}.network",
          f"[Match]\nName={card}\n\n[Network]\nDHCP=ipv4\nIPv6AcceptRA=yes\nLinkLocalAddressing=ipv6\nIPv6PrivacyExtensions=no\n{more}\n"
          "[DHCPv4]\nClientIdentifier=mac\n")


def addition(card, rank=100, more=""):
    """What our program writes: only an addition to that file."""
    write(f"{FILES}/50-{card}.network.d/10-decided.conf",
          f"[DHCPv4]\nRouteMetric={rank}\n\n[IPv6AcceptRA]\nRouteMetric={rank}\n{more}")


def reload():
    """Has the files read again; how long the answer took."""
    t = now()
    sh("busctl", "call", *NETWORKD, "Reload")
    return now() - t


def afresh(card):
    """The other command: everything of this link goes, and it begins again."""
    t = now()
    sh("busctl", "call", *NETWORKD, "ReconfigureLink", "i", str(socket.if_nametoindex(card)))
    return now() - t


def quiet():
    """NetworkManager off, and the service of ours that speaks to it."""
    sh("systemctl", "mask", "--runtime", "--now", "rouge-network.socket", "rouge-network.service", check=False)
    sh("systemctl", "stop", "NetworkManager-dispatcher.service", "NetworkManager.service")
    # The machine's own card is not part of this.
    for card in os.listdir("/sys/class/net"):
        if os.path.exists(f"/sys/class/net/{card}/device") and not os.path.exists(f"/sys/class/net/{card}/phy80211"):
            sh("ip", "address", "flush", "dev", card)
            sh("ip", "link", "set", card, "down")


def networkd(loud):
    write("/run/systemd/networkd.conf.d/50-trial.conf",
          "[Network]\nManageForeignRoutes=no\nManageForeignRoutingPolicyRules=no\nManageForeignNextHops=no\n")
    if loud:
        write("/run/systemd/system/systemd-networkd.service.d/50-trial.conf", "[Service]\nEnvironment=SYSTEMD_LOG_LEVEL=debug\n")
        sh("systemctl", "daemon-reload")
    sh("systemctl", "start", "systemd-networkd.service")


# --- what is recorded ---------------------------------------------------------

class Record:
    """Every change of an address, a route or a rule, as the kernel tells it."""

    def __init__(self):
        self.heard = []
        self.process = subprocess.Popen(["ip", "-o", "monitor", "address", "route", "rule"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        threading.Thread(target=self.read, daemon=True).start()
        time.sleep(0.3)

    def read(self):
        for line in self.process.stdout:
            self.heard.append((now(), " ".join(line.replace("\\", " ").split())))

    def since(self, t0, t1=None, *words):
        return [(t, x) for t, x in list(self.heard) if t >= t0 and (t1 is None or t <= t1) and all(w in x for w in words)]

    def first(self, t0, card, word):
        """When the card got an address that begins with `word`. One that is
        still being checked for a double (tentative) does not count."""
        for t, x in self.since(t0, None, f" {card} ", word):
            if not x.startswith("Deleted") and "tentative" not in x:
                return t
        return None


def told(n, t0, t1):
    with open(f"{RUN}/net{n}.log") as f:
        return [(t, f"network {n}: {x}") for t, x in map(json.loads, f) if t0 <= t <= t1]


def journal(t0, t1, unit="systemd-networkd"):
    out = sh("journalctl", "-b", "-u", unit, "-o", "short-monotonic", "--no-pager", timeout=120)
    found = []
    for line in out.splitlines():
        m = re.match(r"\[ *(\d+\.\d+)\] \S+ (.*)", line)
        if m and t0 <= float(m[1]) <= t1:
            found.append((float(m[1]), m[2][:220]))
    return found


class Probes:
    """A question of each family to the far host every 20 ms, each as a new
    conversation: the kernel chooses the way for each."""

    def __init__(self):
        self.sent, self.back, self.lock, self.go = {4: [], 6: []}, {4: {}, 6: {}}, threading.Lock(), True
        for family, host in ((4, FAR4), (6, FAR6)):
            s = socket.socket(socket.AF_INET6 if family == 6 else socket.AF_INET, socket.SOCK_DGRAM)
            threading.Thread(target=self.ask, args=(family, s, host), daemon=True).start()
            threading.Thread(target=self.hear, args=(family, s), daemon=True).start()

    def ask(self, family, s, host):
        next_at = now()
        while self.go:
            t = now()
            i = len(self.sent[family])
            self.sent[family].append(t)
            try:
                s.sendto(struct.pack("!I", i), (host, ECHO))
            except OSError as e:
                with self.lock:
                    self.back[family][i] = (t, e.strerror)
            next_at = max(next_at + EVERY, now())
            time.sleep(max(0, next_at - now()))

    def hear(self, family, s):
        while self.go:
            try:
                data = s.recv(100)
            except OSError:
                time.sleep(0.005)
                continue
            with self.lock:
                self.back[family][struct.unpack("!I", data[1:5])[0]] = (now(), data[0])

    def window(self, family, t0, t1):
        """Each probe sent then: when, and which network answered (a number),
        or why it was not sent, or None."""
        with self.lock:
            back = dict(self.back[family])
        return [(t, back.get(i, (None, None))[1]) for i, t in enumerate(list(self.sent[family])) if t0 <= t <= t1]

    def lost(self, family, t0, t1):
        """How many got no answer, and the longest time without one."""
        lost, longest, last = 0, 0.0, None
        for t, who in self.window(family, t0, t1):
            if isinstance(who, int):
                longest = max(longest, t - last) if last is not None else longest
                last = t
            else:
                lost += 1
        end = [t for t, _ in self.window(family, t0, t1)][-1:]
        if end:
            longest = max(longest, end[0] - (t0 if last is None else last))
        return lost, longest

    def lines(self, family, t0, t1):
        """The same as lines: from when to when who answered."""
        out, was = [], object()
        for t, who in self.window(family, t0, t1):
            if who != was:
                out.append((t, f"probe IPv{family}: " + (f"answered by network {who}" if isinstance(who, int) else f"LOST ({who or 'no answer'})")))
                was = who
        return out


class Stream:
    """A download that goes on. Its longest silence."""

    def __init__(self, family):
        self.family, self.at, self.gaps, self.end = family, None, [], None
        self.s = socket.create_connection((FAR6 if family == 6 else FAR4, STREAM), timeout=5)
        self.s.settimeout(None)
        self.at = now()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        try:
            while True:
                data = self.s.recv(65536)
                t = now()
                if not data:
                    self.end = "closed"
                    return
                if t - self.at > 0.1:
                    self.gaps.append((self.at, t - self.at))
                self.at = t
        except OSError as e:
            self.end = e.strerror or str(e)

    def silence(self, t0):
        return max([g for t, g in list(self.gaps) if t + g >= t0] + [now() - self.at])

    def close(self):
        try:
            self.s.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        self.s.close()


def show(title, t0, *lists):
    print(f"\n== {title}")
    for t, x in sorted((e for es in lists for e in es), key=lambda e: e[0]):
        print(f"  {t - t0:8.3f} {x}")
    sys.stdout.flush()


RESULT = {"checks": {}, "rounds": {}}


def round_done(part, facts, ok, why=""):
    RESULT["rounds"].setdefault(part, []).append({**facts, "ok": ok})
    print(f"-- {part} {len(RESULT['rounds'][part])}: {'ok' if ok else 'NOT OK'} "
          + " ".join(f"{k}={round(v, 3) if isinstance(v, float) else v}" for k, v in facts.items()) + (f" ({why})" if why else ""), flush=True)


def spread(values):
    values = sorted(v for v in values if v is not None)
    return f"{len(values)} times: least {values[0]:.3f}, half {values[len(values) // 2]:.3f}, most {values[-1]:.3f}" if values else "never"


def ended():
    for part, rounds in RESULT["rounds"].items():
        RESULT["checks"][f"{part}: {len(rounds)} of {len(rounds)}"] = all(r["ok"] for r in rounds)
        print(f"\n[{part}] {sum(r['ok'] for r in rounds)} of {len(rounds)} ok")
        for k in rounds[0]:
            if k != "ok" and all(isinstance(r.get(k), (int, float, type(None))) for r in rounds):
                print(f"  {k}: {spread([r.get(k) for r in rounds])}")
    print(json.dumps(RESULT))


# --- 1. a switch that opens its port late --------------------------------------

def forget():
    """networkd starts again and remembers no address: a first visit. With an
    earlier address it asks for that one first, so that its later questions
    come at other times (about 3, 8, 16 and 33 s, not 0, 4, 12, 28 and 60)."""
    sh("systemctl", "stop", "systemd-networkd.service")
    sh("find", "/run/systemd/netif", "/var/lib/systemd/network", "-type", "f", "-delete", check=False)
    sh("systemctl", "reset-failed", "systemd-networkd.service", check=False)
    sh("systemctl", "start", "systemd-networkd.service")


def part_first(rounds):
    part_slow(rounds, first=True)


def part_slow(rounds, first=False):
    network(1, late=True)
    cable(1, 1)
    base("cable1")
    addition("cable1")
    networkd(loud=rounds == 1 or first)
    record = Record()
    few = max(1, rounds // 4)
    for name, how, again, times in (("written anew every 5 s, a first visit", {}, True, rounds),
                                    ("left alone, a first visit", {}, False, rounds)) if first else (("written anew every 5 s", {}, True, rounds), ("offer after 4 s", {"offer": 4}, True, few),
                                    ("offer after 10 s", {"offer": 10}, True, few), ("left alone", {}, False, min(3, rounds)),
                                    ("left alone, offer after 10 s", {"offer": 10}, False, min(3, rounds))):
        tell(1, **how)
        for i in range(times):
            plug(1, 1, False)
            until("the old address is gone", lambda: not sh("ip", "-o", "address", "show", "dev", "cable1", "scope", "global"), 20, 0.1)
            if first:
                forget()
            time.sleep(1)
            t0 = now()
            plug(1, 1)
            up = until("the link is up", lambda: open("/sys/class/net/cable1/operstate").read().strip() == "up" and now(), 10, 0.005)
            written = []
            got = None
            while now() < up + 100:
                got = record.first(t0, "cable1", "inet 10.78.")
                if got:
                    break
                due = up + 5 * (len(written) + 1)
                if again and due <= up + 45 and now() >= due:
                    addition("cable1")
                    took = reload()
                    written.append((now(), f"written anew and read again ({took:.3f} s)"))
                time.sleep(0.01)
            got6 = until("", lambda: record.first(t0, "cable1", "inet6 fd78:"), 15)
            opened = next((t for t, x in told(1, t0, now()) if x.endswith("port1 open")), None)
            facts = {"opened": opened and opened - up, "ipv4_after_opening": got and opened and got - opened,
                     "ipv6_after_opening": got6 and opened and got6 - opened, "ipv4_after_link": got and got - up, "written": len(written)}
            limit = 6 if name.startswith("written") else 60
            ok = bool(got and opened and (got - opened <= limit if name.startswith("written") else got - up <= limit))
            round_done(name, facts, ok or not again)
            if i == 0 or not (ok or not again):
                show(f"{name}, from the link's coming up", up, [(up, "link up")], written, record.since(t0), told(1, t0, now()),
                     journal(t0, now()) if rounds == 1 or first else [])


# --- 2. written anew under traffic ---------------------------------------------

def joined(record, t0, card, n, seconds=30):
    until(f"{card} has its addresses", lambda: record.first(t0, card, f"inet 10.78.{n}.") and record.first(t0, card, "inet6 fd78:"), seconds)


def part_again(rounds):
    network(1)
    cable(1, 1)
    base("cable1")
    addition("cable1")
    networkd(loud=rounds == 1)
    record, t0 = Record(), now()
    plug(1, 1)
    joined(record, t0, "cable1", 1)
    show("joined", t0, record.since(t0), told(1, t0, now()), journal(t0, now()) if rounds == 1 else [])
    probes, streams = Probes(), [Stream(4), Stream(6)]
    time.sleep(2)
    for i in range(rounds):
        t = now()
        addition("cable1")
        took = reload()
        time.sleep(2)
        time.sleep(0.3)
        gone = [x for _, x in record.since(t, t + 2, "Deleted")]
        lost = {f: probes.lost(f, t - 0.1, t + 2) for f in (4, 6)}
        silence = [s.silence(t) for s in streams]
        facts = {"reload": took, "lost_ipv4": lost[4][0], "lost_ipv6": lost[6][0], "gap_ipv4": lost[4][1], "gap_ipv6": lost[6][1],
                 "silence_ipv4": silence[0], "silence_ipv6": silence[1], "taken_away": len(gone)}
        ok = (not any(re.search(r"inet6? (10\.78|fd78)", x) for x in gone) and max(lost[4][1], lost[6][1], *silence) <= 1
              and not any(s.end for s in streams))
        round_done("written anew", facts, ok, " / ".join(gone))
        if i == 0 or not ok:
            show("written anew under two downloads", t, [(t, "written anew")], record.since(t, t + 2), told(1, t, t + 2),
                 probes.lines(4, t - 0.1, t + 2), probes.lines(6, t - 0.1, t + 2), journal(t, t + 2) if rounds == 1 else [])
    print("downloads:", [s.end or "still running" for s in streams])


# --- 3. which of two comes first -------------------------------------------------

def own_way(k):
    """What has come in by a cable goes back out by it: a table of its own for
    what carries this link's address."""
    return (f"\n[Route]\nGateway=_dhcp4\nTable={1000 + k}\n\n[Route]\nGateway=_ipv6ra\nTable={1000 + k}\n"
            f"\n[RoutingPolicyRule]\nFrom=10.78.{k}.0/24\nTable={1000 + k}\nPriority=100\n"
            f"\n[RoutingPolicyRule]\nFrom=fd78:0:0:{k}::/64\nTable={1000 + k}\nPriority=100\n")


def part_rank(rounds):
    for k in (1, 2):
        network(k)
        cable(k, k)
        base(f"cable{k}")
        addition(f"cable{k}", 100 * k)
    networkd(loud=rounds == 1)
    record, t0 = Record(), now()
    for k in (1, 2):
        plug(k, k)
        joined(record, t0, f"cable{k}", k)
    probes = Probes()
    time.sleep(1)
    for name, more in (("rank only", lambda k: ""), ("rank, and a table for each link", own_way)):
        for k in (1, 2):
            addition(f"cable{k}", 100 * k, more(k))
        reload()
        time.sleep(3)
        print(f"\n[{name}: routes and rules before]\n" + sh("ip", "route") + "\n" + sh("ip", "-6", "route") + "\n" + sh("ip", "rule") + "\n" + sh("ip", "-6", "rule"))
        # The first is there to compare: its old connections stall.
        for i in range(2 * (rounds if name != "rank only" else min(rounds, 3))):
            first, then = (1, 2) if i % 2 == 0 else (2, 1)
            streams = [Stream(4), Stream(6)]
            time.sleep(0.5)
            t = now()
            addition("cable1", 300 if then == 2 else 100, more(1))
            took = reload()
            time.sleep(4.3)
            facts, ok = {"reload": took}, True
            for f in (4, 6):
                answers = probes.window(f, t, t + 4)
                old = [at for at, who in answers if who != then]
                lost, gap = probes.lost(f, t - 0.1, t + 4)
                facts |= {f"new_after_ipv{f}": (max(old) - t if old else 0.0) if answers[-1][1] == then else None, f"lost_ipv{f}": lost, f"gap_ipv{f}": gap}
                ok = ok and facts[f"new_after_ipv{f}"] is not None and facts[f"new_after_ipv{f}"] <= (1 if f == 4 else 2) and gap <= (1 if f == 4 else 2)
            for s in streams:
                facts[f"old_silent_ipv{s.family}"] = s.silence(t)
                ok = ok and s.silence(t) <= 2 and not s.end
                s.close()
            facts["addresses_gone"] = len([1 for _, x in record.since(t, t + 4, "Deleted") if re.search(r"inet6? (10\.78|fd78)", x)])
            ok = ok and not facts["addresses_gone"]
            round_done(f"{name}: {'cable 1 goes behind' if then == 2 else 'cable 1 comes first again'}", facts, ok)
            if i < 2 or (not ok and i < 6):
                show(f"{name}: from cable {first} to cable {then}", t, [(t, "written anew")], record.since(t, t + 4), told(1, t, t + 4),
                     told(2, t, t + 4), probes.lines(4, t - 0.1, t + 4), probes.lines(6, t - 0.1, t + 4), journal(t, t + 4) if rounds == 1 and i < 2 else [])


# --- Wi-Fi ----------------------------------------------------------------------

def air():
    spec = importlib.util.spec_from_file_location("network_radios", os.path.join(os.path.dirname(ME), "network-radios.py"))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


class Radios:
    """Radio 0 is the computer's; each other one stands in a network."""

    def __init__(self, places):
        self.m, self.places = air(), places
        sh("modprobe", "mac80211_hwsim", f"radios={len(places) + 1}")
        names = lambda: sorted(c for c in os.listdir("/sys/class/net") if os.path.exists(f"/sys/class/net/{c}/phy80211"))
        until("the radios", lambda: len(names()) == len(places) + 1, 15)
        self.cards = names()
        for card, n in zip(self.cards[1:], places):
            self.m.AIR = f"trial{n}"
            with open(f"/sys/class/net/{card}/phy80211/index") as f:
                self.m.to_the_air(int(f.read()))

    def station(self, r, name, kind="wpa2"):
        card, n = self.cards[r], self.places[r - 1]
        self.stop(r)
        lines = [f'ssid="{name}"', "mode=2", f"frequency={self.m.CHANNELS[r - 1]}", *self.m.KINDS[kind]]
        if kind in ("wpa2", "both"):
            lines.append(f'psk="{PASSWORD}"')
        if kind in ("wpa3", "both"):
            lines.append(f'sae_password="{PASSWORD}"')
        write(f"{RUN}/station{r}.conf", "\n".join([f"ctrl_interface={RUN}/ctrl{r}", "sae_pwe=2", "network={", *lines, "}", ""]))
        inside(n, "ip", "link", "set", card, "nomaster", check=False)
        sh("systemd-run", "--quiet", "--collect", f"--unit=trial-station{r}", "ip", "netns", "exec", f"trial{n}",
           "wpa_supplicant", "-i", card, "-D", "nl80211", "-b", "br0", "-c", f"{RUN}/station{r}.conf")
        until(f"base station {r}", lambda: "wpa_state=COMPLETED" in sh("wpa_cli", "-p", f"{RUN}/ctrl{r}", "-i", card, "status", check=False), 20, 0.1)
        inside(n, "ip", "link", "set", card, "master", "br0")
        return inside(n, "cat", f"/sys/class/net/{card}/address")

    def stop(self, r):
        sh("systemctl", "stop", f"trial-station{r}.service", check=False)


class Helper:
    """The Wi-Fi helper over the bus, and what it says."""

    def __init__(self, card):
        self.heard = []
        self.process = subprocess.Popen(["busctl", "--json=short", "monitor", f"--match=type='signal',sender='{HELPER}'"],
                                        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, errors="replace")
        threading.Thread(target=self.read, daemon=True).start()
        time.sleep(0.5)
        self.path = self.call("/fi/w1/wpa_supplicant1", HELPER, "CreateInterface", "a{sv}", "2", "Ifname", "s", card, "Driver", "s", "nl80211")[0]

    def read(self):
        for line in self.process.stdout:
            t = now()
            try:
                m = json.loads(line)
                data = m["payload"]["data"]
            except (ValueError, KeyError, TypeError):
                continue
            if m.get("member") == "PropertiesChanged":
                for changed in data:
                    if isinstance(changed, dict):
                        for k, v in changed.items():
                            if k in ("State", "CurrentBSS", "DisconnectReason", "RoamTime", "RoamComplete", "AuthStatusCode", "AssocStatusCode"):
                                self.heard.append((t, f"helper: {k} {v.get('data')}"))
            elif m.get("member") not in ("BSSAdded", "BSSRemoved", "NetworkAdded", "NetworkRemoved", "NetworkSelected"):
                self.heard.append((t, f"helper: {m.get('member')} {json.dumps(data)[:120]}"))

    def call(self, path, interface, method, *args):
        out = sh("busctl", "--json=short", "call", HELPER, path, interface, method, *args)
        return json.loads(out)["data"] if out else []

    def since(self, t0, t1=None):
        return [(t, x) for t, x in list(self.heard) if t >= t0 and (t1 is None or t <= t1)]

    def join(self, name, kind="wpa2"):
        how = {"wpa2": ("WPA-PSK", 0), "wpa3": ("SAE", 2), "both": ("WPA-PSK SAE", 1), "open": ("NONE", 0), "owe": ("OWE", 2)}[kind]
        words = ["ssid", "s", name, "key_mgmt", "s", how[0], "ieee80211w", "i", str(how[1])]
        if kind in ("wpa2", "wpa3", "both"):
            words += ["psk", "s", PASSWORD, "proto", "s", "RSN"]
        t = now()
        network = self.call(self.path, HELPER_CARD, "AddNetwork", "a{sv}", str(len(words) // 3), *words)[0]
        self.call(self.path, HELPER_CARD, "SelectNetwork", "o", network)
        return t, network

    def is_joined(self, t0):
        """When it first said so after t0."""
        return next((t for t, x in self.since(t0) if x == "helper: State completed"), None)

    def leave(self, network):
        self.call(self.path, HELPER_CARD, "Disconnect")
        self.call(self.path, HELPER_CARD, "RemoveNetwork", "o", network)

    def look(self):
        t = now()
        self.call(self.path, HELPER_CARD, "Scan", "a{sv}", "1", "Type", "s", "active")
        until("", lambda: any("ScanDone" in x for _, x in self.since(t)), 15, 0.1)
        time.sleep(0.5)


# --- 4. from one base station to another ------------------------------------------

def move(name, helper, record, probes, card, nets, to, address, again, loud, limit, raw, clean=False):
    """`clean`: once the address turns out to be of another range than before,
    the link begins afresh."""
    helper.look()
    time.sleep(1)
    before = set(re.findall(r"inet (10\.78\.\d+)\.", sh("ip", "-o", "address", "show", "dev", card)))
    t = now()
    helper.call(helper.path, HELPER_CARD, "Roam", "s", address)
    moved = until("", lambda: helper.is_joined(t), 15, 0.005)
    written = []
    if again and moved:
        addition(card)
        took = reload()
        written.append((now(), f"written anew and read again ({took:.3f} s)"))
        other = lambda: [x for _, x in record.since(t, None, f" {card} ", "inet 10.78.") if not x.startswith("Deleted")
                         and re.search(r"inet (10\.78\.\d+)\.", x)[1] not in before]
        if clean and until("", other, 5, 0.005):
            took = afresh(card)
            written.append((now(), f"another range: begun afresh ({took:.3f} s)"))
    time.sleep(8.3)
    end = t + 8
    facts, ok = {"moved_after": moved and moved - t}, bool(moved)
    for f in (4, 6):
        answers = probes.window(f, t, end)
        right = [at for at, who in answers if who == to]
        # From when on every probe is answered by the network it is on now.
        steady = None
        for at, who in reversed(answers):
            if who != to:
                break
            steady = at
        facts |= {f"right_after_ipv{f}": steady and steady - t, f"lost_ipv{f}": probes.lost(f, t - 0.1, end)[0], f"gap_ipv{f}": probes.lost(f, t - 0.1, end)[1]}
        ok = ok and bool(right) and steady is not None and facts[f"right_after_ipv{f}"] <= limit
    facts["addresses_gone"] = len([1 for _, x in record.since(t, end, "Deleted") if re.search(r"inet6? (10\.78|fd78)", x)])
    held = sh("ip", "-o", "address", "show", "dev", card)
    facts["old_range_left"] = len([1 for n in nets if n != to for w in (f"inet 10.78.{n}.", f"inet6 fd78::{n}:", f"inet6 fd78:0:0:{n}:") if w in held])
    round_done(name, facts, ok if again else True)
    if raw or (again and not ok):
        show(name, t, [(t, "told to move")], written, helper.since(t, end), record.since(t, end), *(told(n, t, end) for n in nets),
             probes.lines(4, t - 0.1, end), probes.lines(6, t - 0.1, end), journal(t, end) if loud else [])
        print(sh("ip", "-o", "address", "show", "dev", card))
        print(sh("ip", "route") + "\n" + sh("ip", "-6", "route"))


def part_moves(rounds):
    network(1)
    network(2)
    radios = Radios([1, 1, 2])
    card = radios.cards[0]
    same = [radios.station(1, "trial-same"), radios.station(2, "trial-same")]
    base(card, "IgnoreCarrierLoss=10s\n")
    addition(card)
    networkd(loud=rounds == 1)
    record, helper = Record(), Helper(card)
    t, net = helper.join("trial-same")
    until("on the network", lambda: helper.is_joined(t), 30)
    joined(record, t, card, 1)
    show("joined", t, helper.since(t), record.since(t), told(1, t, now()), journal(t, now()) if rounds == 1 else [])
    probes = Probes()
    on = 0 if helper_bss(helper).lower() == same[0].lower() else 1
    raws = {}

    def go(name, to, address, again, limit, clean=False):
        raws[name] = raws.get(name, 0) + 1
        move(name, helper, record, probes, card, (1, 2), to, address, again, rounds == 1, limit, raws[name] <= 2, clean)
    for again, times in ((True, rounds), (False, 1)):
        for _ in range(times):
            on = 1 - on
            go("one address range, " + ("written anew" if again else "left alone"), 1, same[on], again, 1)
    helper.leave(net)
    time.sleep(12)
    print("\n[after leaving]\n" + sh("ip", "-o", "address", "show", "dev", card))
    radios.stop(2)
    two = [radios.station(1, "trial-two"), radios.station(3, "trial-two")]
    helper.look()
    t, net = helper.join("trial-two")
    until("on the other network", lambda: helper.is_joined(t), 30)
    until("an address there", lambda: record.first(t, card, "inet 10.78."), 30)
    time.sleep(2)
    show("joined the other", t, helper.since(t), record.since(t), told(1, t, now()), told(2, t, now()), journal(t, now()) if rounds == 1 else [])
    on = 0 if helper_bss(helper).lower() == two[0].lower() else 1
    few = max(2, rounds // 4)
    for name, nak, again, times, clean in (("two address ranges, written anew", True, True, few, False),
                                           ("two address ranges, written anew, then afresh", True, True, max(2, rounds), True),
                                           ("two address ranges, no refusal, written anew, then afresh", False, True, few, True),
                                           ("two address ranges, left alone", True, False, 2, False)):
        for n in (1, 2):
            tell(n, nak=nak)
        for _ in range(times):
            on = 1 - on
            go(name, on + 1, two[on], again, 5, clean)
            if not again or not clean:
                # Back in order for the next one.
                sh("networkctl", "reconfigure", card)
                time.sleep(5)


def helper_bss(helper):
    path = json.loads(sh("busctl", "--json=short", "get-property", HELPER, helper.path, HELPER_CARD, "CurrentBSS"))["data"]
    return bytes(json.loads(sh("busctl", "--json=short", "get-property", HELPER, path, f"{HELPER}.BSS", "BSSID"))["data"]).hex(":")


# --- 5. what is not networkd's -------------------------------------------------------

def foreign():
    """What the other program made, without the ages that change by themselves."""
    out = "\n".join([sh("ip", "-o", "route", "show", "table", "all", timeout=120), sh("ip", "-6", "-o", "route", "show", "table", "all", timeout=120),
                     sh("ip", "-o", "rule"), sh("ip", "-6", "-o", "rule"), sh("ip", "nexthop"), sh("ip", "-o", "address", "show", "dev", "tunnel0")])
    ours = lambda x: "proto dhcp" in x or "proto ra" in x or "proto kernel" in x
    return sorted(re.sub(r" expires \S+| (valid|preferred)_lft \S+", "", x) for x in out.splitlines() if x.strip() and not ours(x))


def part_others(rounds):
    network(1)
    cable(1, 1)
    base("cable1")
    addition("cable1")
    networkd(loud=False)
    record, t = Record(), now()
    plug(1, 1)
    joined(record, t, "cable1", 1)
    sh("ip", "link", "add", "other0", "type", "veth", "peer", "name", "other1")
    for c in ("other0", "other1"):
        sh("ip", "link", "set", c, "up")
    sh("ip", "address", "add", "10.201.0.1/16", "dev", "other0")
    sh("ip", "tuntap", "add", "mode", "tun", "name", "tunnel0")
    sh("ip", "address", "add", "10.200.0.1/24", "dev", "tunnel0")
    sh("ip", "address", "add", "fd99::1/64", "dev", "tunnel0")
    sh("ip", "link", "set", "tunnel0", "up")
    many = "".join(f"route add 172.{16 + i // 250 // 250}.{i // 250 % 250}.{i % 250}/32 via 10.201.0.2 dev other0 proto static\n" for i in range(9000))
    many += "".join(f"route add fd55::{i:x}/128 dev other0 proto static\n" for i in range(1000))
    many += ("route add default dev tunnel0 table 51820 proto static\nroute add 203.0.113.7/32 via 10.78.1.1 dev cable1 proto static\n"
             "rule add from 10.200.0.0/24 lookup 51820 priority 200\nrule add from all lookup main suppress_prefixlength 0 priority 199\n"
             "nexthop add id 77 via 10.78.1.1 dev cable1 proto static\n")
    print(sh("ip", "-batch", "-", stdin=many, timeout=120))
    before = foreign()
    print(f"foreign lines before: {len(before)}")
    print("\n".join(x for x in before if "172." not in x and "fd55:" not in x))
    probes = Probes()
    time.sleep(2)

    def one(name, act):
        t = now()
        act()
        back = until("", lambda: "routable" in sh("networkctl", "--no-pager", "status", "cable1", check=False) and now(), 60, 0.1)
        time.sleep(3.3)
        after = foreign()
        missing, new = sorted(set(before) - set(after)), sorted(set(after) - set(before))
        gone = [x for _, x in record.since(t, None, "Deleted", "cable1") if re.search(r"inet6? (10\.78|fd78)", x)]
        end = now() - 0.3
        lost = {f: probes.lost(f, t - 0.1, end) for f in (4, 6)}
        facts = {"routable_after": back and back - t, "foreign_missing": len(missing), "foreign_new": len(new), "own_addresses_gone": len(gone),
                 "lost_ipv4": lost[4][0], "lost_ipv6": lost[6][0], "gap_ipv4": lost[4][1], "gap_ipv6": lost[6][1]}
        ok = bool(back) and not missing and not gone and max(lost[4][1], lost[6][1]) <= 1
        round_done(name, facts, ok if "default settings" not in name else True)
        if len(RESULT["rounds"][name]) == 1 or not ok:
            show(name, t, [(t, name)], [e for e in record.since(t, end) if "172." not in e[1] and "fd55:" not in e[1]][:60], told(1, t, end),
                 probes.lines(4, t - 0.1, end), probes.lines(6, t - 0.1, end), journal(t, end)[:40],
                 journal(t, end, "systemd-networkd-persistent-storage"))
            print(f"missing: {missing[:12]}\nnew: {new[:12]}")
    for _ in range(rounds):
        one("restart", lambda: sh("systemctl", "restart", "systemd-networkd.service"))
    for _ in range(max(1, rounds // 5)):
        one("killed", lambda: sh("systemctl", "kill", "-s", "KILL", "systemd-networkd.service"))
        sh("systemctl", "reset-failed", check=False)
    # Its companion's stop command asks networkd, which cannot start before
    # that command has ended.
    write("/run/systemd/system/systemd-networkd-persistent-storage.service.d/50-trial.conf", "[Service]\nExecStop=\n")
    sh("systemctl", "daemon-reload")
    for _ in range(max(1, rounds // 2)):
        sh("ip", "route", "replace", "203.0.113.7/32", "via", "10.78.1.1", "dev", "cable1", "proto", "static")
        one("killed, its companion without a stop command", lambda: sh("systemctl", "kill", "-s", "KILL", "systemd-networkd.service"))
        sh("systemctl", "reset-failed", check=False)
    os.unlink("/run/systemd/networkd.conf.d/50-trial.conf")
    one("restart with networkd's default settings", lambda: sh("systemctl", "restart", "systemd-networkd.service"))


# --- 6. the Wi-Fi helper under its own user -------------------------------------------

OWN_USER = """[Service]
User=rouge-wifi
AmbientCapabilities=CAP_NET_ADMIN CAP_NET_RAW
CapabilityBoundingSet=CAP_NET_ADMIN CAP_NET_RAW
NoNewPrivileges=yes
"""
LOCKS = """UMask=0077
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
ProtectProc=invisible
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectKernelTunables=yes
ReadWritePaths=/proc/sys/net/ipv4/conf /proc/sys/net/ipv6/conf
ProtectControlGroups=yes
ProtectClock=yes
ProtectHostname=yes
PrivateIPC=yes
KeyringMode=private
DevicePolicy=closed
DeviceAllow=/dev/rfkill r
RestrictAddressFamilies=AF_UNIX AF_NETLINK AF_PACKET AF_INET AF_INET6
RestrictNamespaces=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
LockPersonality=yes
MemoryDenyWriteExecute=yes
SystemCallArchitectures=native
SystemCallFilter=@system-service
SystemCallFilter=~@privileged @resources
SystemCallErrorNumber=EPERM
LimitCORE=0
"""
OWN_BUS = """<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-BUS Bus Configuration 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <policy user="rouge-wifi">
    <allow own="fi.w1.wpa_supplicant1"/>
  </policy>
</busconfig>
"""


def helper_runs():
    pid = sh("systemctl", "show", "-P", "MainPID", "wpa_supplicant.service")
    with open(f"/proc/{pid}/status") as f:
        st = dict(x.split(":\t", 1) for x in f.read().splitlines() if ":\t" in x)
    return f"user {st['Uid'].split()[0]} rights {st['CapEff']} no-new-rights {st['NoNewPrivs']} filter {st['Seccomp']}"


def part_helper(rounds):
    print("[before]", helper_runs(), sh("systemctl", "cat", "wpa_supplicant.service", check=False), sep="\n")
    print(sh("systemd-sysusers", "-", stdin='u rouge-wifi - "Wi-Fi helper"\n', check=False), sh("id", "rouge-wifi", check=False))
    write("/etc/dbus-1/system.d/zz-rouge-wifi.conf", OWN_BUS)
    print("bus reads its files:", sh("busctl", "call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ReloadConfig", check=False) or "yes")
    network(1)
    network(2)
    radios = Radios([1, 1, 2])
    card = radios.cards[0]
    for name, unit in (("two rights", OWN_USER), ("two rights and the locks", OWN_USER + LOCKS)):
        write("/run/systemd/system/wpa_supplicant.service.d/50-own-user.conf", unit)
        sh("systemctl", "daemon-reload")
        sh("systemctl", "restart", "wpa_supplicant.service", check=False)
        t0 = now()
        time.sleep(2)
        try:
            print(f"\n[{name}] {helper_runs()}")
            helper = Helper(card)
        except (RuntimeError, OSError) as e:
            round_done(f"{name}: it runs", {}, False, str(e))
            print("\n".join(x for _, x in journal(t0, now(), "wpa_supplicant")))
            continue
        for kind in ("wpa2", "wpa3", "both", "open", "owe"):
            for i in range(rounds):
                if not i:
                    there = [radios.station(r, f"trial-{kind}", kind) for r in (1, 2)]
                t, net = helper.join(f"trial-{kind}", kind)
                got = until("", lambda: helper.is_joined(t), 20)
                facts, ok = {"joined_after": got and got - t}, bool(got)
                if got:
                    helper.look()
                    on = helper_bss(helper).lower()
                    to = next(a for a in there if a.lower() != on)
                    t2 = now()
                    helper.call(helper.path, HELPER_CARD, "Roam", "s", to)
                    moved = until("", lambda: helper.is_joined(t2), 15)
                    facts["moved_after"] = moved and moved - t2
                    ok = bool(moved)
                round_done(f"{name}: {kind}", facts, ok)
                if not ok:
                    show(f"{name}: {kind}", t, helper.since(t))
                    print("\n".join(x for _, x in journal(t, now(), "wpa_supplicant")[-40:]))
                helper.leave(net)
                time.sleep(1)
        helper.call("/fi/w1/wpa_supplicant1", HELPER, "RemoveInterface", "o", helper.path)
        helper.process.kill()
        print("[its log]\n" + "\n".join(x for _, x in journal(t0, now(), "wpa_supplicant") if "CTRL-EVENT" not in x and "Trying" not in x)[-3000:])
    # As it would be with NetworkManager in place: also when NetworkManager
    # has to start it, over the bus.
    radios.station(1, "trial-nm2", "wpa2")
    radios.station(2, "trial-nm3", "wpa3")
    write("/run/NetworkManager/conf.d/99-trial.conf", "[keyfile]\nunmanaged-devices=interface-name:cable*,interface-name:port*\n")
    for name, act in (("NetworkManager starts, the helper runs", lambda: None),
                      ("NetworkManager starts, the helper was stopped", lambda: sh("systemctl", "stop", "NetworkManager.service", "wpa_supplicant.service"))):
        act()
        t = now()
        sh("systemctl", "start", "NetworkManager.service")
        until("", lambda: sh("nmcli", "-g", "GENERAL.STATE", "device", "show", card, check=False).startswith("30"), 30, 0.2)
        print(f"\n[{name}] {helper_runs()}")
        for ssid, key in (("trial-nm2", "wpa-psk"), ("trial-nm3", "sae")):
            sh("nmcli", "connection", "delete", ssid, check=False)
            print(sh("nmcli", "connection", "add", "type", "wifi", "con-name", ssid, "ifname", card, "ssid", ssid, "save", "no",
                     "wifi-sec.key-mgmt", key, "wifi-sec.psk", PASSWORD, "ipv4.method", "auto", "ipv6.method", "auto", check=False))
            t2 = now()
            out = sh("nmcli", "-w", "60", "connection", "up", ssid, check=False, timeout=90)
            address = sh("ip", "-4", "-o", "address", "show", "dev", card)
            round_done(f"{name}: {key}", {"up_after": now() - t2}, "successfully" in out and "10.78." in address, out)
    print("[the helper's log]\n" + "\n".join(x for _, x in journal(t, now(), "wpa_supplicant"))[-3000:])


def about():
    """What this machine has: a few answers that the page was missing."""
    print("[about]", sh("uname", "-r"), sh("networkctl", "--version").splitlines()[0], sh("wpa_supplicant", "-v", check=False).splitlines()[0], sep="\n")
    for f in ("/usr/bin/ModemManager", "/usr/sbin/ModemManager", "/usr/bin/usbmuxd", "/usr/sbin/usbmuxd", "/usr/bin/bluetoothctl",
              "/usr/lib/systemd/systemd-networkd", "/usr/share/dbus-1/system.d/org.freedesktop.network1.conf"):
        print(f"{'there' if os.path.exists(f) else 'not there'}: {f}")
    for m in ("ipheth", "rndis_host", "cdc_ether", "cdc_ncm", "cdc_mbim", "qmi_wwan", "bnep", "mhi_wwan_mbim"):
        print(f"driver {m}: {'there' if subprocess.run(['modinfo', m], capture_output=True).returncode == 0 else 'not there'}")
    print("networkd is", sh("systemctl", "is-enabled", "systemd-networkd.service", check=False), flush=True)


PARTS = {"slow": part_slow, "first": part_first, "again": part_again, "rank": part_rank, "moves": part_moves, "others": part_others, "helper": part_helper}


def main(args):
    if args[:1] == ["serve"] and len(args) == 2:
        serve(int(args[1]))
        return 0
    if len(args) != 2 or args[0] not in PARTS:
        print(__doc__, file=sys.stderr)
        return 2
    os.umask(0o022)
    about()
    try:
        quiet()
        PARTS[args[0]](int(args[1]))
    except (RuntimeError, OSError, subprocess.SubprocessError, ValueError, KeyError, IndexError, StopIteration) as e:
        import traceback
        traceback.print_exc()
        RESULT["checks"][f"it came to its end ({type(e).__name__})"] = False
        print(sh("ip", "-o", "address", check=False), sh("networkctl", "--no-pager", check=False), sep="\n")
        print(sh("journalctl", "-b", "-u", "systemd-networkd", "-u", "wpa_supplicant", "-u", "trial-*", "-o", "short-monotonic", "--no-pager", check=False)[-6000:])
    ended()
    sys.stdout.flush()
    os._exit(0)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
