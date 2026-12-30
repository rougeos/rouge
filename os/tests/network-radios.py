#!/usr/bin/env python3
"""Virtual radios with base stations of the test's own, inside the test
machine (T898). Run as root:

    network-radios.py up COUNT
        One radio for the computer and COUNT for base stations, by the kernel's
        mac80211_hwsim: they hear each other and nothing else. Prints the name
        of the computer's; asked again, only that.
    network-radios.py station N NAME KIND [PASSWORD] [no-addresses] [full] [hidden]
        Base station N (from 1) with the network NAME, or hex:BYTES for one
        that is not text. KIND is wpa2, wpa3, both, open or owe (open, and
        encrypted). It gives the address 10.77.N.2, unless told not to. One
        that is full lets nobody in, whatever the password. One that is hidden
        answers only to who calls its name. One that runs already is replaced.
    network-radios.py lease N LAST SECONDS
        From now on base station N gives 10.77.N.LAST, for so long.
    network-radios.py router N PREFIX VALID PREFERRED
        Base station N says once, as a router does (RFC 4861), that the network
        has the IPv6 addresses of PREFIX (a /64) for VALID seconds, PREFERRED of
        them for new use. 0 and 0 take it away.
    network-radios.py stop N
    network-radios.py heard N
        The addresses of the radios that are joined to base station N.

The base stations live in a network of their own (a network namespace), so the
computer's network service never sees them: no setting of the service's is
changed for the test, and what it does to its radios does not reach theirs. The
one exception is the switch for all radios, which the kernel keeps for the whole
machine: after Wi-Fi was turned off, start the station again, which switches its
radio on. Radios that come while Wi-Fi is off are switched off by the kernel, and
systemd-rfkill looks at each of them: `up` ends only once that is done.

A base station is wpa_supplicant in its access point mode; the image has no
hostapd.
"""
import glob
import os
import socket
import struct
import subprocess
import sys
import time

AIR = "rouge-test-air"
RUN = "/run/rouge-test-air"
CHANNELS = (2412, 2437, 2462)
IN_AIR = ["ip", "netns", "exec", AIR]

# linux/rfkill.h: which switch, its kind (Wi-Fi), what to do, off by the system,
# off by a key. By its number, as /sys hides the switch of a radio that is in
# another network.
RFKILL_EVENT = struct.Struct("=IBBBB")
RFKILL_TYPE_WLAN, RFKILL_OP_CHANGE = 1, 2

# linux/netlink.h, linux/genetlink.h and linux/nl80211.h; Python has no name
# for the first.
NETLINK_GENERIC = 16
NLM_F_REQUEST, NLM_F_ACK, NLMSG_ERROR = 1, 4, 2
GENL_ID_CTRL, CTRL_CMD_GETFAMILY, CTRL_ATTR_FAMILY_ID, CTRL_ATTR_FAMILY_NAME = 16, 3, 1, 2
NL80211_CMD_SET_WIPHY_NETNS, NL80211_ATTR_WIPHY, NL80211_ATTR_NETNS_FD = 49, 1, 219

KINDS = {
    "wpa2": ["key_mgmt=WPA-PSK", "proto=RSN", "pairwise=CCMP", "ieee80211w=0"],
    "wpa3": ["key_mgmt=SAE", "proto=RSN", "pairwise=CCMP", "ieee80211w=2"],
    "both": ["key_mgmt=WPA-PSK SAE", "proto=RSN", "pairwise=CCMP", "ieee80211w=1"],
    "open": ["key_mgmt=NONE"],
    "owe": ["key_mgmt=OWE", "proto=RSN", "pairwise=CCMP", "ieee80211w=2"],
}


def must(argv):
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if r.returncode != 0:
        raise SystemExit(f"{' '.join(argv)}: {r.returncode}: {r.stdout.strip()}")
    return r.stdout.strip()


def until(what, test, seconds=15):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        got = test()
        if got:
            return got
        time.sleep(0.1)
    raise SystemExit(f"not within {seconds} s: {what() if callable(what) else what}")


def attribute(kind, data):
    return struct.pack("=HH", 4 + len(data), kind) + data + b"\0" * (-len(data) % 4)


def ask_kernel(s, family, command, attributes):
    """One generic netlink request; the reply's attributes, or its error."""
    body = struct.pack("=BBH", command, 1, 0) + attributes
    s.send(struct.pack("=IHHII", 16 + len(body), family, NLM_F_REQUEST | NLM_F_ACK, 1, 0) + body)
    found = {}
    while True:
        data = s.recv(65536)
        while data:
            size, kind = struct.unpack_from("=IH", data)
            if kind == NLMSG_ERROR:
                error = -struct.unpack_from("=i", data, 16)[0]
                if error:
                    raise OSError(error, os.strerror(error))
                return found
            at = 20
            while at + 4 <= size:
                n, a = struct.unpack_from("=HH", data, at)
                found[a & 0x3FFF] = data[at + 4:at + n]
                at += (n + 3) & ~3
            data = data[(size + 3) & ~3:]


