#!/usr/bin/env python3
"""G35's guest side (task T2143): the network of a signed-in person's apps and
containers. Run as root in the TEST image. It makes two people and a world
outside this computer (a network namespace behind a veth pair), looks from
apps' sandboxes and from containers, and takes things away to see that what is
left is no network, never an open one.

    person-net-guest.py setup | look | broken | containers | ipv6

Prints `check NAME: True|False ...` and `fact NAME: ...`, and at its end
`end PART`.

What G35 does not cover, named so that none is forgotten: the permission
service's question (an app that waits for an answer), which needs a graphical
session; a document picked in the file dialog; a real graphics card (the test
PC); and x86_64, which the run on that architecture is.
"""
import json
import os
import pwd
import shutil
import subprocess
import sys
import time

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


def probe(user, words, rights="--share=network", timeout=120):
    """What the probe says from a sandbox of USER's, and the start's status."""
    rc, o = managed(user, f"/usr/bin/flatpak run {rights} --command=python3 {APP} {data(user)}/probe.py {words}", timeout)
    for line in reversed(o.splitlines()):
        try:
            return json.loads(line), rc, o
        except ValueError:
            continue
    return None, rc, o


def start(user, unit, words, rights="--share=network"):
    """The same, left running; its lines go to a file of the person's."""
    out = f"{data(user)}/{unit}.out"
    sh(f"{person(user)} systemd-run --user --quiet --collect --unit={unit} -p StandardOutput=truncate:{out} "
       f"-- /usr/bin/flatpak run {rights} --command=python3 {APP} {data(user)}/probe.py {words}")
    return out


def lines(path):
    try:
        with open(path) as f:
            return [json.loads(x) for x in f.read().splitlines() if x.startswith(("[", '"'))]
    except (OSError, ValueError):
        return []


def stop(user, unit):
    sh(f"{person(user)} systemctl --user stop {unit}")


def active(unit):
    return sh(f"systemctl is-active {unit}")[0] == 0


def helper(user):
    return f"rouge-apps-net@{uid(user)}.service"


def holder(user):
    try:
        with open(f"/run/user/{uid(user)}/rouge-person-net/holder") as f:
            return int(f.read().split()[0])
    except (OSError, ValueError, IndexError):
        return 0


def netns(pid):
    try:
        return os.readlink(f"/proc/{pid}/ns/net")
    except OSError:
        return "none"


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
        m, who = s.recvfrom(100); s.sendto(b"here", who)
for address, family in (("{FAR4}", socket.AF_INET), ("{FAR6}", socket.AF_INET6)):
    for f in (tcp, udp):
        threading.Thread(target=f, args=(address, family)).start()
"""
    with open(f"{RUN}/world.py", "w") as f:
        f.write(server)
    sh(f"systemd-run --quiet --unit=g35-world -p NetworkNamespacePath=/run/netns/g35 -- /usr/bin/python3 -I {RUN}/world.py")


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
        check(f"{user}: the holder and the helper are up", wait(lambda: holder(user) and active(helper(user)), 30),
              sh(f"journalctl -b -o cat --no-pager -u {helper(user)} | tail -4; journalctl -b -o cat --no-pager -t rouge-person-net | tail -4")[1])
    for user in (A, B):
        fact(f"{user}: the holder's unit", sh(f"{person(user)} systemctl --user show -p ActiveState "
                                              f"-p UnitFileState -p NRestarts rouge-person-net.service")[1])
    here = netns("self")
    check("each person has a network of their own", len({here, netns(holder(A)), netns(holder(B))}) == 3)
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
    check("nothing listens inside at the start but the names", listening == {("tcp", 53), ("udp", 53)}, listening)
    world()
    for address in (FAR4, FAR6):
        check(f"outside is reached over TCP ({address})",
              wait(lambda: reaches(A, address, FAR_PORT)[0] == "ok", 30))
        check(f"outside is reached over UDP ({address})", probe(A, f"udp {address} {FAR_PORT}")[0] == "here")

    # Nothing of this computer, on any address.
    server = (f"import socket,time; l=[socket.create_server(('0.0.0.0',{HERE_PORT})), "
              f"socket.create_server(('::',{HERE_PORT}),family=socket.AF_INET6)]; "
              f"a=socket.socket(socket.AF_UNIX); a.bind('\\\\0g35-computer'); a.listen(); time.sleep(3600)")
    sh(f"systemd-run --quiet --unit=g35-here -- /usr/bin/python3 -I -c \"{server}\"")
    check("the computer's own server runs", wait(lambda: sh(f"ss -Hltn 'sport = :{HERE_PORT}' | grep -q .")[0] == 0, 10))
    got = {a: reaches(A, a, HERE_PORT)[0] for a in addresses() + ["10.0.2.2", "127.0.0.1", "::1"]}
    check("no address of this computer reaches it", got and "ok" not in got.values(), got)
    check("its abstract sockets are not seen", "@g35-computer" not in said.get("unix", []) and
          "@g35-computer" not in (probe(A, "look")[0] or {}).get("unix", []))

    # Nor by what goes to many at once, which would come back to listeners here
    # by the interface it is sent on.
    heard = f"{RUN}/heard"
    groups = ("224.0.0.251", "239.255.255.250", "255.255.255.255", "203.0.113.255", "198.51.100.255",
              "ff02::fb", "ff05::c")
    with open(f"{RUN}/listen.py", "w") as f:
        f.write(f"""
