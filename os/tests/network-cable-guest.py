#!/usr/bin/env python3
"""The cable under systemd-networkd with the image's files, against networks of
the test's own (T2345; the numbers are those of specs/42-networks.md, section 6).

    network-cable-guest.py PART...
        As root, with network-cables.py beside this file. PART is one of files,
        late (C1), slow (C2, C3), odd (C4), taken (C5), renewal (C6), families
        (C7), changes (C8), names (C9), two (C10), unsaid (known, not judged)
        and others (C11, without the part of a VPN's service). The last line is
        JSON:
        {"checks": {part: {what: bool}}}.

The image starts NetworkManager and not networkd. This stops the one and starts
the other, for this start of the machine only, and plays what rouge-network
will do (`Program`): it gives a cable one of the image's files, and has networkd
ask again. "Joined" is an address, names and a page from the far host.
"""
import glob
import importlib.util
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("network_cables", os.path.join(HERE, "network-cables.py"))
nets = importlib.util.module_from_spec(spec)
spec.loader.exec_module(nets)
sh, until, now = nets.sh, nets.until, nets.now

RUN = "/run/systemd/network"
NETWORKD = ("org.freedesktop.network1", "/org/freedesktop/network1", "org.freedesktop.network1.Manager")
NOBODY = {"user": 65534, "group": 65534, "extra_groups": []}
CHECKS = {}


def check(part, what, ok, more=""):
    CHECKS.setdefault(part, {})[what] = bool(ok)
    print(f"  {'ok ' if ok else 'NO '} {what}" + (f": {more}" if more != "" else ""), flush=True)


