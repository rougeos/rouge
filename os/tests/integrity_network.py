"""integrity_network.py: the network. Part of integrity.py, which lists its files."""
import json
import os
import tempfile
import time

from integrity_lib import *  # noqa: E402,F401,F403


# --- Networks: a cable by itself, and Wi-Fi that belongs to the computer (T897) ---

NET_KEPT = "/var/lib/rouge/area/shared/networkmanager"
NET_NAME, NET_WORD = "rouge-test-wifi", "correct horse battery staple"
# Two virtual radios of the kernel's (mac80211_hwsim), which hear each other:
# the second is a base station with a password (wpa_supplicant's own access
# point mode, a process of the test's), the first is the computer's.
# NetworkManager is told to leave the second alone before it exists: told
# after, it takes the radio down when it lets go, sometimes once the base
# station is up (run 51482816710).
NET_RADIOS = (
    "mkdir -p /run/NetworkManager/conf.d; printf '[keyfile]\\nunmanaged-devices=interface-name:wlan1\\n' "
    "> /run/NetworkManager/conf.d/99-rouge-test-ap.conf; nmcli general reload conf; "
    "modprobe mac80211_hwsim radios=2; for i in $(seq 40); do r=$(ls -d /sys/class/net/*/phy80211 2>/dev/null | cut -d/ -f5 | sort | tr '\\n' ' '); "
    "[ $(echo $r | wc -w) = 2 ] && break; sleep 0.25; done; set -- $r; echo \"radios $r\"; "
    "for i in $(seq 40); do s=$(nmcli -g GENERAL.STATE device show $2 2>/dev/null) && break; sleep 0.25; done; echo \"left alone $2 $s\"; "
    f"printf 'ctrl_interface=/run/rouge-test-ap\\nnetwork={{{{\\nssid=\"{NET_NAME}\"\\nmode=2\\nfrequency=2412\\nkey_mgmt=WPA-PSK\\nproto=RSN\\n"
    f"pairwise=CCMP\\npsk=\"{NET_WORD}\"\\n}}}}\\n' > /run/rouge-test-ap.conf; "
    "systemd-run --quiet --collect --unit=rouge-test-ap wpa_supplicant -i $2 -D nl80211 -c /run/rouge-test-ap.conf; "
    "for i in $(seq 40); do wpa_cli -p /run/rouge-test-ap -i $2 status 2>/dev/null | grep -q '^wpa_state=COMPLETED' && break; sleep 0.25; done; "
    "echo \"station $(wpa_cli -p /run/rouge-test-ap -i $2 status 2>&1 | grep -E '^(wpa_state|mode)=' | tr '\\n' ' ')\"").replace("{{", "{").replace("}}", "}")
NET_JOIN = (
    "set -- $(ls -d /sys/class/net/*/phy80211 | cut -d/ -f5 | sort); "
    f"nmcli connection add type wifi con-name {NET_NAME} ifname $1 ssid {NET_NAME} wifi-sec.key-mgmt wpa-psk "
    f"wifi-sec.psk '{NET_WORD}' ipv4.method manual ipv4.addresses 10.77.0.2/24 ipv6.method disabled 2>&1; "
    f"nmcli -w 60 connection up {NET_NAME} 2>&1; echo \"join rc=$?\"")
NET_STATE = "; ".join([
    "set -- $(ls -d /sys/class/net/*/phy80211 2>/dev/null | cut -d/ -f5 | sort)",
    'echo "area $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)"',
    'echo "service $(systemctl show -P ActiveState NetworkManager.service) $(systemctl show -P Result NetworkManager.service)"',
    # Without the radios (the first start) neither is asked: wpa_cli with no
    # interface waits for commands.
    'echo "wifi $([ -z "$1" ] || nmcli -g GENERAL.STATE,GENERAL.CONNECTION device show $1 2>&1 | tr "\\n" " ")"',
    'echo "heard $([ -z "$2" ] || wpa_cli -p /run/rouge-test-ap -i $2 all_sta 2>/dev/null | grep -c "^$(cat /sys/class/net/$1/address)$")"',
    'echo "address $(cat /sys/class/net/$1/address 2>/dev/null)"',
    f'echo "folder $(stat -c %a:%U {NET_KEPT} 2>&1) $(findmnt -nro FSTYPE -T {NET_KEPT} 2>&1)"',
    f'echo "saved $(cd {NET_KEPT} && stat -c %a:%U:%n * 2>/dev/null | tr "\\n" " ")"',
    f'echo "elsewhere $(ls -A /etc/NetworkManager/system-connections 2>/dev/null | tr "\\n" " ")"',
    'echo "people $(loginctl list-users --no-legend | awk "{print \\$2}" | tr "\\n" " ")"'])
