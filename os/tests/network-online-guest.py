#!/usr/bin/env python3
"""Whether a network wants a sign-in page, on the TEST image with virtual
radios; run by integrity.py's NW19 (T751).

    network-online-guest.py PART...
        As root, with the cable pulled, and network-radios.py,
        network-service-guest.py (whose helpers it uses) and
        unit-locks-guest.py beside this file. PART is one of unasked (first,
        with nobody signed in), page (makes the person), sleeps, words,
        hostile, walls and server. The last line is JSON:
        {"checks": {part: {what: bool}}}.
    network-online-guest.py hotel CARD
        In the base stations' network: a web server that catches every address,
        for whoever comes in by CARD. It behaves as the file /run/nw/hotel says,
        and writes what it is asked to /run/nw/hotel-seen.
    network-online-guest.py ours CARD
        There as well: HTTPS at every address, as the file /run/nw/ours says,
        with the certificates in /run/nw/tls.
    network-online-guest.py instead
        In the place of rouge-online, under its unit: what can it reach?

No request leaves the machine: the hotel is all there is, and the server of ours
that `server` names is in it.
"""
import ctypes
import errno
import importlib.util
import json
import os
import re
import socket
import ssl
import struct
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
PLACES = {"nobody's address": NOBODY, "the network around": STATION, "this computer": "127.0.0.1", "this computer by its address": OURS}
# The servers of `server`, and where it says so.
OURS_MODE, TLS, NAMED = "/run/nw/ours", "/run/nw/tls", "/run/nw/server"
FIRST, SECOND, SIX = "203.0.113.7", "203.0.113.8", "2001:db8::7"
ASKS, ASKER = "/run/rouge-online/socket", 859
QUESTION = "GET / HTTP/1.1\r\nHost: 192.0.2.1\r\nConnection: close\r\n\r\n"
# The longest that a check may take: rouge-online's 5 s, and some for a slow
# machine. And from one to the next.
LONGEST, EVERY = 7, 3.2


# ---- The hotel ----

def hotel(card):
    def page(c):
        with open(MODE) as f:
            mode = json.load(f)
        c.settimeout(60)
        asked = b""
        try:
            while b"\r\n\r\n" not in asked and (more := c.recv(4096)):
                asked += more
        except OSError:
            pass
        with open(SEEN, "a") as f:
            f.write(json.dumps({"page": asked.decode("latin1"), "at": c.getsockname()[0]}) + "\n")
        try:
            if "say" in mode:
                c.sendall(mode["say"].encode("latin1"))
            elif mode["do"] == "endless":
                while True:
                    c.sendall(b"HTTP/1.1 200 OK and more " * 100)
            elif mode["do"] == "slow":
                while True:
                    c.sendall(b"H")
                    time.sleep(0.1)
            elif mode["do"] == "silent":
                c.recv(1)
        except OSError:
            pass
        c.close()

    web = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    web.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    web.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, card.encode())
    web.bind(("", 80))
    web.listen(16)
    while True:
        threading.Thread(target=page, args=(web.accept()[0],), daemon=True).start()


def ours(card):
    def page(c, at):
        with open(OURS_MODE) as f:
            mode = json.load(f)
        c.settimeout(60)
        try:
            if "certificate" not in mode:
                # The first message may come in pieces: until the other side ends.
                while c.recv(1 << 16):
                    pass
            time.sleep(mode.get("late", 0))
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(f"{TLS}/{mode['certificate']}.pem", f"{TLS}/{mode['certificate']}.key")
            c = context.wrap_socket(c, server_side=True)
            asked = c.recv(4096)
            with open(SEEN, "a") as f:
                f.write(json.dumps({"https": asked.decode("latin1"), "at": at}) + "\n")
            c.sendall(b"HTTP/1.1 204 No Content\r\n\r\n")
        except (OSError, KeyError):
            pass
        c.close()

    web = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    web.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    web.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, card.encode())
    web.bind(("", 443))
    web.listen(16)
    # One instruction, "take nothing": who comes hears no word, not even a no.
    nothing = ctypes.create_string_buffer(struct.pack("HBBI", 6, 0, 0, 0))
    is_dropped = False
    web.settimeout(0.05)
    while True:
        with open(OURS_MODE) as f:
            wants = json.load(f).get("drops", False)
        if wants != is_dropped:
            is_dropped = wants
            # SO_ATTACH_FILTER and SO_DETACH_FILTER, which Python does not name.
            web.setsockopt(socket.SOL_SOCKET, *((26, struct.pack("HP", 1, ctypes.addressof(nothing))) if wants else (27, 0)))
        try:
            c = web.accept()[0]
        except TimeoutError:
            continue
        threading.Thread(target=page, args=(c, c.getsockname()[0]), daemon=True).start()


