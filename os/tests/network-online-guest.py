#!/usr/bin/env python3
"""Whether a network wants a sign-in page, on the TEST image with virtual
radios; run by integrity.py's NW19 (T751).

    network-online-guest.py PART...
        As root, with the cable pulled, and network-radios.py,
        network-service-guest.py (whose helpers it uses) and
        unit-locks-guest.py beside this file. PART is one of unasked (first,
        with nobody signed in), page (makes the person), sleeps, words,
        hostile and walls. The last line is JSON: {"checks": {part: {what: bool}}}.
    network-online-guest.py hotel CARD
        In the base stations' network: a web server that catches every address,
        and a name server, for whoever comes in by CARD. It behaves as the file
        /run/nw/hotel says, and writes what it is asked to /run/nw/hotel-seen.
    network-online-guest.py instead
        In the place of rouge-online, under its unit: what can it reach?

No request leaves the machine: the hotel is all there is.
"""
import errno
import importlib.util
import json
import os
import re
import socket
import subprocess
import sys
import threading
import time

ME = os.path.abspath(__file__)
HERE = os.path.dirname(ME)
MODE, SEEN = "/run/nw/hotel", "/run/nw/hotel-seen"
HOTEL, OTHER = "Rouge-Hotel", "Rouge-Other"
AIR = ["ip", "netns", "exec", "rouge-test-air"]
NOBODY = "192.0.2.1"
STATION, OURS = "10.77.1.1", "10.77.1.2"
PAGE = "http://login.hotel.test/?from=1"
ASKS, ASKER = "/run/rouge-online/socket", 859
QUESTION = "GET / HTTP/1.1\r\nHost: 192.0.2.1\r\nConnection: close\r\n\r\n"
# The longest that a check may take: rouge-online's 5 s, and some for a slow
# machine. And from one to the next.
LONGEST, EVERY = 7, 3.2


# ---- The hotel ----

def hotel(card):
    def note(**what):
        with open(SEEN, "a") as f:
            f.write(json.dumps(what) + "\n")

    def on(kind, port):
        s = socket.socket(socket.AF_INET, kind)
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        s.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, card.encode())
        s.bind(("", port))
        return s

    def page(c):
        with open(MODE) as f:
            mode = json.load(f)
        asked = c.recv(4096).decode("latin1")
        note(page=asked, at=c.getsockname()[0])
        try:
            if "say" in mode:
                c.sendall(mode["say"].encode("latin1"))
            elif mode["do"] == "endless":
                c.sendall(b"HTTP/1.1 302 Found\r\n")
                while True:
                    c.sendall(b"X-More: and more\r\n" * 100)
            elif mode["do"] == "slow":
                for b in f"HTTP/1.1 302 Found\r\nLocation: {PAGE}\r\n\r\n".encode() * 20:
                    c.sendall(bytes([b]))
                    time.sleep(0.1)
            elif mode["do"] == "silent":
                c.settimeout(60)
                c.recv(1)
        except OSError:
            pass
        c.close()

    def names():
        s = on(socket.SOCK_DGRAM, 53)
        while True:
            q, who = s.recvfrom(2048)
            at, parts = 12, []
            while q[at]:
                parts.append(q[at + 1:at + 1 + q[at]].decode("latin1"))
                at += 1 + q[at]
            name, kind = ".".join(parts).lower(), q[at + 2]
            note(name=name)
            # evil.hotel.test is this computer, says the hotel.
            there = {"evil.hotel.test": "127.0.0.1", "login.hotel.test": STATION}.get(name)
            a = b"\xc0\x0c\0\x01\0\x01\0\0\0\x05\0\x04" + socket.inet_aton(there) if there and kind == 1 else b""
            s.sendto(q[:2] + (b"\x81\x80" if there else b"\x81\x83") + b"\0\x01" + (b"\0\x01" if a else b"\0\0") + b"\0\0\0\0" + q[12:at + 5] + a, who)

    threading.Thread(target=names, daemon=True).start()
    web = on(socket.SOCK_STREAM, 80)
    web.listen(16)
    while True:
        threading.Thread(target=page, args=(web.accept()[0],), daemon=True).start()