# The cable (every test machine has one, with QEMU's own DHCP server): an
# address, a way out and a name server, with nothing saved.
NET_CABLE = "; ".join([
    "for i in $(seq 120); do ip -4 route show default | grep -q . && break; sleep 0.5; done",
    'echo "cable-address $(ip -4 -o addr show scope global | awk "\\$4 ~ /^10\\.0\\.2\\./ {print \\$2, \\$4}")"',
    'echo "cable-way-out $(ip -4 route show default | head -1)"',
    'echo "cable-names $(resolvectl dns --no-pager 2>/dev/null | grep -c "10\\.0\\.2\\.3")"',
    'echo "cable-up-at $(systemctl show -P ActiveEnterTimestampMonotonic network.target) of $(systemctl show -P FinishTimestampMonotonic)"'])
# The time client tries when the computer goes online (files/network/
# 50-rouge-clock): it was started again after NetworkManager's start, or had
# set the clock before that was needed.
NET_CLOCK = "; ".join([
    "n=$(systemctl show -P ActiveEnterTimestampMonotonic NetworkManager.service)",
    "for i in $(seq 40); do t=$(systemctl show -P ActiveEnterTimestampMonotonic systemd-timesyncd.service); "
    "{ [ -e /run/systemd/timesync/synchronized ] || [ \"$t\" -gt \"$n\" ]; } && break; sleep 0.5; done",
    'echo "clock-client $(systemctl show -P ActiveState systemd-timesyncd.service)"',
    'echo "clock-try $([ "$t" -gt "$n" ] && echo online || echo start-only)"',
    'echo "clock-set $([ -e /run/systemd/timesync/synchronized ] && echo yes || echo no)"'])


def cable_ok(f):
    return (" 10.0.2." in " " + f.get("cable-address", "") and "via 10.0.2.2" in f.get("cable-way-out", "")
            and f.get("cable-names", "0") != "0")


def t_network():
    """NW1, NW2, NW3: a cable works by itself from the first start, a Wi-Fi
    network joined once is joined again after a restart with nobody signed
    in, and the cable works with a machine area that does not open (T897)."""
    title = "A cable works by itself, from a new disk's first start"
    crit = ("The first start of a new disk, with nothing saved and nobody signed in: the wired card has an address, a way "
            "out and a name server from DHCP, and NetworkManager runs. The time client tries when the computer goes online")
    title2 = "A Wi-Fi network joined once is joined again after a restart, with nobody signed in"
    crit2 = ("Two virtual radios, one of them a base station with a password: the computer joins it, both sides say so, and "
             f"the network is one file in the machine area ({NET_KEPT}, folder and file root's alone) and nowhere in /etc. "
             "After a restart, with no account signed in but the console's root, the computer joins it by itself")
    title3 = "A cable works with a machine area that does not open"
    crit3 = ("The same disk started with another TPM: the area is closed, NetworkManager runs with its folder in memory, the "
             "saved network is not known, and the cable works as in NW1")

    def joined(x):
        return (x.get("wifi", "").startswith("100 (") and x.get("wifi", "").split()[-1:] == [NET_NAME] and x.get("heard") == "1"
                and x.get("folder") == "700:root btrfs" and x.get("saved", "").split() == [f"600:root:{NET_NAME}.nmconnection"]
                and x.get("elsewhere") == "")

    d = overlay("NW1")
    with vm(d, "NW1") as v:
        v.login(300)
        _, cable = v.run(NET_CABLE, timeout=120)
        _, first = v.run(NET_STATE)
        _, clock = v.run(NET_CLOCK, timeout=60)
        _, radios = v.run(NET_RADIOS, timeout=90)
        _, join = v.run(NET_JOIN, timeout=120)
        _, one = v.run(NET_STATE)
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        again, radios2, two, cable2 = relogin(v, mark), "", "", ""
        if again:
            _, cable2 = v.run(NET_CABLE, timeout=120)
            _, radios2 = v.run(NET_RADIOS, timeout=90)
            v.run(f"for i in $(seq 90); do nmcli -g GENERAL.STATE,GENERAL.CONNECTION device | grep -q . ; "
                  f"nmcli -t -f NAME,STATE connection show --active | grep -qx '{NET_NAME}:activated' && break; sleep 1; done", timeout=150)
            _, two = v.run(NET_STATE)
            if not joined(esp_fields(two)):
                two += "\n[the service's journal]\n" + v.run("journalctl -b -u NetworkManager -u rouge-test-ap -o short-monotonic --no-pager | grep -E 'wlan|ap\\[' | tail -40")[1]
            v.poweroff()
    z, f, g = esp_fields(first), esp_fields(one), esp_fields(two)
    c = esp_fields(clock)
    record("NW1", title, crit, cable_ok(esp_fields(cable)) and z.get("service") == "active success" and z.get("saved") == ""
           and c.get("clock-client") == "active" and (c.get("clock-try") == "online" or c.get("clock-set") == "yes"),
           f"{cable}\n{first}\n{clock}")
    record("NW2", title2, crit2,
           again and "join rc=0" in join and joined(f) and joined(g) and g.get("people", "").split() == ["root"]
           and cable_ok(esp_fields(cable2)),
           f"{radios}\n{join}\n[joined]\n{one}\n[after the restart{'' if again else ': NO LOGIN'}]\n{radios2}\n{two or tail(v)}\n{cable2}")
    with vm(d, "NW3") as v:
        v.login(300)
        _, cable = v.run(NET_CABLE, timeout=120)
        _, st = v.run(NET_STATE)
        v.poweroff()
    c = esp_fields(st)
    record("NW3", title3, crit3,
           c.get("area") == "closed" and c.get("service") == "active success" and c.get("folder") == "700:root tmpfs"
           and c.get("saved") == "" and cable_ok(esp_fields(cable)), f"{cable}\n{st}")