# ---- In rouge-online's place ----

def tries(what):
    try:
        return what() or "yes"
    except OSError as e:
        return errno.errorcode.get(e.errno, "timeout" if isinstance(e, TimeoutError) else str(e))


def web(address):
    with socket.create_connection((address, 80), timeout=2):
        pass


def instead():
    def bus():
        with socket.socket(socket.AF_UNIX) as s:
            s.connect("/run/dbus/system_bus_socket")

    def write(folder):
        with open(f"{folder}/rouge-online-was-here", "w"):
            pass

    def children():
        # The unit leaves room for its five threads.
        for _ in range(5):
            if os.fork() == 0:
                time.sleep(20)
                os._exit(0)

    print(json.dumps({
        **{place: tries(lambda a=a: web(a)) for place, a in PLACES.items()}, "the bus": tries(bus), "a sixth process": tries(children),
        **{f"write in {f}": tries(lambda f=f: write(f)) for f in ("/run", "/run/rouge/network", "/var/lib", "/etc")},
        "who": os.getuid()}), flush=True)


# ---- What the parts share ----

def behaves(**how):
    with open(MODE + ".new", "w") as f:
        json.dump(how, f)
    os.rename(MODE + ".new", MODE)


def says(first, *lines):
    behaves(say="\r\n".join([f"HTTP/1.1 {first}", *lines, "", ""]))


def has_a_page():
    """Elsewhere. Whoever follows it is seen: the hotel is there too."""
    says("302 Found", f"Location: http://{NOBODY}/login", "Content-Length: 0")


def catches(is_so):
    """Whether the hotel takes every address for its own. If not, what is sent
    to nobody's address goes nowhere, as on any network without such a page."""
    nw.must(*AIR, "ip", "route", "replace", *(["local", "default", "dev", "lo"] if is_so else ["blackhole", "default"]), "table", "main")


def seen():
    """Every request that the hotel has had."""
    if not os.path.exists(SEEN):
        return []
    with open(SEEN) as f:
        return [json.loads(line) for line in f]


def internet(s=None):
    """What the file says of it: the word, and when it was checked."""
    s = (nw.state() if s is None else s) or {}
    return s.get("internet"), s.get("internet_checked")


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
    has_a_page()
    nw.station(1, HOTEL, "open")
    nw.station(2, OTHER, "open")
    with open("/run/rouge-test-air/1") as f:
        card = f.read().split()[0]
    nw.must("systemd-run", "-q", "--collect", "--unit=rouge-test-hotel", *AIR, sys.executable, "-I", ME, "hotel", card)
    catches(True)
    got = nw.join("root", HOTEL)
    check("joined, and nobody has checked", nw.end(got) == "done" and internet(got["file"]) == ("unknown", None), got)
    time.sleep(20)
    check("for 20 s nobody asks for any page", not seen() and internet() == ("unknown", None), [seen(), internet()])
    # The one that comes to the screen last is there.
    at_the_screen("rouge-setup", "rouge-setup", 11)
    at_the_screen("rouge-greeter", "rouge-greeter", 10)
    for user, what in (("rouge-greeter", "the sign-in screen"), ("rouge-setup", "the setup's user behind it")):
        got = nw.ask(user, "CheckInternet")
        check(f"{what} is refused", nw.end(got) == "Refused not_allowed", got)
    got = nw.sh("systemd-run", "-q", "--wait", "--pipe", "--uid=rouge-example", "python3", "-I", nw.ME, "boxed", "CheckInternet")[1]
    check("another service is refused", got == "Refused not_allowed", got)
    check("and still nobody has asked", not seen() and internet() == ("unknown", None), [seen(), internet()])
    # Had anybody asked, the hotel would have seen it.
    got = nw.ask("root", "CheckInternet")
    check("root's call is a question, and the hotel sees it", word(got) == "sign_in" and len(seen()) == 1, [got, seen()])
    nw.front("rouge-setup")
    time.sleep(EVERY)
    got = nw.ask("rouge-setup", "CheckInternet")
    check("the setup's too, once it is at the screen", word(got) == "sign_in" and len(seen()) == 2, [got, seen()])
    for user in ("rouge-greeter", "rouge-setup"):
        nw.sh("systemctl", "stop", f"nw-{user}")


