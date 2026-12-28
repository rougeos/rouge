#!/usr/bin/env python3
"""Networks of the test's own with cables to them, inside the test machine
(T2345). A test imports this file; it is run by itself only as

    network-cables.py serve N
        What answers inside network N.

A network is a network namespace with a switch, a router and, behind the
router, one far host with a web page. Network N has the addresses 10.78.N.0/24
and fd78:0:0:N::/64, and after `renumber` 10.79.N.0/24 and fd79:0:0:N::/64.
The far hosts of all networks have the same addresses and names, and each page
says which network it is in. As behind any home router, no network knows
another's addresses.

A cable is a pair of virtual ones: `cableK` in the computer, `portK` in the
network's switch.

What answers reads its settings (`tell`) at every message, so a network can
change while the computer is on it:

    dhcp       yes, no (silent), refuse (says no to whoever renews)
    from       silent before this time (CLOCK_MONOTONIC, one clock for all
               networks)
    delay      seconds before each answer
    lease      seconds
    odd        one of ODD: how the answer differs from a proper one
    damaged    so many damaged answers before each proper one
    seed       of the damage
    names      yes, no (silent), cut (only over TCP), wrong (every name leads to
               the far host), or a number of seconds before each answer
    first_dead the first of two name servers is nobody
    routers    a list of {"last", "preference", "lifetime"}: a router each, with
               the address fe80::LAST. With "card": False it does not say the
               address of its card. Empty: no IPv6
    range      1 or 2, see above
    ahead      seconds that its time server is ahead of this machine
"""
import json
import os
import random
import socket
import struct
import subprocess
import sys
import threading
import time

ME = os.path.abspath(__file__)
RUN = "/run/rouge-test-cables"
FAR4, FAR6 = "10.99.0.1", "2001:db8:99::1"
# The far host through a translator: IPv4 addresses inside IPv6 ones (RFC
# 6052). The network has no translator; the host has this address too.
FAR64 = "64:ff9b::a63:1"
# Which addresses each name has.
NAMES = {"page.example": (FAR4, FAR6), "four.example": (FAR4, None), "six.example": (None, FAR6), "through.example": (None, FAR64)}
USUAL = {"dhcp": "yes", "from": 0, "delay": 0, "lease": 3600, "odd": "", "damaged": 0, "seed": 1, "names": "yes", "first_dead": False,
         "routers": [{"last": 1, "preference": "medium", "lifetime": 1800}], "range": 1}
COOKIE = b"\x63\x82\x53\x63"
DISCOVER, OFFER, REQUEST, DECLINE, ACK, NAK, RELEASE = 1, 2, 3, 4, 5, 6, 7
SAID = {DISCOVER: "discover", OFFER: "offer", REQUEST: "request", DECLINE: "decline", ACK: "ack", NAK: "nak", RELEASE: "release"}
now = time.monotonic


def sh(*argv, check=True, timeout=60, stdin=None):
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", timeout=timeout, input=stdin)
    if check and r.returncode != 0:
        raise RuntimeError(f"{' '.join(argv)}: {r.returncode}: {r.stdout.strip()}")
    return r.stdout.strip()


def inside(n, *argv, **kw):
    return sh("ip", "netns", "exec", f"rouge-test-net{n}", *argv, **kw)


def until(what, test, seconds, step=0.02):
    """What `test` gives once it gives something. None after `seconds`, or an
    error that says `what`."""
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


# ---- From the computer's side ----