def t_network_answers():
    """NW0: what the network service's words for a failed join are written
    from (T898): what NetworkManager and the Wi-Fi program say of each kind
    of join, of leaving, and of the way back to the old network. It judges
    nothing but that every case came to its end."""
    here = os.path.dirname(os.path.abspath(__file__))
    out, rcs = [], []
    with vm(overlay("NW0"), "NW0") as v:
        v.login(300)
        for f in ("network-radios.py", "network-answers-guest.py"):
            push_file(v, os.path.join(here, f), f"/run/{f}")
        for case in ("passwords", "others", "refusing", "changed", "stronger", "leaving", "back", "looking"):
            rc, o = v.run(f"python3 -I /run/network-answers-guest.py {case} 2>&1", timeout=900)
            rcs.append(rc)
            out.append(f"[{case}: {rc}]\n{o}")
        _, o = v.run("journalctl -b -u wpa_supplicant -o short-monotonic --no-pager | "
                     "grep -vE 'SCAN|BSS-|REGDOM' | cut -c1-200 | tail -150")
        out.append(f"[the Wi-Fi program's log]\n{o}")
        v.poweroff()
    record("NW0", "What is said when a Wi-Fi network is joined, left, or cannot be joined",
           "Recorded: every message of a wrong password (WPA2, WPA3, both), a password that changed, no address, nobody "
           "there, leaving, and the way back; every case comes to its end", "recorded" if not any(rcs) else False, "\n".join(out))


def network_parts(v, *parts, guest="network-service-guest.py", more=()):
    """Runs parts of network-service-guest.py, or of another GUEST built on it
    that needs MORE files, in the machine: what each found, by its name, and
    everything they said."""
    here = os.path.dirname(os.path.abspath(__file__))
    for f in dict.fromkeys(("network-radios.py", "network-service-guest.py", guest, *more)):
        push_file(v, os.path.join(here, f), f"/run/{f}")
    checks, said = {}, []
    for part in parts:
        _, out = v.run(f"python3 -I /run/{guest} {part} 2>&1", timeout=1200)
        said.append(out)
        try:
            checks.update(json.loads(out.strip().splitlines()[-1])["checks"])
        except (ValueError, IndexError, KeyError, TypeError):
            checks[part] = {"an answer from the guest": False}
    _, log = v.run("journalctl -b -u rouge-network -u 'rouge-online*' -o short-monotonic --no-pager | cut -c1-200 | tail -60")
    return checks, "\n".join(said) + f"\n[the service's log]\n{log}"


def network_record(tid, title, crit, checks, said, *parts):
    """One result out of several parts, each of which has to have checks."""
    of = [checks.get(p, {}) for p in parts]
    wrong = [what for c in of for what, ok in c.items() if not ok]
    record(tid, title, crit, all(of) and not wrong, f"wrong: {wrong}\n{sum(map(len, of))} checks\n{said}")