def to_the_air(index):
    """Moves a radio, by its number, into the base stations' network."""
    with socket.socket(socket.AF_NETLINK, socket.SOCK_RAW, NETLINK_GENERIC) as s, open(f"/run/netns/{AIR}") as ns:
        s.bind((0, 0))
        got = ask_kernel(s, GENL_ID_CTRL, CTRL_CMD_GETFAMILY, attribute(CTRL_ATTR_FAMILY_NAME, b"nl80211\0"))
        family = struct.unpack("=H", got[CTRL_ATTR_FAMILY_ID][:2])[0]
        ask_kernel(s, family, NL80211_CMD_SET_WIPHY_NETNS,
                   attribute(NL80211_ATTR_WIPHY, struct.pack("=I", index))
                   + attribute(NL80211_ATTR_NETNS_FD, struct.pack("=I", ns.fileno())))


def up(count):
    if os.path.exists(f"{RUN}/0"):
        return print(radio(0)[0])
    if glob.glob("/sys/class/net/*/phy80211"):
        raise SystemExit("there is a radio already: this is for a machine without one")
    os.makedirs(RUN, mode=0o700)
    must(["ip", "netns", "add", AIR])
    must(["modprobe", "mac80211_hwsim", f"radios={count + 1}"])
    names = until("the radios", lambda: (lambda n: n if len(n) == count + 1 else None)(
        sorted(p.split("/")[4] for p in glob.glob("/sys/class/net/*/phy80211"))))
    # The radios have started it already, by its socket. It says that it is ready
    # once it is through with those there are.
    subprocess.run(["systemctl", "start", "systemd-rfkill.service"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for n, name in reversed(list(enumerate(names))):
        with open(f"/sys/class/net/{name}/phy80211/index") as f:
            index = int(f.read())
        switch = glob.glob(f"/sys/class/net/{name}/phy80211/rfkill*/index")[0]
        with open(switch) as f:
            switch = int(f.read())
        if n:
            to_the_air(index)
        with open(f"{RUN}/{n}", "w") as f:
            f.write(f"{name} {switch}")
    print(names[0])


def radio(n):
    with open(f"{RUN}/{n}") as f:
        return f.read().split()


def stop(n):
    for unit in (f"rouge-test-station-{n}", f"rouge-test-addresses-{n}"):
        subprocess.run(["systemctl", "stop", f"{unit}.service"], stderr=subprocess.DEVNULL)


def switch_on(switch):
    with open("/dev/rfkill", "wb", buffering=0) as f:
        f.write(RFKILL_EVENT.pack(switch, RFKILL_TYPE_WLAN, RFKILL_OP_CHANGE, 0, 0))


def is_on(switch):
    fd = os.open("/dev/rfkill", os.O_RDONLY | os.O_NONBLOCK)
    try:
        while True:  # one for each switch there is, and then none
            number, _, _, by_system, by_key = RFKILL_EVENT.unpack(os.read(fd, RFKILL_EVENT.size))
            if number == switch:
                return not by_system and not by_key
    except BlockingIOError:
        return False
    finally:
        os.close(fd)


def station(n, name, kind, password=None, words=()):
    card, switch = radio(n)[0], int(radio(n)[1])
    stop(n)
    switch_on(switch)
    until(f"the radio of base station {n} is switched on", lambda: is_on(switch))
    ssid = name[4:] if name.startswith("hex:") else os.fsencode(name).hex()
    lines = [f"ssid={ssid}", "mode=2", f"frequency={CHANNELS[n - 1]}", *KINDS[kind], *(["ignore_broadcast_ssid=1"] if "hidden" in words else [])]
    if kind in ("wpa2", "both"):
        lines.append(f'psk="{password}"')
    if kind in ("wpa3", "both"):
        lines.append(f'sae_password="{password}"')
    with open(f"{RUN}/{n}.conf", "w") as f:
        f.write("\n".join([f"ctrl_interface={RUN}/ctrl-{n}", "sae_pwe=2", *(["max_num_sta=0"] if "full" in words else []),
                           "network={", *lines, "}", ""]))
    must([*IN_AIR, "ip", "address", "replace", f"10.77.{n}.1/24", "dev", card])
    must(["systemd-run", "--quiet", "--collect", f"--unit=rouge-test-station-{n}", *IN_AIR,
          "wpa_supplicant", "-i", card, "-D", "nl80211", "-c", f"{RUN}/{n}.conf"])
    until(lambda: f"base station {n} (its radio is {'on' if is_on(switch) else 'off'}; {' '.join(say(n, 'status').split())})",
          lambda: "wpa_state=COMPLETED" in say(n, "status").splitlines())
    if "no-addresses" not in words:
        must(["systemd-run", "--quiet", "--collect", f"--unit=rouge-test-addresses-{n}", *IN_AIR,
              sys.executable, "-I", os.path.abspath(__file__), "addresses", card, str(n)])


def say(n, command):
    return subprocess.run(["wpa_cli", "-p", f"{RUN}/ctrl-{n}", "-i", radio(n)[0], command],
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True).stdout


def heard(n):
    return [w for w in say(n, "all_sta").split() if len(w) == 17 and w.count(":") == 5]


def lease(n):
    """The last part of the address that base station N gives, and for how long."""
    try:
        with open(f"{RUN}/{n}.lease") as f:
            return [int(w) for w in f.read().split()]
    except FileNotFoundError:
        return [2, 3600]


def router(n, prefix, valid, preferred):
    """One router advertisement with one prefix, sent in the air."""
    card = radio(n)[0]
    with socket.socket(socket.AF_INET6, socket.SOCK_RAW, socket.IPPROTO_ICMPV6) as s:
        index = socket.if_nametoindex(card)
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_HOPS, 255)
        s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_MULTICAST_IF, index)
        # No router's lifetime: addresses and no way out.
        message = struct.pack("!BBHBBHII", 134, 0, 0, 64, 0, 0, 0, 0)
        message += struct.pack("!BBBBIII16s", 3, 4, 64, 0xC0, valid, preferred, 0, socket.inet_pton(socket.AF_INET6, prefix))
        s.sendto(message, ("ff02::1", 0, 0, index))