def network(n, late=False, **settings):
    """LATE: its switch opens a port 30 s after the cable is in, as one with
    spanning tree does."""
    os.makedirs(RUN, exist_ok=True)
    tell(n, **settings)
    sh("ip", "netns", "add", f"rouge-test-net{n}")
    # A router, and it says so when it is asked for its hardware address:
    # networkd gives up one that says it is none.
    inside(n, "sh", "-ec", "cd /proc/sys/net/ipv6/conf; for i in all default; do echo 0 > $i/accept_dad; echo 0 > $i/accept_ra; done; echo 1 > all/forwarding")
    inside(n, "ip", "link", "set", "lo", "up")
    inside(n, "ip", "link", "add", "br0", "address", f"02:78:00:00:00:{n:02x}", "type", "bridge",
           *(["stp_state", "1", "forward_delay", "1500"] if late else ["stp_state", "0"]))
    # The third is the router that stands outside the network (ODD).
    for a in (f"10.78.{n}.1/24", f"fd78:0:0:{n}::1/64", "10.66.6.1/32"):
        inside(n, "ip", "address", "add", a, "dev", "br0", *(["nodad"] if ":" in a else []))
    for a in (f"{FAR4}/32", f"{FAR6}/128", f"{FAR64}/128"):
        inside(n, "ip", "address", "add", a, "dev", "lo", *(["nodad"] if ":" in a else []))
    inside(n, "ip", "link", "set", "br0", "up")
    sh("systemd-run", "--quiet", "--collect", f"--unit=rouge-test-net{n}", f"--property=StandardOutput=append:{RUN}/{n}.log",
       "ip", "netns", "exec", f"rouge-test-net{n}", sys.executable, "-I", ME, "serve", str(n))
    until(f"network {n} answers", lambda: os.path.exists(f"{RUN}/{n}.log") and "serving" in open(f"{RUN}/{n}.log").read(), 15)


def tell(n, **settings):
    """What is not named is as usual again."""
    with open(f"{RUN}/{n}.new", "w") as f:
        json.dump({**USUAL, **settings}, f)
    os.rename(f"{RUN}/{n}.new", f"{RUN}/{n}.json")


def renumber(n, to=2):
    """The router starts again with other addresses, and says nothing of the
    old ones."""
    for r, act in ((3 - to, "del"), (to, "add")):
        for a in (f"10.{77 + r}.{n}.1/24", f"fd{77 + r}:0:0:{n}::1/64"):
            inside(n, "ip", "address", act, a, "dev", "br0", *(["nodad"] if ":" in a and act == "add" else []))
    tell(n, range=to)


def holds(n, last, is_held=True):
    """Another device on the network has this address."""
    inside(n, "ip", "address", "add" if is_held else "del", f"10.78.{n}.{last}/32", "dev", "br0")


def cable(k, n):
    """It is not in the switch yet: see `plug`."""
    sh("ip", "link", "add", f"cable{k}", "address", f"02:79:00:00:00:{k:02x}", "type", "veth", "peer", "name", f"port{k}", "netns", f"rouge-test-net{n}")
    inside(n, "ip", "link", "set", f"port{k}", "master", "br0")


def plug(k, n, is_in=True):
    inside(n, "ip", "link", "set", f"port{k}", "up" if is_in else "down")


def heard(n, since=0):
    """What network N has said and heard: (when, what)."""
    with open(f"{RUN}/{n}.log") as f:
        return [(t, x) for t, x in map(json.loads, f) if t >= since]


# ---- Inside a network ----

def say(text):
    print(json.dumps([now(), text]), flush=True)


def settings(n):
    with open(f"{RUN}/{n}.json") as f:
        return json.load(f)


def serve(n):
    for target in (addresses, routers, ports, *(lambda n, a=a: pages(n, a) for a in (FAR4, FAR6, FAR64)), *(lambda n, f=f: names(n, f) for f in (socket.AF_INET, socket.AF_INET6)),
                   names_over_tcp, clock):
        threading.Thread(target=target, args=(n,), daemon=True).start()
    time.sleep(0.2)
    say("serving")
    threading.Event().wait()


def ip(text):
    return socket.inet_aton(text)