def page(check):
    nw.must("rouge-accounts", "create", "ann", "--size", "1G", env={**os.environ, "NEWPASSWORD": "nw-password"}, timeout=200)
    nw.must("rouge-accounts", "signin", "ann", env={**os.environ, "PASSWORD": "nw-password"}, timeout=200)
    nw.sign_in("ann")
    # Another join than the one that root had checked.
    nw.ask("ann", "Leave")
    joined = nw.join("ann", HOTEL)
    check("a new join: nobody has checked", nw.end(joined) == "done" and internet(joined["file"]) == ("unknown", None), joined)
    before, count = since_start(), len(seen())
    got = checked()
    now = internet(got["file"])
    check("the reply is sign_in", word(got) == "sign_in", got)
    check("the file says so by then, with the time", now[0] == "sign_in" and before - 1 <= now[1] <= since_start(), [now, before])
    time.sleep(1)
    one = seen()[count:]
    check("one question, to nobody's address, that says nothing of this computer, and nobody goes where the reply sends", one == [{"page": QUESTION, "at": NOBODY}], one)
    # Two at once, and one right after.
    more = [nw.POOL.submit(nw.ask, "ann", "CheckInternet") for _ in range(2)]
    more = [m.result() for m in more] + [nw.ask("ann", "CheckInternet")]
    check("within three seconds the answer is the known one, and nobody is asked", {word(m) for m in more} == {"sign_in"}
          and max(map(nw.took, more)) < 1 and len(seen()) == count + 1, [more, len(seen()) - count])
    # Signed in: the hotel lets everything through, and nobody answers there.
    catches(False)
    got = checked()
    after = internet(got["file"])
    check("after the sign-in it is unknown", word(got) == "unknown" and after[0] == "unknown" and after[1] > now[1], [got, now])
    catches(True)
    check("it is noticed again", word(checked()) == "sign_in" and internet()[0] == "sign_in", internet())
    other = nw.join("ann", OTHER)
    check("on another network nothing is known", nw.end(other) == "done" and internet(other["file"]) == ("unknown", None), other)
    back = nw.join("ann", HOTEL)
    check("nor on the first one, joined again", nw.end(back) == "done" and internet(back["file"]) == ("unknown", None), back)


def sleeps(check):
    """What was found is forgotten at a sleep because the login service says it,
    also when the network stays: NetworkManager stands still here, so that it
    can end nothing. The sleep itself is a stand-in."""
    check("on the hotel's network, and it is known", word(checked()) == "sign_in" and internet()[0] == "sign_in", internet())
    drop, slept = "/run/systemd/system/systemd-suspend.service.d", f"{nw.RUN}/slept"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/99-nw19.conf", "w") as f:
        f.write(f"[Service]\nExecStart=\nExecStart=/usr/bin/sleep 2\nExecStart=/usr/bin/touch {slept}\n")
    nw.must("systemctl", "daemon-reload")
    before = nw.state()
    nw.must("systemctl", "kill", "--kill-whom=main", "--signal=STOP", "NetworkManager.service")
    try:
        nw.must("systemctl", "suspend")
        # This is before the sleep: the stand-in has to stay until it is over.
        nw.until(lambda: internet() != internet(before), 15)
        now = nw.state()
    finally:
        nw.sh("systemctl", "kill", "--kill-whom=main", "--signal=CONT", "NetworkManager.service")
    check("about to sleep: unknown, and not checked, on the same network", internet(now) == ("unknown", None) and nw.on(now) == HOTEL, now)
    has_slept = nw.until(lambda: os.path.exists(slept), 40)
    if has_slept:
        os.unlink(f"{drop}/99-nw19.conf")
        nw.must("systemctl", "daemon-reload")
    # Awake: NetworkManager has heard of both by now, leaves, and joins again by
    # itself.
    time.sleep(5)
    nw.until(lambda: nw.on() == HOTEL, 40)
    check("awake: still unknown until somebody asks", has_slept and nw.on() == HOTEL and internet() == ("unknown", None), [has_slept, nw.state()])
    check("and then it is known again", word(checked()) == "sign_in" and internet()[0] == "sign_in", internet())


def gives(check, what, wanted, least=0):
    got = checked()
    check(f"{what}: {wanted}", word(got) == wanted and internet(got["file"])[0] == wanted and internet(got["file"])[1] and least <= nw.took(got) < LONGEST, got)