def t_network_service():
    """NW4 to NW7: rouge-network says how the networks are, joins and leaves
    them for the person at the screen alone, and gives no password away
    (T898, os/tests/network-service-guest.py)."""
    qsock = os.path.join(tempfile.mkdtemp(prefix="nw4-"), "qmp.sock")
    cable = {}
    with vm(overlay("NW4"), "NW4", extra_args=["-qmp", f"unix:{qsock},server=on,wait=off"]) as v:
        v.login(300)
        checks, said = network_parts(v, "prepare", "file")

        def cable_says(word):
            return v.run(f"for i in $(seq 100); do grep -q '\"cable\":\"{word}\"' /run/rouge/network/state.json && echo yes && break; sleep 0.1; done")[1].strip() == "yes"
        _, card = v.run("ls -d /sys/class/net/*/device | cut -d/ -f5 | grep -v '^wl' | head -1")
        for up, word in ((False, "unplugged"), (True, "joined")):
            network_link(qsock, up)
            cable[f"the cable is {'put back' if up else 'pulled'}: {word}"] = cable_says(word)
        checks["cable"] = cable
        more, rest = network_parts(v, "ends", "who", "secrets")
        checks.update(more)
        v.poweroff()
    network_record("NW4", "The file says how the networks are, and is right by the time a call is answered",
                   "The file is there from the start, first with a cable and no radio. It then says on, off, joining and joined, each right "
                   "after the reply of the call that did it; a cable that is pulled and put back shows. systemd reads the interface's file, "
                   "and the service has its 42 threads", checks, f"{said}\n[the cable, {card.strip()}] {cable}", "prepare", "file", "cable")
    network_record("NW5", "Each way that a join ends is said by its name, and a join that failed leaves nothing",
                   "With one network saved and joined: a wrong password at another (WPA2, WPA3, both), one that lets nobody in, one that gives no "
                   "address, one that is not there (the computer never leaves its own for it), another join, Wi-Fi turned off. After each the saved "
                   "networks are what they were and the old one is back. A password that changed at the router is noticed, and the new one takes its "
                   "place under the same identifier", checks, rest, "ends")
    network_record("NW6", "Only the person at the screen changes the networks",
                   "The second person joins what the first one saved. Every call is refused, and changes nothing, from the person signed in behind, a "
                   "sandboxed app, another service's user and an account that is not signed in; root may", checks, rest, "who")
    network_record("NW7", "Nobody is given a password",
                   "After a join, the password is in no reply, not in the log, in no file that a person can read, for root only in NetworkManager's "
                   "own, and not in the service's memory. The service's own user is refused it by NetworkManager, and every call that it does not "
                   "need. A person cannot listen to the bus", checks, rest, "secrets")


def network_link(qsock, up):
    """Pulls the machine's cable, or puts it back."""
    import socket
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(qsock)
        f = s.makefile("rw")
        f.readline()
        for execute, arguments in (("qmp_capabilities", {}), ("set_link", {"name": "n0", "up": up})):
            f.write(json.dumps({"execute": execute, "arguments": arguments}) + "\n")
            f.flush()
            while not {"return", "error"} & (answer := json.loads(f.readline())).keys():
                pass
            if "error" in answer:
                raise RuntimeError(f"{execute}: {answer['error']}")