def routes(*ways):
    """The classless routes of RFC 3442."""
    return b"".join(bytes([bits]) + ip(to)[:(bits + 7) // 8] + ip(by) for to, bits, by in ways)


# How an answer differs from a proper one: given its options and the router's
# address, the options that change. None takes one out. The words after `reply`
# are done to the whole message, in `answer`. Each has been met in the field or
# is named in a standard.
ODD = {
    "a lease of no time": lambda o, r: {51: b"\0" * 4},
    "a lease of 8 seconds": lambda o, r: {51: struct.pack("!I", 8)},
    "a lease without an end": lambda o, r: {51: b"\xff" * 4},
    "no word on the lease": lambda o, r: {51: None},
    "no network mask": lambda o, r: {1: None},
    "a mask for one address, and a router beyond it": lambda o, r: {1: b"\xff" * 4},
    "a router outside the network": lambda o, r: {3: ip("10.66.6.1")},
    "three routers, two of them nobody": lambda o, r: {3: r + r[:3] + b"\x07" + r[:3] + b"\x08"},
    "no router": lambda o, r: {3: None},
    "classless routes beside another router": lambda o, r: {121: routes(("0.0.0.0", 0, socket.inet_ntoa(r)), ("10.50.0.0", 16, socket.inet_ntoa(r))), 3: r[:3] + b"\x09"},
    "classless routes that lead nowhere else": lambda o, r: {121: routes(("10.50.0.0", 16, socket.inet_ntoa(r)))},
    "several names in the field for one": lambda o, r: {15: b"one.example two.example three.example"},
    "names with a zero at the end": lambda o, r: {12: b"computer\0", 15: b"home.example\0"},
    "this computer as the first name server": lambda o, r: {6: ip("127.0.0.1") + r},
    "nobody as the first name server": lambda o, r: {6: ip("0.0.0.0") + r},
    "junk": lambda o, r: {i: bytes(range(i % 40)) for i in (2, 13, 19, 43, 77, 120, 125, 175, 224, 252, 254)},
    "very small packets": lambda o, r: {26: struct.pack("!H", 68)},
    "somewhat small packets": lambda o, r: {26: struct.pack("!H", 1400)},
    "reply without its end": None,
    "reply with padding between": None,
    "reply with an option in two pieces": None,
    "reply with options in the names' fields": None,
    "reply with each option twice": None,
    "reply to this computer alone": None,
    "reply of two servers": None,
    "reply after a refusal of another server": None,
    # Nothing to join by.
    "reply of the older protocol": None,
    "reply to another question": None,
    "reply to another computer": None,
}
NO_ANSWER = ("reply of the older protocol", "reply to another question", "reply to another computer")


def packed(options):
    return b"".join(bytes([k, len(v)]) + v for k, v in options)


def answer(m, kind, give, router, how, server=None):
    """The messages to send for one answer to the question M."""
    odd, server = how["odd"], server or router
    o = {53: bytes([kind]), 54: server}
    if kind != NAK:
        o |= {51: struct.pack("!I", how["lease"]), 1: b"\xff\xff\xff\0", 3: router, 6: (router[:3] + b"\x09" if how["first_dead"] else b"") + router}
        o |= ODD.get(odd) and ODD[odd](o, router) or {}
    if odd == "reply of the older protocol":
        del o[53]
    o = [(k, v) for k, v in o.items() if v is not None]
    xid, card, sname, file, flags = m[4:8], m[28:44], b"\0" * 64, b"\0" * 128, b"\x80\0"
    if odd == "reply to another question":
        xid = bytes(b ^ 0x55 for b in xid)
    if odd == "reply to another computer":
        card = bytes(b ^ 0x55 for b in card[:6]) + card[6:]
    if odd == "reply with options in the names' fields":
        late = [x for x in o if x[0] in (1, 3)], [x for x in o if x[0] == 6]
        file, sname = (packed(x) + b"\xff" for x in late)
        file, sname = file.ljust(128, b"\0"), sname.ljust(64, b"\0")
        o = [x for x in o if x[0] not in (1, 3, 6)] + [(52, b"\x03")]
    body = packed(o)
    if odd == "reply with padding between":
        body = b"\0" * 40 + b"".join(packed([x]) + b"\0" * 7 for x in o)
    if odd == "reply with each option twice":
        body = packed(o + o)
    if odd == "reply with an option in two pieces":
        ways = routes(("0.0.0.0", 0, socket.inet_ntoa(router)), ("10.50.0.0", 16, socket.inet_ntoa(router)))
        body = packed(o + [(121, ways[:7]), (121, ways[7:])])
    head = b"\x02\x01\x06\0" + xid + b"\0\0" + flags + b"\0" * 4 + (b"\0" * 4 if kind == NAK else give) + b"\0" * 8 + card + sname + file + COOKIE
    return head + body + (b"" if odd == "reply without its end" else b"\xff")


def damage(good, dice):
    """The question's number stays right most of the time: a reply with
    another is passed over unread."""
    b = bytearray(good)
    for _ in range(dice.choice((1, 1, 2, 5, 20))):
        at = dice.randrange(240, len(b)) if dice.random() < 0.8 else dice.randrange(len(b))
        if not (4 <= at < 8 and dice.random() < 0.9):
            b[at] = dice.choice((0, 1, 255, dice.randrange(256)))
    cut = dice.random()
    if cut < 0.2:
        del b[dice.randrange(len(b)):]
    elif cut < 0.3:
        b += dice.randbytes(dice.randrange(1, 900))
    return bytes(b) or b"\0"


def addresses(n):
    """An address server (RFC 2131). An address that was declined is not given
    again."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    for option, value in ((socket.SO_BROADCAST, 1), (socket.SO_BINDTODEVICE, b"br0"), (socket.SO_SNDBUF, 1 << 22)):
        s.setsockopt(socket.SOL_SOCKET, option, value)
    s.bind(("", 67))
    given, last, dice, spoilt = {}, 99, random.Random(), 0
    while True:
        m = s.recv(4096)
        if len(m) < 241 or m[0] != 1 or m[236:240] != COOKIE:
            continue
        options, at = {}, 240
        while at + 1 < len(m) and m[at] != 255:
            if m[at] == 0:
                at += 1
                continue
            options[m[at]] = m[at + 2:at + 2 + m[at + 1]]
            at += 2 + m[at + 1]
        how, kind, card = settings(n), options.get(53, b"\0")[0], m[28:34]
        net = bytes([10, 77 + how["range"], n])
        wanted = options.get(50) or (m[12:16] if m[12:16] != b"\0" * 4 else b"")
        say(f"{SAID.get(kind, kind)} of {card.hex(':')}" + (f" for {socket.inet_ntoa(wanted)}" if len(wanted) == 4 else ""))
        if kind == DECLINE or card not in given or given[card][:3] != net:
            last += 1
            given[card] = net + bytes([last])
        if kind == DECLINE or how["dhcp"] == "no" or now() < how["from"]:
            continue
        theirs, router = given[card], net + b"\x01"
        if kind == DISCOVER:
            what = OFFER
        elif kind == REQUEST and options.get(54, router) == router:
            # Whoever renews says its address where one has none that asks for it.
            what = NAK if wanted != theirs or (how["dhcp"] == "refuse" and m[12:16] == theirs) else ACK
        else:
            continue
        if what == NAK and wanted == theirs:
            last += 1
            given[card] = net + bytes([last])
        replies = [answer(m, what, theirs, router, how)]
        if how["odd"] == "reply of two servers" and what == OFFER:
            replies.append(answer(m, what, net + b"\xc8", router, how, server=net + b"\x02"))
        if how["odd"] == "reply after a refusal of another server" and what == ACK:
            replies.insert(0, answer(m, NAK, theirs, router, how, server=net + b"\x02"))
        if how["damaged"]:
            dice.seed(how["seed"] * 1000003 + spoilt)
            replies = [damage(replies[0], dice) for _ in range(how["damaged"])] + replies
            spoilt += how["damaged"]
        # To whoever has the address already, and renews it, a yes goes there
        # and a no to everybody (RFC 2131, section 4.1).
        to = socket.inet_ntoa(theirs) if what == ACK and m[12:16] == theirs else "255.255.255.255"
        if how["odd"] == "reply to this computer alone":
            to = socket.inet_ntoa(theirs)
            sh("ip", "neigh", "replace", to, "lladdr", card.hex(":"), "dev", "br0", check=False)

        def send(replies=replies, to=to, what=what, theirs=theirs):
            try:
                for r in replies:
                    s.sendto(r, (to, 68))
                say(f"{SAID[what]} {socket.inet_ntoa(theirs)}" + (f" after {len(replies) - 1} others, {spoilt} damaged so far" if len(replies) > 1 else ""))
            except OSError as e:
                say(f"answer not sent: {e}")
        if how["delay"]:
            threading.Timer(how["delay"], send).start()
        else:
            send()


def routers(n):
    """Routers that announce themselves (RFC 4861) to whoever asks, and once
    when what they say has changed: never at other times, as one speaks by
    itself only once in some minutes."""
    index = socket.if_nametoindex("br0")
    with open("/sys/class/net/br0/address") as f:
        card = bytes.fromhex(f.read().strip().replace(":", ""))
    s = socket.socket(socket.AF_INET6, socket.SOCK_RAW, socket.IPPROTO_ICMPV6)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, b"br0")
    for name in (socket.IPV6_MULTICAST_HOPS, socket.IPV6_UNICAST_HOPS):
        s.setsockopt(socket.IPPROTO_IPV6, name, 255)
    s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_IF, index)
    s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_JOIN_GROUP, socket.inet_pton(socket.AF_INET6, "ff02::2") + struct.pack("@I", index))
    s.settimeout(0.2)
    was = None
    while True:
        try:
            m, who = s.recvfrom(4096)
        except TimeoutError:
            m = b""
        try:
            how = settings(n)
        except ValueError:
            continue
        say_now = (how["routers"], how["range"])
        if m[:1] != b"\x85" and (was is None or say_now == was):
            was = say_now
            continue
        was = say_now
        for r in how["routers"]:
            prefix = socket.inet_pton(socket.AF_INET6, f"fd{77 + how['range']}:0:0:{n}::")
            flags = {"high": 0x08, "medium": 0, "low": 0x18}[r["preference"]]
            announce = (struct.pack("!BBHBBHII", 134, 0, 0, 64, flags, r["lifetime"], 0, 0)
                        + struct.pack("!BBBBIII", 3, 4, 64, 0xC0, 86400, 14400, 0) + prefix
                        # Its name server (RFC 8106).
                        + struct.pack("!BBHI", 25, 3, 0, 1800) + prefix[:15] + b"\x01"
                        # Its card's address, as nearly every router says it.
                        + (b"\x01\x01" + card if r.get("card", True) else b""))
            source = f"fe80::{r['last']}"
            sh("ip", "address", "replace", f"{source}/64", "dev", "br0", "nodad", check=False)
            try:
                s.sendmsg([announce], [(socket.IPPROTO_IPV6, socket.IPV6_PKTINFO, socket.inet_pton(socket.AF_INET6, source) + struct.pack("@I", index))],
                          0, ("ff02::1", 0, 0, index))
                say(f"router {source} announced, {r['preference']}, for {r['lifetime']} s" + (f", asked by {who[0]}" if m else ""))
            except OSError as e:
                say(f"router {source} not announced: {e}")


def ports(n):
    """When a port of the switch opens and closes."""
    states, was = ("disabled", "listening", "learning", "open", "blocking"), {}
    while True:
        for p in os.listdir("/sys/class/net/br0/brif"):
            try:
                with open(f"/sys/class/net/br0/brif/{p}/state") as f:
                    state = states[int(f.read())]
            except OSError:
                continue
            if was.get(p) != state:
                was[p] = state
                say(f"{p} {state}")
        time.sleep(0.01)


def pages(n, address):
    s = socket.socket(socket.AF_INET6 if ":" in address else socket.AF_INET, socket.SOCK_STREAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind((address, 80))
    s.listen(64)

    def give(c):
        with c:
            try:
                c.settimeout(20)
                asked = c.recv(4096)
                if b" /stream " in asked:
                    c.sendall(b"HTTP/1.0 200 OK\r\n\r\n")
                    c.settimeout(None)
                    while True:
                        c.sendall(b"." * 1000)
                        time.sleep(0.005)
                c.sendall(b"HTTP/1.0 200 OK\r\nContent-Type: text/plain\r\n\r\nnetwork %d\n" % n)
            except OSError:
                pass
    while True:
        c, who = s.accept()
        # A program that is quicker than the computer's address comes from one
        # that is good on this cable alone. Nobody further away could answer.
        if who[0].startswith("fe80:"):
            c.close()
            continue
        threading.Thread(target=give, args=(c,), daemon=True).start()


def name_answer(q, how, is_cut):
    """A name server's answer (RFC 1035) for NAMES, and that there is no other."""
    at, labels = 12, []
    while q[at]:
        labels.append(q[at + 1:at + 1 + q[at]].decode("latin1").lower())
        at += 1 + q[at]
    kind, name = struct.unpack("!H", q[at + 1:at + 3])[0], ".".join(labels)
    known = (FAR4, FAR6) if how["names"] == "wrong" else NAMES.get(name)
    found = known and {1: known[0], 28: known[1]}.get(kind)
    head = q[:2] + struct.pack("!HHHHH", 0x8180 | (0x0200 if is_cut else 0) | (0 if known else 3), 1, 1 if found and not is_cut else 0, 0, 0)
    body = q[12:at + 5]
    if found and not is_cut:
        raw = socket.inet_pton(socket.AF_INET6 if ":" in found else socket.AF_INET, found)
        body += b"\xc0\x0c" + struct.pack("!HHIH", kind, 1, 1, len(raw)) + raw
    return name, kind, head + body


def names(n, family):
    s = socket.socket(family, socket.SOCK_DGRAM)
    if family == socket.AF_INET6:
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1)
        # Answers go out from the address that was asked.
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_RECVPKTINFO, 1)
    else:
        s.setsockopt(socket.IPPROTO_IP, 8, 1)    # IP_PKTINFO
    s.bind(("", 53))
    while True:
        q, more, _, who = s.recvmsg(4096, 256)
        how = settings(n)
        try:
            name, kind, reply = name_answer(q, how, how["names"] == "cut")
        except (IndexError, struct.error):
            continue
        say(f"asked for {name} ({ {1: 'IPv4', 28: 'IPv6'}.get(kind, kind)}) over IPv{4 if family == socket.AF_INET else 6}")
        if how["names"] == "no":
            continue
        # The same interface and, as source, the address that was asked.
        level, kind_of, data = more[0]
        if family == socket.AF_INET:
            data = data[:8] + b"\0" * 4
        threading.Timer(how["names"] if isinstance(how["names"], (int, float)) else 0, lambda r=reply, w=who, d=data, a=level, b=kind_of: s.sendmsg([r], [(a, b, d)], 0, w)).start()