# ---- In rouge-online's place ----

def instead():
    def tries(what):
        try:
            return what() or "yes"
        except OSError as e:
            return errno.errorcode.get(e.errno, "timeout" if isinstance(e, TimeoutError) else str(e))

    def web(address):
        with socket.create_connection((address, 80), timeout=2):
            pass

    def bus():
        with socket.socket(socket.AF_UNIX) as s:
            s.connect("/run/dbus/system_bus_socket")

    def name():
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
            s.settimeout(2)
            s.sendto(b"\0\1\1\0\0\1\0\0\0\0\0\0\5login\5hotel\4test\0\0\1\0\1", (STATION, 53))
            s.recv(512)

    def write(folder):
        with open(f"{folder}/rouge-online-was-here", "w"):
            pass

    def child():
        if os.fork() == 0:
            os._exit(0)

    print(json.dumps({
        "nobody's address": tries(lambda: web(NOBODY)), "the network around": tries(lambda: web(STATION)),
        "this computer": tries(lambda: web("127.0.0.1")), "this computer by its address": tries(lambda: web(OURS)),
        "a name server": tries(name), "the bus": tries(bus), "a second process": tries(child),
        **{f"write in {f}": tries(lambda f=f: write(f)) for f in ("/run", "/run/rouge/network", "/var/lib", "/etc")},
        "who": os.getuid()}), flush=True)


# ---- What the parts share ----

def behaves(**how):
    with open(MODE + ".new", "w") as f:
        json.dump(how, f)
    os.rename(MODE + ".new", MODE)


def says(first, *lines):
    behaves(say="\r\n".join([f"HTTP/1.1 {first}", *lines, "", ""]))


def sends_to(place):
    says("302 Found", f"Location: {place}", "Content-Length: 0")


def catches(is_so):
    """Whether the hotel takes every address for its own. If not, what is sent
    to nobody's address goes nowhere, as on any network without such a page."""
    nw.must(*AIR, "ip", "route", "replace", *(["local", "default", "dev", "lo"] if is_so else ["blackhole", "default"]), "table", "main")


def seen(what):
    if not os.path.exists(SEEN):
        return []
    with open(SEEN) as f:
        return [line for line in map(json.loads, f) if what in line]


def internet(s=None):
    """What the file says of it: the word, the page, and when it was checked."""
    s = (nw.state() if s is None else s) or {}
    return s.get("internet"), s.get("sign_in_page"), s.get("internet_checked")


def word(got):
    """The reply's word, or its error."""
    return got["said"][-1][1]["parameters"].get("internet") if nw.end(got) == "done" else nw.end(got)


def since_start():
    return time.clock_gettime(time.CLOCK_BOOTTIME)


def checked(who="ann"):
    """One check, not too soon after the last."""
    time.sleep(EVERY)
    return nw.ask(who, "CheckInternet")


def at_the_screen(user, pam, vt):
    """A program of this system user's, in a session of its own at the screen,
    as the sign-in screen's and the setup's are opened."""
    nw.PEOPLE[user] = vt
    nw.must("systemd-run", "-q", "--collect", f"--unit=nw-{user}", "-p", f"User={user}", "-p", f"PAMName={pam}",
            "-E", "XDG_SESSION_CLASS=greeter", "-E", "XDG_SESSION_TYPE=tty", "-E", "XDG_SEAT=seat0", "-E", f"XDG_VTNR={vt}",
            "/usr/bin/python3", "-I", nw.ME, "session", user)
    if not nw.until(lambda: os.path.exists(f"{nw.RUN}/{user}"), 40):
        raise RuntimeError(f"{user} has no session: {nw.sh('systemctl', 'status', f'nw-{user}')[1][-400:]}")
    nw.front(user)