def t_network_online():
    """NW19 to NW23, NW25: whether a network wants a sign-in page (T751): the
    word, when it is asked, hostile replies, the walls around the one that asks,
    and what a server of ours adds (os/tests/network-online-guest.py)."""
    qsock = os.path.join(tempfile.mkdtemp(prefix="nw19-"), "qmp.sock")
    with vm(overlay("NW19"), "NW19", extra_args=["-qmp", f"unix:{qsock},server=on,wait=off"]) as v:
        v.login(300)
        # The question goes out by the network that the computer uses: with a
        # cable that is the cable, and no test asks anybody but its own.
        network_link(qsock, False)
        checks, said = network_parts(v, "unasked", "page", "sleeps", "words", "hostile", "walls", "server", guest="network-online-guest.py",
                                     more=("unit-locks-guest.py",))
        v.poweroff()
    network_record("NW19", "A network that wants a sign-in page is noticed",
                   "On a network of the test's that catches every web request and sends it to its own page, CheckInternet replies `sign_in`, and "
                   "the file says so with the time. The network is asked for one page, at an address that is nobody's, by a request that says "
                   "nothing of this computer, and nobody goes where the reply sends. After the sign-in the file says `unknown`. Two calls within three "
                   "seconds are one question. With another join the answer is forgotten, and at a sleep too (a stand-in for the sleep itself), also "
                   "where the network stays", checks, said, "page", "sleeps")
    network_record("NW20", "Each kind of reply gives its word, in time",
                   "302, 200, 511, 204, 500, silence, and nobody there: `sign_in` or `unknown`, each within 7 s. While a "
                   "check waits, another call is answered within 2 s, and the calls that come meanwhile share the one question", checks, said, "words")
    network_record("NW21", "Nobody asks a network by itself, nor for the sign-in screen; the setup of a new computer may",
                   "For 20 s after a join, with nobody signed in, no program of the computer asks the network for a page. With the sign-in screen's "
                   "user at the screen CheckInternet is refused to it and to the setup's user, and it is refused to another service's; nothing is "
                   "asked. With the setup at the screen its call is one question, and the hotel sees it", checks, said, "unasked")
    network_record("NW22", "A hostile reply is given up in time",
                   "A line without an end, a byte at a time, half a line, a status that is no number, another protocol, and bytes that are no "
                   "text: each check ends within 7 s with `unknown`, and nothing of the reply is in the log", checks, said, "hostile")
    network_record("NW23", "The one that asks can reach one address and nothing else, and rouge-network has no network",
                   "While a check waits, G22's comparison finds the locks of its unit on it. A program in its place, under the same unit, reaches "
                   "192.0.2.1 and not the network around it, this computer or the bus, starts no sixth process, and writes nowhere. Only rouge-network may "
                   "ask it. rouge-network has the loopback alone", checks, said, "walls")
    network_record("NW25", "With a server of ours the computer knows whether the internet is there",
                   "With servers of the test's that a file names, under the image's own unit: `online` only for the right certificate, or for one "
                   "wrong by its date alone with the right plain answer. A page in its place is `sign_in`, with the server's address to open: "
                   "within 2 s where HTTPS is dropped without a word, and never while an HTTPS connection may still answer (3 s). Both servers "
                   "silent is `no_internet`; one alone, or one with no way to the other, is `unknown`. After the file's last day, and without the "
                   "file, only nobody's address is asked", checks, said, "server")


def t_network_life():
    """NW8, NW9: rouge-network through restarts of either service, a sleep and
    a sign-out, and with networks whose names are special (T898)."""
    with vm(overlay("NW8"), "NW8") as v:
        v.login(300)
        checks, said = network_parts(v, "prepare", "restarts", "names")
        v.poweroff()
    network_record("NW8", "Whatever is stopped or killed, the networks are in order afterwards",
                   "The service is aborted, stopped, and killed at several moments of a join; NetworkManager is restarted in a join and stopped; the "
                   "computer sleeps in a join (a stand-in for the sleep itself); the person who joined signs out. Each time the computer is on a "
                   "saved network afterwards and nothing is left that was only tried. The file's folder keeps its place, owner and mode, and no "
                   "old file is left while the service is away. After Leave the computer stays off. Of two passwords that a kill left for one network, the "
                   "newer stays", checks, said, "prepare", "restarts")
    network_record("NW9", "Networks with special names are listed and joined",
                   "A name that is not text, a hidden one (also when it is saved), one name with two securities, and an open network that encrypts", checks, said, "names")


def t_network_helper():
    """NW24: the Wi-Fi helper under its own user (T2201)."""
    with vm(overlay("NW24"), "NW24") as v:
        v.login(300)
        checks, said = network_parts(v, "no-radio", "prepare", "helper")
        # A sleep asked of the login service, which NetworkManager listens to,
        # and ended by a key on the serial port (SR1 says why).
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup; systemd-run -q --on-active=3 systemctl suspend")
        time.sleep(25)
        v.send("\n")
        time.sleep(5)
        more, rest = network_parts(v, "slept")
        checks.update(more)
        _, log = v.run("journalctl -b -u wpa_supplicant -o short-monotonic --no-pager | cut -c1-200 | tail -80")
        # A radio that came later was once not found, and nothing said why
        # (run 52188814174). It is among the first lines.
        _, manager = v.run("journalctl -b -u NetworkManager -o short-monotonic --no-pager | cut -c1-200 | head -120")
        v.poweroff()
    network_record("NW24", "The Wi-Fi helper works under its own user",
                   "The program that does the handshake (wpa_supplicant) is one process under the user rouge-wifi, with two rights and no more. The "
                   "computer is on its network again by itself after that program was started again, killed, or stopped and started by NetworkManager, "
                   "after NetworkManager alone was, after the radio was off and on, and after a real sleep; and on it with a radio that came after both. "
                   "Without its user the program's unit fails, and the cable stays as it is. Nothing that the program tried was refused, by its own log",
                   checks, f"{said}\n[after a sleep]\n{rest}\n[the helper's log]\n{log}\n[NetworkManager's log, its start]\n{manager}",
                   "no-radio", "prepare", "helper", "slept")


