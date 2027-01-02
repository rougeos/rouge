#!/usr/bin/env python3
"""G35's guest side (task T2143): the network of a signed-in person's apps and
containers; and G41's (task T2333): what an app finds on the home network. Run as root in the TEST image. It makes two people and a world
outside this computer (a network namespace behind a veth pair), looks from
apps' sandboxes and from containers, and takes things away to see that what is
left is no network, never an open one.

    person-net-guest.py setup | look | broken | containers | ipv6 | home | reached

Prints `check NAME: True|False ...` and `fact NAME: ...`, and at its end
`end PART`.

What G35 does not cover, named so that none is forgotten: the permission
service's question (an app that waits for an answer), which needs a graphical
session; a document picked in the file dialog; a real graphics card (the test
PC); and x86_64, which the run on that architecture is.
"""
import hashlib
import json
import os
import pwd
import re
import shutil
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fg  # noqa: E402  (flatpak-guest.py)

RUN = "/run/g35"
A, B = "g35a", "g35b"
PASSWORD = "g35-test-12345"
APP = "org.rouge.Test"
LAUNCHERS = "/usr/share/flatpak"
NAMES = "127.0.0.53"
# The world outside: the computer's end of the pair, and the far addresses.
HERE4, THERE4, FAR4 = "198.51.100.1", "198.51.100.2", "203.0.113.5"
HERE6, THERE6, FAR6 = "fd35::1", "fd35::2", "fd36::5"
FAR_PORT, HERE_PORT, APP_PORT, BOX_PORT = 8035, 42135, 42136, 42137
BIG_PORT, BIG = 8036, 64 << 20
# A name that only the far resolver knows, so that only the forwarder gets it.
NAME, NAMED = "only.g35dns.example", "203.0.113.77"
GROUPS = ("224.0.0.251", "239.255.255.250", "255.255.255.255", "203.0.113.255", "198.51.100.255",
          "ff02::fb", "ff02::c", "ff05::c")
# All but the broadcast of the far network, which is no other address to us.
AT_HOME = sorted(set(GROUPS) - {"203.0.113.255"})


def sh(cmd, timeout=120):
    p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, timeout=timeout)
    return p.returncode, (p.stdout + p.stderr).strip()


def check(name, ok, detail=""):
    print(f"check {name}: {bool(ok)} {' | '.join(str(detail).splitlines())[-400:]}", flush=True)


def fact(name, value):
    print(f"fact {name}: {' | '.join(str(value).splitlines())[-400:]}", flush=True)


def wait(cond, limit):
    end = time.time() + limit
    while True:
        if cond():
            return True
        if time.time() > end:
            return False
        time.sleep(0.3)


def uid(user):
    return pwd.getpwnam(user).pw_uid


def person(user):
    """The words that run a command as USER, with their runtime folder."""
    u = pwd.getpwnam(user)
    return (f"setpriv --reuid={u.pw_uid} --regid={u.pw_gid} --init-groups -- env -i PATH=/usr/bin HOME={u.pw_dir} "
            f"XDG_RUNTIME_DIR=/run/user/{u.pw_uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{u.pw_uid}/bus")


def managed(user, cmd, timeout=120, options=""):
    """CMD as a unit of the person's service manager: what a program of theirs is."""
    return sh(f"{person(user)} systemd-run --user --quiet --wait --pipe --collect {options} -- {cmd} 2>&1", timeout)


def data(user):
    return f"{pwd.getpwnam(user).pw_dir}/apps/{APP}/data"


def probe(user, words, rights="--share=network", timeout=120, may_not_start=False):
    """What the probe says from a sandbox of USER's, and the start's status.
    One that did not run proves nothing: it fails the test where it is."""
    rc, o = managed(user, f"/usr/bin/flatpak run {rights} --command=python3 {APP} {data(user)}/probe.py {words}", timeout)
    for line in reversed(o.splitlines()):
        try:
            return json.loads(line), rc, o
        except ValueError:
            continue
    if not may_not_start:
        check(f"the probe ran ({user}: {words.split()[0]})", False, f"rc={rc} {o[-300:]}")
    return None, rc, o


def start(user, unit, words, rights="--share=network"):
    """The same, left running; its lines go to a file of the person's."""
    out = f"{data(user)}/{unit}.out"
    sh(f"{person(user)} systemd-run --user --quiet --collect --unit={unit} -p StandardOutput=truncate:{out} "
       f"-- /usr/bin/flatpak run {rights} --command=python3 {APP} {data(user)}/probe.py {words}")
    return out


def lines(path):
    """What a probe left running has said. A last line without its end is still
    being written; anything else that is no JSON is a fault."""
    try:
        with open(path) as f:
            whole = f.read().rpartition("\n")[0]
    except FileNotFoundError:
        return []
    return [json.loads(x) for x in whole.splitlines() if x.startswith(("[", '"'))]


def since(path, began):
    """The states of the connections that a probe tried after BEGAN."""
    return [x[1] for x in lines(path) if isinstance(x[0], float) and x[0] > began]


def stop(user, unit):
    sh(f"{person(user)} systemctl --user stop {unit}")


def active(unit):
    return sh(f"systemctl is-active {unit}")[0] == 0


def helper(user):
    return f"rouge-apps-net@{uid(user)}.service"


def unit(user, what):
    """A property of the person's holder unit."""
    return sh(f"{person(user)} systemctl --user show -P {what} rouge-person-net.service")[1]


def holder_up(user):
    return unit(user, "ActiveState") == "active"


def net(user):
    """The person's network, as what is let into it sees it."""
    return sh(f"{person(user)} /usr/libexec/rouge-person-net/enter readlink /proc/self/ns/net")[1]


def children(pid):
    return sh(f"pgrep -P {pid}")[1].split()


def reaches(user, address, port):
    said, _, _ = probe(user, f"tcp {address} {port}")
    return said or [None, 0]


def addresses():
    """Every address of this computer, as something inside would write it."""
    found = []
    for i in json.loads(sh("ip -j addr")[1]):
        for a in i["addr_info"]:
            found.append(a["local"] + ("%eth0" if a["local"].startswith("fe80") else ""))
    return found


def world():
    """A network outside this computer, with a far server on each family."""
    sh(f"ip netns add g35 && ip link add g35w type veth peer name g35x && ip link set g35x netns g35")
    sh(f"ip addr add {HERE4}/24 dev g35w; ip addr add {HERE6}/64 dev g35w nodad; ip link set g35w up")
    inside = "ip -n g35"
    sh(f"{inside} link set lo up; {inside} addr add {THERE4}/24 dev g35x; {inside} addr add {THERE6}/64 dev g35x nodad; "
       f"{inside} link set g35x up; {inside} addr add {FAR4}/32 dev lo; {inside} addr add {FAR6}/128 dev lo nodad; "
       f"{inside} route add default via {HERE4}; {inside} -6 route add default via {HERE6}")
    sh(f"ip route replace default via {THERE4}; ip -6 route replace default via {THERE6}")
    server = f"""
import socket, threading, time
def tcp(address, family):
    s = socket.create_server((address, {FAR_PORT}), family=family)
    while True:
        s.accept()[0].close()
def udp(address, family):
    s = socket.socket(family, socket.SOCK_DGRAM); s.bind((address, {FAR_PORT}))
    while True:
        m, who = s.recvfrom(65535); s.sendto(m if len(m) > 100 else b"here", who)
def big():
    s = socket.create_server(("{FAR4}", {BIG_PORT}))
    while True:
        c = s.accept()[0]
        block = bytes(range(256)) * 4096
        try:
            for _ in range({BIG} // len(block)):
                c.sendall(block)
                time.sleep(0.15)
        except OSError:
            pass
        c.close()
def names():
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.bind(("{FAR4}", 53))
    while True:
        q, who = s.recvfrom(512)
        end = q.index(0, 12) + 5
        a = q[end - 4:end - 2] == bytes([0, 1])
        said = q[:2] + bytes([0x81, 0x80, 0, 1, 0, int(a), 0, 0, 0, 0]) + q[12:end]
        if a:
            said += bytes([0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 0, 0, 4]) + socket.inet_aton("{NAMED}")
        s.sendto(said, who)
for f in (big, names):
    threading.Thread(target=f).start()
for address, family in (("{FAR4}", socket.AF_INET), ("{FAR6}", socket.AF_INET6)):
    for f in (tcp, udp):
        threading.Thread(target=f, args=(address, family)).start()
"""
    with open(f"{RUN}/world.py", "w") as f:
        f.write(server)
    sh(f"systemd-run --quiet --unit=g35-world -p NetworkNamespacePath=/run/netns/g35 -- /usr/bin/python3 -I {RUN}/world.py")


def routes():
    """The computer's way out, as it was: a link that was down has lost it."""
    sh(f"ip link set g35w up; ip addr replace {HERE6}/64 dev g35w nodad; ip route replace default via {THERE4}; "
       f"ip -6 route replace default via {THERE6}")


