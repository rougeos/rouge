#!/usr/bin/env python3
"""The service rouge-network on the TEST image, with virtual radios; run by
integrity.py's NW4 (T898).

    network-service-guest.py PART...
        As root, with network-radios.py beside this file. PART is one of
        prepare (first), file, ends, who, secrets, restarts, names, looks,
        flood, room, addresses, costs (last), closed and after-closed (without the
        machine area), setup and after-setup (a computer with no account, and
        its next start), no-radio (before prepare), helper and slept (the Wi-Fi
        helper), rules, choices and after-rules (whose the networks and the
        switch are, and the next start), or state. The last line is JSON:
        {"checks": {part: {what: bool}}, "seen": [...]}.
    network-service-guest.py session NAME
        Inside a person's session: makes the calls it is asked to make, so
        that they come from a program of that person's.
    network-service-guest.py boxed METHOD
        In a sandbox made as Flatpak makes one: one call; prints the reply.
    network-service-guest.py once
        One call, as [METHOD, PARAMETERS] on its input; prints the reply.

The password that NW7 looks for everywhere is made on the machine, and is never
an argument or in a file that a person can read.
"""
import base64
import concurrent.futures
import errno
import glob
import hashlib
import json
import os
import pwd
import re
import signal
import socket
import stat
import subprocess
import sys
import threading
import time
import traceback
import uuid

ME = os.path.abspath(__file__)
RADIOS = os.path.join(os.path.dirname(ME), "network-radios.py")
SOCKET, FILE = "/run/rouge-network/socket", "/run/rouge/network/state.json"
FOLDER = os.path.dirname(FILE)
IDL = "/usr/share/rouge-network/com.rougeos.Network.varlink"
SAVED, TRIED = "/var/lib/rouge/area/shared/networkmanager", "/run/NetworkManager/system-connections"
RUN = "/run/nw"
UNIT, SERVICE = "rouge-network.service", 857
# The Wi-Fi helper, its user, and its two rights: CAP_NET_ADMIN and CAP_NET_RAW.
HELPER, HELPER_USER, HELPER_RIGHTS = "wpa_supplicant.service", 860, 1 << 12 | 1 << 13
HELPER_BUS, HELPER_PATH = "fi.w1.wpa_supplicant1", "/fi/w1/wpa_supplicant1"
NM, NM_PATH = "org.freedesktop.NetworkManager", "/org/freedesktop/NetworkManager"
PEOPLE = {"bob": 8, "ann": 9}
# The setup of a new computer (NW18), and the first account as it makes it.
SETUP, SETUP_UID, GREETER, GREETER_UID = "rouge-setup-first.service", 855, "rouge-greeter.service", 849
FIRST = {"language": "fr_FR.UTF-8", "layout": "fr", "variant": "oss", "timeZone": "Europe/Paris", "hostname": "nw18",
         "user": "ann", "name": "Ann Test", "password": "correct-horse-battery-9"}
RIGHT, WRONG = "correct horse battery staple", "incorrect horse battery staple"
HOME, WORK, NEAR = "Rouge-Home", "Rouge-Work", "Rouge-Nebenan"
CHECKS, SEEN, REPLIES = {}, [], []
POOL = concurrent.futures.ThreadPoolExecutor(16)


# ---- Small things ----

def sh(*argv, timeout=60, **kw):
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", timeout=timeout, **kw)
    return r.returncode, r.stdout.strip()


def must(*argv, **kw):
    rc, out = sh(*argv, **kw)
    if rc != 0:
        raise RuntimeError(f"{' '.join(argv)[:120]}: {rc}: {out[-300:]}")
    return out


def until(test, seconds=20, every=0.05):
    """What `test` gives, once that is something; else what it gave last."""
    end = time.monotonic() + seconds
    while not (got := test()) and time.monotonic() < end:
        time.sleep(every)
    return got


def b64(name):
    return base64.b64encode(name if isinstance(name, bytes) else name.encode()).decode()


def state():
    try:
        with open(FILE) as f:
            return json.load(f)
    except FileNotFoundError:
        return None


def wifi(s=None):
    return ((state() if s is None else s) or {}).get("wifi") or {}


def on(s=None):
    """The name of the network that the file says the computer is on."""
    return wifi(s).get("joined", {}).get("name", {}).get("text")


def ours(folder):
    """The networks of the service's that have a file there, by identifier.
    NetworkManager adds more to a name that is taken, as it is when a network
    gets a new password, and has files of its own there."""
    names = [re.fullmatch(r"([0-9a-f]{16})(-[0-9a-f-]{36})?\.nmconnection", f) for f in os.listdir(folder)]
    return sorted(m[1] for m in names if m)


def saved():
    return ours(SAVED)


def tried():
    return ours(TRIED)


def kept(network):
    """What is in the file of a saved one."""
    with open(glob.glob(f"{SAVED}/{network}*.nmconnection")[0]) as f:
        return f.read()


def turn(network):
    """How often a saved one has had a new password from the service."""
    said = re.search(r"(?m)^rouge\.turn=(\d+)$", kept(network))
    return int(said[1]) if said else 0


def secret():
    """The password that nobody else is to see."""
    path = f"{RUN}/secret"
    if not os.path.exists(path):
        with open(os.open(path, os.O_WRONLY | os.O_CREAT, 0o600), "w") as f:
            f.write(f"nw7 {uuid.uuid4()}")
    with open(path) as f:
        return f.read()


def main_pid(unit=UNIT):
    return int(must("systemctl", "show", "-P", "MainPID", unit))


def as_service(*argv):
    return sh("setpriv", f"--reuid={SERVICE}", f"--regid={SERVICE}", "--clear-groups", "busctl", "--json=short", "call", NM, *argv)


# ---- Calls ----

def talk(method, parameters, hold=0, more=False):
    """One call: every reply with its second, and the file as it was right
    after the last one."""
    start, said, told = time.monotonic(), [], b""
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(100)
    call = {"method": f"com.rougeos.Network.{method}", "parameters": parameters, **({"more": True} if more else {})}
    try:
        s.connect(SOCKET)
        try:
            s.sendall(json.dumps(call).encode() + b"\0")
        except BrokenPipeError:
            pass  # refused before it was read: the reply is there
        end = start + hold if hold else None
        while True:
            if end:
                s.settimeout(max(0.01, end - time.monotonic()))
            data = s.recv(65536)
            if not data:
                break
            told += data
            while b"\0" in told:
                one, told = told.split(b"\0", 1)
                said.append([round(time.monotonic() - start, 2), json.loads(one)])
            if said and "continues" not in said[-1][1]:
                break
    except TimeoutError:
        pass
    except OSError as e:
        said.append([round(time.monotonic() - start, 2), {"error": e.strerror, "parameters": {}}])
    try:
        with open(FILE) as f:
            then = json.load(f)
    except (OSError, ValueError):
        then = None
    s.close()
    return {"said": said, "file": then}


def ask(who, method, hold=0, more=False, **parameters):
    """The same from `who`: root itself, or a program in a person's session."""
    if who == "root":
        got = talk(method, parameters, hold, more)
    else:
        got = in_session(who, {"call": [method, parameters, hold, more]})
    REPLIES.append(json.dumps(got))
    return got


def in_session(who, what):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(120)
    s.connect(f"{RUN}/{who}")
    s.sendall(json.dumps(what).encode() + b"\n")
    return json.loads(s.makefile().readline())