def write(path, text):
    """Anew: another file under the same name."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(f"{path}~", "w") as f:
        f.write(text)
    os.rename(f"{path}~", path)


class Program:
    """What rouge-network will do. It writes additions, and nothing else."""

    def __init__(self):
        self.files = {}

    def gives(self, slot, card, rank=100, net=None):
        """Its own file for a card. NET: the beginning of its IPv4 and IPv6
        addresses, once it has them, for the rule that leads back out by it."""
        table = 10000 + slot
        # The test's cables are one end of a veth pair each, which the image's
        # files leave alone: Type= and Kind= are emptied here, for them.
        text = (f"[Match]\nName=\nType=\nKind=\nName={card}\n\n[DHCPv4]\nRouteMetric={rank}\n\n[IPv6AcceptRA]\nRouteMetric={rank}:{rank + 1}:{rank + 2}\n"
                f"\n[Route]\nGateway=_dhcp4\nTable={table}\n\n[Route]\nGateway=_ipv6ra\nTable={table}\n")
        for of in net or ():
            text += f"\n[RoutingPolicyRule]\nFrom={of}\nTable={table}\nPriority={20000 + slot}\n"
        self.files[f"{RUN}/50-rouge-cable-{slot}.network.d/10-rouge.conf"] = text

    def reads(self):
        """Written anew and read again: every card without an address asks at
        once, and one with an address keeps it."""
        for path, text in self.files.items():
            write(path, text)
        sh("busctl", "call", *NETWORKD, "Reload")

    def asks_again(self, seconds=45, every=4):
        """While a cable has no address, in the background."""
        def run(end=now() + seconds):
            while now() < end:
                time.sleep(every)
                if not addresses("cable1", 4):
                    self.reads()
        threading.Thread(target=run, daemon=True).start()


PROGRAM = Program()


def addresses(card, family):
    r = subprocess.run(["ip", "-j", f"-{family}", "address", "show", "dev", card, "scope", "global"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    # What is not of this card is an empty entry.
    found = [a for link in json.loads(r.stdout or "[]") for a in link.get("addr_info", []) if "local" in a]
    return [a["local"] for a in found if not a.get("tentative")]


def page(name="page.example", *how, seconds=5):
    """Which network's page the computer sees, and after how long."""
    t = now()
    r = subprocess.run(["curl", "-s", "--max-time", str(seconds), *how, f"http://{name}/"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    got = re.fullmatch(r"network (\d+)\n", r.stdout)
    return (int(got[1]) if got else None), now() - t


def joined(n, seconds, since=None, *how):
    """After how long the page of network N is there."""
    since = since or now()
    return until("", lambda: page("page.example", *how, seconds=2)[0] == n and now() - since, max(0.1, since + seconds - now()), 0.1)


def networkd_runs():
    return sh("systemctl", "show", "-P", "MainPID", "-P", "NRestarts", "systemd-networkd.service", "systemd-resolved.service")


def clean():
    """What an earlier part has left."""
    # Its sockets too: one that hears of a card in between would start it again, before the test's own
    # settings are written, and the start below would then be none.
    sh("systemctl", "stop", "systemd-networkd*.socket", "systemd-networkd.service", "rouge-test-net*.service", check=False)
    for ns in sh("ip", "netns", "list").splitlines():
        if ns.startswith("rouge-test-net"):
            sh("ip", "netns", "del", ns.split()[0])
    for card in os.listdir("/sys/class/net"):
        if re.fullmatch(r"cable\d+|bridge0|box[01]|other0", card):
            sh("ip", "link", "del", card, check=False)
    for a in ("rule flush", "-6 rule flush"):
        sh("ip", *a.split(), check=False)
    for a in ("rule add pref 0 lookup local", "rule add pref 32766 lookup main", "rule add pref 32767 lookup default", "-6 rule add pref 0 lookup local", "-6 rule add pref 32766 lookup main"):
        sh("ip", *a.split(), check=False)
    shutil.rmtree(nets.RUN, ignore_errors=True)
    for d in glob.glob(f"{RUN}/*.network.d"):
        shutil.rmtree(d)


def begin(late=False, networks=1, **settings):
    """Networkd in the place of NetworkManager, and cable K to network K."""
    sh("systemctl", "mask", "--runtime", "--now", "rouge-network.socket", "rouge-network.service", check=False)
    sh("systemctl", "stop", "NetworkManager-dispatcher.service", "NetworkManager.service", check=False)
    clean()
    # The machine's own card is not part of this, and the test's cables, which
    # are no cards, are.
    for card in os.listdir("/sys/class/net"):
        if os.path.exists(f"/sys/class/net/{card}/device") and not os.path.exists(f"/sys/class/net/{card}/phy80211"):
            sh("ip", "address", "flush", "dev", card)
            sh("ip", "link", "set", card, "down")
    write(f"{RUN}/60-rouge-cable.network.d/90-test.conf", "[Match]\nType=\nKind=\nName=cable*\n")
    for n in range(1, networks + 1):
        nets.network(n, late, **settings)
        nets.cable(n, n)
    # networkd starts only where the cables are its own: said by hand, as the
    # word says it (rouge-network-word).
    os.makedirs("/run/rouge", exist_ok=True)
    open("/run/rouge/network-cable", "w").close()
    sh("systemctl", "restart", "systemd-networkd.service")
    sh("systemctl", "start", "systemd-resolved.service")


def again(k=1, seconds=2):
    """The cable out, until its addresses are gone, and in again."""
    nets.plug(k, k, False)
    until(f"cable {k} has lost its addresses", lambda: not addresses(f"cable{k}", 4) + addresses(f"cable{k}", 6), 20, 0.1)
    time.sleep(seconds)
    t = now()
    nets.plug(k, k)
    return t


# ---- The files ----

def part_files():
    c = lambda *a, **k: check("files", *a, **k)
    state = sh("systemctl", "is-enabled", "systemd-networkd.service", "systemd-networkd-wait-online.service", check=False).split()
    c("the image does not start networkd", state == ["disabled", "disabled"], state)
    begin()
    t = now()
    nets.plug(1, 1)
    c("a cable is joined", joined(1, 15, t), f"{now() - t:.1f} s")
    print(sh("networkctl", "--no-pager", "status", "cable1"))
    companion = sh("systemctl", "show", "-P", "ActiveState", "-P", "Result", "systemd-networkd-persistent-storage.service").split()
    c("its companion runs", companion == ["active", "success"], companion)
    until("", lambda: addresses("cable1", 6), 10)
    four, six = addresses("cable1", 4), addresses("cable1", 6)
    c("one address of each family, and the IPv6 one is not made of the card's own", len(four) == len(six) == 1 and "ff:fe" not in six[0], four + six)
    t = again()
    joined(1, 15, t)
    until("", lambda: addresses("cable1", 6), 10)
    c("the same ones at the same network", addresses("cable1", 4) + addresses("cable1", 6) == four + six)
    # Who may ask it, and who may change it. The first call shows that this
    # program reaches the bus at all.
    r = subprocess.run(["busctl", "call", "org.freedesktop.DBus", "/", "org.freedesktop.DBus", "GetId"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **NOBODY)
    c("an ordinary program can call the bus itself", r.returncode == 0, r.stdout.strip()[:100])
    for what, call in (("read over the bus", ["busctl", "get-property", *NETWORKD, "OperationalState"]),
                       ("change it over the bus", ["busctl", "call", *NETWORKD, "Reload"]),
                       ("read over its socket", ["varlinkctl", "call", "/run/systemd/netif/io.systemd.Network", "io.systemd.Network.Describe", "{}"])):
        r = [subprocess.run(call, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **who) for who in (NOBODY, {})]
        c(f"an ordinary program cannot {what}, and root can", r[0].returncode != 0 and r[1].returncode == 0, r[0].stdout.strip()[:100] + (" / " + r[1].stdout.strip()[:100] if r[1].returncode else ""))
    sockets = [x for x in sh("sh", "-c", "find /run/systemd -type s -name 'io.systemd.Network*' -printf '%m %u %p\\n'", check=False).splitlines()]
    c("none of its sockets is open to everybody", len(sockets) == 3 and all(x.startswith("600 ") for x in sockets), sockets)
    # What it did not make is left alone, and it is back at once.
    sh("ip", "link", "add", "other0", "type", "veth", "peer", "name", "other1")
    for card in ("other0", "other1"):
        sh("ip", "link", "set", card, "up")
    for a in ("route add 203.0.113.0/24 dev other0", "route add default dev other0 table 30000", "rule add pref 15000 uidrange 4000-4000 lookup 30000", "nexthop add id 77 dev other0"):
        sh("ip", *a.split())
    others = lambda: [sh("ip", *a.split()) for a in ("route show dev other0", "route show table 30000", "rule show", "nexthop show id 77")]
    before = others()
    for how in ("restart", "kill"):
        old, t = sh("systemctl", "show", "-P", "MainPID", "systemd-networkd.service"), now()
        sh("systemctl", *(["restart"] if how == "restart" else ["kill", "-s", "KILL"]), "systemd-networkd.service")
        back = until("", lambda: sh("systemctl", "show", "-P", "ActiveState", "systemd-networkd.service") == "active"
                     and sh("systemctl", "show", "-P", "MainPID", "systemd-networkd.service") not in (old, "0") and now() - t, 60, 0.05)
        c(f"back within 3 s after a {how}", back and back < 3, back and f"{back:.2f} s")
        time.sleep(4)
        c(f"what others made is there after a {how}", others() == before)
        c(f"the cable works after a {how}", page()[0] == 1)


# ---- C1 ----

def part_late(times=3):
    """Three tries in a build. Before the cable is the default, 20 in all (C1),
    as the four tests C1A to C1D, each on a machine of its own."""
    begin(late=True)
    PROGRAM.gives(1, "cable1")
    PROGRAM.reads()
    for i in range(times):
        t = again()
        PROGRAM.asks_again()
        took = [joined(1, 60, t, f) for f in ("-4", "-6")]
        opened = next((x for x, what in nets.heard(1, t) if what == "port1 open"), None)
        check("late", f"joined within 6 s after the port opens, time {i + 1}", all(took) and opened and t + max(took) - opened <= 6,
              f"opened after {opened and opened - t:.1f} s, IPv4 after {took[0] and round(took[0], 1)} s, IPv6 after {took[1] and round(took[1], 1)} s")
        time.sleep(max(0, t + 50 - now()))


# ---- C2, C3 ----

def part_slow():
    begin()
    PROGRAM.gives(1, "cable1")
    PROGRAM.reads()
    for after, limit in ((40, 10), (180, 70)):
        nets.tell(1, dhcp="yes", **{"from": now() + 3600}, routers=[])
        t = again()
        start = t + after
        nets.tell(1, **{"from": start}, routers=[])
        PROGRAM.asks_again()
        early = until("", lambda: addresses("cable1", 4), start - now() - 0.5, 0.2)
        check("slow", f"no address is made up before the server answers, after {after} s", not early, early or "")
        took = joined(1, limit, start)
        check("slow", f"a server that answers after {after} s: joined within {limit} s of it", took, took and f"{took:.1f} s")


# ---- C4 ----

def part_odd():
    begin()
    PROGRAM.gives(1, "cable1")
    PROGRAM.reads()
    runs = networkd_runs()
    for odd in nets.ODD:
        nets.tell(1, odd=odd, routers=[])
        t = again(seconds=0.5)
        if odd in nets.NO_ANSWER:
            time.sleep(12)
            check("odd", f"{odd}: no address", not addresses("cable1", 4), addresses("cable1", 4) or "")
            continue
        got = until("", lambda: addresses("cable1", 4), 20, 0.05)
        nowhere = odd in ("no router", "classless routes that lead nowhere else")
        took = got and joined(1, 1 if nowhere else 15, t)
        check("odd", f"{odd}: " + ("an address, and no way out" if nowhere else "joined"), got and bool(took) != nowhere,
              " ".join([*got, "way out:", sh("ip", "route", "show", "default"), "| size", open("/sys/class/net/cable1/mtu").read().strip(), "|", f"{took:.1f} s" if took else "no page"]) if got else "no address")
    nets.tell(1, damaged=400, routers=[])
    t = again()
    # Each reading of the files makes it ask again.
    spoilt = 0
    while spoilt < 10000 and now() < t + 240:
        PROGRAM.reads()
        time.sleep(1)
        spoilt = max([int(x) for _, what in nets.heard(1, t) for x in re.findall(r"(\d+) damaged so far", what)] or [0])
    nets.tell(1, routers=[])
    t = again()
    took = joined(1, 75, t)
    check("odd", "10,000 damaged answers, and joined afterwards", spoilt >= 10000 and took, f"{spoilt} damaged, joined after {took and round(took, 1)} s")
    check("odd", "no service started again", networkd_runs() == runs, networkd_runs())


# ---- C5 ----

def part_taken():
    begin()
    nets.holds(1, 100)
    t = now()
    nets.plug(1, 1)
    took = joined(1, 30, t)
    got = addresses("cable1", 4)
    declined = [what for _, what in nets.heard(1, t) if what.startswith("decline")]
    check("taken", "an address that another has is declined, and another one is used within 30 s", took and got and got != ["10.78.1.100"] and declined,
          f"{took and round(took, 1)} s, {got}, {declined}")
    nets.holds(1, 100, False)
    t = again()
    took = joined(1, 15, t)
    check("taken", "looking whether an address is free takes no more than a second", took and took < 3, f"joined after {took and round(took, 1)} s")


# ---- C6 ----

def part_renewal():
    begin(lease=20, routers=[])
    t = now()
    nets.plug(1, 1)
    joined(1, 15, t)
    lost = until("", lambda: not addresses("cable1", 4) and now() - t, 45, 0.1)
    renewed = len([1 for _, what in nets.heard(1, t) if what.startswith("ack")]) - 1
    check("renewal", "a server that is there: the address stays over two of its times", not lost and renewed >= 2, f"{renewed} times renewed")
    for how, what in (("no", "is silent"), ("refuse", "says no")):
        nets.tell(1, lease=40, routers=[])
        t = again()
        joined(1, 15, t)
        got, given = addresses("cable1", 4), now()
        nets.tell(1, lease=40, dhcp=how, routers=[])
        if how == "no":
            kept = not until("", lambda: addresses("cable1", 4) != got, given + 34 - now(), 0.2)
            gone = until("", lambda: not addresses("cable1", 4), 12, 0.2)
            check("renewal", "a server that is silent: the address is kept until its time is up, and not longer", kept and gone, f"kept {kept}, gone {now() - given:.0f} s after it was given")
            nets.tell(1, lease=40, routers=[])
            took = until("", lambda: page()[0] == 1 and now(), 75, 0.5)
            check("renewal", "it asks on, and is joined once the server is there", took, took and f"{now() - given - 40:.0f} s after the end")
        else:
            said = until("", lambda: next((x for x, w in nets.heard(1, given) if w.startswith("nak")), None), 35, 0.2)
            # The no comes to everybody, and networkd, which at first asks its
            # own server alone, listens at its own address alone. It hears the
            # no once it asks everybody: at seven eighths of the time.
            until("", lambda: addresses("cable1", 4) not in (got, []), given + 45 - now())
            other = addresses("cable1", 4)
            check("renewal", f"a server that {what}: another address before the time of the old one is up", said and other not in (got, []) and joined(1, 5),
                  f"{got}, refused after {said and said - given:.0f} s, {other} after {now() - given:.0f} s")


# ---- C7 ----

def part_families():
    begin()
    for what, settings, pages in (
            ("IPv4 only", {"routers": []}, {"page.example": True, "four.example": True, "six.example": False}),
            ("IPv6 only", {"dhcp": "no"}, {"page.example": True, "six.example": True, "four.example": False}),
            ("IPv6 only, with a translator", {"dhcp": "no"}, {"through.example": True}),
            ("both", {}, {"page.example": True, "four.example": True, "six.example": True})):
        nets.tell(1, **settings)
        t = again()
        # Where a name is to be reached over IPv6, that address too: it is there
        # a second or two after the IPv4 one, and until then a program that
        # tries IPv6 comes from the cable-only address.
        six = pages.get("six.example", pages.get("through.example"))
        until("", lambda: page()[0] == 1 and (not six or addresses("cable1", 6)), 15, 0.2)
        first = now() - t
        time.sleep(1)
        saw = {name: page(name) for name in pages}
        check("families", f"{what}: a page within 15 s, and those that can open within 5 s", first < 15 and all((saw[p][0] == 1) == can for p, can in pages.items()),
              f"ready after {first:.1f} s; " + ", ".join(f"{p} {'seen' if x[0] else 'not'} {x[1]:.1f} s" for p, x in saw.items()))
    # Announced, and nothing behind it.
    nets.inside(1, "ip", "-6", "route", "replace", "blackhole", "2001:db8:99::/48")
    nets.inside(1, "ip", "address", "del", f"{nets.FAR6}/128", "dev", "lo")
    t = again()
    until("", lambda: page()[0] == 1 and addresses("cable1", 6), 15, 0.2)
    got, six = page(), addresses("cable1", 6)
    check("families", "IPv6 announced and dead: the page opens within 5 s", got[0] == 1 and got[1] < 5 and six, f"{got[1]:.1f} s, {six}")
    between_the_two()


def far_behind():
    """The far host behind the router, and not on it: the router then refuses a
    packet from a cable-only address (beyond the scope of the address), as a
    real one does."""
    far, via = "rouge-test-netfar", ("ip", "netns", "exec", "rouge-test-netfar")
    sh("ip", "netns", "add", far)
    nets.inside(1, "ip", "link", "add", "to-far", "type", "veth", "peer", "name", "to-router", "netns", far)
    for a in (f"{nets.FAR4}/32", f"{nets.FAR6}/128"):
        nets.inside(1, "ip", "address", "del", a, "dev", "lo")
    nets.inside(1, "sh", "-ec", "echo 1 > /proc/sys/net/ipv4/ip_forward; ip address add 10.98.0.1/30 dev to-far; ip address add fd98::1/64 dev to-far nodad; ip link set to-far up")
    sh(*via, "sh", "-ec", f"ip link set lo up; ip link set to-router up; ip address add 10.98.0.2/30 dev to-router; ip address add fd98::2/64 dev to-router nodad; "
       f"ip address add {nets.FAR4}/32 dev lo; ip address add {nets.FAR6}/128 dev lo nodad; ip route add default via 10.98.0.1; ip -6 route add default via fd98::1")
    nets.inside(1, "ip", "route", "add", f"{nets.FAR4}/32", "via", "10.98.0.2")
    nets.inside(1, "ip", "-6", "route", "add", f"{nets.FAR6}/128", "via", "fd98::2")
    serve = ("import importlib.util, sys, threading\n"
             "s = importlib.util.spec_from_file_location('n', sys.argv[1]); n = importlib.util.module_from_spec(s); s.loader.exec_module(n)\n"
             "t = [threading.Thread(target=n.pages, args=(1, a)) for a in (n.FAR4, n.FAR6)]\n"
             "[x.start() for x in t]\n")
    sh("systemd-run", "--quiet", "--collect", f"--unit={far}", *via, sys.executable, "-I", "-c", serve, nets.ME)
    for a in (nets.FAR4, f"[{nets.FAR6}]"):
        until(f"the far host answers at {a}", lambda: nets.inside(1, "curl", "-s", "--max-time", "1", f"http://{a}/", check=False) == "network 1", 10)


def between_the_two():
    """A page that is asked for when IPv4 is there and IPv6 is not yet: the
    router has announced itself and there is a route by it, and the computer's
    IPv6 address is still being tried out. A program that tries IPv6 then comes
    from the cable-only address, which no router passes on."""
    begin()
    far_behind()
    seen, opened = [], True
    for _ in range(8):
        again()
        until("", lambda: addresses("cable1", 4) and all(sh("ip", f"-{f}", "route", "show", "default", "dev", "cable1") for f in (4, 6)), 15, 0.02)
        if addresses("cable1", 6):
            continue
        t = now()
        r = subprocess.run(["curl", "-sv", "--max-time", "5", "-w", "from %{local_ip}", "http://page.example/"], capture_output=True, text=True)
        took = now() - t
        opened = opened and r.stdout.startswith("network 1\n") and took < 5
        if f"Trying [{nets.FAR6}]" in r.stderr:
            seen.append(f"IPv6 tried, then {took:.2f} s, {r.stdout.split(maxsplit=2)[-1] if r.stdout else r.returncode}")
        if len(seen) == 3:
            break
    check("families", "IPv4 there and IPv6 not yet: a page opens within 5 s, by falling back", seen and opened, "; ".join(seen) or "no page was asked for in between")


# ---- C8 ----

def new_range(what, t, old=("10.78.", "fd78:")):
    """OLD: how the addresses begin of which none may be left."""
    took, six = (until("", lambda f=f: page("page.example", f)[0] == 1 and now() - t, 15, 0.1) for f in ("-4", "-6"))
    left = [a for f in (4, 6) for a in addresses("cable1", f) if a.startswith(old)]
    check("changes", f"{what}: its addresses are used within 10 s", took and took < 10 and six and six < 10 and not left,
          f"IPv4 after {took and round(took, 1)} s, IPv6 after {six and round(six, 1)} s, left of the old range: {left}")


def part_changes():
    begin()
    t = now()
    nets.plug(1, 1)
    joined(1, 15, t)
    way = lambda: re.findall(r"via (\S+)", sh("ip", "-6", "route", "get", nets.FAR6, check=False))
    two = [{"last": 5, "preference": "low", "lifetime": 1800}, {"last": 6, "preference": "high", "lifetime": 1800}, {"last": 1, "preference": "medium", "lifetime": 1800}]
    nets.tell(1, routers=two)
    took = until("", lambda: way() == ["fe80::6"], 10, 0.2)
    check("changes", "of several routers the preferred one carries the traffic", took, way())
    nets.tell(1, routers=[{**r, "lifetime": 0 if r["last"] == 6 else 1800} for r in two])
    took = until("", lambda: way() == ["fe80::1"], 10, 0.2)
    check("changes", "once it says that it is none, the next one does", took, way())
    # The router starts again with other addresses, and nothing of the cable
    # shows it. The program will see that the router does not answer, and then
    # has the card's file read again: networkd asks for the address it has, is
    # told no, and takes another. It keeps the old one while nobody answers.
    PROGRAM.gives(1, "cable1")
    PROGRAM.reads()
    joined(1, 15)
    nets.renumber(1)
    t = now()
    PROGRAM.reads()
    # An address of the old IPv6 range stays until its own time is up: the new
    # router says nothing of it. Pages open by the new one.
    new_range("a router with another range, from when the card's file is read again", t, old=("10.78.",))
    nets.renumber(1, 1)
    PROGRAM.reads()
    joined(1, 15)
    # The same, and its port goes down and up.
    nets.plug(1, 1, False)
    nets.renumber(1)
    time.sleep(3)
    t = now()
    nets.plug(1, 1)
    new_range("a router with another range, whose port went down and up", t)


# ---- C9 ----

def part_names():
    begin()
    for what, settings, limits in (("a name server that takes 2 s", {"names": 2}, (6, 3)), ("the first of two is nobody", {"first_dead": True, "routers": []}, (6, 1)),
                                   ("large answers are cut short", {"names": "cut"}, (6, 1))):
        nets.tell(1, **settings)
        t = again()
        until("", lambda: addresses("cable1", 4), 15, 0.1)
        sh("resolvectl", "flush-caches")
        # The first moment has no name server yet: the computer says so at once.
        t = now()
        first = until("", lambda: (lambda got: got[0] and (got[0], now() - t))(page(seconds=8)), 10, 0.1) or (None, now() - t)
        time.sleep(1)
        # Names that were not asked for yet.
        later = [page(name, seconds=8) for name in ("four.example", *(() if settings.get("routers") == [] else ("six.example",)))]
        check("names", f"{what}: the first name within {limits[0]} s, the next within {limits[1]} s", first[0] == 1 and first[1] < limits[0] and all(x[0] == 1 and x[1] < limits[1] for x in later),
              f"{first[1]:.1f} s, then " + ", ".join(f"{x[1]:.1f} s{'' if x[0] else ' (none)'}" for x in later))


# ---- C10 ----

def part_two():
    begin(networks=2)
    for k in (1, 2):
        nets.plug(k, k)
        PROGRAM.gives(k, f"cable{k}", 100 * k)
    PROGRAM.reads()
    until("both have addresses", lambda: all(addresses(f"cable{k}", 4) and addresses(f"cable{k}", 6) for k in (1, 2)), 15)
    for k in (1, 2):
        PROGRAM.gives(k, f"cable{k}", 100 * k, (f"10.78.{k}.0/24", f"fd78:0:0:{k}::/64"))
    PROGRAM.reads()
    time.sleep(3)
    print("\n".join(sh("ip", *a.split()) for a in ("route", "-6 route", "rule", "-6 rule")))
    own = lambda k: page("page.example", "--interface", addresses(f"cable{k}", 4)[0])[0]
    check("two", "the first one carries the traffic", page()[0] == 1, page())
    check("two", "what carries a cable's address goes out by that cable", (own(1), own(2)) == (1, 2), (own(1), own(2)))
    # A cable that goes: the other one carries on. One that comes is first again
    # once its router has answered, for IPv6 the router's announcement; until
    # then the other one carries on.
    for what, act, to, limit in (("the first is pulled", lambda: nets.plug(1, 1, False), 2, 3), ("the first is put back", lambda: nets.plug(1, 1), 1, 15),
                                 ("the second is pulled", lambda: nets.plug(2, 2, False), 1, 3), ("the second is put back", lambda: nets.plug(2, 2), 1, 3),
                                 ("the first is taken out of the computer", lambda: sh("ip", "link", "del", "cable1"), 2, 3),
                                 ("another card comes in its place", lambda: (nets.cable(1, 1), nets.plug(1, 1)), 1, 15)):
        t = last = now()
        act()
        took, longest = {}, 0
        while now() < t + limit and len(took) < 2:
            for f in ("-4", "-6"):
                got = page("page.example", f, seconds=1)[0]
                if got:
                    longest, last = max(longest, now() - last), now()
                if got == to:
                    took.setdefault(f, now() - t)
        longest = max(longest, now() - last)
        check("two", f"{what}: a page at every moment, and from network {to} within {limit} s", len(took) == 2 and longest <= 3,
              ", ".join(f"IPv{f[1]} after {s:.1f} s" for f, s in took.items()) + f"; longest without a page {longest:.1f} s")
        time.sleep(2)
    # A card gets its name late, as udev gives it.
    sh("ip", "link", "set", "cable1", "name", "cable9", check=False)
    PROGRAM.gives(1, "cable9", 100, ("10.78.1.0/24", "fd78:0:0:1::/64"))
    PROGRAM.reads()
    time.sleep(3)
    check("two", "a cable that is renamed works on", page()[0] == 1 and addresses("cable9", 4), f"{page()} {addresses('cable9', 4)}")


# ---- Known, and not judged ----

def part_unsaid():
    """A cable that is put back, where the routers do not say the addresses of
    their cards. A kernel without IPV6_ROUTER_PREF (T1917) takes such a router
    only when there is no other: IPv6 stays on the second cable."""
    begin(networks=2, routers=[{"last": 1, "preference": "medium", "lifetime": 1800, "card": False}])
    for k in (1, 2):
        nets.plug(k, k)
        PROGRAM.gives(k, f"cable{k}", 100 * k)
    PROGRAM.reads()
    until("both have addresses", lambda: all(addresses(f"cable{k}", f) for k in (1, 2) for f in (4, 6)), 15)
    nets.plug(1, 1, False)
    time.sleep(3)
    t = now()
    nets.plug(1, 1)
    took = [joined(1, 15, t, f) for f in ("-4", "-6")]
    check("unsaid", "the first cable is first again within 15 s, over IPv4", took[0], took[0] and f"{took[0]:.1f} s")
    check("unsaid", "the same over IPv6", took[1], took[1] and f"{took[1]:.1f} s")


# ---- C11 ----

def part_others():
    """Without the part of a VPN's service, which is not there yet."""
    begin()
    t = now()
    nets.plug(1, 1)
    joined(1, 15, t)
    sh("ip", "link", "add", "bridge0", "type", "bridge")
    sh("ip", "address", "add", "10.201.0.1/16", "dev", "bridge0")
    sh("ip", "link", "add", "box0", "type", "veth", "peer", "name", "box1")
    sh("ip", "link", "set", "box0", "master", "bridge0")
    for c in ("bridge0", "box0", "box1"):
        sh("ip", "link", "set", c, "up")
    sh("ip", "-batch", "-", timeout=120, stdin="".join(f"route add 172.{16 + i // 62500}.{i // 250 % 250}.{i % 250}/32 via 10.201.0.2 dev bridge0\n" for i in range(9000))
       + "".join(f"route add fd55::{i:x}/128 dev bridge0\n" for i in range(1000))
       + "route add default dev bridge0 table 30000\nrule add pref 15000 uidrange 4000-4000 lookup 30000\nnexthop add id 77 dev bridge0\n")
    theirs = lambda: [re.sub(r" expires \S+", "", sh("ip", *a.split(), timeout=120)) for a in ("route show dev bridge0", "-6 route show dev bridge0", "route show table 30000",
                                                                                          "rule show", "-6 rule show", "nexthop show id 77", "-br address show dev bridge0")]
    before = theirs()
    until("a page over IPv6", lambda: page("page.example", "-6")[0] == 1, 15)
    downloads = {f: subprocess.Popen(["curl", f"-{f}", "-sN", "http://page.example/stream"], stdout=open(f"/run/stream{f}", "w")) for f in (4, 6)}
    time.sleep(1)
    longest = {4: [], 6: []}
    for i in range(20):
        for of in longest.values():
            of.append(0)
        size, since, start = {f: 0 for f in downloads}, {f: now() for f in downloads}, now()
        sh("systemctl", "reset-failed", "systemd-networkd.service", check=False)
        sh("systemctl", "kill", "-s", "KILL", "systemd-networkd.service")
        while now() < start + 8:
            for f in downloads:
                s = os.path.getsize(f"/run/stream{f}")
                if s != size[f]:
                    size[f], since[f] = s, now()
                longest[f][-1] = max(longest[f][-1], now() - since[f])
            time.sleep(0.05)
    alive = {f: d.poll() is None for f, d in downloads.items()}
    # Started again, networkd makes the addresses anew, and looks first whether
    # another computer has them.
    check("others", "networkd is killed 20 times, and two downloads go on, silent for less than 5 s each time", all(alive.values()) and max(longest[4] + longest[6]) < 5,
          "; ".join(f"IPv{f} silent for {', '.join(f'{x:.1f}' for x in of)} s, {'goes on' if alive[f] else 'ended'}" for f, of in longest.items()))
    check("others", "containers' links and 10,000 routes, rules and gateways of others are as before", theirs() == before)
    for d in downloads.values():
        d.kill()


# ---- The service's own half ----

WORD = "/run/rouge/network-cable"
SOCKETS = ("rouge-cable-write-ask.socket", "rouge-online-router.socket")
NEIGHBOUR = "10.78.1.50"


def the_word(is_there):
    """What rouge-network-word does (spec 42, "Two managers in one image"), done
    by hand here: these cables are veth, which neither it nor NetworkManager's
    rule of it takes for cards. The program itself: NC14 and NC15, in
    network-word-guest.py."""
    if is_there:
        for unit in ("rouge-network.service", "rouge-cable-write-ask@.service"):
            # The test's cables are veth, which the two take for no cards.
            write(f"/run/systemd/system/{unit}.d/90-test.conf", "[Service]\nEnvironment=ROUGE_CABLE_TEST=1\n")
        for n in range(1, 9):
            write(f"{RUN}/50-rouge-cable-{n}.network.d/00-test.conf", "[Match]\nType=\nKind=\n")
        os.makedirs("/run/rouge", exist_ok=True)
        open(WORD, "w").close()
        sh("systemd-tmpfiles", "--create", "rouge-cable-write.conf")
        sh("systemctl", "daemon-reload")
        sh("systemctl", "unmask", "--runtime", "rouge-network.socket", "rouge-network.service")
        sh("systemctl", "start", *SOCKETS)
    else:
        sh("systemctl", "stop", *SOCKETS)
        os.remove(WORD)
    sh("systemctl", "restart", "rouge-network.service")


def place_of_cable1():
    """The file of the place that cable1 has. Any of the eight: an image's machine
    has a card of its own too, which has one as well."""
    for path in glob.glob(f"{RUN}/50-rouge-cable-*.network.d/10-rouge.conf"):
        with open(path) as f:
            if "From=10.78.1." in f.read():
                return path
    return None


def a_neighbour():
    """A second computer on network 1's cable, which sends back what it gets."""
    sh("ip", "netns", "add", "rouge-test-netpc")
    sh("ip", "link", "add", "toit", "netns", "rouge-test-net1", "type", "veth", "peer", "name", "eth0", "netns", "rouge-test-netpc")
    nets.inside(1, "ip", "link", "set", "toit", "master", "br0", "up")
    for argv in (("link", "set", "lo", "up"), ("address", "add", f"{NEIGHBOUR}/24", "dev", "eth0"), ("link", "set", "eth0", "up")):
        sh("ip", "netns", "exec", "rouge-test-netpc", "ip", *argv)
    echo = ("import socket\ns = socket.create_server(('', 7))\nwhile True:\n c = s.accept()[0]\n"
            " while got := c.recv(64):\n  c.sendall(got)\n")
    sh("systemd-run", "--quiet", "--collect", "--unit=rouge-test-netpc", "ip", "netns", "exec", "rouge-test-netpc", sys.executable, "-I", "-c", echo)


def part_away():
    """A router that is away for 3 minutes, with a second computer on the cable
    that is being talked to all the while; and the word coming and going."""
    c = lambda *a, **k: check("away", *a, **k)
    begin()
    nets.plug(1, 1)
    c("a cable is joined", joined(1, 15))
    the_word(True)
    began = now()
    written = until("", lambda: place_of_cable1() and now() - began, 15, 0.1)
    c("the word comes while the computer runs: both sockets listen and the card's place is written within 5 s",
      written and written < 5 and sh("systemctl", "is-active", *SOCKETS, check=False).split() == ["active", "active"], written)
    a_neighbour()
    to = until("", lambda: socket_to(NEIGHBOUR), 15, 0.2)
    gaps, over = [0.0], threading.Event()

    def talks():
        last = now()
        while not over.is_set():
            try:
                to.sendall(b".")
                if not to.recv(1):
                    raise OSError("closed")
            except OSError:
                gaps.append(float("inf"))
                return
            gaps.append(now() - last)
            last = now()
            time.sleep(0.2)

    talking = threading.Thread(target=talks, daemon=True)
    talking.start()
    had = addresses("cable1", 4)
    wall = time.time()
    nets.tell(1, dhcp="no", routers=[])
    nets.inside(1, "ip", "address", "flush", "dev", "br0", "scope", "global")
    away, others = now(), []
    while now() - away < 180:
        # Traffic to the router: the kernel looks for it only then.
        page(seconds=2)
        if addresses("cable1", 4) != had:
            others.append((round(now() - away), addresses("cable1", 4)))
        time.sleep(1)
    # This card's alone: the machine has one of its own, which may be set up in between.
    # By each line's own time: --since takes whole seconds, and the word's own
    # setting up of the card is less than one before.
    lines = sh("journalctl", "--since", f"@{int(wall)}", "--no-pager", "-o", "short-unix", "-u", "systemd-networkd", check=False).splitlines()
    asked = sum(1 for line in lines if "cable1: Reconfiguring with" in line and float(line.split()[0]) > wall)
    c("while the router is away the card keeps its address", had and not others, others[:3])
    c("and is asked again, once or twice", 1 <= asked <= 2, asked)
    nets.tell(1)
    for a in ("10.78.1.1/24", "fd78:0:0:1::1/64", "10.66.6.1/32"):
        nets.inside(1, "ip", "address", "add", a, "dev", "br0", *(["nodad"] if ":" in a else []))
    back = joined(1, 90)
    c("the router comes back and pages open", back, back)
    time.sleep(2)
    over.set()
    talking.join(10)
    c("the second computer was reached all the while, over one connection, with no gap of 2 s", max(gaps) < 2 and len(gaps) > 500,
      f"{max(gaps):.2f} s longest of {len(gaps)}")
    the_word(False)
    state = sh("systemctl", "is-active", *SOCKETS, check=False).split()
    place = place_of_cable1()
    before = place and os.stat(place).st_mtime
    again()
    time.sleep(5)
    c("the word goes: both sockets are closed and the card's file is left alone",
      state == ["inactive", "inactive"] and place and os.stat(place).st_mtime == before, state)


def socket_to(address):
    try:
        return socket.create_connection((address, 7), timeout=10)
    except OSError:
        return None


PARTS = {"away": part_away, "files": part_files, "late": part_late, "late-of-five": lambda: part_late(5), "slow": part_slow, "odd": part_odd, "taken": part_taken, "renewal": part_renewal, "families": part_families,
         "changes": part_changes, "names": part_names, "two": part_two, "unsaid": part_unsaid, "others": part_others}

if __name__ == "__main__":
    if len(sys.argv) != 2 or sys.argv[1] not in PARTS:
        raise SystemExit(__doc__)
    part = sys.argv[1]
    print(f"== {part}", flush=True)
    try:
        PARTS[part]()
    except Exception as e:    # noqa: BLE001: what was found before it is told too
        import traceback
        traceback.print_exc(file=sys.stdout)
        check(part, "came to its end", False, e)
    print(sh("journalctl", "-b", "-u", "systemd-networkd", "-o", "short-monotonic", "--no-pager", "-n", "25", check=False))
    print(json.dumps({"checks": CHECKS}))