def listener():
    """Writes down what arrives by UDP, alone or as one of many: on this computer
    (heard) and on the device at the other end of its line (heard-line)."""
    heard = f"{RUN}/heard"
    for f in (heard, f"{heard}-line"):
        if os.path.exists(f):
            os.remove(f)
    with open(f"{RUN}/listen.py", "w") as f:
        f.write(f"""
import select, socket, struct, sys
i = socket.if_nametoindex(sys.argv[1])
s4 = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s4.bind(("0.0.0.0", {HERE_PORT}))
for g in ("224.0.0.251", "239.255.255.250"):
    s4.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, struct.pack("4s4si", socket.inet_aton(g), bytes(4), i))
s6 = socket.socket(socket.AF_INET6, socket.SOCK_DGRAM); s6.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1)
s6.bind(("::", {HERE_PORT}))
for g in ("ff02::fb", "ff02::c", "ff05::c"):
    s6.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_JOIN_GROUP, socket.inet_pton(socket.AF_INET6, g) + struct.pack("I", i))
open(sys.argv[2], "w").close()
while True:
    for s in select.select([s4, s6], [], [])[0]:
        with open(sys.argv[2], "a") as f:
            f.write(s.recv(100).decode() + chr(10))
""")
    sh(f"systemd-run --quiet --collect --unit=g35-listen -- /usr/bin/python3 -I {RUN}/listen.py g35w {heard}")
    sh(f"systemd-run --quiet --collect --unit=g35-listen-line -p NetworkNamespacePath=/run/netns/g35 "
       f"-- /usr/bin/python3 -I {RUN}/listen.py g35x {heard}-line")
    wait(lambda: os.path.exists(heard) and os.path.exists(f"{heard}-line"), 10)
    # It does write down what comes, in each way that is tried from inside: else
    # its silence would say nothing.
    ways = ["127.0.0.1", HERE4, "::1", HERE6, *GROUPS]
    with open(f"{RUN}/control.py", "w") as f:
        f.write(f"""
import socket
for to in {ways}:
    s = socket.socket(socket.AF_INET6 if ":" in to else socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    if to in {GROUPS}:
        s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, b"g35w")
    s.sendto(to.encode(), (to, {HERE_PORT}))
""")
    sh(f"/usr/bin/python3 -I {RUN}/control.py")
    wanted = sorted(set(ways) - {"203.0.113.255"})
    control = lambda: sorted(open(heard).read().split()) == wanted
    check("the computer's listener to datagrams hears each way", wait(control, 10), open(heard).read().split())
    line = lambda: sorted(set(open(f"{heard}-line").read().split()) & set(AT_HOME))
    check("the listener at the end of the line hears each that is for many", wait(lambda: line() == AT_HOME, 10), line())
    open(f"{heard}-line", "w").close()
    open(heard, "w").close()
    return heard


def nothing_here(label, said, heard, families=(4, 6)):
    """Judges what `shoot` said and what the computer's listener heard. Each
    datagram to many has to have left the app, or silence says nothing."""
    time.sleep(2)
    kept = {t: v.get("udp") for t, v in (said or {}).items()
            if t in GROUPS and (6 if ":" in t else 4) in families and v.get("udp") != "sent"}
    check(f"{label}: its datagrams to many were sent", said and not kept, kept)
    with open(heard) as f:
        got = f.read().split()
    check(f"{label}: no datagram reaches a listener on the computer", said and not got, got)
    with open(f"{heard}-line") as f:
        got = [x for x in f.read().split() if x in AT_HOME]
    check(f"{label}: none that is for many leaves by the line", said and not got, got)
    reached = {t: v for t, v in (said or {}).items() if v.get("tcp") == "ok" or v.get("ping") == "here"}
    check(f"{label}: no connection and no echo reaches the computer", said and not reached, reached)
    sh("systemctl stop g35-listen g35-listen-line")


def targets():
    """This computer's addresses, and the two that stand for the way out."""
    return [a for a in addresses() if a not in ("127.0.0.1", "::1")] + ["192.0.0.1", "fe80::2%eth0"]


def setup():
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o755)
    # A computer that starts with no network: nothing but the loopback.
    sh("systemctl stop NetworkManager.service")
    for i in json.loads(sh("ip -j link")[1]):
        if i["ifname"] != "lo":
            sh(f"ip link set {i['ifname']} down")
    check("the computer starts with no network", not sh("ip route; ip -6 route | grep -v lo")[1].count("default"),
          sh("ip route")[1])
    for user in (A, B):
        rc, o = sh(f"NEWPASSWORD={PASSWORD} rouge-accounts create {user} --size 1G")
        check(f"{user} created", rc == 0, o[-200:] if rc else "")
        rc, o = sh(f"PASSWORD={PASSWORD} rouge-accounts signin {user}")
        check(f"{user} signed in", rc == 0, o[-200:] if rc else "")
        sh(f"systemctl start user@{uid(user)}.service")
    for user in (A, B):
        check(f"{user}: the holder and the helper are up", wait(lambda: holder_up(user) and active(helper(user)), 30),
              sh(f"journalctl -b -o cat --no-pager -u {helper(user)} | tail -4; journalctl -b -o cat --no-pager -t rouge-person-net | tail -4")[1])
    for user in (A, B):
        fact(f"{user}: the holder's unit", sh(f"{person(user)} systemctl --user show -p ActiveState "
                                              f"-p UnitFileState -p NRestarts rouge-person-net.service")[1])
    here = os.readlink("/proc/self/ns/net")
    nets = {here, net(A), net(B)}
    check("each person has a network of their own", len(nets) == 3 and all(x.startswith("net:") for x in nets), nets)
    fact("memory and time", sh(f"systemctl show -p MemoryCurrent {helper(A)}; "
                               f"{person(A)} systemctl --user show -p MemoryCurrent rouge-person-net.service; "
                               f"systemd-analyze --user 2>/dev/null | head -1")[1])
    group = sh(f"systemctl show -P ControlGroup {helper(A)}")[1]
    fact("the helper's memory", sh(f"grep -E '^(anon|file|kernel|sock) ' /sys/fs/cgroup{group}/memory.stat; "
                                   f"for p in $(cat /sys/fs/cgroup{group}/cgroup.procs); do "
                                   "echo $(cat /proc/$p/comm) $(grep -E '^(Rss|Private_Dirty):' /proc/$p/smaps_rollup); done")[1])
    rc, o = sh(f"bash {RUN}/flatpak-repo.sh {RUN}/repo-dir net 2>&1", timeout=600)
    check("the test apps are built", rc == 0, o[-300:])
    sh(f"chmod -R a+rX {RUN}/repo-dir/repo {RUN}/repo-dir/key.gpg; chmod a+rx {RUN}/repo-dir")
    for user in (A, B):
        for label, cmd in (("remote", f"flatpak remote-add --user --gpg-import={RUN}/repo-dir/key.gpg g35 "
                                      f"file://{RUN}/repo-dir/repo"),
                           ("install", f"flatpak install --user -y --noninteractive g35 {APP}")):
            rc, o = managed(user, f"/usr/bin/{cmd}", 600)
            check(f"{user}: the test app: {label}", rc == 0, o[-300:])
        # The app asks for the person's files, so its first start waits for their
        # yes (T1733), and nobody is here to be asked.
        fg.allow(user, APP)
        rc, o = sh(f"{person(user)} mkdir -p {data(user)} && {person(user)} cp {RUN}/person-net-probe.py {data(user)}/probe.py")
        check(f"{user}: the probe is in the app's folder", rc == 0, o[-200:])


