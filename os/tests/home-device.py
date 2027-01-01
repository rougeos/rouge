"""G41's other sides (task T2333), run by person-net-guest.py as root.

    home-device.py device LINK HEARD
        A device on a home network, as a TV or a printer is one: hears the
        three groups, writes each question down (a line of JSON in HEARD) and
        answers it, over IPv4 from its address there and over IPv6 from its
        fe80:: address alone. By mDNS it gives a wrong address first, from a
        port that is not mDNS's own. SIGUSR1: it says to all that it is there.
        SIGUSR2: from now on it takes 1.5 seconds for an answer, or none again.
    home-device.py here LINK SECONDS
        A program on the computer itself: listens to the groups, and says to
        all and to every port of the relay's what a device would say, from the
        computer's own addresses and from one of that network that nobody has.
        Prints which questions it heard, and whether it heard itself.
"""
import glob
import json
import os
import re
import select
import signal
import socket
import struct
import subprocess
import sys
import time

DEVICE, PORT = "192.168.41.50", 8037
GROUPS = {5353: ("224.0.0.251", "ff02::fb"), 1900: ("239.255.255.250", "ff02::c"), 3702: ("239.255.255.250", "ff02::c")}
WSD = "http://schemas.xmlsoap.org/ws/2005/04/discovery"
SEARCH = b"HTTP/1.1 200 OK\r\nST: ssdp:all\r\nUSN: %s\r\n\r\n"
NOTIFY = b"NOTIFY * HTTP/1.1\r\nNT: upnp:rootdevice\r\nUSN: %s\r\n\r\n"


def group(link, port, six):
    """A socket for what is said to all by one kind, on LINK."""
    s = socket.socket(socket.AF_INET6 if six else socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEPORT, 1)
    name, i = GROUPS[port][six], socket.if_nametoindex(link)
    if six:
        s.bind((name, port, 0, i))
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_JOIN_GROUP, socket.inet_pton(socket.AF_INET6, name) + struct.pack("I", i))
    else:
        s.bind((name, port))
        s.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, struct.pack("4s4si", socket.inet_aton(name), bytes(4), i))
    return s


def own(link, address, port, free=False):
    """A socket that sends from ADDRESS, by LINK; `free`: also if it is nobody's."""
    six, i = ":" in address, socket.if_nametoindex(link)
    s = socket.socket(socket.AF_INET6 if six else socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    if six:
        s.setsockopt(socket.IPPROTO_IPV6, 78, int(free))  # IPV6_FREEBIND
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_IF, i)
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_HOPS, 255)
        s.bind((address, port, 0, i if address.startswith("fe80") else 0))
    else:
        s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF, struct.pack("4s4si", bytes(4), bytes(4), i))
        s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_TTL, 255)
        s.bind((address, port))
    return s


def near(link):
    """The fe80:: address of LINK."""
    return re.search(r"inet6 (fe80\S+)/", subprocess.run(["ip", "-6", "addr", "show", "dev", link], capture_output=True, text=True).stdout)[1]


def mdns(number, own6, own4=DEVICE):
    """Its name, with the IPv4 address first and the fe80:: one after it."""
    name = b"\x03g41\x05local\x00"
    four, six = socket.inet_aton(own4), socket.inet_pton(socket.AF_INET6, own6)
    return (struct.pack(">6H", number, 0x8400, 0, 2, 0, 0) + name + struct.pack(">HHIH", 1, 1, 120, 4) + four
            + name + struct.pack(">HHIH", 28, 1, 120, 16) + six)


def wsd(word, number=""):
    return (f"<?xml version='1.0'?><e:Envelope xmlns:e='http://www.w3.org/2003/05/soap-envelope'><e:Header><a:Action>{WSD}/{word}"
            f"</a:Action><a:RelatesTo>{number}</a:RelatesTo></e:Header></e:Envelope>").encode()