# ---- The parts ----

def unasked(check):
    os.makedirs(nw.RUN, exist_ok=True)
    os.chmod(nw.RUN, 0o1777)
    nw.radios("up", 2)
    check("the cable is out, and the radio is there", nw.until(lambda: (nw.state() or {}).get("cable") == "unplugged" and nw.wifi().get("on"), 30), nw.state())
    check("on no network the reply is offline, at once", (lambda got: word(got) == "offline" and nw.took(got) < 1)(nw.ask("root", "CheckInternet")))
    sends_to(PAGE)
    nw.station(1, HOTEL, "open", None, "hotel")
    nw.station(2, OTHER, "open")
    with open("/run/rouge-test-air/1") as f:
        card = f.read().split()[0]
    nw.must("systemd-run", "-q", "--collect", "--unit=rouge-test-hotel", *AIR, sys.executable, "-I", ME, "hotel", card)
    catches(True)
    got = nw.join("root", HOTEL)
    check("joined, and nobody has checked", nw.end(got) == "done" and internet(got["file"]) == ("unknown", None, None), got)
    time.sleep(20)
    check("for 20 s nobody asks for any page", not seen("page") and internet() == ("unknown", None, None), [seen("page"), internet()])
    for user, pam, vt in (("rouge-greeter", "rouge-greeter", 10), ("rouge-setup", "rouge-setup", 11)):
        at_the_screen(user, pam, vt)
        got = nw.ask(user, "CheckInternet")
        check(f"{user} at the screen is refused", nw.end(got) == "Refused not_allowed", got)
    got = nw.ask("rouge-setup", "SetWifi", on=True)
    check("the setup's other calls are taken", nw.end(got) == "done", got)
    got = nw.sh("systemd-run", "-q", "--wait", "--pipe", "--uid=rouge-example", "python3", "-I", nw.ME, "boxed", "CheckInternet")[1]
    check("another service is refused", got == "Refused not_allowed", got)
    check("and still nobody has asked", not seen("page") and internet() == ("unknown", None, None), [seen("page"), internet()])
    # Had anybody asked, the hotel would have seen it.
    got = nw.ask("root", "CheckInternet")
    check("root's call is a question, and the hotel sees it", word(got) == "sign_in" and len(seen("page")) == 1, [got, seen("page")])
    for user in ("rouge-greeter", "rouge-setup"):
        nw.sh("systemctl", "stop", f"nw-{user}")


def announced():
    """Not judged (T751): does NetworkManager ask for the network's own
    announcement (RFC 8910, option 114), and does it hand it on?"""
    print("announced: the hotel's DHCP:", nw.sh("journalctl", "-b", "-u", "rouge-test-addresses-1", "-o", "cat", "--no-pager")[1][-600:])
    for line in nw.sh("nmcli", "-f", "DHCP4", "device", "show")[1].splitlines():
        if line.strip():
            print("announced: NetworkManager has:", line)
    print("announced:", nw.sh("NetworkManager", "--version")[1], flush=True)