def names_over_tcp(n):
    s = socket.socket(socket.AF_INET6, socket.SOCK_STREAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 0)
    s.bind(("::", 53))
    s.listen(16)

    def give(c):
        with c:
            try:
                c.settimeout(20)
                while (size := c.recv(2, socket.MSG_WAITALL)):
                    name, _, reply = name_answer(c.recv(struct.unpack("!H", size)[0], socket.MSG_WAITALL), settings(n), False)
                    say(f"asked for {name} over TCP")
                    c.sendall(struct.pack("!H", len(reply)) + reply)
            except (OSError, IndexError, struct.error):
                pass
    while True:
        threading.Thread(target=give, args=(s.accept()[0],), daemon=True).start()


def clock(n):
    """The right time (RFC 4330), which is this machine's: a test sets the
    computer's own clock wrong after it has told the difference (`ahead`)."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind((FAR4, 123))
    while True:
        q, who = s.recvfrom(1024)
        if len(q) < 48:
            continue
        t = time.time() + settings(n).get("ahead", 0) + 2208988800
        stamp = struct.pack("!II", int(t), int(t % 1 * 2 ** 32))
        say("asked for the time")
        s.sendto(struct.pack("!BBbbII4s", 0x24, 1, 4, -20, 0, 0, b"TEST") + stamp + q[40:48] + stamp + stamp, who)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] != "serve":
        raise SystemExit(__doc__)
    serve(int(sys.argv[2]))