import select, socket, struct
i = socket.if_nametoindex("g35w")
s4 = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s4.bind(("0.0.0.0", {HERE_PORT}))
for g in ("224.0.0.251", "239.255.255.250"):
    s4.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, struct.pack("4s4si", socket.inet_aton(g), bytes(4), i))
s6 = socket.socket(socket.AF_INET6, socket.SOCK_DGRAM); s6.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1)
s6.bind(("::", {HERE_PORT}))
for g in ("ff02::fb", "ff05::c"):
    s6.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_JOIN_GROUP, socket.inet_pton(socket.AF_INET6, g) + struct.pack("I", i))
open("{heard}", "w").close()
while True:
    for s in select.select([s4, s6], [], [])[0]:
        with open("{heard}", "a") as f:
            f.write(s.recv(100).decode() + chr(10))
""")
    sh(f"systemd-run --quiet --unit=g35-listen -- /usr/bin/python3 -I {RUN}/listen.py")
    check("the computer's listener to many runs", wait(lambda: os.path.exists(heard), 10))
    for to in groups:
        probe(A, f"many {to} {HERE_PORT}")
    time.sleep(2)
    with open(heard) as f:
        got = f.read().split()
    check("nothing that an app sends to many reaches a listener on the computer", not got, got)
    sh("systemctl stop g35-listen")

    # Two apps of one person reach each other; the other person reaches neither.
    out = start(B, "g35-serve", f"serve {APP_PORT} 0.0.0.0")
    check("an app of the other person listens", wait(lambda: "listening" in lines(out), 30), lines(out))
    check("it is not reached from this person's app", reaches(A, "127.0.0.1", APP_PORT)[0] != "ok")
    check("it is not reached from the computer", sh(f"timeout 3 bash -c '</dev/tcp/127.0.0.1/{APP_PORT}'")[0] != 0)
    check("it is reached from another app of its own person", reaches(B, "127.0.0.1", APP_PORT)[0] == "ok")
    stop(B, "g35-serve")

    # Names: what the computer knows by itself is the same inside.
    with open("/etc/hosts", "a") as f:
        f.write(f"{FAR4} g35.test g35.local\n")
    for name in ("g35.test", "g35.local"):
        said, _, o = probe(A, f"resolve {name}")
        check(f"the name {name} is answered inside", said == [FAR4], f"{said} {o[-200:]}")

    # No right over the network, from the app and from the children it asks for.
    # The network has to be the person's, or a refusal proves nothing.
    inside = (probe(A, "look")[0] or {}).get("interfaces")
    said, _, o = probe(A, "change")
    check("an app changes nothing of the person's network",
          inside == ["eth0", "lo"] and said == {"address": "EPERM", "route": "EPERM", "rule": "EPERM"},
          f"{inside} {said or o[-300:]}")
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


def journal_has(text):
    return text in sh("journalctl -b -o cat --no-pager -t rouge-person-net")[1]


def broken():
    # The helper ended and started again, under an app that runs.
    out = start(A, "g35-watch", f"watch {FAR4} {FAR_PORT} 25")
    check("a running app reaches outside", wait(lambda: [x for x in lines(out) if x[1] == "ok"], 30))
    sh(f"systemctl kill -s KILL {helper(A)}")
    killed = time.time()
    check("after the helper was ended, the same app reaches outside again",
          wait(lambda: [x for x in lines(out) if x[1] == "ok" and x[0] > killed + 2], 20), lines(out)[-6:])
    stop(A, "g35-watch")

    # The computer's rules flushed: still nothing of the computer.
    sh("nft flush ruleset")
    check("after a flush of the computer's rules an app still reaches nothing of it",
          reaches(A, HERE4, HERE_PORT)[0] != "ok" and reaches(A, FAR4, FAR_PORT)[0] == "ok")

    # A helper that is not kept off the computer gives no network at all.
    drop = "/run/systemd/system/rouge-apps-net@.service.d"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/g35.conf", "w") as f:
        f.write("[Service]\nRestrictNetworkInterfaces=\n")
    sh(f"systemctl daemon-reload; systemctl restart {helper(A)}")
    time.sleep(4)
    check("a helper without its restriction says so", journal_has("not kept off the computer's own addresses"))
    check("and an app then has no network, not an open one",
          reaches(A, HERE4, HERE_PORT)[0] != "ok" and reaches(A, FAR4, FAR_PORT)[0] != "ok")
    shutil.rmtree(drop)
    sh(f"systemctl daemon-reload; systemctl restart {helper(A)}")
    check("with it back the network is back", wait(lambda: reaches(A, FAR4, FAR_PORT)[0] == "ok", 30))

    # No holder: no network, and a line.
    sh(f"{person(A)} systemctl --user stop rouge-person-net.service")
    began = time.time()
    said, rc, o = probe(A, "look")
    check("with no holder an app starts with no network", (said or {}).get("interfaces") == ["lo"],
          f"rc={rc} {said} {o[-200:]}")
    fact("seconds a start waits for a holder", round(time.time() - began, 1))
    check("and the journal says why", journal_has("an app starts with no network"))
    sh(f"{person(A)} systemctl --user start rouge-person-net.service")
    check("with the holder back the network is back", wait(lambda: reaches(A, FAR4, FAR_PORT)[0] == "ok", 30))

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
        said, status, o = probe(A, "look")
        sh(f"umount {LAUNCHERS}")
        if starts:
            check(f"the launcher's file {name}: the start is as without the patch",
                  "g35w" in (said or {}).get("interfaces", []), f"{status} {said} {o[-200:]}")
        else:
            check(f"the launcher's file {name}: the app does not start", said is None and status != 0,
                  f"{status} {said} {o[-200:]}")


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

    out = start(A, "g35-app", f"serve {APP_PORT} 127.0.0.1")
    out_all = start(A, "g35-app-all", f"serve {APP_PORT + 10} 0.0.0.0")
    check("two apps listen", wait(lambda: "listening" in lines(out) and "listening" in lines(out_all), 30))
    for label, network in (("Podman's usual network", ""), ("a network of its own", "--network g35net")):
        if network:
            rc, o = remote("network create g35net")
            check("a network is made", rc == 0, o[-200:])
        rc, o = remote(f"run -d --name g35box {network} -p {BOX_PORT}:{BOX_PORT} {box} -m http.server {BOX_PORT}", 300)
        check(f"{label}: a container starts", rc == 0, o[-300:])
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
        remote("rm -f -t 1 g35box")
    # What may happen to Podman takes no network away from the apps.
    rc, o = managed(A, "/usr/bin/podman system migrate", 180)
    fact("podman system migrate", f"{rc} {o[-200:]}")
    sh(f"pkill -u {uid(A)} -f 'podman pause'; pkill -u {uid(A)} -x catatonit")
    check("after a migrate and the end of Podman's pause process an app has its network",
          reaches(A, FAR4, FAR_PORT)[0] == "ok" and active(helper(A)))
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


if __name__ == "__main__":
    part = sys.argv[1]
    {"setup": setup, "look": look, "broken": broken, "containers": containers, "ipv6": ipv6}[part]()
    print(f"end {part}", flush=True)