def page(check):
    nw.must("rouge-accounts", "create", "ann", "--size", "1G", env={**os.environ, "NEWPASSWORD": "nw-password"}, timeout=200)
    nw.must("rouge-accounts", "signin", "ann", env={**os.environ, "PASSWORD": "nw-password"}, timeout=200)
    nw.sign_in("ann")
    # Another join than the one that root had checked.
    nw.ask("ann", "Leave")
    joined = nw.join("ann", HOTEL)
    check("a new join: nobody has checked", nw.end(joined) == "done" and internet(joined["file"]) == ("unknown", None, None), joined)
    announced()
    before, count = since_start(), len(seen("page"))
    got = checked()
    now, one = internet(got["file"]), seen("page")[count:]
    check("the reply is sign_in", word(got) == "sign_in", got)
    check("the file says so by then, with the page and the time", now[:2] == ("sign_in", PAGE) and before - 1 <= now[2] <= since_start(), [now, before])
    check("one question, to nobody's address, that says nothing of this computer", one == [{"page": QUESTION, "at": NOBODY}], one)
    # Two at once, and one right after.
    more = [nw.POOL.submit(nw.ask, "ann", "CheckInternet") for _ in range(2)]
    more = [m.result() for m in more] + [nw.ask("ann", "CheckInternet")]
    check("within three seconds the answer is the known one, and nobody is asked", {word(m) for m in more} == {"sign_in"}
          and max(map(nw.took, more)) < 1 and len(seen("page")) == count + 1, [more, len(seen("page")) - count])
    # Signed in: the hotel lets everything through, and nobody answers there.
    catches(False)
    got = checked()
    after = internet(got["file"])
    check("after the sign-in it is unknown, without a page", word(got) == "unknown" and after[:2] == ("unknown", None) and after[2] > now[2], [got, now])
    catches(True)
    check("it is noticed again", word(checked()) == "sign_in" and internet()[:2] == ("sign_in", PAGE), internet())
    other = nw.join("ann", OTHER)
    check("on another network nothing is known", nw.end(other) == "done" and internet(other["file"]) == ("unknown", None, None), other)
    back = nw.join("ann", HOTEL)
    check("nor on the first one, joined again", nw.end(back) == "done" and internet(back["file"]) == ("unknown", None, None), back)


def sleeps(check):
    """What was found is forgotten at a sleep because the login service says it,
    also when the network stays: NetworkManager stands still here, so that it
    can end nothing. The sleep itself is a stand-in."""
    check("on the hotel's network, and it is known", word(checked()) == "sign_in" and internet()[1] == PAGE, internet())
    drop = "/run/systemd/system/systemd-suspend.service.d"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/99-nw19.conf", "w") as f:
        f.write("[Service]\nExecStart=\nExecStart=/usr/bin/sleep 2\n")
    nw.must("systemctl", "daemon-reload")
    before = nw.state()
    nw.must("systemctl", "kill", "--kill-whom=main", "--signal=STOP", "NetworkManager.service")
    try:
        nw.must("systemctl", "suspend")
        nw.until(lambda: internet() != internet(before), 15)
        now = nw.state()
    finally:
        nw.sh("systemctl", "kill", "--kill-whom=main", "--signal=CONT", "NetworkManager.service")
        os.unlink(f"{drop}/99-nw19.conf")
        nw.must("systemctl", "daemon-reload")
    check("asleep: unknown, with no page and no time, on the same network", internet(now) == ("unknown", None, None) and nw.on(now) == HOTEL, now)
    # Awake: NetworkManager hears of both now, leaves, and joins again by itself.
    nw.until(lambda: nw.sh("systemctl", "is-active", "systemd-suspend.service")[1] != "activating", 40)
    time.sleep(5)
    nw.until(lambda: nw.on() == HOTEL, 40)
    check("awake: still unknown until somebody asks", nw.on() == HOTEL and internet() == ("unknown", None, None), nw.state())
    check("and then it is known again", word(checked()) == "sign_in" and internet()[1] == PAGE, internet())