def addresses(card, n):
    """A DHCP server for one computer (RFC 2131): 10.77.N.2, for an hour, unless
    `lease` says otherwise."""
    ours = bytes([10, 77, n, 1])
    offer, ack, nak = 2, 5, 6
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, card.encode())
    s.bind(("", 67))
    while True:
        m = s.recv(2048)
        if len(m) < 241 or m[0] != 1 or m[236:240] != b"\x63\x82\x53\x63":
            continue
        options, at = {}, 240
        while at + 1 < len(m) and m[at] != 255:
            if m[at] == 0:
                at += 1
                continue
            options[m[at]] = m[at + 2:at + 2 + m[at + 1]]
            at += 2 + m[at + 1]
        kind = options.get(53, b"\0")[0]
        last, seconds = lease(n)
        theirs = bytes([10, 77, n, last])
        if kind == 1:
            answer = offer
        elif kind == 3 and options.get(54, ours) == ours:
            wanted = options.get(50) or m[12:16]
            answer = ack if wanted == theirs else nak
        else:
            continue
        reply = (b"\x02\x01\x06\0" + m[4:8] + b"\0\0" + m[10:12] + b"\0" * 4 + (b"\0" * 4 if answer == nak else theirs)
                 + b"\0" * 8 + m[28:44] + b"\0" * 192 + m[236:240] + bytes([53, 1, answer, 54, 4]) + ours)
        if answer != nak:
            reply += (b"\x33\x04" + struct.pack("!I", seconds) + b"\x01\x04\xff\xff\xff\0" + b"\x03\x04" + ours)
        # A renewal is from the address it has, and is answered there.
        renews = answer == ack and m[12:16] != b"\0" * 4
        s.sendto(reply + b"\xff", (socket.inet_ntoa(m[12:16]) if renews else "255.255.255.255", 68))
        print({offer: "offered", ack: "given", nak: "refused"}[answer], ".".join(map(str, theirs)), flush=True)


def main(args):
    if args[:1] == ["up"] and len(args) == 2:
        up(int(args[1]))
    elif args[:1] == ["station"] and len(args) >= 4 and args[3] in KINDS:
        # A password is none of the three words.
        words = [a for a in args[4:] if a in ("no-addresses", "full", "hidden")]
        station(int(args[1]), args[2], args[3], *(a for a in args[4:] if a not in words), words=words)
    elif args[:1] == ["lease"] and len(args) == 4:
        with open(f"{RUN}/{int(args[1])}.lease", "w") as f:
            f.write(f"{int(args[2])} {int(args[3])}")
    elif args[:1] == ["router"] and len(args) == 5:
        must([*IN_AIR, sys.executable, "-I", os.path.abspath(__file__), "say-router", *args[1:]])
    elif args[:1] == ["say-router"] and len(args) == 5:
        router(int(args[1]), args[2], int(args[3]), int(args[4]))
    elif args[:1] == ["stop"] and len(args) == 2:
        stop(int(args[1]))
    elif args[:1] == ["heard"] and len(args) == 2:
        print("\n".join(heard(int(args[1]))))
    elif args[:1] == ["addresses"] and len(args) == 3:
        addresses(args[1], int(args[2]))
    else:
        print(__doc__, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