def session(name):
    """In a person's session: one line of JSON asks, one answers."""
    server = socket.socket(socket.AF_UNIX)
    server.bind(f"{RUN}/{name}")
    os.chmod(f"{RUN}/{name}", 0o600)
    server.listen(64)

    def one(s):
        what = json.loads(s.makefile().readline())
        if "call" in what:
            got = talk(*what["call"])
        elif "silent" in what:
            # Connections that say nothing, for so long.
            count, seconds = what["silent"]
            held = [socket.socket(socket.AF_UNIX) for _ in range(count)]
            for h in held:
                h.connect(SOCKET)
            threading.Timer(seconds, lambda: [h.close() for h in held]).start()
            got = len(held)
        elif "flood" in what:
            threads, seconds = what["flood"]
            end, counts = time.monotonic() + seconds, [0] * threads

            def calls(i):
                while time.monotonic() < end:
                    talk("Leave", {})
                    counts[i] += 1
            all_of = [threading.Thread(target=calls, args=(i,)) for i in range(threads)]
            for t in all_of:
                t.start()
            for t in all_of:
                t.join()
            got = sum(counts)
        elif "start" in what:
            got = subprocess.Popen(what["start"]).pid
        else:
            r = subprocess.run(what["run"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", timeout=100)
            got = [r.returncode, r.stdout.strip()]
        s.sendall(json.dumps(got).encode() + b"\n")

    while True:
        threading.Thread(target=one, args=(server.accept()[0],), daemon=True).start()


def end(got):
    """The last reply in short: an error's name and reason, or "done"."""
    if not got["said"]:
        return "nothing"
    reply = got["said"][-1][1]
    if "error" not in reply:
        return "done"
    return " ".join([reply["error"].rsplit(".", 1)[-1], *(str(v) for v in reply["parameters"].values())])


def took(got):
    return got["said"][-1][0] if got["said"] else -1


def network(got):
    return got["said"][-1][1].get("parameters", {}).get("network") if got["said"] else None


def join(who, name, password=None, **kw):
    if password is None:
        return ask(who, "Join", name=b64(name), security="open", **kw)
    return ask(who, "Join", name=b64(name), security="password", password=b64(password), **kw)


# ---- The computer ----

def radios(*args):
    return must(sys.executable, "-I", RADIOS, *map(str, args), timeout=60)


def station(n, name, kind, password=None, *words):
    """A base station, which `again` can start again as it was."""
    args = ["station", n, name, kind, *([password] if password else []), *words]
    with open(f"{RUN}/station-{n}", "w") as f:
        os.chmod(f.name, 0o600)
        json.dump(args, f)
    radios(*args)


def no_station(n):
    radios("stop", n)
    if os.path.exists(f"{RUN}/station-{n}"):
        os.unlink(f"{RUN}/station-{n}")


def again():
    """After Wi-Fi was off: the switch is the base stations' too."""
    for f in sorted(glob.glob(f"{RUN}/station-*")):
        with open(f) as args:
            radios(*json.load(args))


def forget(names):
    """Networks that a part saved, by root."""
    for f in names:
        sh("nmcli", "connection", "delete", "id", f)


def at_home(who="ann"):
    """On HOME, which is saved, and nothing else of the test's."""
    if on() != HOME:
        got = join(who, HOME, RIGHT)
        if end(got) != "done":
            raise RuntimeError(f"not on {HOME}: {got}")
    home = wifi()["joined"]["network"]
    forget(f for f in saved() if f != home)
    return home


def front(name):
    must("chvt", str(PEOPLE[name]))

    def read(what, path):
        try:
            with open(f"/run/systemd/{path}") as f:
                return (re.search(rf"^{what}=(.*)$", f.read(), re.M) or ["", ""])[1]
        except OSError:
            return ""

    # The seat says it first; the session is active once it has the devices.
    if not until(lambda: read("ACTIVE_UID", "seats/seat0") == str(pwd.getpwnam(name).pw_uid)
                 and read("STATE", f"sessions/{read('ACTIVE', 'seats/seat0')}") == "active", 10):
        raise RuntimeError(f"{name} is not at the screen")


def sign_in(name):
    if os.path.exists(f"{RUN}/{name}"):
        os.unlink(f"{RUN}/{name}")
    must("systemd-run", "-q", "--collect", f"--unit=nw-{name}", "-p", f"User={name}", "-p", "PAMName=rouge-signin",
         "-E", "XDG_SESSION_CLASS=user", "-E", "XDG_SESSION_TYPE=tty", "-E", "XDG_SEAT=seat0", "-E", f"XDG_VTNR={PEOPLE[name]}",
         "/usr/bin/python3", "-I", ME, "session", name)
    if not until(lambda: os.path.exists(f"{RUN}/{name}"), 40):
        raise RuntimeError(f"{name} has no session: {sh('systemctl', 'status', f'nw-{name}')[1][-400:]}")
    front(name)


def prepare(check):
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o1777)
    first = until(state, 10)
    check("the file is there from the start, and tells of the cable and no radio",
          first and first["cable"] == "joined" and "wifi" not in first and first["kept"] is True, first)
    again = sh("systemctl", "show", "-P", "NRestarts", "rouge-network.service")[1]
    check("it was there before NetworkManager, and waited for it in one process", again == "0", again)
    check("a call about Wi-Fi says that there is no radio", end(ask("root", "SetWifi", on=True)) == "Unavailable no_device")
    radios("up", 2)
    seen = until(lambda: wifi().get("on") and state(), 20)
    check("a radio that comes later is in it", bool(seen), seen)
    for name in PEOPLE:
        for step in (("create", name, "--size", "1G"), ("signin", name)):
            word = {"NEWPASSWORD" if step[0] == "create" else "PASSWORD": "nw-password"}
            must("rouge-accounts", *step, env={**os.environ, **word}, timeout=200)
        sign_in(name)
    must("rouge-accounts", "create", "carol", "--size", "1G", env={**os.environ, "NEWPASSWORD": "nw-password"}, timeout=200)
    station(1, HOME, "wpa2", RIGHT)
    rc, out = sh("varlinkctl", "validate-idl", IDL)
    check("systemd reads the interface's file", rc == 0, out[-300:])
    pid = main_pid()
    check("42 threads, all from the start", len(os.listdir(f"/proc/{pid}/task")) == 42, os.listdir(f"/proc/{pid}/task")[-1])


def the_file(check):
    card = radios("up", 2).splitlines()[-1]
    before = state()
    got = join("ann", HOME, RIGHT)
    now = got["file"]
    held = list(port_addresses(card))
    check("right after the reply it says joined, with a new count", end(got) == "done" and on(now) == HOME
          and held and wifi(now)["joined"] == {"name": {"text": HOME, "bytes": b64(HOME)}, "security": "password", "bars": 3, "network": network(got),
                                               "addresses": held}
          and "joining" not in wifi(now) and now["saved"] > before["saved"], [got, held])
    s = os.stat(FILE)
    check("everyone may read it, only the service writes it", (stat.S_IMODE(s.st_mode), s.st_uid) == (0o644, SERVICE)
          and in_session("ann", {"run": ["cat", FILE]})[0] == 0)
    check("the network's own file is root's alone", os.stat(glob.glob(f"{SAVED}/{network(got)}*")[0]).st_mode & 0o777 == 0o600 and saved() == [network(got)], saved())
    station(2, WORK, "wpa2", RIGHT, "no-addresses")
    pending = POOL.submit(join, "ann", WORK, RIGHT)
    joining = until(lambda: wifi().get("joining") and "joined" not in wifi() and state(), 20)
    check("while it joins, it says so", joining and wifi(joining)["joining"] == {"name": {"text": WORK, "bytes": b64(WORK)}, "security": "password", "asked": True}, joining)
    left = ask("ann", "Leave")
    # It may be on its way back already to the network that is saved, by itself.
    back = {"name": {"text": HOME, "bytes": b64(HOME)}, "security": "password", "network": network(got), "asked": False}
    check("Leave ends a join, and the reply comes after the file", end(left) == "done"
          and wifi(left["file"]) in ({"on": True}, {"on": True, "joining": back})
          and end(pending.result()) == "NotJoined replaced", [left, pending.result()])
    off = ask("ann", "SetWifi", on=False)
    check("off, right after the reply", end(off) == "done" and wifi(off["file"]) == {"on": False} and took(off) < 15, off)
    check("while it is off, a join says so", end(join("ann", HOME, RIGHT)) == "Unavailable off")
    back = ask("ann", "SetWifi", on=True)
    check("on, right after the reply", end(back) == "done" and wifi(back["file"]).get("on") is True and took(back) < 15, back)
    again()


def ends(check):
    home = at_home()
    keep = saved()

    def failed(what, got, why, seconds):
        there = [saved() == keep, tried() == [] or until(lambda: not tried(), 5)]
        start = time.monotonic()
        is_back = until(lambda: on() == HOME, 40)
        check(f"{what}: {why}", end(got) == why and took(got) < seconds, got["said"])
        check(f"{what}: nothing is left of it, and the old network is back", all(there) and is_back and wifi()["joined"]["network"] == home,
              f"back after {time.monotonic() - start:.1f} s, {there}, {saved()}")

    for kind in ("wpa2", "wpa3", "both"):
        station(2, WORK, kind, RIGHT)
        failed(f"a wrong password, {kind}", join("ann", WORK, WRONG), "NotJoined wrong_password", 40)
        got = join("ann", WORK, RIGHT)
        check(f"the right one, {kind}", end(got) == "done" and on(got["file"]) == WORK and saved() == sorted([*keep, network(got)]), [got["said"], saved()])
        at_home()
    station(2, WORK, "wpa2", RIGHT, "full")
    failed("it lets nobody in", join("ann", WORK, RIGHT), "NotJoined refused", 60)
    station(2, WORK, "wpa2", RIGHT, "no-addresses")
    failed("it gives no address", join("ann", WORK, RIGHT), "NotJoined no_address", 75)
    never_left, watching = [True], [True]

    def watch():
        while watching[0]:
            never_left[0] &= on() == HOME
            time.sleep(0.05)
    watcher = POOL.submit(watch)
    got = join("ann", "Rouge-Nobody", RIGHT)
    watching[0] = False
    watcher.result()
    print(f"ends: nobody answers to that name: after {took(got)} s", flush=True)
    failed("nobody answers to that name", got, "NotJoined out_of_reach", 40)
    check("nobody answers to that name: the computer never left its network", never_left[0])
    first = POOL.submit(join, "ann", WORK, RIGHT)
    until(lambda: wifi().get("joining") and "joined" not in wifi(), 20)
    second = join("ann", HOME, RIGHT)
    check("another join takes its place", end(first.result()) == "NotJoined replaced" and end(second) == "done" and on(second["file"]) == HOME, [first.result()["said"], second["said"]])
    first = POOL.submit(join, "ann", WORK, RIGHT)
    until(lambda: wifi().get("joining") and "joined" not in wifi(), 20)
    off = ask("ann", "SetWifi", on=False)
    check("Wi-Fi is turned off", end(first.result()) == "NotJoined interrupted" and end(off) == "done", first.result()["said"])
    ask("ann", "SetWifi", on=True)
    again()
    check("a password that is too short is refused", end(join("ann", WORK, "short")) == "Refused value password")
    check("an identifier that nobody has", end(ask("ann", "JoinSaved", network="0123456789abcdef")) == "Refused changed")

    # The router gets another password.
    at_home()
    station(1, HOME, "wpa3", secret())

    def is_wrong():
        rows = [r for r in ask("ann", "Look", hold=3, more=True)["said"][-1][1].get("parameters", {}).get("networks", []) if r["name"]["text"] == HOME]
        return rows and rows[0].get("wrong_password") is True
    check("a password that no longer holds is noticed without being asked", until(is_wrong, 60, 1))
    check("and said", end(ask("ann", "JoinSaved", network=home)) == "NotJoined wrong_password")
    was = turn(home)
    got = ask("ann", "JoinSaved", network=home, password=b64(secret()))
    check("the new one takes its place, under the same identifier", end(got) == "done" and until(lambda: saved() == keep, 10) and wifi()["joined"]["network"] == home, [got["said"], saved()])
    check("and it is the new one that is kept, and counted", secret() in kept(home) and RIGHT not in kept(home) and turn(home) == was + 1)
    forget(saved())
    station(1, HOME, "wpa2", RIGHT)
    # Until it is seen as what it is now: the list still has it with WPA3 alone.
    until(lambda: f"{HOME}:WPA2" in sh("nmcli", "-t", "-f", "SSID,SECURITY", "device", "wifi", "list", "--rescan", "yes")[1].splitlines(), 40, 1)


def port_addresses(card):
    """What the kernel says of one port: each address that reaches further than
    the link, with its flags."""
    links = json.loads(must("ip", "-j", "address", "show", "dev", card))
    return {a["local"]: sorted(k for k in ("tentative", "deprecated", "dadfailed") if a.get(k))
            for link in links for a in link.get("addr_info", []) if a["scope"] == "global"}


def addresses(check):
    """The joined network's addresses in the file (T2764): the port's own, and
    as they come and go. A cable is joined all along."""
    card = radios("up", 2).splitlines()[-1]
    wired = next(os.path.basename(os.path.dirname(p)) for p in glob.glob("/sys/class/net/*/device")
                 if not os.path.basename(os.path.dirname(p)).startswith("wl"))
    cables = set(port_addresses(wired))
    heard = []

    def said():
        now = wifi().get("joined", {}).get("addresses")
        if now != (heard[-1][1] if heard else None):
            heard.append([time.monotonic(), now])
        return now

    def becomes(test, seconds=60):
        return until(lambda: said() is not None and test(said()), seconds)

    def v6(prefix, all_of):
        return [a for a in all_of if a.startswith(prefix)]

    home = at_home()
    forget([home])
    until(lambda: not on(), 10)
    radios("lease", 1, 2, 30)
    station(1, HOME, "wpa2", RIGHT)
    got = join("ann", HOME, RIGHT)
    check("right after the reply it says the port's address", end(got) == "done"
          and got["file"]["wifi"]["joined"].get("addresses") == ["10.77.1.2"], got["said"])
    check("the cable is joined, and none of its addresses is there", state()["cable"] == "joined" and bool(cables)
          and said() == ["10.77.1.2"] and not cables & set(said()), [sorted(cables), said()])

    def given():
        return must("journalctl", "-b", "-u", "rouge-test-addresses-1", "-o", "cat", "--no-pager").count("given 10.77.1.2")
    before, written = given(), os.stat(FILE).st_ino
    renewed = until(lambda: given() > before, 40)
    time.sleep(3)
    check("a renewal with the same address says nothing", renewed and os.stat(FILE).st_ino == written, [given() - before, said()])

    radios("lease", 1, 7, 30)
    check("a renewal with another address is said, and the old one goes", becomes(lambda a: a == ["10.77.1.7"]), heard)
    check("it is the port's", "10.77.1.7" in port_addresses(card), port_addresses(card))
    radios("lease", 1, 7, 3600)

    radios("router", 1, "2001:db8:77::", 600, 600)
    came = becomes(lambda a: v6("2001:db8:77:", a), 30)
    now = said() or []
    check("an IPv6 address that comes later is said, after the IPv4 one", came and now[0] == "10.77.1.7"
          and set(v6("2001:db8:77:", now)) <= set(port_addresses(card)), [now, port_addresses(card)])
    check("none that works on the link alone", came and not [a for a in now if a.startswith(("fe80:", "169.254.", "127.")) or a == "::1"], now)

    # What NetworkManager does with one that is deprecated, or not checked yet:
    # seen, and not judged.
    radios("router", 1, "2001:db8:77::", 600, 0)
    time.sleep(4)
    print(f"seen deprecated: the kernel {port_addresses(card)}; the file {said()}", flush=True)
    with open(f"/proc/sys/net/ipv6/conf/{card}/dad_transmits") as f:
        checks_first = f.read().strip()
    with open(f"/proc/sys/net/ipv6/conf/{card}/dad_transmits", "w") as f:
        f.write("8")
    radios("router", 1, "2001:db8:78::", 600, 600)
    for _ in range(12):
        print(f"seen checking: the kernel {port_addresses(card)}; the file {said()}", flush=True)
        time.sleep(1)
    with open(f"/proc/sys/net/ipv6/conf/{card}/dad_transmits", "w") as f:
        f.write(checks_first)

    # One that runs out. A router that takes one back at once is not believed
    # (RFC 4862, 5.5.3), so it is given for a short time from the start.
    radios("router", 1, "2001:db8:79::", 25, 25)
    came = becomes(lambda a: v6("2001:db8:79:", a), 20)
    check("one that runs out is gone from the file", came and becomes(lambda a: not v6("2001:db8:79:", a) and "10.77.1.7" in a, 60),
          [came, said(), port_addresses(card)])

    left = ask("ann", "Leave")
    check("after a disconnect there is no address", end(left) == "done" and "joined" not in wifi(left["file"])
          and "10.77.1." not in json.dumps(left["file"]), left["file"])
    station(2, WORK, "wpa2", RIGHT)
    got = join("ann", WORK, RIGHT)
    check("on another network only that one's address", end(got) == "done"
          and got["file"]["wifi"]["joined"].get("addresses") == ["10.77.2.2"], got["file"])
    log = must("journalctl", "-b", "-u", "rouge-network.service", "-o", "cat", "--no-pager")
    check("the service's log has no address", not [a for a in ("10.77.1.", "10.77.2.", "2001:db8:7") if a in log])
    ask("ann", "Leave")
    no_station(2)
    radios("lease", 1, 2, 3600)
    station(1, HOME, "wpa2", RIGHT)
    forget(saved())


def every_call(saved_one):
    return {"Look": {}, "Join": {"name": b64(HOME), "security": "password", "password": b64(RIGHT)},
            "JoinSaved": {"network": saved_one}, "Leave": {}, "SetWifi": {"on": False}, "ListSaved": {},
            "Change": {"network": saved_one, "revision": 0, "join_by_itself": False}, "Forget": {"network": saved_one, "revision": 0}}


def who(check):
    home = at_home()
    calls, no = every_call(home), "Refused not_allowed"

    def refused(name, asks):
        before = state()
        got = {method: asks(method, parameters) for method, parameters in calls.items()}
        check(f"{name}: every call is refused, and nothing changes", set(got.values()) == {no} and state() == before, got)

    refused("the one signed in behind", lambda m, p: end(ask("bob", m, more=m == "Look", **p)))
    # Without what a session at the screen may do, which bwrap does not take.
    box = ["setpriv", "--ambient-caps=-all", "--inh-caps=-all", "bwrap", "--tmpfs", "/", "--ro-bind", "/usr", "/usr",
           "--ro-bind", "/etc", "/etc", "--ro-bind", "/run", "/run", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
           "--proc", "/proc", "--dev", "/dev", "--ro-bind", "/run/nw/flatpak-info", "/.flatpak-info", "python3", "-I", ME, "boxed"]
    with open(f"{RUN}/flatpak-info", "w") as f:
        f.write("[Application]\nname=org.example.Fake\n")
    os.chmod(f.name, 0o644)
    refused("a sandboxed app of the one at the screen",
            lambda m, p: in_session("ann", {"run": ["systemd-run", "-q", "--user", "--scope", f"--unit=app-flatpak-org.example.Fake-{list(calls).index(m)}", *box, m]})[1])
    for name in ("rouge-example", "carol"):
        refused(f"{name}, a service or an account that is not signed in",
                lambda m, p: sh("systemd-run", "-q", "--wait", "--pipe", f"--uid={name}", "python3", "-I", ME, "boxed", m)[1])
    front("bob")
    refused("the first one, now behind", lambda m, p: end(ask("ann", m, more=m == "Look", **p)))
    left, got = ask("bob", "Leave"), ask("bob", "JoinSaved", network=home)
    check("the second person joins what the first one saved", end(left) == "done" and end(got) == "done" and on(got["file"]) == HOME, [left, got])
    front("ann")
    check("root may, whoever is at the screen", end(ask("root", "JoinSaved", network=home)) == "done")


def secrets(check):
    at_home()
    station(2, WORK, "wpa2", secret())
    pid = main_pid()
    got = join("ann", WORK, secret())
    check("joined with it", end(got) == "done", got["said"])
    forms = [secret().encode(), b64(secret()).encode(), secret().encode().hex().encode()]

    def holds(text):
        return any(f in text for f in forms)

    def memory():
        found = {"secret": 0, "name": 0}
        with open(f"/proc/{pid}/maps") as maps, open(f"/proc/{pid}/mem", "rb", 0) as mem:
            for line in maps:
                span, rights = line.split()[:2]
                if not rights.startswith("rw"):
                    continue
                a, b = (int(x, 16) for x in span.split("-"))
                try:
                    mem.seek(a)
                    data = mem.read(b - a)
                except OSError:
                    continue
                found["secret"] += sum(data.count(f) for f in forms)
                found["name"] += data.count(WORK.encode())
        return found
    found = memory()
    check("not in the service's memory once it is joined, where the network's name is", found["secret"] == 0 and found["name"] > 0, found)
    log = subprocess.run(["journalctl", "-b", "-a", "-o", "export", "--no-pager"], stdout=subprocess.PIPE).stdout
    check("not in the log", not holds(log) and len(log) > 10000, len(log))
    profile = next(p for p in must("busctl", "tree", "--list", NM).split() if "/Settings/" in p
                   and f'"{network(got)}"' in sh("busctl", "--json=short", "call", NM, p, f"{NM}.Settings.Connection", "GetSettings")[1])
    settings = as_service(profile, f"{NM}.Settings.Connection", "GetSettings")
    asked = as_service(profile, f"{NM}.Settings.Connection", "GetSecrets", "s", "802-11-wireless-security")
    check("the service's user is given the settings without it, and refused it", settings[0] == 0 and not holds(settings[1].encode())
          and asked[0] != 0 and "Access denied" in asked[1], asked)
    rest = {
        "Disconnect": (f"{NM_PATH}/Devices/1", f"{NM}.Device", "Disconnect"), "Reload": (NM_PATH, NM, "Reload", "u", "0"),
        "SaveHostname": (f"{NM_PATH}/Settings", f"{NM}.Settings", "SaveHostname", "s", "x"),
        "its DNS": (NM_PATH, "org.freedesktop.DBus.Properties", "Set", "ssv", NM, "GlobalDnsConfiguration", "a{sv}", "0"),
        "a device": (f"{NM_PATH}/Devices/1", "org.freedesktop.DBus.Properties", "Set", "ssv", f"{NM}.Device", "Autoconnect", "b", "false")}
    answers = {k: as_service(*a) for k, a in rest.items()}
    check("nor may it do what the service does not", all(rc != 0 and ("Access denied" in o or "Not authorized" in o) for rc, o in answers.values()), answers)
    hers = in_session("ann", {"run": ["busctl", "monitor", "--timeout=2", "--system"]})
    check("a person cannot listen to the bus", hers[0] != 0, hers[1][-200:])
    places = ["/run", "/tmp", "/etc", "/var", "/home/ann"]
    # Handed over on a pipe, so that it is in no command line.
    pattern = "\n".join(f.decode() for f in forms)
    grep = "import subprocess,sys;p=sys.stdin.read();r=subprocess.run(['grep','-rlFsf','/dev/stdin',*sys.argv[1:]],input=p,stdout=subprocess.PIPE,text=True);print(r.stdout)"
    ann = pwd.getpwnam("ann")
    out = subprocess.run(["setpriv", f"--reuid={ann.pw_uid}", f"--regid={ann.pw_gid}", "--init-groups", sys.executable, "-I", "-c", grep, "--exclude-dir=proc", "--devices=skip", *places],
                         input=pattern, stdout=subprocess.PIPE, text=True, timeout=120).stdout.strip()
    check("in no file that a person can read", out == "", out)
    out = subprocess.run([sys.executable, "-I", "-c", grep, "--devices=skip", "--exclude-dir=nw", "--exclude-dir=rouge-test-air", "/run", "/tmp", "/etc", "/var"],
                         input=pattern, stdout=subprocess.PIPE, text=True, timeout=120).stdout.split()
    check("for root in one, NetworkManager's own", len(out) == 1 and out[0].startswith(f"{SAVED}/{network(got)}"), out)
    check("no reply ever held one", REPLIES and not holds("\n".join(REPLIES).encode()), len(REPLIES))


def what_happened(since):
    """What NetworkManager, the login service and ours wrote from `since` on, by
    the computer's monotonic clock: did the sleep reach who has to hear it."""
    units = ["NetworkManager", "systemd-logind", "rouge-network", "systemd-suspend"]
    _, log = sh("journalctl", "-b", f"--since=@{since:.3f}", "-o", "short-monotonic", "--no-pager", *[f"--unit={u}.service" for u in units])
    print("restarts: from just before the join:", *[line[:200] for line in log.splitlines()[:120]], sep="\n  ", flush=True)


def restarts(check):
    home = at_home()
    drop = f"/run/systemd/system/{UNIT}.d"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/99-nw.conf", "w") as f:
        f.write("[Service]\nRestartSec=3\n")
    must("systemctl", "daemon-reload")

    def folder():
        s = os.stat(FOLDER)
        return s.st_ino, s.st_uid, s.st_gid, stat.S_IMODE(s.st_mode)
    was = folder()
    os.kill(main_pid(), signal.SIGABRT)
    time.sleep(1.2)
    gone, meanwhile = state(), folder()
    back = until(lambda: on() == HOME, 15)
    check("aborted: its folder stays as it is, the file is gone until it is back", gone is None and was == meanwhile == folder()
          and was[1:] == (SERVICE, SERVICE, 0o755) and back, [was, meanwhile, gone])
    must("systemctl", "stop", UNIT)
    gone, meanwhile = state(), folder()
    must("systemctl", "start", UNIT)
    check("stopped: the same", gone is None and meanwhile == was and until(lambda: on() == HOME, 15), [gone, meanwhile])
    must("systemctl", "stop", UNIT)
    got = ask("ann", "JoinSaved", network=home)
    check("stopped, and called: it starts, and joins", end(got) == "done" or end(got) == "Unavailable not_running", got["said"])
    until(lambda: on() == HOME, 15)
    os.unlink(f"{drop}/99-nw.conf")
    must("systemctl", "daemon-reload")

    def is_in_order():
        """On a network that is saved, and nothing is only tried."""
        name = wifi().get("joined", {}).get("network")
        return name and name in saved() and not tried() and "joining" not in wifi()
    station(2, WORK, "wpa2", RIGHT)
    for after in (0.02, 0.1, 0.25, 0.6):
        pending = POOL.submit(join, "ann", WORK, RIGHT)
        time.sleep(after)
        os.kill(main_pid(), signal.SIGKILL)
        pending.result()
        time.sleep(1)
        check(f"killed {after} s into a join: all in order by itself", until(is_in_order, 60), [state(), saved(), tried()])
        at_home()
    station(2, WORK, "wpa2", RIGHT, "no-addresses")
    pending = POOL.submit(join, "ann", WORK, RIGHT)
    until(lambda: wifi().get("joining") and "joined" not in wifi(), 20)
    os.kill(main_pid(), signal.SIGKILL)
    pending.result()
    check("killed in a join that fails: nothing is left of it", until(lambda: is_in_order() and on() == HOME, 90, 0.5) and len(saved()) == 1, [state(), saved(), tried()])
    pending = POOL.submit(join, "ann", WORK, RIGHT)
    until(lambda: wifi().get("joining") and "joined" not in wifi(), 20)
    must("systemctl", "restart", "NetworkManager.service")
    check("NetworkManager restarted in a join: not known how it ended", end(pending.result()) in ("NotKnown", "NotJoined interrupted"), pending.result()["said"])
    check("and the old network is back, with nothing left", until(lambda: is_in_order() and on() == HOME, 60) and len(saved()) == 1, [state(), saved(), tried()])
    pid = main_pid()
    must("systemctl", "stop", "NetworkManager.service")
    check("without NetworkManager there is no file, and every call says so", until(lambda: state() is None, 5) and end(ask("ann", "Leave")) == "Unavailable not_running")
    must("systemctl", "start", "NetworkManager.service")
    check("it comes back in the same process", until(lambda: on() == HOME, 60) and main_pid() == pid)

    # The login service says that the computer sleeps; the sleep is a stand-in.
    sleep = "/run/systemd/system/systemd-suspend.service.d"
    os.makedirs(sleep, exist_ok=True)
    with open(f"{sleep}/99-nw.conf", "w") as f:
        f.write("[Service]\nExecStart=\nExecStart=/usr/bin/sleep 4\n")
    must("systemctl", "daemon-reload")
    since = time.time()
    pending = POOL.submit(join, "ann", WORK, RIGHT)
    until(lambda: wifi().get("joining") and "joined" not in wifi(), 20)
    asked, answer = time.monotonic(), sh("systemctl", "suspend")
    got = pending.result()
    is_cut = answer[0] == 0 and end(got) == "NotJoined interrupted"
    if not is_cut:
        what_happened(since)
    check("a join that a sleep cuts", is_cut, {"reply": got["said"], "suspend asked at": round(asked, 3), "it answered": answer})
    check("and the network is back after it", until(lambda: is_in_order() and on() == HOME, 90, 0.5), [state(), saved(), tried()])
    os.unlink(f"{sleep}/99-nw.conf")
    must("systemctl", "daemon-reload")

    front("bob")
    must("systemctl", "stop", "nw-ann")
    time.sleep(3)
    check("the one who joined signs out: the computer stays on the network", on() == HOME, state())
    sign_in("ann")
    no_station(2)
    left = ask("ann", "Leave")
    time.sleep(25)
    check("Leave: 25 s later still on none, with the network near", end(left) == "done" and wifi(left["file"]) == {"on": True} and wifi() == {"on": True}, [left, state()])
    ask("ann", "SetWifi", on=False)
    ask("ann", "SetWifi", on=True)
    again()
    asked = []
    is_back = until(lambda: asked.append(wifi().get("joining", {}).get("asked")) or on() == HOME, 90, 0.02)
    check("Leave, then Wi-Fi off and on: back on it, and nobody asked for it", is_back and True not in asked, [state(), sorted(set(map(str, asked)))])
    left = ask("ann", "Leave")
    must("systemctl", "restart", "NetworkManager.service")
    check("Leave, then NetworkManager starts anew, as when the computer does: back on it", end(left) == "done" and until(lambda: on() == HOME, 60), [left, state()])

    # Killed after a new password was saved and before the old one was taken
    # away; then nobody is near who could say which of them holds.
    ask("ann", "Leave")
    no_station(1)
    must("systemctl", "stop", UNIT)
    (old,), new, count = glob.glob(f"{SAVED}/{home}*.nmconnection"), str(uuid.uuid4()), turn(home) + 1
    text = re.sub(r"(?m)^(\[user\]|rouge\.turn=.*)\n", "", re.sub(r"(?m)^psk=.*$", "psk=another horse", re.sub(r"(?m)^uuid=.*$", f"uuid={new}", kept(home))))
    path = f"{SAVED}/{home}-{new}.nmconnection"
    with open(os.open(path, os.O_WRONLY | os.O_CREAT, 0o600), "w") as f:
        f.write(f"{text}\n[user]\nrouge.turn={count}\n")
    must("nmcli", "connection", "load", path)
    both = saved()
    must("systemctl", "start", UNIT)
    check("of two passwords of one network the newer one stays", both == [home, home] and until(lambda: saved() == [home], 15) and os.path.exists(path) and not os.path.exists(old),
          [both, os.listdir(SAVED)])
    forget(saved())
    station(1, HOME, "wpa2", RIGHT)


def names(check):
    at_home()
    raw = b"\xff\xfe Caf\xe9"
    station(2, f"hex:{raw.hex()}", "open")

    def rows():
        return ask("ann", "Look", hold=6, more=True)["said"][-1][1].get("parameters", {}).get("networks", [])
    row = until(lambda: [r for r in rows() if r["name"]["bytes"] == b64(raw)], 30)
    check("a name that is not text is in the list by its bytes", row and row[0]["security"] == "open", row)
    got = join("ann", raw)
    check("and joined by them", end(got) == "done" and wifi(got["file"])["joined"]["name"]["bytes"] == b64(raw), got)
    at_home()
    station(2, "Rouge-Hidden", "wpa2", RIGHT, "hidden")
    got = join("ann", "Rouge-Hidden", RIGHT)
    print(f"names: a network that hides its name: {end(got)} after {took(got)} s", flush=True)
    check("a network that hides its name", end(got) == "done" and on(got["file"]) == "Rouge-Hidden", got["said"])
    until(lambda: not tried(), 5)
    # Later, by itself: it is saved as one that has to be called.
    hidden = network(got)
    at = ask("ann", "Leave"), ask("ann", "JoinSaved", network=hidden)
    check("and again, saved", end(at[1]) == "done", at[1]["said"])
    at_home()
    station(2, "Rouge-Free", "owe")
    row = until(lambda: [r for r in rows() if r["name"]["text"] == "Rouge-Free"], 30)
    got = join("ann", "Rouge-Free")
    check("open and encrypted is open, in the list and joined", row and row[0]["security"] == "open" and end(got) == "done"
          and wifi(got["file"])["joined"]["security"] == "open", [row, got])
    # One name with two securities. The home's place in the air is needed.
    at_home()
    station(1, "Rouge-Twin", "open")
    station(2, "Rouge-Twin", "wpa2", RIGHT)
    two = until(lambda: (lambda r: r if len(r) == 2 else None)([r for r in rows() if r["name"]["text"] == "Rouge-Twin"]), 60)
    check("one name with two securities: two rows", two and {r["security"] for r in two} == {"open", "password"}, two)
    got = join("ann", "Rouge-Twin", RIGHT), join("ann", "Rouge-Twin")
    check("and each is joined as itself", [end(g) for g in got] == ["done", "done"] and [wifi(g["file"])["joined"]["security"] for g in got] == ["password", "open"]
          and network(got[0]) != network(got[1]), got)
    forget(saved())
    no_station(2)
    station(1, HOME, "wpa2", RIGHT)


def looks(check):
    at_home()
    station(2, NEAR, "wpa2", RIGHT)
    device = next(d for d in must("busctl", "tree", "--list", NM).split() if "/Devices/" in d
                  and sh("busctl", "get-property", NM, d, f"{NM}.Device.Wireless", "LastScan")[0] == 0)

    def last():
        return must("busctl", "get-property", NM, device, f"{NM}.Device.Wireless", "LastScan")

    def count(seconds):
        """How many looks around end in that time."""
        found, now, stop = 0, last(), time.monotonic() + seconds
        while time.monotonic() < stop:
            time.sleep(0.2)
            if (new := last()) != now:
                found, now = found + 1, new
        return found
    time.sleep(5)
    quiet = count(40)
    pending = POOL.submit(ask, "ann", "Look", hold=40, more=True)
    looked = count(40)
    said = pending.result()["said"]
    # The one that is under way takes 10 s on a computer that is joined.
    time.sleep(12)
    after = count(30)
    first_over = next((t for t, r in said if r["parameters"].get("is_looking") is False), None)
    print(f"looks: {looked} looks around in 40 s, the first was over after {first_over} s", flush=True)
    check("nobody has a list open: no look around", quiet == 0 and after == 0, [quiet, looked, after])
    check("while one is open: one after the other", looked >= 2, [quiet, looked, after])
    check("the first answer is there at once, and the network near by in a later one", said and said[0][0] < 1 and said[0][1]["parameters"]["is_looking"] is True
          and any(r["name"]["text"] == NEAR for r in said[-1][1]["parameters"]["networks"]), said[-1:])
    pending = POOL.submit(ask, "ann", "Look", hold=30, more=True)
    time.sleep(3)
    start = time.monotonic()
    front("bob")
    ended = pending.result()
    check("somebody else comes to the screen: it ends", end(ended) == "Refused not_allowed" and time.monotonic() - start < 4, ended["said"][-1:])
    front("ann")
    log = must("journalctl", "-b", "-a", "-o", "cat", "--no-pager", timeout=120)
    lines = [line for line in log.splitlines() if NEAR in line]
    check("a network that is only near is not in the log", not lines, lines[:3])
    no_station(2)


def flood(check):
    home = at_home()
    nobody = ["systemd-run", "-q", "--collect", "--uid=nobody", "-E", f"NW={RUN}", "/usr/bin/python3", "-I", "-c",
              f"import socket,time\nh=[]\nend=time.time()+25\nwhile time.time()<end:\n    s=socket.socket(1)\n    try: s.connect({SOCKET!r}); h.append(s)\n    except OSError: pass\n    h=h[-60:]\n    time.sleep(0.002)"]
    must(*nobody)
    silent = in_session("bob", {"silent": [40, 25]})
    calls = POOL.submit(in_session, "bob", {"flood": [16, 18]})
    time.sleep(1)
    slowest, ok = 0, True
    for _ in range(15):
        for name in ("ann", "root"):
            got = ask(name, "JoinSaved", network=home)
            ok, slowest = ok and end(got) == "done", max(slowest, took(got))
        time.sleep(0.3)
    check("others' silent connections and calls keep neither the person nor root out", ok and slowest < 2 and calls.result() > 100, [silent, calls.result(), slowest])
    until(lambda: end(ask("ann", "JoinSaved", network=home)) == "done", 10)
    in_session("ann", {"silent": [12, 12]})
    time.sleep(1)
    got = ask("root", "JoinSaved", network=home)
    check("the person's own keep root not out", end(got) == "done" and took(got) < 2, got["said"])
    # A silent one is let go after 10 s.
    check("and end by themselves", until(lambda: end(ask("ann", "JoinSaved", network=home)) == "done", 20, 1))
    pid = main_pid()
    check("it has the threads it began with", len(os.listdir(f"/proc/{pid}/task")) == 42, must("systemctl", "show", "-p", "TasksCurrent,MemoryPeak,NRestarts", UNIT))


def room(check):
    """How much of the networks' folder 300 networks take, by the area's own
    count, and what is said when there is no room for one more."""
    most = 300
    area = "/var/lib/rouge/area"
    home = at_home()
    group = "1/" + must("btrfs", "inspect-internal", "rootid", SAVED)

    def count():
        """What the folder takes, and its limit."""
        os.sync()
        for line in must("btrfs", "qgroup", "show", "--sync", "-r", "--raw", area).splitlines():
            if line.split()[:1] == [group]:
                return int(line.split()[1]), int(line.split()[3])
        raise RuntimeError(f"no {group}")

    def put(path, data):
        """As NetworkManager does it: whole, under another name first."""
        try:
            fd = os.open(f"{path}.new", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
            try:
                os.write(fd, data)
                os.fsync(fd)
            finally:
                os.close(fd)
            os.rename(f"{path}.new", path)
            return True
        except OSError as e:
            if e.errno != errno.EDQUOT:
                raise
            if os.path.exists(f"{path}.new"):
                os.unlink(f"{path}.new")
            return False

    def write(name, password):
        """Up to `most` with the one that is there. How many it came to."""
        for i in range(1, most):
            text = one
            for key, value in (("id", f"{i:016x}"), ("uuid", str(uuid.uuid4())), ("ssid", name(i)), ("psk", password)):
                text, n = re.subn(rf"^{key}=.*$", lambda _: f"{key}={value}", text, flags=re.M)
                if n != 1:
                    raise RuntimeError(f"{n} lines of {key}")
            sizes.add(len(text))
            if not put(f"{SAVED}/{i:016x}.nmconnection", text.encode()):
                return i
        return most

    def clear():
        for i in range(1, most):
            if os.path.exists(path := f"{SAVED}/{i:016x}.nmconnection"):
                os.unlink(path)
    one = kept(home)
    before, limit = count()
    seen = {"limit": limit, "with one": before}
    # As people have them; then the longest: 32 bytes that are no text, which
    # are kept as numbers, and a password of 63.
    kinds = {"longest": (lambda i: "".join(f"{b};" for b in [200 + i % 50, 200 + i // 50] * 16), "p" * 63),
             "usual": (lambda i: f"A usual network {i}", "correct horse battery")}
    fits = {}
    for kind, of in kinds.items():
        sizes = set()
        fits[kind] = write(*of) == most
        seen[kind] = {"files of": [min(sizes), max(sizes)], "networks at the declared limit": len(saved()), "take": count()[0]}
        if not fits[kind]:
            clear()
            must("btrfs", "qgroup", "limit", "3M", group, area)
            write(*of)
            seen[kind] |= {"networks with 3 MiB": len(saved()), "they take": count()[0]}
        if kind != "usual":
            clear()
            must("btrfs", "qgroup", "limit", str(limit), group, area)
    print(f"room: {json.dumps(seen)}", flush=True)
    check(f"{most} networks fit in the folder, also of the longest kind", all(fits.values()), seen)

    # The service with so many.
    station(2, WORK, "wpa2", RIGHT)
    was, busy = state()["saved"], int(must("systemctl", "show", "-P", "CPUUsageNSec", UNIT))
    must("nmcli", "connection", "reload")
    until(lambda: must("nmcli", "-g", "TYPE", "connection", "show").count("wireless") >= most and state()["saved"] != was, 60)
    time.sleep(3)
    busy = (int(must("systemctl", "show", "-P", "CPUUsageNSec", UNIT)) - busy) / 1e9
    got = join("ann", WORK, RIGHT)
    check(f"with {most} saved, one more is refused, and the computer stays where it is", end(got) == "Refused full" and on(got["file"]) == HOME
          and "joining" not in wifi(got["file"]) and len(saved()) == most, [got["said"], len(saved())])
    forget([f"{1:016x}"])
    got = join("ann", WORK, RIGHT)
    check("with one forgotten, it is joined and kept", end(got) == "done" and network(got) in saved() and len(saved()) == most, [got["said"], len(saved())])
    again_with = ask("ann", "JoinSaved", network=network(got), password=b64(RIGHT))
    check("and takes a new password", end(again_with) == "done" and again_with["said"][-1][1]["parameters"]["password_saved"] is True
          and until(lambda: len(saved()) == most, 10), [again_with["said"], len(saved())])
    print(f"room: the service read them with {busy:.2f} s of work; a join took {took(got)} s, with a new password {took(again_with)} s", flush=True)
    clear()
    must("nmcli", "connection", "reload")
    at_home()

    # A folder that is full before that: not by networks, so it is a fault.
    must("btrfs", "qgroup", "limit", str(limit), group, area)
    fill, step = f"{SAVED}/.fill", 65536
    with open(fill, "wb", 0) as f:
        while step >= 512:
            try:
                f.write(os.urandom(step))
                os.fsync(f.fileno())
            except OSError:
                step //= 2
    got = join("ann", WORK, RIGHT)
    check("a folder with no room at all: joined, and both the reply and the file say that it is not saved", end(got) == "done" and network(got) is None
          and got["said"][-1][1]["parameters"].get("password_saved") is False and on(got["file"]) == WORK and "network" not in wifi(got["file"])["joined"], got)
    os.unlink(fill)
    ask("ann", "JoinSaved", network=home)
    check("and nothing of it is left", until(lambda: not tried(), 10) and len(saved()) == 1, [saved(), tried()])
    no_station(2)


def costs(check):
    """The apps' service, with the locks it has, reads what the file says of
    the cost. Its first look is two minutes after it starts."""
    home = at_home()
    ann = pwd.getpwnam("ann")
    note = "/home/ann/config/xdg/state/rouge-apps/round"
    manager = ["systemctl", "--user", f"--machine={ann.pw_uid}@"]

    def a_round(costs_it):
        must("nmcli", "connection", "modify", "id", home, "connection.metered", "yes" if costs_it else "no")
        # Joining is judged in other parts. On a busy machine the test's radio
        # is not heard now and then, and the network is looked for once more.
        if not until(lambda: sh("nmcli", "-w", "30", "connection", "up", "id", home)[0] == 0, 90, 2):
            must("nmcli", "-w", "30", "connection", "up", "id", home)
        # The cable counts first: it is the way out.
        for c in must("nmcli", "-g", "UUID,TYPE", "connection", "show", "--active").splitlines():
            if c.endswith("ethernet"):
                sh("nmcli", "connection", "modify", c.split(":")[0], "connection.metered", "yes" if costs_it else "no")
                sh("nmcli", "-w", "30", "connection", "up", c.split(":")[0])
        said = until(lambda: (state() or {}).get("metered") is costs_it, 20)
        must(*manager, "stop", "rouge-apps.service")
        if os.path.exists(note):
            os.unlink(note)
        must(*manager, "start", "rouge-apps.service")
        return said, until(lambda: os.path.exists(note), 170, 1)
    with_cost, without = a_round(True), a_round(False)
    check("over a connection that costs, the apps' service makes no round", with_cost == (True, False), with_cost)
    check("and one over another", without == (True, True), [without, sh("journalctl", "-b", "--no-pager", "-o", "cat", f"_UID={ann.pw_uid}", "-n", "15")[1][-900:]])


def closed(check):
    check("the machine area is closed", not os.path.ismount("/var/lib/rouge/area"))
    os.makedirs(RUN, exist_ok=True)
    radios("up", 1)
    until(lambda: wifi().get("on"), 20)
    station(1, HOME, "wpa2", RIGHT)
    got = join("root", HOME, RIGHT)
    check("joined all the same, and the file says that it is not kept", end(got) == "done" and on(got["file"]) == HOME and got["file"]["kept"] is False, got)


def after_closed(check):
    os.makedirs(RUN, exist_ok=True)
    radios("up", 1)
    until(lambda: wifi().get("on"), 20)
    station(1, HOME, "wpa2", RIGHT)
    time.sleep(12)
    now = state()
    rows = ask("root", "Look", hold=8, more=True)["said"][-1][1]["parameters"]["networks"]
    check("after a restart it is forgotten", now and wifi(now) == {"on": True} and rows and all("network" not in r for r in rows), [now, rows])


# ---- The setup of a new computer (NW18) ----

def at_screen():
    """The session at the screen, as the login service has it."""
    number = sh("loginctl", "show-seat", "seat0", "-p", "ActiveSession", "--value")[1]
    if not number:
        return {}
    said = sh("loginctl", "show-session", number, "-p", "Id", "-p", "Name", "-p", "Class", "-p", "State")[1]
    return dict(line.split("=", 1) for line in said.splitlines() if "=" in line)


def is_at_screen(name):
    s = at_screen()
    return (s.get("Name"), s.get("Class"), s.get("State")) == (name, "greeter", "active")


def is_active(unit):
    return sh("systemctl", "is-active", unit)[1] == "active"


def as_a_service(uid):
    """Runs a program as that user and outside any session."""
    def run(argv, said):
        return subprocess.run(["systemd-run", "-q", "--wait", "--pipe", f"--uid={uid}", *argv], input=said,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=60).stdout.strip()
    return run


def inside(unit, uid):
    """Runs a program as that user and in the session that the unit has."""
    with open(f"/proc/{main_pid(unit)}/cgroup") as f:
        group = f.read().strip().split("::", 1)[1]
    if not re.fullmatch(rf"/user\.slice/user-{uid}\.slice/session-\w+\.scope", group):
        raise RuntimeError(f"{unit} is in {group}")

    def enter():
        with open(f"/sys/fs/cgroup{group}/cgroup.procs", "w") as f:
            f.write("0")
        os.setgroups([])
        os.setgid(pwd.getpwuid(uid).pw_gid)
        os.setuid(uid)

    def run(argv, said):
        return subprocess.run(argv, input=said, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=60,
                              cwd="/", preexec_fn=enter).stdout.strip()
    return run


def refused(check, what, run, network):
    """Every call of the interface by programs that `run` starts."""
    before = wifi(), saved()
    got = {m: run([sys.executable, "-I", ME, "once"], json.dumps([m, p])) for m, p in every_call(network).items()}
    check(f"{what}: every call is refused, and nothing changes",
          set(got.values()) == {"Refused not_allowed"} and (wifi(), saved()) == before, [got, before, wifi(), saved()])


def one_secret():
    """The password of both starts: made from the machine's own number, so
    that the second start need not take it from what the first one kept."""
    with open("/etc/machine-id") as f:
        word = hashlib.sha256(f.read().encode()).hexdigest()[:32]
    with open(os.open(f"{RUN}/secret", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as f:
        f.write(f"nw18 {word}")


def cannot_read(check, name, network):
    """The password of a saved one, asked for by a program in that session."""
    (path,) = glob.glob(f"{SAVED}/{network}*.nmconnection")
    got = {how: in_session(name, {"run": argv}) for how, argv in {
        "its file": ["cat", path], "NetworkManager": ["nmcli", "-s", "-g", "802-11-wireless-security.psk", "connection", "show", "id", network]}.items()}
    check(f"{name} cannot read its password", got["its file"][0] != 0 and not any(secret() in out for _, out in got.values())
          and REPLIES and secret() not in "\n".join(REPLIES) and b64(secret()) not in "\n".join(REPLIES), got)


def near(name, who):
    """The row of a network near by, in the list as `who` sees it."""
    def row():
        said = ask(who, "Look", hold=3, more=True)["said"]
        return [r for r in (said[-1][1].get("parameters", {}).get("networks", []) if said else []) if r["name"]["text"] == name]
    return (until(row, 40) or [None])[0]


def setup(check):
    """A new computer, in its setup: the program of the setup's own screens is
    this one, with all that the unit gives and forbids it."""
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o1777)
    one_secret()
    new = json.loads(must("rouge-accounts", "computer-state"))["computer"]
    check("the computer has no account", new == "new" and not os.path.exists("/home/ann"), new)
    check("its setup came by itself", until(lambda: is_at_screen("rouge-setup") and sh("systemctl", "is-active", "rouge-screen.service")[1] != "activating", 90, 0.5), at_screen())
    radios("up", 1)
    until(lambda: wifi().get("on"), 20)
    station(1, HOME, "wpa2", secret())
    refused(check, "the sign-in screen's user, while the setup is at the screen", as_a_service(GREETER_UID), "0" * 16)

    with open(f"/usr/lib/systemd/system/{SETUP}") as f:
        start = re.search(r"(?m)^ExecStart=.*$", f.read())[0]
    real = "--shell /usr/libexec/rouge-setup/program"
    if real not in start:
        raise RuntimeError(f"{SETUP} starts another program: {start}")
    start = start.replace(real, f'--shell "/usr/bin/python3 -I {ME} session setup"')
    with open(os.open(f"{RUN}/first", os.O_WRONLY | os.O_CREAT, 0o600), "w") as f:
        json.dump(FIRST, f)
    os.makedirs(f"/run/systemd/system/{SETUP}.d", exist_ok=True)
    with open(f"/run/systemd/system/{SETUP}.d/95-nw18.conf", "w") as f:
        f.write(f"[Service]\nExecStart=\n{start}\nLoadCredential=rouge.test.setup:{RUN}/first\n")
    must("systemctl", "daemon-reload")
    must("systemctl", "stop", SETUP)
    check("the setup is stopped, and nobody is at the screen", until(lambda: not at_screen() and not is_active(SETUP), 10), at_screen())
    refused(check, "the setup's user, without the setup's session", as_a_service(SETUP_UID), "0" * 16)
    check("and nobody came to the screen meanwhile", not at_screen(), at_screen())

    must("systemctl", "start", SETUP)
    if not until(lambda: os.path.exists(f"{RUN}/setup") and is_at_screen("rouge-setup"), 40):
        raise RuntimeError(f"no program of the setup's: {sh('journalctl', '-b', '-t', 'rouge-setup', '-n', '15', '-o', 'cat', '--no-pager')[1][-600:]}")
    at = [in_session("setup", {"run": argv})[1] for argv in (["id", "-u"], ["cat", "/proc/self/cgroup"])]
    check("the program is the setup's user's, in the setup's own session at the screen",
          at == [str(SETUP_UID), f"0::/user.slice/user-{SETUP_UID}.slice/session-{at_screen()['Id']}.scope"], [at, at_screen()])
    row = near(HOME, "setup")
    check("it lists the network near by", row and row["security"] == "password" and "network" not in row, row)
    got = join("setup", HOME, secret())
    home = network(got)
    check("it joins it with the password", end(got) == "done" and on(got["file"]) == HOME, got)
    check("and it is kept", home and saved() == [home] and secret() in kept(home) and got["file"]["kept"] is True
          and wifi(got["file"])["joined"].get("network") == home and got["said"][-1][1]["parameters"]["password_saved"] is True, [got, saved()])
    cannot_read(check, "setup", home)
    row = near(HOME, "setup")
    check("its list shows it as saved", row and row.get("network") == home, row)
    print(f"setup: joined after {took(got)} s", flush=True)

    # The setup goes on to its end as on any new computer: the stand-in makes
    # the account and signs in (os/files/test-setup-standin).
    in_session("setup", {"start": ["/usr/bin/python3", "-I", "/usr/libexec/rouge-setup/program"]})
    over = until(lambda: is_active("rouge-session@ann.service") and not is_active(SETUP)
                 and os.path.exists("/var/lib/rouge/area/services/rouge-setup/.done"), 180, 0.5)
    new = json.loads(must("rouge-accounts", "computer-state"))["computer"]
    check("the first account is made and signed in, and the setup is over", over and new == "not-new",
          [new, sh("journalctl", "-b", "-t", "rouge-setup", "-n", "15", "-o", "cat", "--no-pager")[1][-600:]])
    check("the network is still saved, and joined", saved() == [home] and on() == HOME, [saved(), state()])


def after_setup(check):
    """Its next start."""
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o1777)
    one_secret()

    def nobody():
        people = {s["user"] for s in json.loads(must("loginctl", "list-sessions", "--json=short")) if s["class"].startswith("user")}
        return people <= {"root"} and not os.path.ismount("/home/ann") and is_at_screen("rouge-greeter")
    check("the sign-in screen is there, and nobody has signed in", until(nobody, 90, 0.5), at_screen())
    there = saved()
    if len(there) != 1:
        raise RuntimeError(f"saved: {there}")
    home = there[0]
    check("the network is there", secret() in kept(home) and state()["kept"] is True, state())
    radios("up", 1)
    until(lambda: wifi().get("on"), 20)
    station(1, HOME, "wpa2", secret())
    start = time.monotonic()
    joined = until(lambda: on() == HOME, 90)
    print(f"after-setup: joined by itself after {time.monotonic() - start:.1f} s", flush=True)
    check("it is joined by itself, before anybody signs in", joined and wifi()["joined"].get("network") == home and nobody(), [state(), at_screen()])
    refused(check, "the sign-in screen's user, in its own session at the screen", inside(GREETER, GREETER_UID), home)
    refused(check, "the setup's user, while the sign-in screen is there", as_a_service(SETUP_UID), home)
    must("rouge-accounts", "signin", "ann", env={**os.environ, "PASSWORD": FIRST["password"]}, timeout=200)
    sign_in("ann")
    row = near(HOME, "ann")
    check("the account's person sees it as saved", row and row.get("network") == home, row)
    row = rows("ann").get(HOME, {})
    check("and as saved by nobody knows whom", row.get("network") == home and row.get("saved_by") == "unknown", row)
    cannot_read(check, "ann", home)


def no_radio(check):
    """The Wi-Fi helper and NetworkManager run before any radio is there; the
    next part brings one."""
    must("systemctl", "start", "NetworkManager.service", HELPER)
    pids = [main_pid(HELPER), main_pid("NetworkManager.service")]
    check("both run, and there is no radio", 0 not in pids and not glob.glob("/sys/class/net/*/phy80211"), pids)
    os.makedirs(RUN, exist_ok=True)
    with open(f"{RUN}/before-the-radio", "w") as f:
        json.dump(pids, f)


def helper_is(check, when):
    """The Wi-Fi helper's one process: under its own user, with its two rights
    and no more, and with the switch for the radios open."""
    pid = main_pid(HELPER)
    with open(f"/proc/{pid}/status") as f:
        said = dict(line.rstrip("\n").split(":\t", 1) for line in f if ":\t" in line)
    group = must("systemctl", "show", "-P", "ControlGroup", HELPER)
    with open(f"/sys/fs/cgroup{group}/cgroup.procs") as f:
        pids = f.read().split()
    seen = {k: said[k].split() for k in ("Uid", "Gid", "Groups", "CapInh", "CapPrm", "CapEff", "CapBnd", "CapAmb", "NoNewPrivs", "Seccomp")}
    check(f"{when}: one process, under its own user, with two rights and no more", pids == [str(pid)]
          and set(seen["Uid"] + seen["Gid"] + seen["Groups"]) == {str(HELPER_USER)} and seen["NoNewPrivs"] == ["1"] and seen["Seccomp"] == ["2"]
          and {int(seen[k][0], 16) for k in seen if k.startswith("Cap")} == {HELPER_RIGHTS}, [pids, seen])
    held = [os.readlink(f) for f in glob.glob(f"/proc/{pid}/fd/*")]
    check(f"{when}: it has the switch for the radios open", "/dev/rfkill" in held, held)
    return pid


def helper_joined():
    """Whether the helper's process of this moment says that it has joined a
    network. Asked so that the question does not start it."""
    def ask_it(path, interface, what):
        rc, out = sh("busctl", "--auto-start=no", "--json=short", "get-property", HELPER_BUS, path, interface, what)
        return json.loads(out)["data"] if rc == 0 else []
    return any(ask_it(p, f"{HELPER_BUS}.Interface", "State") == "completed" for p in ask_it(HELPER_PATH, HELPER_BUS, "Interfaces"))


def home_again():
    """The computer joined HOME since its base station was started again: all
    three say so."""
    return on() == HOME and helper_joined() and radios("heard", 1)


def nothing_refused(check):
    """Nothing that it tried was refused, in its log since the start: what a
    missing right makes it say. A thing that failed to open is not that by
    itself: a card that the test has just taken away says the same. The line
    with the reason is printed, and judged by its words."""
    log = must("journalctl", "-b", "-q", "-o", "cat", "-u", HELPER)
    lines = sorted({x for x in log.splitlines() if re.search(r"(?i)denied|not permitted|read-only|not open|can(not|'t)|fail|error|l2_packet|not supported by protocol", x)})
    print("helper: its log's lines about something that failed:", *(lines or ["none"]), sep="\n  ", flush=True)
    check("nothing that it tried was refused",
          log and not [x for x in lines if re.search(r"(?i)denied|not permitted|read-only|rfkill|address family not supported", x)])


def helper_on_the_bus(check):
    """Nobody else is the helper on the bus, and its user speaks there with
    the bus itself alone."""
    def bus(uid, *argv):
        return ["setpriv", f"--reuid={uid}", f"--regid={uid}", "--clear-groups", "busctl", *argv]
    itself = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
    sessions = ("call", "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "ListSessions")
    got = sh("busctl", "call", *itself, "RequestName", "su", HELPER_BUS, "0")
    check("root cannot take its name on the bus", got[0] != 0 and re.search("(?i)denied|not allowed|refused", got[1]), got)
    got = [sh(*bus(HELPER_USER, "call", *itself, "GetId")), sh(*bus(HELPER_USER, *sessions)), sh(*bus(SERVICE, *sessions))]
    check("its user calls the bus, and nobody else", [rc == 0 for rc, _ in got] == [True, False, True] and "denied" in got[1][1].lower(), got)
    word = ("/org/example/Test", "org.example.Test", "Word")
    waits = {uid: subprocess.Popen(bus(uid, "wait", *word), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) for uid in (HELPER_USER, SERVICE)}
    until(lambda: must("busctl", "emit", *word, "s", "said") or waits[SERVICE].poll() is not None, 15, 0.3)
    time.sleep(1)
    got = {uid: p.poll() for uid, p in waits.items()}
    for p in waits.values():
        p.kill()
    check("its user hears no signal of others", got == {HELPER_USER: None, SERVICE: 0}, [got, {uid: p.communicate()[0] for uid, p in waits.items()}])


def cable():
    """The wired link, its addresses and the way out through it."""
    (card,) = [n for n in os.listdir("/sys/class/net") if os.path.exists(f"/sys/class/net/{n}/device") and not os.path.exists(f"/sys/class/net/{n}/phy80211")]
    said = json.loads(must("ip", "-j", "address", "show", "dev", card))[0]
    return [card, said["operstate"], sorted(a["local"] for a in said["addr_info"]), must("ip", "route", "show", "default", "dev", card), state()["cable"]]


def helper(check):
    at_home()
    pid = helper_is(check, "on a network")
    with open(f"{RUN}/before-the-radio") as f:
        check("a radio that came after both is found, and joined", json.load(f) == [pid, main_pid("NetworkManager.service")] and home_again())
    rc, out = sh("nsenter", "-t", str(pid), "-m", "--", "/usr/bin/true")
    check("no other program starts where it runs", rc != 0 and "Permission denied" in out, [rc, out])
    helper_on_the_bus(check)

    def back(what):
        """On the network again, with another process than before."""
        nonlocal pid
        start = time.monotonic()
        came = until(lambda: main_pid(HELPER) not in (0, pid) and helper_joined() and on() == HOME, 90)
        print(f"helper: {what}: on the network again after {time.monotonic() - start:.1f} s", flush=True)
        check(f"{what}: the network is joined again by itself", came, state())
        pid = helper_is(check, what)
    must("systemctl", "restart", HELPER)
    back("started again")
    os.kill(pid, signal.SIGKILL)
    back("killed")
    # Now it is NetworkManager that starts it, over the bus.
    must("systemctl", "stop", "NetworkManager.service", HELPER)
    must("systemctl", "start", "NetworkManager.service")
    back("stopped, and NetworkManager starts anew")
    # NetworkManager alone; the base station knows nobody from before.
    must("systemctl", "stop", "NetworkManager.service")
    again()
    must("systemctl", "start", "NetworkManager.service")
    check("NetworkManager alone starts anew: the network is joined again by itself", until(home_again, 90), state())
    check("and the helper is the same process", helper_is(check, "NetworkManager alone") == pid)
    # The helper cannot start: its user is not there.
    drop, wire = f"/run/systemd/system/{HELPER}.d", cable()
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/99-nw.conf", "w") as f:
        f.write("[Service]\nUser=rouge-not-there\n")
    must("systemctl", "daemon-reload")
    must("systemctl", "stop", HELPER)
    rc, _ = sh("systemctl", "start", HELPER)
    time.sleep(5)

    def failed():
        said = sorted(sh("systemctl", "show", "-p", "ActiveState", "-p", "ExecMainStatus", HELPER)[1].split())
        return said == ["ActiveState=failed", "ExecMainStatus=217"]
    # NetworkManager asks for it now and then, which is one more try.
    check("without its user it does not start, and its unit says so", rc != 0 and until(failed, 10), [rc, sh("systemctl", "status", HELPER)[1][-600:]])
    check("and the cable, its address and the way out stay", cable() == wire and wire[1] == "UP" and wire[2] and wire[3] and wire[4] == "joined", [wire, cable()])
    os.unlink(f"{drop}/99-nw.conf")
    must("systemctl", "daemon-reload")
    must("systemctl", "reset-failed", HELPER)
    must("systemctl", "start", HELPER)
    back("with its user again")
    off = ask("ann", "SetWifi", on=False)
    check("the radio is off", end(off) == "done" and wifi(off["file"]) == {"on": False}, off)
    time.sleep(3)
    back_on = ask("ann", "SetWifi", on=True)
    again()
    check("off and on: the network is joined again by itself", end(back_on) == "done" and until(home_again, 90), [back_on, state()])
    check("and in the same process", helper_is(check, "off and on") == pid)
    got = join("ann", HOME, RIGHT)
    check("a join that a person asks for", end(got) == "done", got["said"])
    nothing_refused(check)


def slept(check):
    """After a real sleep, which integrity.py ended."""
    with open("/sys/power/suspend_stats/success") as f:
        times = int(f.read())
    check("the computer slept, and woke", times == 1, times)
    # The base stations are radios of this computer: they slept too.
    again()
    check("the network is joined again by itself", until(home_again, 90), state())
    helper_is(check, "after a sleep")
    nothing_refused(check)


# ---- Whose the networks and the switch are (NW26) ----

# Root's own, on the computer's encrypted folder: what the first start found.
NOTE = "/var/lib/rouge/area/nw26"
SWITCHES, CHOICES = "/var/lib/rouge/area/shared/networkmanager-state", "/var/lib/rouge/area/services/rouge-network"


def rows(who):
    """The saved networks as `who` is told of them, by name."""
    got = ask(who, "ListSaved")
    if end(got) != "done":
        raise RuntimeError(f"no list for {who}: {got['said']}")
    return {r["name"]["text"]: r for r in got["said"][-1][1]["parameters"]["networks"]}


def told(who):
    """Who saved each, and whether `who` may forget it."""
    return {name: (r["saved_by"], "forget" in r["may"]) for name, r in rows(who).items()}


def forgets(who, name):
    row = rows(who)[name]
    return ask(who, "Forget", network=row["network"], revision=row["revision"])


def seen_by(n):
    return [a.lower() for a in radios("heard", n).split()]


def card():
    """The computer's radio: its name, its own address, and its switch."""
    name = radios("up", 2)
    with open(f"/sys/class/net/{name}/phy80211/name") as f, open(f"/sys/class/net/{name}/phy80211/macaddress") as own:
        phy, address = f.read().strip(), own.read().strip()
    (switch,) = [os.path.dirname(f) for f in glob.glob("/sys/class/rfkill/*/name") if open(f).read().strip() == phy]
    return name, address, f"{switch}/soft"


def is_up(name):
    with open(f"/sys/class/net/{name}/flags") as f:
        return int(f.read(), 16) & 1 == 1


def watch(name, seconds):
    """How often this radio was up in that time, and of how many looks."""
    up, looks, stop = 0, 0, time.monotonic() + seconds
    while time.monotonic() < stop:
        up, looks = up + is_up(name), looks + 1
        time.sleep(0.005)
    return up, looks


def rules(check):
    """Three people. None is an administrator at first; the second one is at
    the end."""
    PEOPLE["carol"] = 10
    must("rouge-accounts", "signin", "carol", env={**os.environ, "PASSWORD": "nw-password"}, timeout=200)
    front("ann")
    home = at_home()
    station(2, WORK, "wpa2", RIGHT)
    front("bob")
    got = ask("bob", "Leave"), ask("bob", "JoinSaved", network=home), join("bob", HOME, RIGHT)
    check("the second person joins the first one's network, also with its password", [end(g) for g in got] == ["done"] * 3 and network(got[2]) == home, got)
    got = join("bob", WORK, RIGHT)
    check("and one of their own", end(got) == "done" and len(saved()) == 2, [got["said"], saved()])
    bobs, roots = told("bob"), told("root")
    check("the second person is told whose each is, and may forget their own alone", bobs == {HOME: ("another", False), WORK: ("me", True)}, bobs)
    check("root may forget each, and saved none", roots == {HOME: ("another", True), WORK: ("another", True)}, roots)
    front("ann")
    anns = told("ann")
    check("the first one the other way round", anns == {HOME: ("me", True), WORK: ("another", False)}, anns)

    # The addresses.
    name, own, _ = card()
    there = rows("ann")
    at_work = seen_by(2)
    got = ask("ann", "JoinSaved", network=home)
    at = {HOME: seen_by(1), WORK: at_work}
    given = {n: r.get("address") for n, r in there.items()}
    check("each network sees the address that the list says", end(got) == "done" and all(given[n] in at[n] for n in given), [given, at])
    check("they are two, and neither is the card's own", len(set(given.values())) == 2 and own not in {*given.values(), *at[HOME], *at[WORK]}, [own, given, at])
    # A network of root's own tools, which has no address in it.
    must("nmcli", "connection", "add", "type", "wifi", "con-name", "by-hand", "ifname", name, "ssid", NEAR, "wifi-sec.key-mgmt", "wpa-psk", "wifi-sec.psk", RIGHT, "connection.autoconnect", "no")
    gets = until(lambda: rows("root").get(NEAR, {}).get("address"), 10, 0.3)
    met = []
    for _ in range(2):
        station(2, NEAR, "wpa2", RIGHT)
        until(lambda: sh("nmcli", "-w", "40", "connection", "up", "by-hand")[0] == 0, 90, 2)
        met.append(seen_by(2))
    check("one that root saved by hand is given one too, and nobody saved it", gets and gets not in {own, *given.values()} and met == [[gets], [gets]] and told("ann")[NEAR] == ("unknown", False), [own, gets, met, told("ann")])
    must("nmcli", "connection", "delete", "by-hand")
    station(2, WORK, "wpa2", RIGHT)

    # Change, which anybody at the screen may.
    ask("ann", "JoinSaved", network=home)
    row = rows("ann")[WORK]
    got = ask("ann", "Change", network=row["network"], revision=row["revision"], join_by_itself=False)
    check("another's network is changed", end(got) == "done" and rows("ann")[WORK]["join_by_itself"] is False and rows("ann")[HOME]["join_by_itself"] is True, got["said"])
    late = ask("ann", "Change", network=row["network"], revision=row["revision"], join_by_itself=True)
    check("not by somebody who saw an older state of it", end(late) == "Refused changed" and rows("ann")[WORK]["join_by_itself"] is False, late["said"])
    got = ask("ann", "JoinSaved", network=row["network"])
    check("its password and its address stay as they were", end(got) == "done" and on(got["file"]) == WORK and given[WORK] in seen_by(2) and rows("ann")[WORK]["address"] == given[WORK], [got["said"], given, seen_by(2)])

    # Forget.
    was = saved()
    got = forgets("ann", WORK)
    check("another's is not forgotten, and nothing changes", end(got) == "Refused not_administrator" and saved() == was and on() == WORK, [got["said"], saved(), state()])
    front("bob")
    got = forgets("bob", HOME)
    check("nor by the other one", end(got) == "Refused not_administrator" and saved() == was, got["said"])
    got = forgets("bob", WORK)
    check("one's own is, by somebody who is no administrator, and the computer leaves it", end(got) == "done" and saved() == [home] and on(got["file"]) != WORK, [got, saved()])
    check("the other one's is back", until(lambda: on() == HOME, 60), state())
    got = join("bob", WORK, RIGHT)
    check("saved anew it is another one, with another address", end(got) == "done" and network(got) not in was and rows("bob")[WORK]["address"] not in given.values(), [got["said"], given])
    got = forgets("bob", WORK)

    # Whoever saved it is gone.
    sign_in("carol")
    got = join("carol", WORK, RIGHT)
    front("bob")
    before = told("bob")
    must("systemctl", "stop", "nw-carol")
    sh("rouge-accounts", "signout", "carol", timeout=100)
    must("rouge-accounts", "wipe", "carol", timeout=100)
    front("ann")
    after = until(lambda: (lambda t: t if t[WORK][0] == "unknown" else None)(told("ann")), 15, 0.5)
    check("once the account of whoever saved it is gone, nobody knows whose it is", end(got) == "done" and before[WORK] == ("another", False) and after == {HOME: ("me", True), WORK: ("unknown", False)}, [before, after or told("ann")])
    got = forgets("ann", WORK)
    check("and not everybody may forget it", end(got) == "Refused not_administrator" and len(saved()) == 2, got["said"])

    front("bob")
    must("rouge-accounts", "admin", "bob", "on", timeout=60)
    now = told("bob")
    check("an administrator may forget each, from the next call on", now == {HOME: ("another", True), WORK: ("unknown", True)}, now)
    got = forgets("bob", WORK), forgets("bob", HOME)
    check("and does", [end(g) for g in got] == ["done", "done"] and saved() == [], [got, saved()])
    check("no reply held a password", RIGHT not in "\n".join(REPLIES) and b64(RIGHT) not in "\n".join(REPLIES))
    front("ann")
    no_station(2)


def choices(check):
    """The switch, as each person left it."""
    home = at_home()
    front("bob")
    check("who never chose finds it on, and the network stays", not until(lambda: on() != HOME, 3), state())
    up = watch(card()[0], 1)
    check("while it is on, each look at the radio finds it up", up[0] == up[1] > 50, up)
    off = ask("bob", "SetWifi", on=False)
    front("ann")
    came = until(lambda: wifi().get("on") is True, 15)
    again()
    check("off for one, on for the other when they come to the screen", end(off) == "done" and came and until(lambda: on() == HOME, 60), [off["said"], state()])
    front("bob")
    check("and off again for the first", until(lambda: wifi() == {"on": False}, 15), state())

    name, pid = card()[0], main_pid()
    looked = POOL.submit(watch, name, 14)
    os.kill(pid, signal.SIGKILL)
    back = until(lambda: main_pid() not in (0, pid), 10)
    looked = looked.result()
    check("the service is killed while it is off: it stays off", back and wifi() == {"on": False} and not is_up(name) and looked[0] == 0 and looked[1] > 500, [looked, state()])
    looked = POOL.submit(watch, name, 20)
    must("systemctl", "restart", "NetworkManager.service")
    looked = looked.result()
    check("NetworkManager starts anew: the same", until(lambda: wifi() == {"on": False}, 10) and looked[0] == 0 and looked[1] > 500, [looked, state()])

    must("systemctl", "stop", "nw-bob")
    time.sleep(2)
    front("ann")
    came = until(lambda: wifi().get("on") is True, 15)
    sign_in("bob")
    check("the one with it off signs out, and in again: on in between, and off again", came and until(lambda: wifi() == {"on": False}, 15), state())

    modes = {p: (stat.S_IMODE(os.stat(p).st_mode), os.stat(p).st_uid) for p in (SWITCHES, CHOICES)}
    check("both are kept in folders that one user alone may enter", modes == {SWITCHES: (0o700, 0), CHOICES: (0o700, SERVICE)}, modes)
    kept_file = "".join(open(f).read() for f in glob.glob(f"{SWITCHES}/*"))
    check("NetworkManager's says off", re.search(r"(?m)^WirelessEnabled=false$", kept_file), kept_file)
    ann = in_session("ann", {"run": ["ls", SWITCHES, CHOICES]})
    check("a person cannot look in", ann[0] != 0 and ".json" not in ann[1] and ".state" not in ann[1], ann)
    # Who saved what goes by the file, not by the service's memory.
    must("systemctl", "restart", UNIT)
    list_now = until(lambda: end(ask("ann", "Leave")) == "Refused not_allowed" and rows("root"), 15)
    with open(os.open(NOTE, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as f:
        json.dump({"home": home, "address": list_now[HOME]["address"]}, f)
    os.sync()


def after_rules(check):
    """The next start: Wi-Fi was left off, by the second person."""
    with open(NOTE) as f:
        was = json.load(f)
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o1777)
    says = sh("busctl", "get-property", NM, NM_PATH, NM, "WirelessEnabled")[1]
    check("NetworkManager has it off, before anybody came", says == "b false" and "wifi" not in (state() or {}), [says, state()])
    # The virtual radio comes too late to be there at the start. So the two
    # services start once more, as they do at a start, with it there.
    must("systemctl", "stop", UNIT, "NetworkManager.service", HELPER)
    radios("up", 2)
    name, own, switch = card()
    station(1, HOME, "wpa2", RIGHT)
    looked = POOL.submit(watch, name, 25)
    must("systemctl", "start", "NetworkManager.service", UNIT)
    looked = looked.result()
    check("in the 25 s after the start the radio is never up, with a saved network near", looked[0] == 0 and looked[1] > 1000 and wifi() == {"on": False}, [looked, state(), open(switch).read()])
    check("and nobody heard it", seen_by(1) == [], seen_by(1))
    log = must("journalctl", "-b", "-q", "-o", "cat", "-u", "NetworkManager.service")
    print("after-rules: what NetworkManager says of the switch:", *[x for x in log.splitlines() if re.search(r"(?i)rfkill|radio|killswitch", x)], sep="\n  ", flush=True)

    for who in ("ann", "bob"):
        must("rouge-accounts", "signin", who, env={**os.environ, "PASSWORD": "nw-password"}, timeout=200)
    sign_in("bob")
    check("the one who left it off finds it off", not until(lambda: wifi().get("on"), 5), state())
    sign_in("ann")
    came = until(lambda: wifi().get("on") is True, 20)
    again()
    check("the other one finds it on, and the network", came and until(lambda: on() == HOME, 60), state())
    row = rows("ann")[HOME]
    check("it is still theirs", (row["network"], row["saved_by"], "forget" in row["may"]) == (was["home"], "me", True), [row, was])
    check("and sees the address that it saw before", row["address"] == was["address"] and was["address"] in seen_by(1) and own not in seen_by(1), [row, was, own, seen_by(1)])
    front("bob")
    # Who is an administrator since the first start.
    check("for the second person it is another's", told("bob") == {HOME: ("another", True)} and until(lambda: wifi() == {"on": False}, 15), told("bob"))
    front("ann")
    until(lambda: wifi().get("on"), 15)
    got = forgets("ann", HOME)
    check("and its own one forgets it", end(got) == "done" and saved() == [], [got["said"], saved()])


# A trial, not a test: (restart NetworkManager before, busy programs, minutes).
TRIAL = (False, 8, 30)


def row(log):
    """What the Wi-Fi port did around the sleep, out of NetworkManager's and the
    login service's lines, each with its monotonic second."""
    signal_at = state = starting = prepared = finished = None
    after = []
    for line in log.splitlines():
        at = re.match(r"\[\s*([\d.]+)\]", line)
        if not at:
            continue
        at = float(at[1])
        change = re.search(r"\(wlan0\): state change: (\S+) -> (\S+) \(reason '([^']+)'", line)
        if "received SLEEP" in line and signal_at is None:
            signal_at = at
        elif "(wlan0): Activation: starting connection" in line and starting is None:
            starting = at
        elif "Operation 'suspend' finished" in line:
            finished = at
        elif change:
            if change[2] == "prepare" and starting is not None and prepared is None:
                prepared = at
            if signal_at is None:
                state = change[2]
            elif len(after) < 3:
                after.append(f"{change[2]}({change[3]}) +{(at - signal_at) * 1000:.0f}ms")
    over = f"{finished - signal_at:.1f}" if finished and signal_at else None
    return f"signal {signal_at}, port then {state}, starting {starting}, prepare {prepared}, after the signal {after}, suspend over after {over} s"


def sleeploop(check):
    try:
        many_sleeps(check)
    except Exception:
        traceback.print_exc(file=sys.stdout)
        raise
    finally:
        for n in range(TRIAL[1]):
            sh("systemctl", "stop", f"nw-busy{n}.service")


def many_sleeps(check):
    restart, busy, minutes = TRIAL
    at_home()
    drop = "/run/systemd/system/systemd-suspend.service.d"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/99-nw.conf", "w") as f:
        f.write("[Service]\nExecStart=\nExecStart=/usr/bin/sleep 4\n")
    must("systemctl", "daemon-reload")
    must("busctl", "set-property", "org.freedesktop.login1", "/org/freedesktop/LogControl1", "org.freedesktop.LogControl1", "LogLevel", "s", "debug")
    print("sleeploop: processors", os.cpu_count(), flush=True)
    for n in range(busy):
        must("systemd-run", "-q", f"--unit=nw-busy{n}", "/bin/sh", "-c", "while :; do :; done")

    def is_back():
        name = wifi().get("joined", {}).get("network")
        return name and name in saved() and not tried() and "joining" not in wifi() and on() == HOME
    station(2, WORK, "wpa2", RIGHT, "no-addresses")
    end_at, i, reds = time.monotonic() + 60 * minutes, 0, 0
    while time.monotonic() < end_at and reds < 6:
        i += 1
        if restart:
            must("systemctl", "stop", "NetworkManager.service")
            until(lambda: state() is None, 10)
            must("systemctl", "start", "NetworkManager.service")
            if not until(lambda: on() == HOME, 90):
                print(f"sleeploop {i}: not back on HOME after the restart", state(), flush=True)
        sh("nmcli", "general", "logging", "level", "INFO", "domains", "DEFAULT,SUSPEND:DEBUG")
        since = time.time()
        began = time.monotonic()
        pending = POOL.submit(join, "ann", WORK, RIGHT)
        until(lambda: wifi().get("joining") and "joined" not in wifi(), 20)
        asked, answer = time.monotonic(), sh("systemctl", "suspend")
        got = pending.result()
        is_cut = answer[0] == 0 and end(got) == "NotJoined interrupted"
        print(f"sleeploop {i}: {'ok' if is_cut else 'RED'}: {end(got)} after {took(got)} s; join at {began:.3f}, suspend at {asked:.3f}, {answer}", flush=True)
        until(lambda: sh("systemctl", "is-active", "systemd-suspend.service")[1] not in ("activating", "active"), 30)
        awake = time.monotonic()
        back = until(is_back, 90, 0.5)
        _, log = sh("journalctl", "-b", f"--since=@{since:.3f}", "-o", "short-monotonic", "--no-pager",
                    *[f"--unit={u}.service" for u in ("NetworkManager", "systemd-logind", "rouge-network", "systemd-suspend")])
        print(f"sleeprow {i}: {'ok' if is_cut else 'RED'}: {row(log)}; on HOME again {time.monotonic() - awake:.1f} s after the sleep was over: {bool(back)}; saved {len(saved())}, tried {len(tried())}", flush=True)
        if not is_cut:
            reds += 1
            lines = [line[:220] for line in log.splitlines() if not re.search(r"Got message|Sent message|varlink", line)]
            print("sleeploop: red, from just before the join:", *lines[:200], sep="\n  ", flush=True)
        if not back:
            print(f"sleeploop {i}: not back", state(), saved(), tried(), flush=True)
            at_home()
    check(f"{i} times, each cut by the sleep", reds == 0, reds)


PARTS = {"prepare": prepare, "file": the_file, "ends": ends, "who": who, "secrets": secrets, "restarts": restarts, "sleeploop": sleeploop, "names": names,
         "looks": looks, "flood": flood, "room": room, "addresses": addresses, "costs": costs, "closed": closed, "after-closed": after_closed,
         "setup": setup, "after-setup": after_setup, "no-radio": no_radio, "helper": helper, "slept": slept,
         "rules": rules, "choices": choices, "after-rules": after_rules}


def main(parts):
    for part in parts:
        CHECKS[part] = {}

        def check(what, ok, seen=None):
            CHECKS[part][what] = bool(ok)
            line = f"{part}: {'ok' if ok else 'NO'}: {what}" + ("" if ok or seen is None else f": {json.dumps(seen, default=str)[:900]}")
            SEEN.append(line)
            print(line, flush=True)
        start = time.monotonic()
        try:
            PARTS[part](check)
        except Exception as e:  # the other parts are still worth knowing
            check(f"came to its end ({type(e).__name__}: {str(e)[:500]})", False)
        print(f"{part}: {time.monotonic() - start:.0f} s", flush=True)
    print(json.dumps({"checks": CHECKS}))


if __name__ == "__main__":
    if sys.argv[1] == "session":
        session(sys.argv[2])
    elif sys.argv[1] == "boxed":
        # Without parameters where one is needed: the refusal comes before.
        print(end(talk(sys.argv[2], {}, 0, sys.argv[2] == "Look")))
    elif sys.argv[1] == "once":
        method, parameters = json.load(sys.stdin)
        look = method == "Look"
        print(end(talk(method, parameters, 5 if look else 0, look)))
    elif sys.argv[1] == "state":
        print(json.dumps(state()))
    else:
        main(sys.argv[1:])