def words(check):
    def gives(what, wanted, page=None, least=0):
        got = checked()
        check(f"{what}: {wanted}", word(got) == wanted and internet(got["file"])[:2] == (wanted, page) and least <= nw.took(got) < LONGEST, got)

    sends_to(PAGE)
    gives("another address", "sign_in", PAGE)
    says("200 OK", "Content-Length: 5")
    gives("a page", "sign_in")
    says("511 Network Authentication Required")
    gives("511", "sign_in")
    says("204 No Content")
    gives("204", "unknown")
    sends_to(PAGE)
    gives("another address again", "sign_in", PAGE)
    says("500 Internal Server Error")
    gives("500", "unknown")
    catches(False)
    gives("nobody there", "unknown", least=4)
    catches(True)
    behaves(do="silent")
    time.sleep(EVERY)
    count = len(seen("page"))
    slow = [nw.POOL.submit(nw.ask, who, "CheckInternet") for who in ("ann", "root")]
    nw.until(lambda: len(seen("page")) > count, 5)
    other = nw.ask("ann", "SetWifi", on=True)
    is_waiting = not any(s.done() for s in slow)
    check("while it waits, another call is answered", nw.end(other) == "done" and nw.took(other) < 2 and is_waiting, [other, is_waiting])
    got = [s.result() for s in slow]
    check("silence: unknown, for both who asked, by one question", {word(g) for g in got} == {"unknown"} and max(map(nw.took, got)) < LONGEST
          and len(seen("page")) == count + 1, [got, len(seen("page")) - count])


def hostile(check):
    here = []

    def listens():
        while True:
            c, who = at.accept()
            here.append(who[0])
            c.close()
    at = socket.create_server(("", 80))
    threading.Thread(target=listens, daemon=True).start()

    def gives(what, wanted):
        got = checked()
        check(f"{what}: {wanted}, and no page", word(got) == wanted and internet(got["file"])[:2] == (wanted, None) and nw.took(got) < LONGEST, got)

    behaves(do="endless")
    gives("endless headers", "unknown")
    behaves(do="slow")
    gives("a byte at a time", "unknown")
    long = "http://login.hotel.test/" + "x" * 3000
    for what, place in (("an address of 3 KB", long), ("control characters", "http://login.hotel.test/\x1b[2J"),
                        ("a space and quotes", "http://login.hotel.test/ \"'"), ("the loopback", "http://127.0.0.1/"),
                        ("the loopback as one number", "http://2130706433/"), ("this computer's address", f"http://{OURS}/"),
                        ("this computer by its name for itself", "http://localhost/"), ("a file", "file:///etc/passwd")):
        sends_to(place)
        gives(what, "sign_in")
    sends_to("http://evil.hotel.test/")
    got = checked()
    check("a name that points at this computer: given on, as text", word(got) == "sign_in" and internet(got["file"])[1] == "http://evil.hotel.test/", got)
    time.sleep(1)
    names = [n["name"] for n in seen("name")]
    check("the name was not looked up", "evil.hotel.test" not in names, names[-10:])
    check("nothing has connected to this computer", not here, here)
    # Had it been looked up or connected to, both would show.
    found = nw.sh("resolvectl", "query", "evil.hotel.test")[1]
    with socket.create_connection(("127.0.0.1", 80), timeout=5):
        nw.until(lambda: here, 5)
    check("a look-up and a connection do show", "evil.hotel.test" in [n["name"] for n in seen("name")] and here == ["127.0.0.1"], [found, here])
    log = nw.sh("journalctl", "-b", "-o", "cat", "--no-pager", "-u", "rouge-network", "-u", "rouge-online*")[1]
    check("no address of a page is in the log", "hotel.test" not in log and "http" not in log, re.findall(r".*(?:hotel\.test|http).*", log)[:5])
    at.close()