def words(check):
    for first, wanted in (("302 Found", "sign_in"), ("204 No Content", "unknown"), ("200 OK", "sign_in"), ("500 Internal Server Error", "unknown"),
                          ("511 Network Authentication Required", "sign_in")):
        says(first, "Content-Length: 0")
        gives(check, first, wanted)
    catches(False)
    gives(check, "nobody there", "unknown", least=4)
    catches(True)
    behaves(do="silent")
    time.sleep(EVERY)
    count = len(seen())
    slow = [nw.POOL.submit(nw.ask, who, "CheckInternet") for who in ("ann", "root")]
    # The hotel writes it down once it has read all of it.
    nw.until(lambda: len(seen()) > count, 5)
    other = nw.ask("ann", "SetWifi", on=True)
    is_waiting = not any(s.done() for s in slow)
    check("while it waits, another call is answered", nw.end(other) == "done" and nw.took(other) < 2 and is_waiting, [other, is_waiting])
    got = [s.result() for s in slow]
    check("silence: unknown, for both who asked, by one question", {word(g) for g in got} == {"unknown"} and max(map(nw.took, got)) < LONGEST
          and len(seen()) == count + 1, [got, len(seen()) - count])


def hostile(check):
    # So that "unknown" is a change each time.
    for what, how in (("a line without an end", {"do": "endless"}), ("a byte at a time", {"do": "slow"}),
                      ("a status that is no number", {"say": "HTTP/1.1 2xx OK\r\n\r\n"}), ("bytes that are no text", {"say": "\xff\xfe\0\x1b[2J\n\n"}),
                      ("another protocol", {"say": "SSH-2.0-hotel\r\n"}), ("half a line", {"say": "HTTP/1.1 200"})):
        has_a_page()
        gives(check, f"a page, before {what}", "sign_in")
        behaves(**how)
        gives(check, what, "unknown")
    log = nw.sh("journalctl", "-b", "-o", "cat", "--no-pager", "-u", "rouge-network", "-u", "rouge-online*")[1]
    check("nothing of it is in the log", not re.search(r"HTTP|SSH|2xx|hotel", log), re.findall(r".*(?:HTTP|SSH|2xx|hotel).*", log)[:5])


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
    count = len(seen())
    slow = nw.POOL.submit(nw.ask, "ann", "CheckInternet")
    nw.until(lambda: len(seen()) > count, 5)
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

    has_a_page()
    check("root hears its word", ask_it() == "sign_in\n")
    at = socket.create_server(("", 80))
    free = {place: tries(lambda a=a: web(a)) for place, a in PLACES.items()}
    check("without its walls, a program reaches all of them", set(free.values()) == {"yes"}, free)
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


def certificates():
    """A root of the test's and a stranger's, and what they have signed."""
    os.makedirs(TLS, exist_ok=True)
    nw.must("sh", "-ec", """
        key="-newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes"
        root() { openssl req -x509 $key -keyout $1.key -out $1.pem -subj "/CN=$1" -not_before 20200101000000Z -not_after 21200101000000Z; }
        leaf() { # name root to
            openssl req $key -keyout $1.key -out $1.csr -subj /CN=check.test
            echo subjectAltName=DNS:check.test > $1.ext
            openssl x509 -req -in $1.csr -CA $2.pem -CAkey $2.key -out $1.pem -not_before 20200101000000Z -not_after $3 -extfile $1.ext
        }
        root ours; root stranger
        leaf right ours 21200101000000Z; leaf past ours 20210101000000Z; leaf strange stranger 21200101000000Z
        """, cwd=TLS)


def names(*addresses, until="2119-12-31"):
    """The file that names our servers."""
    with open(f"{TLS}/ours.pem") as f:
        root = f.read()
    with open(NAMED, "w") as f:
        f.write("".join(["# The test's.\nname check.test\n", *(f"address {a}\n" for a in addresses), f"until {until}\n", root]))


def behaves_ours(**how):
    with open(OURS_MODE + ".new", "w") as f:
        json.dump(how, f)
    os.rename(OURS_MODE + ".new", OURS_MODE)