def t_network_rules():
    """NW26: whose the saved networks and the switch are, and which address a
    network sees (T2344)."""
    t0 = time.time()
    with vm(overlay("NW26"), "NW26") as v:
        v.login(300)
        checks, first = network_parts(v, "prepare", "rules", "choices")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        second = f"no login after the restart\n{tail(v)}"
        if relogin(v, mark):
            more, second = network_parts(v, "after-rules")
            checks.update(more)
            v.poweroff()
    network_record("NW26", "A network is forgotten by whoever saved it, each person finds Wi-Fi as they left it, and each network sees an address of its own",
                   "Of three people, none an administrator, each forgets the networks they saved first and is refused the others', also after joining "
                   "them; an administrator forgets any. Once the account of whoever saved one is gone, nobody knows whose it is. A change of a saved "
                   "network leaves its password and its address. Two networks see two addresses, neither the card's own, and after a restart the same. "
                   "Wi-Fi that one person turned off is on for the other and off again for the first, over a sign-out and a restart. While it is off "
                   "the radio is never up: when the service is killed, when NetworkManager starts anew, and at a start with a saved network near",
                   checks, f"NW26 took {time.time() - t0:.0f} s\n{first}\n[after the restart]\n{second}", "prepare", "rules", "choices", "after-rules")


def cable_parts(v, *parts):
    return network_parts(v, *parts, guest="network-cable-guest.py", more=("network-cables.py",))


def t_cable():
    """NC1, NC5 to NC10: a cable under systemd-networkd with the image's files.
    The image does not start networkd yet: the test does (T2345,
    os/tests/network-cable-guest.py). The numbers are those of
    specs/42-networks.md, section 6."""
    with vm(overlay("NC1"), "NC1") as v:
        v.login(300)
        checks, said = cable_parts(v, "files", "taken", "renewal", "families", "changes", "names", "two")
        v.poweroff()
    network_record("NC1", "networkd's files for a cable", "networkd is not started by the image. Started by the test, it joins a cable. No address is made of the card's own, "
                   "and the same network gives the same ones again. Root alone can ask it or change it, over the bus and its sockets. Started again or killed, it is back "
                   "within 3 s and has left what others made", checks, said, "files")
    network_record("NC5", "An address that another device has is not used", "It is declined, and another one is used within 30 s", checks, said, "taken")
    network_record("NC6", "An address server that goes away or says no at the renewal", "Silent: the address is kept until its time is up, and not longer. A no: another address before that",
                   checks, said, "renewal")
    network_record("NC7", "One kind of address alone, both, a translator, and IPv6 that leads nowhere", "A page within 15 s, and pages open within 5 s where they can",
                   checks, said, "families")
    network_record("NC8", "A router that changes", "The preferred of three routers carries the traffic, and the next one when it leaves. Another range is used within 10 s, and no IPv4 address "
                   "of the old one is left", checks, said, "changes")
    network_record("NC9", "Name servers that are slow, not there, or cut their answers short", "Each name is found: the first within 6 s, the next within 1 s, or 3 s where each "
                   "answer takes 2", checks, said, "names")
    network_record("NC10", "Two cables", "The first carries the traffic. One pulled, put back or taken out: a page at every moment, never 3 s without. What carries a cable's address "
                   "goes out by that cable", checks, said, "two")


def t_cable_slow():
    """NC2: the same with a switch and a server that are slow."""
    with vm(overlay("NC2"), "NC2") as v:
        v.login(300)
        checks, said = cable_parts(v, "late", "slow")
        v.poweroff()
    network_record("NC2", "A switch that opens its port after 30 s, and a server that answers after 40 s and after 3 min", "Joined within 6 s of the port's opening, three of "
                   "three; within 10 s of the server's 40 s, and within 70 s of its 3 min. No address is made up before", checks, said, "late", "slow")