def device(link, heard):
    groups = {group(link, port, six): (port, six) for port in GROUPS for six in (0, 1)}
    six_there = near(link)
    say = {0: own(link, DEVICE, 5353), 1: own(link, six_there, 5353)}
    wrong = {0: own(link, DEVICE, 0), 1: own(link, six_there, 0)}
    door = socket.create_server((DEVICE, PORT))
    state = {"slow": False}

    def tell(*_):
        for six in (0, 1):
            for port, said in ((5353, mdns(0, six_there)), (1900, NOTIFY % b"g41"), (3702, wsd("Hello"))):
                say[six].sendto(said, (GROUPS[port][six], port))

    signal.signal(signal.SIGUSR1, tell)
    signal.signal(signal.SIGUSR2, lambda *_: state.update(slow=not state["slow"]))
    out = open(heard, "a", buffering=1)
    while True:
        for s in select.select([*groups, door], [], [])[0]:
            if s is door:
                s.accept()[0].close()
                continue
            port, six = groups[s]
            said, who = s.recvfrom(9000)
            if port == 5353 and not said[2] & 0x80:
                to_all = who[1] == 5353
                number, to = (0, (GROUPS[port][six], port)) if to_all else (int.from_bytes(said[:2], "big"), who)
                wrong[six].sendto(mdns(number, six_there, "192.168.41.99"), to)
                answer = mdns(number, six_there)
            elif port == 1900 and said.startswith(b"M-SEARCH"):
                answer, to = SEARCH % b"g41", who
            elif port == 3702 and b"/Probe<" in said:
                answer = wsd("ProbeMatches", re.search(rb"urn:uuid:[^<]*", said)[0].decode())
                to = who
            else:
                continue
            out.write(json.dumps([port, who[0].split("%")[0], said.decode("latin-1")]) + "\n")
            if state["slow"]:
                time.sleep(1.5)
            say[six].sendto(answer, to)


def relay_ports():
    """The UDP ports at which the relays wait. ss no longer says them: it asks
    the kernel's UDP_DIAG, which ours has not."""
    theirs, ports = set(), set()
    for comm in glob.glob("/proc/[0-9]*/comm"):
        try:
            if open(comm).read().startswith("rouge-person-n"):
                theirs |= {os.readlink(fd) for fd in glob.glob(comm[:-4] + "fd/*")}
        except OSError:
            pass  # it ended meanwhile
    for name in ("udp", "udp6"):
        for f in map(str.split, open(f"/proc/net/{name}").readlines()[1:]):
            if f[3] == "07" and f"socket:[{f[9]}]" in theirs:
                ports.add(int(f[1].split(":")[1], 16))
    return ports


def here(link, seconds):
    end = time.time() + float(seconds)
    groups = {group(link, port, six): port for port in GROUPS for six in (0, 1)}
    mine = subprocess.run(["ip", "-4", "-o", "addr", "show", "dev", link], capture_output=True, text=True).stdout.split()[3].split("/")[0]
    says = [own(link, mine, 0), own(link, near(link), 0), own(link, "fd41::99", 0, free=True)]
    questions, itself, ports = [], set(), set()
    while time.time() < end:
        ports |= relay_ports()
        for s in says:
            six = s.family == socket.AF_INET6
            for to, said in [((GROUPS[1900][six], 1900), NOTIFY % b"here")] + [(("fd41::1" if six else mine, p), SEARCH % b"here") for p in ports]:
                s.sendto(said, to)
        for s in select.select(groups, [], [], 0.05)[0]:
            said, who = s.recvfrom(9000)
            if b"USN: here" in said:
                itself.add(who[0].split("%")[0])
            elif said.startswith(b"M-SEARCH") or b"/Probe<" in said or (groups[s] == 5353 and not said[2] & 0x80):
                questions.append([groups[s], who[0]])
    print(json.dumps({"questions": questions, "itself": len(itself), "ports": len(ports)}))


if __name__ == "__main__":
    {"device": device, "here": here}[sys.argv[1]](*sys.argv[2:])