def server(check):
    """With servers of ours, which the test names in place of the image's file:
    the unit is the image's but for that name and their addresses."""
    certificates()
    with open("/run/rouge-test-air/1") as f:
        card = f.read().split()[0]
    behaves_ours()
    nw.must("systemd-run", "-q", "--collect", "--unit=rouge-test-ours", *AIR, sys.executable, "-I", ME, "ours", card)
    drop = "/run/systemd/system/rouge-online-ask@.service.d"
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/95-nw25.conf", "w") as f:
        f.write(f"[Service]\nIPAddressAllow={FIRST} {SECOND} {SIX}\nExecStart=\nExecStart=/usr/libexec/rouge-online/rouge-online {NAMED}\n")
    nw.must("systemctl", "daemon-reload")
    catches(True)
    if nw.on() != HOTEL:
        nw.join("ann", HOTEL)

    def gone(*addresses):
        for a in (FIRST, SECOND):
            nw.sh(*AIR, "ip", "route", "del", "blackhole", f"{a}/32")
        for a in addresses:
            nw.must(*AIR, "ip", "route", "add", "blackhole", f"{a}/32")

    def finds(what, wanted, opens=None, asked=None, least=0, most=LONGEST):
        time.sleep(EVERY)
        count = len(seen())
        got = nw.ask("ann", "CheckInternet")
        said = (word(got), got["file"].get("internet"), got["file"].get("sign_in_open"))
        time.sleep(0.3)
        who = [("https" if "https" in s else "plain", s["at"]) for s in seen()[count:]]
        print(f"server: {what}: {said[0]} after {nw.took(got):.2f} s, asked {who}", flush=True)
        is_so = said == (wanted, wanted, opens) and least <= nw.took(got) < most and (asked is None or who == asked)
        check(f"{what}: {wanted}", is_so, [got, who])

    names(FIRST, SECOND)
    has_a_page()
    count = len(seen())
    behaves_ours(certificate="right")
    finds("our server answers", "online", asked=[("https", FIRST)], most=2)
    mine = QUESTION.replace(NOBODY, "check.test")
    check("the request says nothing of this computer", [s.get("https") for s in seen()[count:]] == [mine], seen()[count:])

    behaves_ours(certificate="strange")
    finds("a stranger's certificate, and a page", "sign_in", f"http://{FIRST}/", [("plain", FIRST)], most=2)
    check("the plain request too", seen()[-1].get("page") == mine, seen()[-1])
    says("204 No Content")
    finds("a stranger's certificate, and the plain answer", "unknown", asked=[("plain", FIRST), ("plain", SECOND)], most=2)
    behaves_ours(certificate="past")
    finds("only the date is wrong, and the plain answer", "online", asked=[("https", FIRST), ("plain", FIRST)], most=2)
    has_a_page()
    finds("only the date is wrong, and a page", "sign_in", f"http://{FIRST}/", most=2)

    # A network with a page that drops HTTPS without a word, and a slow line.
    behaves_ours(drops=True)
    finds("HTTPS dropped, and a page", "sign_in", f"http://{FIRST}/", [("plain", FIRST)], least=0.6, most=2)
    says("204 No Content")
    finds("HTTPS dropped, and the plain answer", "unknown", least=4)
    has_a_page()
    behaves_ours(certificate="right", late=1.8)
    finds("HTTPS late, and a page meanwhile", "online", least=1.7, most=3.5)
    behaves_ours()
    finds("HTTPS taken and never answered, and a page", "sign_in", f"http://{FIRST}/", least=2.8, most=4.5)

    behaves_ours(certificate="right")
    gone(FIRST)
    finds("the first is silent, the second answers", "online", asked=[("https", SECOND)], least=1.8, most=4)
    behaves_ours()
    finds("the first is silent, a page at the second, and HTTPS taken there", "sign_in", f"http://{SECOND}/", [("plain", SECOND)], least=4)
    gone(FIRST, SECOND)
    finds("both silent", "no_internet", least=4)
    names(FIRST)
    finds("the only one silent", "no_internet", least=4)
    names(FIRST, SIX)
    finds("one silent, and no way to the other", "no_internet", least=4)

    gone()
    names(FIRST, SECOND, until="2026-01-31")
    finds("after the file's last day, nobody's address alone", "sign_in", asked=[("plain", NOBODY)], most=2)
    os.unlink(NAMED)
    finds("without the file too", "sign_in", asked=[("plain", NOBODY)], most=2)
    log = nw.sh("journalctl", "-b", "-o", "cat", "--no-pager", "-u", "rouge-online*")[1]
    check("no question was refused by its walls", not re.search(r"not whole|panicked|not permitted|oom", log, re.I), log[-600:])
    os.unlink(f"{drop}/95-nw25.conf")
    nw.must("systemctl", "daemon-reload")


def load(name):
    spec = importlib.util.spec_from_file_location("nw", os.path.join(HERE, name))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    if sys.argv[1] == "hotel":
        hotel(sys.argv[2])
    elif sys.argv[1] == "ours":
        ours(sys.argv[2])
    elif sys.argv[1] == "instead":
        instead()
    else:
        nw = load("network-service-guest.py")
        nw.PARTS = {"unasked": unasked, "page": page, "sleeps": sleeps, "words": words, "hostile": hostile, "walls": walls, "server": server}
        nw.main(sys.argv[1:])