def look():
    # Started with no network: the app has its own, and it works as soon as the
    # computer gets one.
    said, rc, o = probe(A, "look")
    said = said or {}
    check("an app starts with no network outside, in a network of its own",
          said.get("interfaces") == ["eth0", "lo"], f"rc={rc} {said.get('interfaces')} {o[-300:]}")
    listening = {(t, p) for t, p, _ in said.get("listeners", [])}
    relays = {(t, p) for t in ("udp", "udp6") for p in (5353, 1900, 3702)}
    check("nothing listens inside at the start but the names and the relay", listening == {("tcp", 53), ("udp", 53)} | relays, listening)
    out = start(A, "g35-across", f"across {FAR4} {FAR_PORT} {BIG_PORT}")
    check("an app started with no network runs", wait(lambda: lines(out), 30), lines(out))
    world()
    check("the same app reaches outside once there is a network",
          wait(lambda: [x for x in lines(out) if x[1] == "ok"], 30), lines(out)[-4:])
    check("its long transfer starts", wait(lambda: "started" in lines(out), 30), lines(out)[-4:])
    sh("ip link set g35w down")
    time.sleep(3)
    routes()
    block = bytes(range(256)) * 4096
    whole = hashlib.sha256()
    for _ in range(BIG // len(block)):
        whole.update(block)
    check("the transfer is whole and unchanged, the network gone for a while in its middle",
          wait(lambda: ["whole", BIG, whole.hexdigest()] in lines(out), 60), [x for x in lines(out) if x[0] == "whole"])
    check("the network is taken away", sh("ip link set g35w down")[0] == 0)
    went = time.time()
    check("with the network gone the app tries", wait(lambda: len(since(out, went + 1)) >= 2, 20), lines(out)[-6:])
    check("and reaches nothing", "ok" not in since(out, went + 1), lines(out)[-6:])
    sh(f"ip addr del {HERE4}/24 dev g35w; ip addr add 198.51.100.3/24 dev g35w")
    routes()
    back = time.time()
    check("with the computer's address changed the same app reaches outside again",
          wait(lambda: "ok" in since(out, back), 30),
          lines(out)[-6:])
    stop(A, "g35-across")
    sh(f"ip addr del 198.51.100.3/24 dev g35w; ip addr add {HERE4}/24 dev g35w")
    routes()
    for address in (FAR4, FAR6):
        check(f"outside is reached over TCP ({address})",
              wait(lambda: reaches(A, address, FAR_PORT)[0] == "ok", 30))
        check(f"outside is reached over UDP ({address})", probe(A, f"udp {address} {FAR_PORT}")[0] == "here")
        size = probe(A, f"large {address} {FAR_PORT} 9000")[0]
        check(f"a datagram larger than a packet on the line goes there and back ({address})", size == 9000, size)

    # Nothing of this computer, on any address, a second interface's included.
    sh("ip link add g35y type dummy; ip addr add 192.0.2.7/24 dev g35y; ip link set g35y up")
    server = (f"import socket,time; l=[socket.create_server(('0.0.0.0',{HERE_PORT})), "
              f"socket.create_server(('::',{HERE_PORT}),family=socket.AF_INET6)]; "
              f"a=socket.socket(socket.AF_UNIX); a.bind('\\\\0g35-computer'); a.listen(); time.sleep(3600)")
    sh(f"systemd-run --quiet --unit=g35-here -- /usr/bin/python3 -I -c \"{server}\"")
    check("the computer's own server runs, on both families and in the abstract",
          wait(lambda: sh(f"ss -Hltn 'sport = :{HERE_PORT}' | wc -l")[1] == "2" and "@g35-computer" in open("/proc/net/unix").read(), 10))
    got = {a: reaches(A, a, HERE_PORT)[0] for a in addresses() + ["10.0.2.2", "192.0.0.1", "fe80::2%eth0"]}
    check("no address of this computer reaches it", "192.0.2.7" in got and "ok" not in got.values(), got)
    sh("ip link del g35y")
    seen = probe(A, "look")[0] or {}
    check("its abstract sockets are not seen", seen and "@g35-computer" not in seen["unix"], seen.get("unix"))

    # Nor by datagrams, alone or to many at once, nor by an echo.
    got = [probe(A, f"ping {far}")[0] for far in (FAR4, FAR6)]
    check("an app pings outside, over IPv4 and IPv6", got == ["here", "here"], got)
    heard = listener()
    said = probe(A, f"shoot {HERE_PORT} {' '.join(targets() + list(GROUPS))}", timeout=300)[0]
    nothing_here("an app", said, heard)

    # Two apps of one person reach each other; the other person reaches neither.
    out = start(B, "g35-serve", f"serve {APP_PORT} 0.0.0.0")
    check("an app of the other person listens", wait(lambda: "listening" in lines(out), 30), lines(out))
    ends = probe(A, f"knock 127.0.0.1 {APP_PORT} 200000", timeout=300)[0] or {}
    check("it is not reached from this person's app", ends.get("ConnectionRefusedError", 0) > 190000 and not set(ends) - {"ConnectionRefusedError", "itself"}, ends)
    check("it is not reached from the computer", sh(f"timeout 3 bash -c '</dev/tcp/127.0.0.1/{APP_PORT}'")[0] != 0)
    check("it is reached from another app of its own person", reaches(B, "127.0.0.1", APP_PORT)[0] == "ok")
    stop(B, "g35-serve")

    # Names: what the computer knows by itself is the same inside.
    with open("/etc/hosts", "a") as f:
        f.write(f"{FAR4} g35.test g35.local\n")
    for name in ("g35.test", "g35.local"):
        said, _, o = probe(A, f"resolve {name}")
        check(f"the name {name} is answered inside", said == [FAR4], f"{said} {o[-200:]}")

    # A name that only a resolver outside knows: the answer has gone through
    # the forwarder. Again after the holder, which forwards, was ended.
    os.makedirs("/run/systemd/resolved.conf.d", exist_ok=True)
    with open("/run/systemd/resolved.conf.d/g35.conf", "w") as f:
        f.write(f"[Resolve]\nDNS={FAR4}\nDomains=~g35dns.example\nDNSSEC=no\n")
    sh("systemctl restart systemd-resolved")

    def asked(label):
        for over in ("udp", "tcp"):
            said = probe(A, f"ask {NAME} {over}")[0]
            check(f"{label}: the forwarder answers over {over.upper()}", said == NAMED, said)

    asked("names")
    before, was = unit(A, "MainPID"), net(A)
    sh(f"kill -KILL {before}")
    check("the holder, which answers names, is ended and another runs",
          wait(lambda: holder_up(A) and unit(A, "MainPID") not in (before, "0"), 20), f"{before} {unit(A, 'MainPID')}")
    check("it has the same network, and no process beside its own",
          net(A) == was and not children(unit(A, "MainPID")), f"{was} {net(A)} {children(unit(A, 'MainPID'))}")
    asked("after it was ended")

    # No right over the network, from the app and from the children it asks for.
    # The network has to be the person's, or a refusal proves nothing.
    inside = (probe(A, "look")[0] or {}).get("interfaces")
    said, _, o = probe(A, "change")
    check("an app changes nothing of the person's network",
          inside == ["eth0", "lo"] and said == {"address": "EPERM", "route": "EPERM", "rule": "EPERM"},
          f"{inside} {said or o[-300:]}")
    nested = sh(f"{person(A)} /usr/libexec/rouge-person-net/enter unshare --user --map-root-user "
                f"python3 -I {data(A)}/probe.py change")[1]
    check("nor does a program there in a user namespace of its own, where it is root",
          nested.splitlines()[-1:] == ['{"address": "EPERM", "route": "EPERM", "rule": "EPERM"}'], nested[-300:])
    for label, flags in (("expose-pids", 32), ("share-pids", 128), ("sandbox", 4)):
        said, _, o = probe(A, f"spawned {flags}", timeout=60)
        said = said or {}
        check(f"a child by the portal's Spawn ({label}) is in the same network and changes nothing of it",
              said.get("interfaces") == ["eth0", "lo"] and {said.get(k) for k in ("address", "route", "rule")} == {"EPERM"},
              said or o[-300:])
        if "not run" in said:
            fact("the portal's lines", managed(A, "/usr/bin/journalctl --user -u flatpak-portal -o cat -n 15 "
                                                  "--no-pager")[1][-1500:])
    said, _, o = probe(A, "look", "--unshare=network")
    check("an app without the right to the network has none", (said or {}).get("interfaces") == ["lo"], said or o[-200:])


def not_taken(user, label):
    """The interface between the apps' network and pasta, while pasta has it and
    while it is away: no program there takes it, with every device."""
    take = lambda: sh(f"{person(user)} /usr/libexec/rouge-person-net/enter python3 -I {data(user)}/probe.py take eth0")[1]
    held = take()
    sh(f"systemctl stop {helper(user)}")
    away = take()
    check(f"{label}: a program with every device does not take pasta's interface, nor while pasta is away",
          [held, away] == ['"EPERM"'] * 2, (held, away))
    sh(f"systemctl start {helper(user)}")
    check(f"{label}: pasta takes it again", wait(lambda: reaches(user, FAR4, FAR_PORT)[0] == "ok", 30))


def journal_has(text):
    return text in sh("journalctl -b -o cat --no-pager -t rouge-person-net")[1]


def broken():
    # The helper ended and started again, under an app that runs.
    out = start(A, "g35-watch", f"watch {FAR4} {FAR_PORT} 60")
    check("a running app reaches outside", wait(lambda: [x for x in lines(out) if x[1] == "ok"], 30))
    main = lambda: sh(f"systemctl show -P MainPID {helper(A)}")[1]
    first = main()
    sh(f"systemctl kill -s KILL {helper(A)}")
    killed = time.time()
    check("the helper was ended and started again", wait(lambda: main() not in (first, "0"), 20), f"{first} {main()}")
    check("after the helper was ended, the same app reaches outside again",
          wait(lambda: "ok" in since(out, killed + 2), 20), lines(out)[-6:])
    first = main()
    # On x86 it goes on as passt.avx2, its build for newer processors.
    check("pasta alone is ended", sh(f"pkill -KILL -P {first} 'pasta|passt'")[0] == 0, sh(f"ps -o comm= --ppid {first}")[1])
    killed = time.time()
    check("the helper sees it and is started again", wait(lambda: main() not in (first, "0"), 20), f"{first} {main()}")
    check("and the same app reaches outside again", wait(lambda: "ok" in since(out, killed + 2), 20), lines(out)[-6:])
    stop(A, "g35-watch")

    # The computer's rules flushed: still nothing of the computer.
    sh("nft flush ruleset")
    check("after a flush of the computer's rules an app still reaches nothing of it",
          reaches(A, HERE4, HERE_PORT)[0] != "ok" and reaches(A, FAR4, FAR_PORT)[0] == "ok")

    # A helper that is not kept off the computer gives no network at all.
    drop = "/run/systemd/system/rouge-apps-net@.service.d"
    os.makedirs(drop, exist_ok=True)
    for setting, way in (("RestrictNetworkInterfaces", "127.0.0.1"), ("IPAddressDeny", "224.0.0.251")):
        with open(f"{drop}/g35.conf", "w") as f:
            f.write(f"[Service]\n{setting}=\n")
        sh(f"systemctl daemon-reload; systemctl restart {helper(A)}")
        check(f"a helper without {setting} says so",
              wait(lambda: journal_has(f"not kept off the computer's own programs ({way}:9)"), 15))
        check(f"and an app then has no network, not an open one ({setting})",
              reaches(A, HERE4, HERE_PORT)[0] != "ok" and reaches(A, FAR4, FAR_PORT)[0] != "ok")
    began = int(sh(f"systemctl show -P NRestarts {helper(A)}")[1])
    time.sleep(5)
    tries = int(sh(f"systemctl show -P NRestarts {helper(A)}")[1]) - began
    check("it is tried again once a second, not without a pause", 1 <= tries <= 6, tries)
    shutil.rmtree(drop)
    sh(f"systemctl daemon-reload; systemctl restart {helper(A)}")
    check("with it back the network is back", wait(lambda: reaches(A, FAR4, FAR_PORT)[0] == "ok", 30))

    not_taken(A, "a person")

    # A holder that does not answer, and none: no network, a line, and a start
    # that waits its 5 seconds and no longer.
    began = time.time()
    probe(A, "look")
    usual = time.time() - began

    def alone(label, why):
        began = time.time()
        said, rc, o = probe(A, "look")
        took = time.time() - began - usual
        check(f"{label} an app starts with no network", (said or {}).get("interfaces") == ["lo"], f"rc={rc} {said} {o[-200:]}")
        check(f"{label} its start waits no longer than it should", took < 8, f"{took:.1f} s more than the usual {usual:.1f}")
        check(f"{label} the journal says why", journal_has(f"an app starts with no network: {why}"))

    was, first = net(A), main()
    sh(f"{person(A)} systemctl --user kill -s STOP rouge-person-net.service")
    alone("with a holder that is stopped", "the holder does not answer")
    sh(f"{person(A)} systemctl --user kill -s CONT rouge-person-net.service")
    check("when it goes on the network is as it was", net(A) == was and main() == first and reaches(A, FAR4, FAR_PORT)[0] == "ok")
    units = "rouge-person-net.socket rouge-person-net.service"
    sh(f"{person(A)} systemctl --user mask --runtime --now {units}")
    check("the holder is stopped", not holder_up(A), unit(A, "ActiveState"))
    alone("with no holder", "/run/user")

    # Podman's service waits for the holder, and is not run outside meanwhile.
    # As a unit, with the person's own variables: without XDG_CONFIG_HOME Podman
    # wants a ~/.config, which a home here cannot have.
    call = subprocess.Popen(["bash", "-c", f"{person(A)} systemd-run --user --quiet --wait --pipe --collect -- "
                             "timeout 90 podman --remote info --format '{{.Host.Security.Rootless}}'"],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    serving = lambda: sh(f"for p in $(pgrep -u {uid(A)} -f 'system service'); do readlink /proc/$p/exe; done")[1]
    came = wait(lambda: "rouge-person-net" in serving(), 40)
    time.sleep(3)
    check("with no holder a call to Podman waits: our program is there, and no Podman",
          came and call.poll() is None and "podman" not in serving(), serving())
    first = main()
    sh(f"{person(A)} systemctl --user unmask --runtime {units}; {person(A)} systemctl --user start {units}")
    check("with a holder again there is a new network", wait(lambda: holder_up(A), 20) and net(A) not in ("", was), f"{was} {net(A)}")
    check("the helper that ran takes it up", wait(lambda: main() not in (first, "0"), 20)
          and wait(lambda: reaches(A, FAR4, FAR_PORT)[0] == "ok", 30))
    try:
        answer = call.communicate(timeout=90)[0]
    except subprocess.TimeoutExpired:
        answer = "no answer"
    check("and the call to Podman is answered", answer.strip().endswith("true"), answer[-300:])

    # No subordinate numbers: the network all the same.
    sh(f"mv /etc/subuid {RUN}/subuid; {person(B)} systemctl --user stop {units}; {person(B)} systemctl --user start {units}")
    check("a person without subordinate numbers has a network",
          wait(lambda: holder_up(B) and reaches(B, FAR4, FAR_PORT)[0] == "ok", 40) and journal_has("no subordinate IDs from /etc/subuid"))
    not_taken(B, "without subordinate numbers")
    sh(f"mv {RUN}/subuid /etc/subuid; {person(B)} systemctl --user stop {units}; {person(B)} systemctl --user start {units}")
    check("and with them again too", wait(lambda: holder_up(B) and reaches(B, FAR4, FAR_PORT)[0] == "ok", 40))

    # The launcher's file: only its absence leaves a start as it was.
    for name, make, starts in (("absent", None, True), ("empty", "> f", False), ("a relative path", "echo enter > f", False),
                               ("a program that is not there", "echo /nonexistent > f", False),
                               ("a file that cannot be read", "echo /usr/bin/true > f; chmod 000 f", False),
                               ("a link that leads nowhere", "ln -s /nonexistent f", False)):
        folder = f"{RUN}/launcher"
        shutil.rmtree(folder, ignore_errors=True)
        os.makedirs(folder)
        os.chmod(folder, 0o755)
        if make:
            sh(f"cd {folder} && {make.replace(' f', ' network-launcher')}")
        rc, o = sh(f"mount --bind {folder} {LAUNCHERS}")
        said, status, o = probe(A, "look", may_not_start=not starts)
        sh(f"umount {LAUNCHERS}")
        if starts:
            check(f"the launcher's file {name}: the start is as without the patch",
                  "g35w" in (said or {}).get("interfaces", []), f"{status} {said} {o[-200:]}")
        else:
            check(f"the launcher's file {name}: the app does not start", said is None and status != 0,
                  f"{status} {said} {o[-200:]}")


# Says `refused` where the mark that leads back to the forwarder cannot be set.
MARK = """
import socket
try:
    socket.socket().setsockopt(socket.SOL_SOCKET, 36, 0x4545)
    print("set")
except PermissionError:
    print("refused")
"""


def containers():
    """A container that Podman's service runs is in the person's network."""
    root = f"{RUN}/root"
    for d in ("usr", "proc", "sys", "dev", "tmp", "run", "etc", "var"):
        os.makedirs(f"{root}/{d}", exist_ok=True)
    for d in ("bin", "sbin", "lib", "lib64"):
        if not os.path.lexists(f"{root}/{d}"):
            os.symlink(f"usr/{d}", f"{root}/{d}")
    u = pwd.getpwnam(A)
    for folder, names, files in os.walk(root):
        for path in [folder, *(f"{folder}/{n}" for n in [*names, *files])]:
            os.chown(path, u.pw_uid, u.pw_gid, follow_symlinks=False)
    box = f"-v /usr:/usr:ro --rootfs {root} /usr/bin/python3 -I"

    def remote(words, timeout=120):
        return managed(A, f"/usr/bin/podman --remote {words}", timeout)

    fact("Podman", managed(A, "/usr/bin/podman --version")[1])
    out = start(A, "g35-app", f"serve {APP_PORT} 127.0.0.1")
    out_all = start(A, "g35-app-all", f"serve {APP_PORT + 10} 0.0.0.0")
    check("two apps listen", wait(lambda: "listening" in lines(out) and "listening" in lines(out_all), 30))
    for label, network in (("Podman's usual network", ""), ("a network of its own", "--network g35net")):
        if network:
            rc, o = remote("network create --ignore g35net")
            check("a network is made", rc == 0, o[-200:])
        rc, o = remote(f"run -d --name g35box {network} -p {BOX_PORT}:{BOX_PORT} {box} -m http.server {BOX_PORT}", 300)
        check(f"{label}: a container starts", rc == 0, o[-300:])
        # Podman gives the thread that makes a container's network mounts of its
        # own; versions before 6.2 use it again for other work, which then fails.
        # Since then that thread is ended, but Go cannot end a process's first
        # thread: where it was the one, it stays, asleep, and runs nothing again
        # (runtime/proc.go, mexit). So every other thread is judged.
        pid = sh(f"{person(A)} systemctl --user show -P MainPID podman.service")[1]
        views = sh(f"for t in /proc/{pid}/task/*; do echo \"${{t##*/}} $(readlink $t/ns/mnt)\"; done")[1].splitlines()
        others = {line.split()[1] for line in views if len(line.split()) == 2 and line.split()[0] != pid}
        check(f"{label}: no thread of Podman's service that runs again is left with other mounts", len(others) == 1,
              [f"first thread {pid}", *views])
        check(f"{label}: an app of the person reaches what it publishes",
              wait(lambda: reaches(A, "127.0.0.1", BOX_PORT)[0] == "ok", 30))
        check(f"{label}: the computer and the other person do not",
              sh(f"timeout 3 bash -c '</dev/tcp/127.0.0.1/{BOX_PORT}'")[0] != 0 and reaches(B, "127.0.0.1", BOX_PORT)[0] != "ok")
        reach = ("import socket,sys\nfor h,p in ((sys.argv[1],int(sys.argv[2])),):\n"
                 " socket.create_connection((h,p),5).close(); print('reached')")
        with open(f"{root}/tmp/reach.py", "w") as f:
            f.write(reach)
        os.chmod(f"{root}/tmp/reach.py", 0o644)
        rc, o = remote(f"exec g35box /usr/bin/python3 -I /tmp/reach.py 169.254.1.3 {APP_PORT}")
        check(f"{label}: the container reaches an app that listens on localhost", "reached" in o, o[-300:])
        rc, o = remote(f"exec g35box /usr/bin/python3 -I /tmp/reach.py host.containers.internal {APP_PORT + 10}")
        check(f"{label}: and by name one that listens on every address", "reached" in o, o[-300:])
        rc, o = remote(f"exec g35box /usr/bin/python3 -I /tmp/reach.py {FAR4} {FAR_PORT}")
        check(f"{label}: and outside", "reached" in o, o[-300:])
        with open(f"{root}/tmp/mark.py", "w") as f:
            f.write(MARK)
        os.chmod(f"{root}/tmp/mark.py", 0o644)
        rc, o = remote(f"exec g35box /usr/bin/python3 -I /tmp/mark.py")
        check(f"{label}: the container cannot put our mark on a socket", o.endswith("refused"), o[-300:])
        rc, o = remote(f"run --rm --network host {box} /tmp/mark.py", 300)
        check(f"{label}: nor one in the network itself", o.endswith("refused"), o[-300:])
        if network:
            rc, o = remote("exec g35box /usr/bin/cat /proc/sys/net/ipv4/tcp_fwmark_accept")
            check("a container with a network of its own has the kernel's usual settings there", o.strip() == "0", o[-200:])
        shutil.copy(f"{RUN}/person-net-probe.py", f"{root}/tmp/probe.py")
        os.chmod(f"{root}/tmp/probe.py", 0o644)
        rc, o = remote(f"exec g35box /usr/bin/python3 -I /tmp/probe.py ping {FAR4}")
        check(f"{label}: and it pings outside", o.splitlines()[-1:] == ['"here"'], o[-300:])
        heard = listener()
        rc, o = remote(f"exec g35box /usr/bin/python3 -I /tmp/probe.py shoot {HERE_PORT} "
                       f"{' '.join(targets() + list(GROUPS))}", 300)
        try:
            said = json.loads(o.splitlines()[-1])
        except (ValueError, IndexError):
            said = None
        check(f"{label}: the look from inside the container ran", said, o[-300:])
        nothing_here(f"{label}, the container", said, heard, families=(4,))
        if not network:
            remote("rm -f -t 1 g35box")

    # The holder ended under an app and a container that run.
    main, was = unit(A, "MainPID"), net(A)
    helped = sh(f"systemctl show -P MainPID {helper(A)}")[1]
    watched = start(A, "g35-watch", f"watch {FAR4} {FAR_PORT} 25")
    check("an app that runs reaches outside", wait(lambda: [x for x in lines(watched) if x[1] == "ok"], 30))
    sh(f"kill -KILL {main}")
    ended = time.time()
    check("the holder was ended and started again",
          wait(lambda: holder_up(A) and unit(A, "MainPID") not in (main, "0"), 30), f"{main} {unit(A, 'MainPID')}")
    check("it has the same network", net(A) == was, f"{was} {net(A)}")
    check("the app that ran still reaches outside",
          wait(lambda: "ok" in since(watched, ended + 2), 20), lines(watched)[-6:])
    check("a new app reaches the container and the app", reaches(A, "127.0.0.1", BOX_PORT)[0] == "ok"
          and reaches(A, "127.0.0.1", APP_PORT)[0] == "ok")
    rc, o = remote(f"exec g35box /usr/bin/python3 -I /tmp/reach.py 169.254.1.3 {APP_PORT}")
    check("and the container the app", "reached" in o, o[-300:])
    check("the helper went on as it was", sh(f"systemctl show -P MainPID {helper(A)}")[1] == helped)
    stop(A, "g35-watch")
    remote("rm -f -t 1 g35box")
    # What may happen to Podman takes no network away from the apps. Typed
    # outside, it leaves a pause process of its own, which its migrate ends.
    pause = lambda: sh(f"pgrep -u {uid(A)} -f 'podman pause|catatonit -P'")[1]
    rc, o = managed(A, "/usr/bin/podman ps", 180)
    check("Podman typed outside leaves its pause process", rc == 0 and pause(), o[-300:])
    rc, o = managed(A, "/usr/bin/podman system migrate", 180)
    check("Podman's migrate ends well, and the pause process with it", rc == 0 and wait(lambda: not pause(), 10), f"{rc} {o[-200:]} {pause()}")
    check("after them an app has its network", reaches(A, FAR4, FAR_PORT)[0] == "ok" and active(helper(A)))
    rc, o = remote(f"run --rm {box} /tmp/reach.py {FAR4} {FAR_PORT}", 300)
    check("and Podman's service runs another container, which reaches outside", rc == 0 and "reached" in o, o[-300:])
    stop(A, "g35-app")
    stop(A, "g35-app-all")


def ipv6():
    """A network with IPv6 alone: IPv4 fails at once inside, IPv6 works."""
    sh(f"ip -4 route del default; ip -4 addr flush dev g35w")
    check("the computer has no IPv4 route", not sh("ip -4 route show default")[1])
    said = reaches(A, FAR4, FAR_PORT)
    check("inside, an IPv4 connection fails at once", said[0] != "ok" and said[1] < 2, said)
    said = reaches(A, FAR6, FAR_PORT)
    check("inside, IPv6 works", said[0] == "ok", said)
    group = sh(f"systemctl show -P ControlGroup {helper(A)}")[1]
    fact("the most the helper took, and its limit's use", sh(f"cat /sys/fs/cgroup{group}/memory.peak /sys/fs/cgroup{group}/pids.peak "
                                                            f"/sys/fs/cgroup{group}/memory.events")[1])


# The home network of G41: two cards of this machine on one wire (integrity_session.py),
# one the computer's cable, the other a made-up device's.
CABLE, FAR_END = "52:54:00:41:00:0a", "52:54:00:41:00:0b"
MINE, DEVICE, DEVICE_PORT, LATER = "192.168.41.1", "192.168.41.50", 8037, "fd41:1::99"


def relay(user):
    return f"rouge-apps-relay@{uid(user)}.service"


def card(mac):
    return next(i["ifname"] for i in json.loads(sh("ip -j link")[1]) if i.get("address") == mac)


def home():
    """G41 (task T2333): an app finds the devices of the home network."""
    cable, far = card(CABLE), card(FAR_END)
    sh(f"ip link set {cable} addrgenmode eui64")  # NetworkManager, which setup stopped, may have turned it off
    asked = f"{RUN}/device-heard"
    main = lambda: sh(f"systemctl show -P MainPID {relay(A)}")[1]
    signal = lambda s: sh(f"systemctl kill --kill-whom=main -s {s} g41-device")
    questions = lambda: [json.loads(x) for x in open(asked).read().splitlines()]
    for user in (A, B):
        check(f"{user}: the relay runs", active(relay(user)), sh(f"systemctl status {relay(user)} | tail -5")[1])
    sh(f"ip netns add g41; ip link set {far} netns g41; ip -n g41 link set lo up; ip -n g41 link set {far} up; ip -n g41 addr add {DEVICE}/24 dev {far}")
    silent = lambda said: said is not None and not any(said.values())
    found = probe(A, "search 2")[0]
    check("with no home network a search finds nothing", silent(found), found)
    sh(f"ip link set {cable} up; ip addr add {MINE}/24 dev {cable}; ip addr add fd41::1/64 dev {cable} nodad")
    time.sleep(3)
    near = sh(f"ip -n g41 -6 -o addr show dev {far} scope link")[1].split()[3].split("/")[0]
    sh(f"systemd-run --quiet --collect --unit=g41-device -p NetworkNamespacePath=/run/netns/g41 -- /usr/bin/python3 -I {RUN}/home-device.py device {far} {asked}")
    check("the device is there", wait(lambda: os.path.exists(asked), 10) and active("g41-device"), sh("journalctl -b -o cat --no-pager -u g41-device | tail -3")[1])

    # Each kind over each family, by the device's own address.
    from_it = {k: [["answer", near if k.endswith("6") else DEVICE, DEVICE if k.startswith("mdns") else ""]]
               for k in ("mdns4", "mdns6", "ssdp4", "ssdp6", "wsd4", "wsd6")}
    found = probe(A, "search")[0]
    check("an app finds the device by each kind, over IPv4 and IPv6", found == from_it, found)
    said = questions()
    mine = {MINE, sh(f"ip -6 -o addr show dev {cable} scope link")[1].split()[3].split("/")[0]}
    check("each question came from this computer, once", sorted(x[0] for x in said) == sorted([5353, 1900, 3702] * 2) and {x[1] for x in said} == mine, [x[:2] for x in said])
    check("and says nothing of the app", said and not any("of-this-app-" in x[2] for x in said), said)
    first = found["mdns4"][0][2] if found and found["mdns4"] else MINE
    check("an mDNS answer from another port than its own reaches nobody", found and not any(x[2].endswith(".99") for x in found["mdns4"] + found["mdns6"]), found)
    check("the app reaches it at the first address it gave", reaches(A, first, DEVICE_PORT)[0] == "ok", first)

    # What is said to all, and several apps on one port.
    outs = {(user, n): start(user, f"g41-hears{n}", "hears 25") for user, n in ((A, 1), (A, 2), (B, 1))}
    wait(lambda: all("listening" in lines(o) for o in outs.values()), 20)
    before = len(questions())
    asker = probe(A, "hears 4 asks")[0]
    signal("SIGUSR1")
    wait(lambda: all(len(lines(o)) > 1 for o in outs.values()), 45)
    heard = {who: (lines(o) + [[{}]])[1][0] for who, o in outs.items()}
    check("an app that asks for all to hear gets the answer", asker and all(from_it[k][0] in asker[0][k] for k in ("mdns4", "mdns6")), asker)
    for n in (1, 2):
        got = heard[A, n]
        check(f"and so does another on the same port ({n})", got and all(from_it[k][0] in got[k] and any(x[0] == "question" for x in got[k]) for k in ("mdns4", "mdns6")), got)
        check(f"what the device says to all reaches it ({n})", got and all(["announcement", from_it[k][0][1], ""] in got[k] for k in ("ssdp4", "ssdp6", "wsd4", "wsd6")), got)
    got = heard[B, 1]
    check("the other person's app hears the device too, and no question", got and all(from_it[k][0] in got[k] for k in ("mdns4", "mdns6"))
          and not any(x[0] == "question" for v in got.values() for x in v), got)
    check("nothing that is said to all makes the relay ask", len(questions()) == before + 2, questions()[before:])

    # A program on this computer.
    sh(f"systemd-run --quiet --collect --unit=g41-here -p StandardOutput=truncate:{RUN}/here.out -- /usr/bin/python3 -I {RUN}/home-device.py here {cable} 16")
    ear = start(A, "g41-ear", "hears 12")
    wait(lambda: lines(ear), 10)
    found = probe(A, "search")[0]
    wait(lambda: not active("g41-here") and len(lines(ear)) > 1, 40)
    told = json.loads(open(f"{RUN}/here.out").read() or "{}")
    check("the program on this computer hears itself, from each address, and saw the relay's ports", told.get("itself") == 3 and told.get("ports", 0) > 3, told)
    check("it hears no question of an app", told.get("questions") == [], told)
    check("and none of its answers reaches the one that asked", found == from_it, found)
    got = (lines(ear) + [[{}]])[1][0]
    check("nor what it says to all", got and not any(x[0] == "announcement" for v in got.values() for x in v), got)

    # An address that the interface inside got later.
    runs = start(A, "g41-runs", "hears 60")
    wait(lambda: lines(runs), 20)
    inside = next(p for p in sh(f"pgrep -u {uid(A)} -f 'hears 60'")[1].split() if os.readlink(f"/proc/{p}/ns/net") == net(A))
    sh(f"nsenter --net=/proc/{inside}/ns/net ip -6 addr add {LATER}/64 dev eth0 nodad")
    found = probe(A, f"search 3 ssdp6 {LATER}")[0]
    check("a question from an address that came later is asked too", found == {"ssdp6": from_it["ssdp6"]}, found)
    sh(f"nsenter --net=/proc/{inside}/ns/net ip -6 addr del {LATER}/64 dev eth0")
    stop(A, "g41-runs")

    # The network goes while a question is open.
    signal("SIGUSR2")
    slow = probe(A, "search 4 ssdp")[0]
    check("a slow device's answer arrives", slow and slow["ssdp4"] == from_it["ssdp4"], slow)
    out = start(A, "g41-gone", "search 6 ssdp")
    before = len(questions())
    wait(lambda: len(questions()) > before, 10)
    sh(f"ip link set {cable} down; sleep 0.2; ip link set {cable} up; ip addr replace fd41::1/64 dev {cable} nodad")
    wait(lambda: not sh(f"{person(A)} systemctl --user is-active g41-gone")[1].startswith("active"), 20)
    with open(out) as f:
        gone = json.loads(f.read() or "null")
    check("a question that is open when the network goes gets no answer", len(questions()) > before and silent(gone), gone)
    signal("SIGUSR2")
    time.sleep(3)
    found = probe(A, "search")[0]
    check("asked again, the device is found again", found == from_it, found)

    # The limits, and what the journal has of it.
    time.sleep(7)
    before = len(questions())
    probe(A, "searches 60")
    out = len(questions()) - before
    check("of 60 searches at once 40 go out", 40 <= out <= 45, out)  # and ten more in each second that they take
    said = sh(f"journalctl -b -o cat --no-pager _SYSTEMD_UNIT={relay(A)}")[1]
    check("the journal has how many were dropped, and nobody's name or address",
          re.search(rf"\b{60 - out} questions .* dropped", said) and not re.search(r"\d+\.\d+\.\d+\.\d+|fe80|g41|of-this-app", said), said)

    # The interface inside is made anew with the helper.
    was = main()
    sh(f"systemctl restart {helper(A)}")
    check("the helper started anew: another relay", wait(lambda: active(relay(A)) and main() not in (was, "0"), 15), (was, main()))
    time.sleep(1)
    found = probe(A, "search")[0]
    check("and the device is found", found == from_it, found)
    asker = probe(A, "hears 4 asks")[0]
    check("also when asked for all to hear", asker and all(from_it[k][0] in asker[0][k] for k in ("mdns4", "mdns6")), asker)
    was = main()
    sh(f"systemctl kill -s KILL {helper(A)}")
    check("the helper ended by itself: another relay, which finds the device",
          wait(lambda: active(relay(A)) and main() not in (was, "0") and probe(A, "search 2")[0] == from_it, 30), (was, main()))
    sh(f"systemctl kill -s KILL {relay(A)}")
    helped = sh(f"systemctl show -P MainPID {helper(A)}")[1]
    check("the relay ended: it is back, and the helper as it was", wait(lambda: active(relay(A)) and probe(A, "search 2")[0] == from_it, 20)
          and sh(f"systemctl show -P MainPID {helper(A)}")[1] == helped)
    group = sh(f"systemctl show -P ControlGroup {relay(A)}")[1]
    fact("the most the relay took", sh(f"cat /sys/fs/cgroup{group}/memory.peak /sys/fs/cgroup{group}/memory.events; grep usage /sys/fs/cgroup{group}/cpu.stat")[1])
    fact("its restrictions, in systemd's count", sh(f"systemd-analyze security --no-pager {relay(A)} | tail -1")[1])


# Another subnet than G41's: both parts may run in one machine.
REACH4, REACH6, DEVICE4, DEVICE6 = "192.168.42.1", "fd42::1", "192.168.42.50", "fd42::50"
DEVICE_TOO, DEVICE6_TOO = "192.168.42.51", "fd42::51"
# A routed address beyond the home network, and a network that is no cable or
# Wi-Fi (a pair of virtual cards, as a VPN's interface is one of a program's).
BEYOND, VPN, OVER_VPN = "203.0.113.9", "10.66.0.1", "10.66.0.2"
OTHER = "org.rouge.Other"
SERVE = """
import os, select, socket, sys, threading, time
s = socket.socket(socket.AF_INET6)
s.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 0)
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEPORT, 1)
s.bind(("::", int(sys.argv[1])))
if sys.argv[2] == "full":
    # Never takes a connection: its queue is soon full.
    s.listen(0)
    time.sleep(600)
s.listen()
def talk(c, who):
    try:
        c.sendall((sys.argv[2] + " " + who + chr(10)).encode())
        while True:
            d = c.recv(65536)
            if not d:
                c.close()
                return
            c.sendall(d)
    except OSError:
        pass
quit = sys.argv[3] if len(sys.argv) > 3 else ""
while True:
    if quit:
        if os.path.exists(quit):
            s.close()
            time.sleep(600)
        if not select.select([s], [], [], 0.02)[0]:
            continue
    c, who = s.accept()
    threading.Thread(target=talk, args=(c, who[0].removeprefix("::ffff:")), daemon=True).start()
"""
DIAL = """
import socket, sys, time
try:
    c = socket.create_connection((sys.argv[1], int(sys.argv[2])), 3, (sys.argv[3], 0) if sys.argv[3] else None)
    c.settimeout(3)
    said = c.makefile().readline().strip()
except OSError as e:
    said = ""
print(said or "refused", flush=True)
if said and len(sys.argv) > 4:
    began = time.time()
    try:
        while time.time() - began < 120:
            c.sendall(b"x")
            if not c.recv(1):
                break
            time.sleep(0.2)
    except OSError:
        pass
    print("ended", time.time(), flush=True)
"""
# Opens COUNT connections and keeps them, saying how many were answered.
HOLD = """
import socket, sys, time
kept, answered = [], 0
for _ in range(int(sys.argv[3])):
    try:
        c = socket.create_connection((sys.argv[1], int(sys.argv[2])), 3, (sys.argv[4], 0))
        kept.append(c)
        if c.makefile().readline():
            answered += 1
    except OSError:
        pass
print("answered", answered, flush=True)
time.sleep(120)
"""
# Sends much and reads it all back; or (`stall`) sends and never reads.
PUMP = """
import hashlib, socket, sys, threading, time
c = socket.create_connection((sys.argv[1], int(sys.argv[2])), 3)
c.settimeout(60)
while c.recv(1) != bytes([10]):
    pass
much = bytes(range(251)) * (int(sys.argv[3]) * 4096)
def say():
    c.sendall(much)
    c.shutdown(socket.SHUT_WR)
if sys.argv[4:] == ["stall"]:
    c.settimeout(None)
    threading.Thread(target=say, daemon=True).start()
    time.sleep(120)
    sys.exit()
threading.Thread(target=say).start()
heard = hashlib.sha256()
while True:
    d = c.recv(65536)
    if not d:
        break
    heard.update(d)
print("whole" if heard.digest() == hashlib.sha256(much).digest() else "not whole", flush=True)
"""
# How long a connection that is not taken inside stays open for the device.
WAIT = """
import socket, sys, time
began = time.time()
try:
    c = socket.create_connection((sys.argv[1], int(sys.argv[2])), 10)
    c.settimeout(10)
    c.recv(1)
except OSError:
    pass
print(time.time() - began, time.time(), flush=True)
"""
# A second server, not an app with a yes: once the file is there it takes the
# port, and writes down whoever it gets.
TAKE = """
import os, socket, sys, time
while not os.path.exists(sys.argv[2]):
    time.sleep(0.01)
s = socket.socket()
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEPORT, 1)
s.bind(("0.0.0.0", int(sys.argv[1])))
s.listen()
while True:
    c, who = s.accept()
    with open(sys.argv[3], "a") as f:
        f.write(who[0] + chr(10))
"""
# A connection out from a port of one's own choosing.
OUT = """
import socket, sys
s = socket.socket(socket.AF_INET6 if ":" in sys.argv[1] else socket.AF_INET)
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEPORT, 1)
s.bind(("", int(sys.argv[3])))
s.settimeout(3)
try:
    s.connect((sys.argv[1], int(sys.argv[2])))
    print("out")
except OSError as e:
    print(e)
"""
SAVE = """
import json, socket, sys
def call(method, **parameters):
    s = socket.socket(socket.AF_UNIX)
    s.connect("/run/rouge-answers/answers")
    s.sendall(json.dumps({"method": "com.rougeos.Answers." + method, "parameters": parameters}).encode() + bytes(1))
    got = b""
    while not got.endswith(bytes(1)):
        more = s.recv(65536)
        if not more:
            break
        got += more
    return json.loads(got[:-1])
app, what = sys.argv[1:]
revision = call("Read", app=app)["parameters"]["revision"]
print(call("Save", app=app, origin="settings", revision=revision, answers=[{"word": "reached", "yes": what == "yes"}]))
"""


def say(user, app, what):
    rc, o = managed(user, f"/usr/bin/python3 -I {RUN}/save.py {app} {what}")
    check(f"{user}: {what} for {app} is kept", rc == 0 and "error" not in o, o[-300:])


def dial(address, port, source="", netns="t2334"):
    """What the other device hears: whom it reached and as whom it was seen, or `refused`."""
    where = f"ip netns exec {netns} " if netns else ""
    return sh(f"{where}/usr/bin/python3 -I {RUN}/dial.py {address} {port} '{source}'")[1].strip()


def service(user, what="ActiveState"):
    return sh(f"{person(user)} systemctl --user show -P {what} rouge-person-reached.service")[1]


def inside(user, cmd):
    """CMD as the person, in their network."""
    return sh(f"{person(user)} /usr/libexec/rouge-person-net/enter {cmd}")[1]


def marks(user):
    """The rules and the settings that lead what is marked back."""
    rules = inside(user, "ip rule; " + f"{person(user)} /usr/libexec/rouge-person-net/enter ip -6 rule")
    said = inside(user, "cat /proc/sys/net/ipv4/tcp_fwmark_accept /proc/sys/net/ipv4/fwmark_reflect /proc/sys/net/ipv6/fwmark_reflect")
    return [l for l in rules.splitlines() if "4545" in l or "sport" in l], said.split()


def on_computer(words):
    return sh(f"ss -Htn {words}")[1]


def serve(user, unit, port, name, more=""):
    with open(f"{data(user)}/serve.py", "w") as f:
        f.write(SERVE)
    os.chmod(f"{data(user)}/serve.py", 0o644)
    sh(f"{person(user)} systemd-run --user --quiet --collect --unit={unit} -- /usr/bin/flatpak run --share=network "
       f"--command=python3 {APP} {data(user)}/serve.py {port} {name} {more}")


def other(port):
    """A second app of A's: a program in the network, in a scope as Flatpak names an app's."""
    sh(f"{person(A)} systemd-run --user --quiet --collect --scope --slice=app.slice --unit=app-flatpak-{OTHER}-1 -- "
       f"/usr/libexec/rouge-person-net/enter /usr/bin/python3 -I {RUN}/serve.py {port} other >/dev/null 2>&1 &")


def listens(user, port):
    return wait(lambda: f":{port} " in sh(f"{person(user)} /usr/libexec/rouge-person-net/enter ss -Hltn")[1], 30)


def reached():
    """T2334: another device at home reaches a server in an app after the person's yes, and not before."""
    # What an earlier run may have left, when it ended early or what it tried was at fault.
    # The home part's device holds its network, and with it the other card.
    # Two commands: in one, pkill would find and end the shell that runs it.
    sh(f"pkill -f {RUN}/dial.py")
    sh("systemctl stop t2334-wire t2334-far g41-device g41-here")
    for user in (A, B):
        sh(f"{person(user)} systemctl --user stop rouge-person-reached.service t2334-a t2334-b app-flatpak-{OTHER}-1.scope")
        managed(user, f"/usr/bin/flatpak kill {APP}")
    sh("ip netns del g41 2>/dev/null; ip netns del t2334 2>/dev/null; ip netns del t2334v 2>/dev/null; ip link del t2334a 2>/dev/null")
    time.sleep(2)
    cable, far = card(CABLE), card(FAR_END)
    for name, text in (("serve.py", SERVE), ("dial.py", DIAL), ("save.py", SAVE), ("hold.py", HOLD), ("pump.py", PUMP),
                       ("wait.py", WAIT), ("take.py", TAKE), ("out.py", OUT)):
        with open(f"{RUN}/{name}", "w") as f:
            f.write(text)
        os.chmod(f"{RUN}/{name}", 0o644)
    sh(f"ip netns add t2334; ip link set {far} netns t2334; ip -n t2334 link set lo up; ip -n t2334 link set {far} up")
    sh(f"ip -n t2334 addr add {DEVICE4}/24 dev {far}; ip -n t2334 addr add {DEVICE6}/64 dev {far} nodad; "
       f"ip -n t2334 addr add {BEYOND}/32 dev {far}; ip -n t2334 addr add {DEVICE_TOO}/24 dev {far}; "
       f"ip -n t2334 addr add {DEVICE6_TOO}/64 dev {far} nodad")
    sh(f"ip link set {cable} up; ip addr replace {REACH4}/24 dev {cable}; ip addr replace {REACH6}/64 dev {cable} nodad; "
       f"ip route replace {BEYOND}/32 dev {cable}")
    sh(f"ip -n t2334 route replace default via {REACH4}")
    sh(f"ip netns add t2334v; ip link add t2334a type veth peer name t2334b; ip link set t2334b netns t2334v; "
       f"ip addr add {VPN}/24 dev t2334a; ip link set t2334a up; ip -n t2334v addr add {OVER_VPN}/24 dev t2334b; "
       f"ip -n t2334v link set t2334b up")
    time.sleep(3)
    sh(f"systemd-run --quiet --collect --unit=t2334-wire -- /usr/bin/python3 -I -m http.server 7999 --bind {REACH4} --directory /var/empty")
    there = lambda: sh(f"ip netns exec t2334 bash -c '</dev/tcp/{REACH4}/7999' 2>&1")
    check("the device is on the wire", wait(lambda: there()[0] == 0, 10), there()[1])
    # Not Forget: that would drop the yes for the files too, which setup gave, and
    # the app's next start would wait for its question.
    for user in (A, B):
        for app in (APP, OTHER):
            say(user, app, "no")

    serve(A, "t2334-a", 6000, "first")
    other(6001)
    serve(B, "t2334-b", 6002, "bs")
    up = [listens(A, 6000), listens(A, 6001), listens(B, 6002)]
    check("three servers listen inside", all(up),
          f"{up} {managed(A, '/usr/bin/journalctl --user -u t2334-a -o cat -n 5 --no-pager')[1][-200:]}")
    time.sleep(2)
    got = [dial(a, 6000) for a in (REACH4, REACH6)]
    check("before the yes the app is not reached", got == ["refused"] * 2, got)
    check("and nothing runs for it", [service(u) for u in (A, B)] == ["inactive"] * 2, [service(u) for u in (A, B)])
    check("nor is anything set in the network", marks(A) == ([], ["0", "0", "0"]), marks(A))

    say(A, APP, "yes")
    wait(lambda: dial(REACH4, 6000) != "refused", 20)
    got = [dial(REACH4, 6000, DEVICE4), dial(REACH6, 6000, DEVICE6)]
    check("after the yes it is answered, over IPv4", got[0].startswith("first "), got)
    check("and over IPv6", got[1].startswith("first "), got)
    check("the app sees the other device's IPv4 address", got[0] == f"first {DEVICE4}", got)
    check("the app sees the other device's IPv6 address", got[1] == f"first {DEVICE6}", got)
    got = [dial(a, 6001) for a in (REACH4, REACH6)]
    check("a second app of the same person is not reached by it", got == ["refused"] * 2, got)
    got = [dial(a, 6002) for a in (REACH4, REACH6)]
    check("nor a second person's app", got == ["refused"] * 2, got)
    got = dial(REACH4, 6000, BEYOND)
    check("nor the first from beyond the home network", got == "refused", got)
    got = dial(VPN, 6000, netns="t2334v")
    check("nor over a network that is no cable or Wi-Fi", got == "refused", got)
    got = dial(REACH4, 6000, netns="")
    check("nor from this computer", got == "refused", got)

    # An address that the cable gets after a port is offered there is of that
    # network too.
    here, there_too = "10.99.40.1", "10.99.40.2"
    sh(f"ip -n t2334 addr add {there_too}/24 dev {far}")
    sh(f"ip addr add {here}/24 dev {cable}")
    got = wait(lambda: dial(REACH4, 6000, there_too) == f"first {there_too}", 10)
    check("a subnet that the home network gets later is at home at every address", got, dial(REACH4, 6000, there_too))
    sh(f"ip addr del {here}/24 dev {cable}; ip -n t2334 addr del {there_too}/24 dev {far}")

    set_up = marks(A)
    check("one rule for each family leads what is marked back, whatever its port",
          len(set_up[0]) == 2 and all("fwmark 0x4545 lookup 4545" in r for r in set_up[0]) and set_up[1] == ["1"] * 3, set_up)
    sh("systemd-run --quiet --collect --unit=t2334-far -p NetworkNamespacePath=/run/netns/t2334 -- "
       "/usr/bin/python3 -I -m http.server 7998 --bind :: --directory /var/empty")
    time.sleep(2)
    got = [inside(A, f"/usr/bin/python3 -I {RUN}/out.py {a} 7998 6000") for a in (DEVICE4, DEVICE6)]
    check("a connection out from a port that is offered goes out as before", got == ["out"] * 2, got)
    rc, o = managed(A, f"/usr/bin/flatpak run --share=network --command=python3 {APP} -c 'import socket; "
                       f"socket.socket().setsockopt(socket.SOL_SOCKET, 36, 0x4545)'")
    check("a sandbox cannot put our mark on a socket", rc != 0 and "PermissionError" in o, o[-200:])
    sh(f"{person(A)} systemctl --user restart rouge-person-reached.service")
    check("a second start sets nothing differently", wait(lambda: dial(REACH4, 6000) != "refused", 20) and marks(A) == set_up, marks(A))

    pid = service(A, "MainPID")
    sh(f"pkill -KILL -P {pid}")
    back = wait(lambda: service(A, "MainPID") not in (pid, "0") and dial(REACH4, 6000) == f"first {DEVICE4}", 20)
    check("when the child inside is gone the service starts again", back, f"{pid} {service(A, 'MainPID')} {dial(REACH4, 6000)}")

    bound = " ".join(line.split()[3] for line in sh("ss -Hltn 'sport = :6000'")[1].splitlines())
    check("it listens on the computer's addresses at home, not on all",
          f"{REACH4}%" in bound and f"[{REACH6}]" in bound and "0.0.0.0" not in bound and "[::]" not in bound, bound)
    rc, o = sh("/usr/bin/python3 -I -c \"import socket; a = socket.socket(); a.bind(('127.0.0.1', 6000)); "
               "b = socket.socket(socket.AF_INET6); b.bind(('::1', 6000))\"")
    check("a program of the computer's still gets the port on the loopback", rc == 0, o[-200:])

    def hold(count):
        out = f"{RUN}/held"
        sh(f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/hold.py {REACH4} 6000 {count} {DEVICE4} >{out} 2>&1 &")
        wait(lambda: "answered" in open(out).read(), 60)
        return open(out).read().strip()

    said = hold(32)
    check("one device holds as many connections as its share", said == "answered 32", said)
    pid = sh(f"{person(A)} systemctl --user show -P MainPID rouge-person-reached.service")[1]
    threads = sh(f"grep Threads /proc/{pid}/status")[1].split()[-1]
    check("one thread passes them all", threads == "1", threads)
    child = sh(f"pgrep -P {pid}")[1].split()
    files = sh(f"ls -l /proc/{child[0] if child else 0}/fd | tail -n +2")[1].splitlines()
    check("the child inside holds no file it does not need", len(files) == 4, files)
    kept = on_computer("-o state established 'sport = :6000'").splitlines()
    check("a device that says nothing is asked within a minute",
          len(kept) == 32 and all(re.search(r"keepalive,(\d+sec|1min)", k) for k in kept), kept[:2])
    got = dial(REACH4, 6000, DEVICE4)
    check("and no more", got == "refused", got)
    got = dial(REACH4, 6000, DEVICE_TOO)
    check("while another device is answered", got == f"first {DEVICE_TOO}", got)
    sh(f"pkill -f {RUN}/hold.py")
    time.sleep(3)

    out = f"{RUN}/held6"
    sh(f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/hold.py {REACH6} 6000 32 {DEVICE6} >{out} 2>&1 &")
    wait(lambda: "answered" in open(out).read(), 60)
    got = dial(REACH6, 6000, DEVICE6_TOO)
    check("another IPv6 address of the same /64 is the same device", open(out).read().strip() == "answered 32" and got == "refused",
          f"{open(out).read().strip()} {got}")
    sh(f"pkill -f {RUN}/hold.py")
    time.sleep(3)

    pump = f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/pump.py"
    got = sh(f"{pump} {REACH4} 6000 32")[1]
    check("32 MiB go there and come back whole", got == "whole", got[-200:])
    sh(f"{pump} {REACH4} 6000 32 stall >/dev/null 2>&1 &")
    time.sleep(1)
    got = sh(f"{pump} {REACH6} 6000 4", 30)[1]
    check("a device that reads nothing holds up no other connection", got == "whole", got[-200:])
    sh(f"pkill -f {RUN}/pump.py")

    # An address that the person's network has is no device's.
    theirs = net(A)
    server = next((p for p in sh(f"pgrep -u {uid(A)} -f 'serve.py 6000'")[1].split()
                   if sh(f"readlink /proc/{p}/ns/net")[1] == theirs), "0")
    sh(f"nsenter -t {server} -n ip addr add {DEVICE_TOO}/32 dev lo")
    got = dial(REACH4, 6000, DEVICE_TOO)
    sh(f"nsenter -t {server} -n ip addr del {DEVICE_TOO}/32 dev lo")
    after = dial(REACH4, 6000, DEVICE_TOO)
    check("an address that is one inside is taken for no device", got == "refused" and after == f"first {DEVICE_TOO}", f"{got} {after}")

    # A port that changes hands between two looks.
    other_scope = f"app-flatpak-{OTHER}-2"
    takes = []
    for turn in range(3):
        flags = [f"{data(A)}/quit{turn}", f"{data(A)}/take{turn}", f"{data(A)}/got{turn}"]
        port = 6010 + turn
        serve(A, f"t2334-q{turn}", port, "going", flags[0])
        sh(f"{person(A)} systemd-run --user --quiet --collect --scope --slice=app.slice --unit={other_scope}{turn} -- "
           f"/usr/libexec/rouge-person-net/enter /usr/bin/python3 -I {RUN}/take.py {port} {flags[1]} {flags[2]} >/dev/null 2>&1 &")
        offered = wait(lambda: dial(REACH4, port) == f"going {DEVICE4}", 30)
        sh(f"touch {flags[0]}")
        wait(lambda: f":{port} " not in inside(A, "ss -Hltn"), 5)
        sh(f"touch {flags[1]}")
        wait(lambda: f":{port} " in inside(A, "ss -Hltn"), 5)
        dial(REACH4, port)
        time.sleep(0.3)
        takes.append((offered, os.path.exists(flags[2])))
        sh(f"{person(A)} systemctl --user stop {other_scope}{turn}.scope t2334-q{turn}; pkill -f 'serve.py {port}'")
    check("an app that takes a port between two looks gets no connection", takes == [(True, False)] * 3, takes)

    serve(A, "t2334-full", 6003, "full")
    check("an app that takes no connection listens", listens(A, 6003))
    time.sleep(2)
    sh(f"for i in $(seq 8); do ip netns exec t2334 /usr/bin/python3 -I {RUN}/dial.py {REACH4} 6003 {DEVICE_TOO} >/dev/null 2>&1 & done")
    time.sleep(0.5)
    began = time.time()
    got = dial(REACH4, 6000)
    took = time.time() - began
    check("an app that takes no connection holds up no other", got == f"first {DEVICE4}" and took < 1, f"{got} {took:.1f} s")
    time.sleep(5)
    say(A, APP, "yes")
    # Another app's yes stays, so that the service goes on.
    say(A, OTHER, "yes")
    out = f"{RUN}/waited"
    sh(f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/wait.py {REACH4} 6003 >{out} 2>&1 &")
    time.sleep(0.2)
    say(A, APP, "no")
    wait(lambda: open(out).read().strip(), 15)
    said = open(out).read().split()
    check("turned off, a connection being made is ended too", said and float(said[0]) < 2.5, said)
    say(A, OTHER, "no")
    say(A, APP, "yes")
    wait(lambda: dial(REACH4, 6000) != "refused", 20)
    sh(f"{person(A)} systemctl --user stop t2334-full")
    # Its sandbox is in a scope of its own: the process in it is ended by name.
    sh("pkill -f 'serve.py 6003'")
    time.sleep(3)

    long = f"{RUN}/long"
    sh(f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/dial.py {REACH4} 6000 '' stay >{long} 2>&1 &")
    wait(lambda: "first" in open(long).read(), 10)
    time.sleep(2)
    check("a connection stays open", "ended" not in open(long).read(), open(long).read())
    gone = f"{RUN}/gone"
    sh(f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/dial.py {REACH4} 6000 '' stay >{gone} 2>&1 &")
    wait(lambda: "first" in open(gone).read(), 10)
    there4 = lambda: on_computer(f"state established 'src {REACH4} and sport = :6000'").splitlines()
    before = len(there4())
    sh(f"ip addr del {REACH4}/24 dev {cable}")
    ended = wait(lambda: not there4(), 5)
    sh(f"ip addr replace {REACH4}/24 dev {cable}; ip route replace {BEYOND}/32 dev {cable}")
    check("when the home address it came to is gone, its connections end", before == 2 and ended, f"{before} {there4()}")
    sh(f"pkill -f '{RUN}/dial.py {REACH4} 6000 .*stay'")
    time.sleep(3)
    sh(f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/dial.py {REACH4} 6000 '' stay >{long} 2>&1 &")
    wait(lambda: "first" in open(long).read(), 10)
    time.sleep(2)

    no = time.time()
    say(A, APP, "no")
    ended = wait(lambda: "ended" in open(long).read(), 10)
    check("turned off, the open connection ends at once", ended and float(open(long).read().split()[-1]) - no < 5, open(long).read())
    got = [dial(a, 6000) for a in (REACH4, REACH6)]
    check("and the app is refused again", got == ["refused"] * 2, got)
    check("and nothing runs for it again", wait(lambda: service(A) == "inactive", 10), service(A))
    check("and what leads back stays as it was, saying nothing of any app", marks(A) == set_up, marks(A))

    # The same port taken by another app, and held by both.
    say(A, APP, "yes")
    wait(lambda: dial(REACH4, 6000) != "refused", 20)
    sh(f"{person(A)} systemctl --user stop app-flatpak-{OTHER}-1.scope")
    other(6000)
    time.sleep(3)
    got = [dial(REACH4, 6000) for _ in range(6)]
    check("a port that two apps hold, one without a yes, is not offered", got == ["refused"] * 6, got)
    # Its sandbox is in a scope of its own, which the unit's end does not reach.
    managed(A, f"/usr/bin/flatpak kill {APP}")
    held = lambda: sh(f"{person(A)} /usr/libexec/rouge-person-net/enter ss -Hltn 'sport = :6000' | wc -l")[1]
    check("the other app alone listens on the port", wait(lambda: held() == "1", 15), held())
    time.sleep(2)
    got = dial(REACH4, 6000)
    check("an app that takes the port of one with a yes is not reached", got == "refused", got)

    # What would have shown the two that were refused, if they had not been.
    say(B, APP, "yes")
    wait(lambda: dial(REACH4, 6002) != "refused", 20)
    got = dial(REACH4, 6002)
    check("the second person's app is reached after their own yes", got == f"bs {DEVICE4}", got)
    say(A, OTHER, "yes")
    wait(lambda: dial(REACH4, 6000) != "refused", 20)
    got = dial(REACH4, 6000)
    check("the second app is reached after a yes of its own", got == f"other {DEVICE4}", got)

    # The second person's holder is away for a while: what passes goes on at its pace.
    sh(f"{person(B)} systemctl --user stop rouge-person-net.socket rouge-person-net.service")
    time.sleep(2)
    began = time.time()
    got = sh(f"ip netns exec t2334 /usr/bin/python3 -I {RUN}/pump.py {REACH4} 6002 4", 120)[1]
    took = time.time() - began
    check("while the holder is away connections pass as fast as before", got == "whole" and took < 15, f"{got[-200:]} {took:.1f} s")
    sh(f"{person(B)} systemctl --user start rouge-person-net.socket rouge-person-net.service")

    # Nothing has been started in app.slice yet, as right after signing in.
    managed(B, f"/usr/bin/flatpak kill {APP}")
    sh(f"{person(B)} systemctl --user stop rouge-person-reached.service app.slice")
    sh(f"{person(B)} systemctl --user start rouge-person-reached.service")
    time.sleep(3)
    said = [service(B), service(B, "NRestarts"), service(B, "Result")]
    check("it starts before anything is in app.slice", said == ["active", "0", "success"], said)
    # The person's bus went with the slice.
    sh(f"systemctl restart user@{uid(B)}.service")
    time.sleep(3)

    fact("the units' lines", sh("journalctl -b -o cat --no-pager -t rouge-person-net | grep -v '^$' | tail -12")[1][-900:])
    for user in (A, B):
        for app in (APP, OTHER):
            say(user, app, "no")
    for user in (A, B):
        managed(user, f"/usr/bin/flatpak kill {APP}")
    sh(f"{person(A)} systemctl --user stop app-flatpak-{OTHER}-1.scope")
    sh("systemctl stop t2334-wire t2334-far")
    sh(f"pkill -f {RUN}/dial.py")
    sh(f"ip netns del t2334; ip netns del t2334v; ip link del t2334a; ip addr flush dev {cable}; rm -f {long}")


if __name__ == "__main__":
    part = sys.argv[1]
    {"setup": setup, "look": look, "broken": broken, "containers": containers, "ipv6": ipv6, "home": home, "reached": reached}[part]()
    print(f"end {part}", flush=True)