def ask_it():
    """rouge-online's line, asked by root itself."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(ASKS)
        return s.makefile().read()


def walls(check):
    pid = nw.main_pid()
    with open(f"/proc/{pid}/net/dev") as f:
        cards = [line.split(":")[0].strip() for line in f if ":" in line]
    check("rouge-network has the loopback alone, in a network of its own",
          cards == ["lo"] and os.readlink(f"/proc/{pid}/ns/net") != os.readlink("/proc/1/ns/net"), cards)
    s = os.stat(ASKS)
    check("the socket is rouge-network's", (s.st_uid, s.st_mode & 0o777) == (nw.SERVICE, 0o600), [s.st_uid, oct(s.st_mode)])
    connects = "import socket; socket.socket(socket.AF_UNIX).connect('" + ASKS + "')"
    got = nw.in_session("ann", {"run": ["python3", "-I", "-c", connects]})
    check("the person cannot ask it", got[0] != 0 and "PermissionError" in got[1], got)

    behaves(do="silent")
    time.sleep(EVERY)
    count = len(seen("page"))
    slow = nw.POOL.submit(nw.ask, "ann", "CheckInternet")
    nw.until(lambda: len(seen("page")) > count, 5)
    unit = (nw.sh("systemctl", "list-units", "--no-legend", "--plain", "--state=running", "rouge-online-ask@*.service")[1].split() or [""])[0]
    own = nw.main_pid(unit) if unit else 0
    status = open(f"/proc/{own}/status").read() if own else ""
    of = {k: v.split() for k, v in re.findall(r"(?m)^(\w+):\s*(.*)$", status)}
    check("while it asks it is its own user, with no right and one thread", of.get("Uid") == [str(ASKER)] * 4 and of.get("CapEff") == ["0" * 16]
          and of.get("CapBnd") == ["0" * 16] and of.get("Threads") == ["1"], {k: of.get(k) for k in ("Uid", "CapEff", "CapBnd", "Threads")})
    locks = nw.sh(sys.executable, "-I", os.path.join(HERE, "unit-locks-guest.py"), "--unit", unit)[1] if unit else "no unit"
    try:
        judged = json.loads(locks.splitlines()[-1])
        ok = judged["checks"]["no difference"] and judged["seen"]["system"]["looked at"] == 1 and judged["seen"]["system"]["locks compared"] > 10
    except (ValueError, KeyError, IndexError):
        ok = False
    check("it has the locks that its unit asks for", ok, locks[-700:])
    slow.result()
    check("it is gone afterwards", nw.until(lambda: not nw.sh("systemctl", "list-units", "--all", "--no-legend", "--plain", "rouge-online-ask@*.service")[1], 10))

    sends_to(PAGE)
    check("root hears its line", ask_it() == f"sign_in {PAGE}\n")
    at = socket.create_server(("", 80))
    drop = "/run/systemd/system/rouge-online-ask@.service.d"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/95-nw23.conf", "w") as f:
        # Room for Python; every other line is the unit's own.
        f.write(f"[Service]\nMemoryMax=64M\nExecStart=\nExecStart=/usr/bin/python3 -I -S {ME} instead\n")
    nw.must("systemctl", "daemon-reload")
    try:
        line = ask_it()
    finally:
        os.unlink(f"{drop}/95-nw23.conf")
        nw.must("systemctl", "daemon-reload")
        at.close()
    try:
        got = json.loads(line)
    except ValueError:
        raise RuntimeError(f"nothing in its place: {line!r}: {nw.sh('journalctl', '-b', '-u', 'rouge-online*', '-n', '15', '-o', 'cat', '--no-pager')[1][-600:]}") from None
    print("walls: in its place:", json.dumps(got), flush=True)
    check("in its place, a program is the same user and reaches nobody's address", got["who"] == ASKER and got["nobody's address"] == "yes", got)
    for what in [w for w in got if w not in ("who", "nobody's address")]:
        check(f"in its place, not: {what}", got[what] != "yes", got[what])
    check("the service runs on", nw.main_pid() == pid and word(checked()) == "sign_in")


def load(name):
    spec = importlib.util.spec_from_file_location("nw", os.path.join(HERE, name))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    if sys.argv[1] == "hotel":
        hotel(sys.argv[2])
    elif sys.argv[1] == "instead":
        instead()
    else:
        nw = load("network-service-guest.py")
        nw.PARTS = {"unasked": unasked, "page": page, "sleeps": sleeps, "words": words, "hostile": hostile, "walls": walls}
        nw.main(sys.argv[1:])