def t_network_word():
    """NC14, NC15: the word that says who holds the cable, its changes, its way
    back, and restarts and power cuts around them (T2345, C14 and C15;
    os/tests/network-word-guest.py). Two cards of the computer's and two of a
    stand-in router's, each pair on a hub of the machine's own."""
    qsock = os.path.join(tempfile.mkdtemp(prefix="nc14-"), "qmp.sock")
    args = ["-qmp", f"unix:{qsock},server=on,wait=off"]
    for n in (1, 2):
        for end, last in (("a", f"0{n}"), ("r", f"1{n}")):
            args += ["-netdev", f"hubport,id=hub{end}{n},hubid={n}", "-device", f"virtio-net-pci,netdev=hub{end}{n},mac=52:54:00:c0:00:{last},romfile="]
    here = os.path.dirname(os.path.abspath(__file__))
    checks, said = {}, []
    with vm(overlay("NC14"), "NC14", extra_args=args) as v:
        def part(*what):
            for f in ("network-cables.py", "network-word-guest.py"):
                push_file(v, os.path.join(here, f), f"/run/{f}")
            _, out = v.run(f"python3 -I /run/network-word-guest.py {' '.join(what)} 2>&1", timeout=900)
            said.append(out)
            try:
                checks.update(json.loads(out.strip().splitlines()[-1])["checks"])
            except (ValueError, IndexError, KeyError, TypeError):
                checks[f"{what[0]}: an answer from the guest"] = False

        def start_again(offline=False):
            # The console's text still holds the last start's login: wait for
            # one that comes after this.
            mark = v.mark()
            v.start()
            if offline:
                # The machine's own card too: no network at this start.
                for _ in range(100):
                    if os.path.exists(qsock):
                        break
                    time.sleep(0.1)
                network_link(qsock, False)
            if not relogin(v, mark):
                raise RuntimeError("no login after a restart")

        v.login(300)
        part("one")
        part("faults")
        part("keep")
        v.poweroff()
        start_again()
        part("after-keep")
        part("trial")
        v.power_cut()
        start_again(offline=True)
        part("after-trial")
        # A power cut while the change is made: at once, and a little later.
        for delay, change in ((0.0, "cable"), (0.3, "cable"), (1.0, "cable"), (0.3, "cable --until-confirmed"), (1.0, "cable --until-confirmed")):
            part("cut", change)
            time.sleep(delay)
            v.power_cut()
            start_again()
            part("after-cut", change)
        v.poweroff()
    of = lambda is_c15: {w: ok for w, ok in checks.items() if w.startswith("C15") == is_c15}
    text = "\n".join(said)
    for tid, title, crit, found in (
            ("NC14", "The word that says who holds the cable: changed, damaged, not confirmed, and cut off by a restart or a power cut",
             "One manager holds each card at every moment, and the computer is back on its network each time. The word is `present` on a new "
             "computer. An unconfirmed change goes back after its time, and at the next start, with or without a network", of(False)),
            ("NC15", "The word `cable` comes while the computer runs, and goes again",
             "Within 5 s of its coming both sockets listen and the cables are watched; within 5 s of its going they are closed and the watch has ended", of(True))):
        wrong = [w for w, ok in found.items() if not ok]
        record(tid, title, crit, bool(found) and not wrong, f"wrong: {wrong}\n{len(found)} checks\n{text if tid == 'NC14' else found}")


def t_cable_away():
    """NC12: the service's half with its units, on a cable whose router is away
    for 3 minutes (T2345)."""
    with vm(overlay("NC12"), "NC12") as v:
        v.login(300)
        checks, said = cable_parts(v, "away")
        v.poweroff()
    network_record("NC12", "A router that is away for 3 minutes, beside a second computer", "The card keeps its address and the second computer is reached without a gap; pages open "
                   "again when the router is back. The word that gives networkd the cables starts and stops the watch while the computer runs", checks, said, "away")


def t_cable_late(tid):
    """C1A to C1D: five of the 20 late ports that C1 asks for before the cable
    is the default. Run only by name, the four side by side."""
    with vm(overlay(tid), tid) as v:
        v.login(300)
        checks, said = cable_parts(v, "late-of-five")
        v.poweroff()
    network_record(tid, "A switch that opens its port after 30 s: five of C1's 20", "Joined within 6 s of the port's opening, five of five", checks, said, "late")


def t_cable_odd():
    """NC4, NC11: the same with odd and damaged answers, and with networkd
    killed under load."""
    with vm(overlay("NC4"), "NC4") as v:
        v.login(300)
        checks, said = cable_parts(v, "odd", "unsaid", "others")
        _, pref = v.run("c=/usr/lib/modules/$(uname -r)/config; [ -s $c ] && { grep -qx CONFIG_IPV6_ROUTER_PREF=y $c && echo yes || echo no; }")
        v.poweroff()
    network_record("NC4", "Odd and damaged answers of an address server", "Each odd answer: joined, or no address. 10,000 damaged ones: joined afterwards, and no service "
                   "started again", checks, said, "odd")
    # Judged where the running kernel has IPV6_ROUTER_PREF (T1917), recorded on
    # an older one, which leaves IPv6 on the other cable. Settings that could
    # not be read are a failure.
    known, pref = checks.get("unsaid", {}), pref.strip()
    if pref == "no":
        result = "recorded" if len(known) == 2 else False
    else:
        result = pref == "yes" and len(known) == 2 and all(known.values())
    record("NC10b", "A cable that is put back, where the router does not say its card's address",
           "First again within 15 s, over IPv4 and IPv6. Not judged on a kernel without IPV6_ROUTER_PREF", result,
           f"IPV6_ROUTER_PREF: {pref or 'not read'}\n" + ("\n".join(f"{what}: {'yes' if ok else 'no'}" for what, ok in known.items()) or said))
    network_record("NC11", "networkd killed under load", "Killed 20 times beside 10,000 routes of others: two downloads go on, and nothing of the others' is touched",
                   checks, said, "others")


def t_network_quiet():
    """NW10, NW13, NW14, NW16, NW17: rouge-network looks around for an open
    list alone, works without the machine area, cannot be kept from the person
    by others, has room for the networks it promises, and the apps' service
    reads its file (T898)."""
    d = overlay("NW10")
    with vm(d, "NW10") as v:
        v.login(300)
        checks, said = network_parts(v, "prepare", "looks", "flood", "room", "costs")
        v.poweroff()
    # Another TPM: the machine area does not open.
    with vm(d, "NW13") as v:
        v.login(300)
        one, first = network_parts(v, "closed")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        two, second = {}, f"no login after the restart\n{tail(v)}"
        if relogin(v, mark):
            two, second = network_parts(v, "after-closed")
            v.poweroff()
        checks.update(one | two)
    network_record("NW10", "Nothing looks around for a list that nobody has open",
                   "On a network, with no list open, no look around ends within 40 s; with one open, at least two do; 12 s after it is closed, none for 30 s. "
                   "An open list ends when somebody else comes to the screen. The name of a network that was only near is not in the log",
                   checks, said, "prepare", "looks")
    network_record("NW13", "Without the machine area a network is joined and not kept",
                   "The disk of NW10 started with another TPM: root joins a network, and the file says that it is not kept. After a restart it is not known",
                   checks, f"{first}\n[after the restart]\n{second}", "closed", "after-closed")
    network_record("NW14", "Others cannot keep the person at the screen or root out",
                   "While a person who is not at the screen holds 40 silent connections and calls from 16 threads, and another account opens "
                   "connections all the time, each call of the person at the screen and of root is answered within 2 s. The person's own silent "
                   "connections do not keep root out", checks, said, "flood")
    network_record("NW16", "Apps are not updated over a connection that costs",
                   "The apps' service of a signed-in person, in the image's unit with all its locks, makes no round of updates while the file says "
                   "that the connection costs, and makes one when it says that it does not", checks, said, "costs")
    network_record("NW17", "There is room for the 300 networks that the service promises to keep",
                   "300 networks fit in their folder of the machine area, by its own count, also with the longest names and passwords. One more is "
                   "refused as `full` and the computer stays on its network; with one forgotten it is joined and kept. In a folder with no room at "
                   "all a network is joined, and the reply and the file say that it is not saved", checks, said, "room")


def t_network_setup():
    """NW18: the setup of a new computer saves a network, which is there from
    the next start on (T898)."""
    qsock = os.path.join(tempfile.mkdtemp(prefix="nw18-"), "qmp.sock")
    screen = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    t0 = time.time()
    with vm(overlay("NW18"), "NW18", extra_args=screen + smbios_cred("rouge.test.greeter", "1")) as v:
        v.login(300)
        checks, first = network_parts(v, "setup")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        second = f"no login after the restart\n{tail(v)}"
        if relogin(v, mark):
            more, second = network_parts(v, "after-setup")
            checks.update(more)
            v.poweroff()
    network_record("NW18", "The setup of a new computer saves a network, and the computer joins it from its next start on",
                   "On a computer with no account, a program of the setup's user in the setup's own session at the screen lists the networks near by, "
                   "joins one with a password, and it is kept. Every call is refused, and changes nothing, from the setup's user without that session, "
                   "and from the sign-in screen's user, also in its own session. After the first account, made as the setup makes it, and a restart, the network "
                   "is there and joined before anybody signs in; the account's person sees it as saved. Neither the setup nor the person can read its password",
                   checks, f"NW18 took {time.time() - t0:.0f} s\n{first}\n[after the restart]\n{second}", "setup", "after-setup")
