"""integrity_machine.py: the machine area and what is kept in it, and the ways a computer is left. Part
of integrity.py, which lists its files."""
import importlib.machinery
import importlib.util
import json
import os
import re
import time

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402


# --- Bluetooth: paired devices belong to the computer (task T896) ---------------

BT_KEPT = "/var/lib/rouge/area/shared/bluetooth"
# Three virtual controllers of BlueZ's own (test/btvirt.bst), which see each
# other: the first is the computer's, the second a device to pair with, the
# third a stranger's device that is only near. One BlueZ drives all three.
BT_START = (
    "modprobe hci_vhci; systemctl reset-failed rouge-test-btvirt.service 2>/dev/null; "
    "systemd-run --quiet --collect --unit=rouge-test-btvirt /usr/libexec/rouge-test/btvirt -l3 && "
    "end=$((SECONDS+45)); while [ $SECONDS -lt $end ]; do n=$(for h in 0 1 2; do busctl --timeout=3 get-property org.bluez /org/bluez/hci$h "
    "org.bluez.Adapter1 Powered 2>/dev/null; done | grep -c 'b true'); [ \"$n\" = 3 ] && break; sleep 0.5; done; echo \"controllers $n\"")
# The computer looks for devices while the two others can be found, then pairs
# with the second. bluetoothctl says yes for both sides (its answer for tests).
BT_PAIR = (
    "a() { busctl --timeout=3 get-property org.bluez /org/bluez/hci$1 org.bluez.Adapter1 Address | cut -d'\"' -f2; }; "
    "[ -n \"$(a 0)\" ] || { echo 'pair rc=no-bluetooth'; false; } && { "
    "d=dev_$(a 1 | tr : _); c=dev_$(a 2 | tr : _); "
    # The service leaves the adapter not pairable (T2252); root pairs here.
    "busctl set-property org.bluez /org/bluez/hci0 org.bluez.Adapter1 Pairable b true; "
    "for h in 1 2; do busctl set-property org.bluez /org/bluez/hci$h org.bluez.Adapter1 Alias s device-$h; "
    "busctl set-property org.bluez /org/bluez/hci$h org.bluez.Adapter1 Discoverable b true; done; "
    "systemd-run --quiet --collect --unit=rouge-test-btagent sh -c "
    "\"(sleep 1; echo default-agent; echo select $(a 0); sleep 1; echo scan on; sleep 90) | bluetoothctl --agent auto:NoInputNoOutput\"; "
    "end=$((SECONDS+30)); while [ $SECONDS -lt $end ]; do "
    "busctl --timeout=3 get-property org.bluez /org/bluez/hci0/$d org.bluez.Device1 Address >/dev/null 2>&1 "
    "&& busctl --timeout=3 get-property org.bluez /org/bluez/hci0/$c org.bluez.Device1 Address >/dev/null 2>&1 && break; sleep 0.5; done; "
    "sleep 2; busctl --timeout=40 call org.bluez /org/bluez/hci0/$d org.bluez.Device1 Pair 2>&1; echo \"pair rc=$?\"; "
    "systemctl stop rouge-test-btagent.service; sleep 1; }")
BT_STATE = "; ".join([
    "a() { busctl --timeout=3 get-property org.bluez /org/bluez/hci$1 org.bluez.Adapter1 Address 2>/dev/null | cut -d'\"' -f2; }; A=$(a 0); B=$(a 1); C=$(a 2)",
    'echo "area $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)"',
    'echo "service $(systemctl show -P ActiveState bluetooth.service) $(systemctl show -P Result bluetooth.service)"',
    'echo "addresses $A $B $C"',
    'echo "paired $(busctl --timeout=3 get-property org.bluez /org/bluez/hci0/dev_$(echo $B | tr : _) org.bluez.Device1 Paired 2>&1)"',
    'echo "folder $(tr "\\0" "\\n" < /proc/$(systemctl show -P MainPID bluetooth.service)/environ | sed -n s/^STATE_DIRECTORY=//p)"',
    'F=$(tr "\\0" "\\n" < /proc/$(systemctl show -P MainPID bluetooth.service)/environ | sed -n s/^STATE_DIRECTORY=//p)',
    'echo "folder-mode $(stat -c %a:%U $F 2>&1)"',
    'echo "folder-on $(findmnt -nro FSTYPE -T $F 2>&1)"',
    'echo "key $(grep -cE "^\\[(LinkKey|LongTermKey|PeripheralLongTermKey|SlaveLongTermKey)\\]" $F/$A/$B/info 2>/dev/null)"',
    'echo "info $(sha256sum $F/$A/$B/info 2>/dev/null | cut -c1-16)"',
    'echo "stranger-known $(test -d $F/$A/$C && echo yes || echo no)"',
    'echo "stranger-written-down $(test -e $F/$A/cache/$C && echo yes || echo no)"',
    'echo "people $(loginctl list-users --no-legend | awk "{print \\$2}" | tr "\\n" " ")"',
    'echo "protocols $(ls -d /sys/module/rfcomm /sys/module/bnep /sys/module/hidp 2>/dev/null | wc -l)"',
    'echo "log $(journalctl -b -o cat --no-pager -u bluetooth.service | tail -4 | tr "\\n" "|")"'])


def t_bluetooth():
    """BT1, BT2, BT3: a device paired once stays paired over a restart with
    nobody signed in, a device that was only near is not remembered, and
    Bluetooth works with a machine area that does not open (task T896)."""
    title = "A Bluetooth device stays paired over a restart, with nobody signed in"
    crit = ("Three virtual controllers of BlueZ's own (btvirt) see each other; the first pairs with the second. BlueZ "
            f"keeps its folder in the machine area ({BT_KEPT}, root's alone), with the pairing's key. After a restart, "
            "with no account signed in but the console's root, the same device is paired, by the same record. The adapter "
            "brings RFCOMM, BNEP and HIDP with it (task T513)")
    title2 = "A Bluetooth device that was only near is not remembered after a restart"
    crit2 = ("The third controller was seen by the first one's search and never paired: BlueZ writes it down (cache/), and "
             "after a restart nothing of it is left in the machine area, while the paired device is")
    title3 = "Bluetooth works with a machine area that does not open"
    crit3 = ("The same disk started with another TPM: the area is closed, bluetooth.service is active, the device paired "
             "before is not known, BlueZ's folder has the same path, root's alone and in memory, and pairing works")
    d = overlay("BT1")
    with vm(d, "BT1") as v:
        v.login(300)
        rc, tool = v.run("ls -l /usr/libexec/rouge-test/btvirt 2>&1")
        if rc != 0:
            for tid, t, c in (("BT1", title, crit), ("BT2", title2, crit2), ("BT3", title3, crit3)):
                record(tid, t, c, False, f"the TEST image has no virtual controllers: {tool}")
            v.poweroff()
            return
        _, up1 = v.run(BT_START, timeout=120)
        _, pair = v.run(BT_PAIR, timeout=180)
        _, one = v.run(BT_STATE)
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        again = relogin(v, mark)
        up2, two = "", ""
        if again:
            _, up2 = v.run(BT_START, timeout=120)
            _, two = v.run(BT_STATE)
            v.poweroff()
    f, g = esp_fields(one), esp_fields(two)
    paired = (f.get("paired") == "b true" and f.get("key", "0") != "0" and "pair rc=0" in pair)
    ok = (paired and again and f.get("protocols") == "3" and f.get("folder") == BT_KEPT and f.get("folder-mode") == "700:root" and f.get("folder-on") == "btrfs"
          and g.get("paired") == "b true" and g.get("folder") == BT_KEPT and g.get("key") == f.get("key")
          and g.get("info") == f.get("info") and g.get("people", "").split() == ["root"] and g.get("service") == "active success")
    ev = f"{up1}\n{pair}\n[paired]\n{one}\n[after the restart{'' if again else ': NO LOGIN'}]\n{up2}\n{two or tail(v)}"
    record("BT1", title, crit, ok, ev)
    record("BT2", title2, crit2,
           again and f.get("stranger-written-down") == "yes" and f.get("stranger-known") == "no" and g.get("paired") == "b true"
           and g.get("stranger-written-down") == "no" and g.get("stranger-known") == "no", "as BT1's evidence")

    with vm(d, "BT3") as v:
        v.login(300)
        _, up3 = v.run(BT_START, timeout=120)
        _, before = v.run(BT_STATE)
        _, pair3 = v.run(BT_PAIR, timeout=180)
        _, after = v.run(BT_STATE)
        v.poweroff()
    b, a = esp_fields(before), esp_fields(after)
    record("BT3", title3, crit3,
           b.get("area") == "closed" and b.get("service") == "active success" and b.get("paired") != "b true"
           and b.get("folder") == BT_KEPT and b.get("folder-on") == "tmpfs" and b.get("folder-mode") == "700:root" and a.get("paired") == "b true" and "pair rc=0" in pair3,
           f"{up3}\n[at the start]\n{before}\n{pair3}\n[paired]\n{after}")


def t_bluetooth_sound():
    """BT4: what a signed-in person's programs may ask of BlueZ (task T2246).
    The guest's part is in bluetooth-sound-guest.py."""
    title = "A person's sound server plays to Bluetooth headphones; pairing, forgetting and the radio are the system's"
    crit = ("The system pairs the first of three virtual controllers with the second and connects it. In a signed-in person's "
            "session the sound server's endpoints are registered, a stream plays to the device and its volume follows the "
            "session's, and the bus refuses no call of the person's programs. Each call that the sound server and mpris-proxy "
            "make passes the bus. Agents, pairing, connecting, forgetting, searching, advertising, the radio and the adapter's "
            "settings are each refused by the bus: they are the system's")
    u, pw = "bt4user", "bt4-password"
    screen = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800"]
    with vm(overlay("BT4"), "BT4", extra_args=screen) as v:
        v.login(300)
        v.run("mkdir -p /run/bt4 && chmod 755 /run/bt4")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "bluetooth-sound-guest.py"), "/run/bt4/guest.py")
        v.run("systemd-run --quiet --collect --unit=rouge-test-btmon sh -c "
              "'exec stdbuf -oL busctl --system monitor --json=short > /run/bt4/monitor.json'", check=True)
        _, up = v.run(BT_START, timeout=120)
        _, made = v.run(f"NEWPASSWORD='{pw}' rouge-accounts create {u} --size 1G 2>&1 | tail -3; "
                        f"PASSWORD='{pw}' rouge-accounts signin {u} 2>&1 | tail -3", timeout=300)
        _, uid = v.run(f"id -u {u}")
        _, session = v.run(f"systemctl start user@{uid}.service; rouge-session start {u} 2>&1 | tail -5; echo rc=${{PIPESTATUS[0]}}", timeout=200)

        def part(name, timeout=180):
            _, out = v.run(f"python3 -I /run/bt4/guest.py {name} {uid} 2>&1", timeout=timeout)
            try:
                return json.loads(out.strip().splitlines()[-1]), out
            except (ValueError, IndexError):
                return {}, out

        ev = [up, made, session]
        results = {"endpoints": part("endpoints")}
        _, pair = v.run(BT_PAIR, timeout=180)
        ev.append(pair)
        for name in ("play", "number", "seen", "allowed", "refused"):
            results[name] = part(name, timeout=300)
        v.poweroff()
    ev += [f"[{k}]\n{json.dumps(r, indent=1) if r else out}" for k, (r, out) in results.items()]
    endpoints, play, number, seen, allowed, refused = (results[k][0] for k in
                                                       ("endpoints", "play", "number", "seen", "allowed", "refused"))
    volumes = [step[2] for step in play.get("volume", [])]
    calls = refused.get("calls", {})
    checks = {
        "a session, with the sound server's endpoints": "rc=0" in session and endpoints.get("registered") is True,
        "paired by the system": "pair rc=0" in pair,
        "the headphones are a sink of the session": bool(play.get("sink")),
        "a stream plays to them": play.get("stream") is True and play.get("player_rc") == 0,
        "their volume follows": len(volumes) == 2 and None not in volumes and volumes[0] < volumes[1],
        "no call of the person's programs is refused": bool(seen.get("asked")) and seen.get("refused") == [],
        "each call of the sound server and mpris-proxy passes": allowed.get("count", 0) > 0 and allowed.get("refused") == {},
        "what is the system's is refused": bool(calls) and all(r[0] for r in calls.values()),
        "the radio is on and the device paired": refused.get("powered") == "true" and refused.get("paired") == "true",
    }
    lines = [f"{name}: {'is the system' + chr(39) + 's' if r[0] else 'NOT REFUSED'}: {r[1]}" for name, r in calls.items()]
    ev.insert(0, "\n".join([*(f"{'ok' if ok else 'NOT OK'}: {name}" for name, ok in checks.items()), *lines,
                            f"T2224, a number to compare: {number}"]))
    record("BT4", title, crit, all(checks.values()), "\n".join(ev))


def t_bluetooth_questions():
    """BS5: which questions of a pairing the virtual controllers can ask (task
    T2252). The guest's part is in bluetooth-pair-guest.py."""
    title = "Each question of a pairing can be asked between two virtual controllers"
    crit = ("The first controller, with an agent as the service's (KeyboardDisplay), pairs with another that has an agent "
            "of the test's: a number to compare, one to type on the device, one to type here and an old device's code each "
            "come as that question and end paired; no, or no answer, pairs nothing")
    with vm(overlay("BS5"), "BS5") as v:
        v.login(300)
        v.run("mkdir -p /run/bs5")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "bluetooth-pair-guest.py"), "/run/bs5/guest.py")
        _, up = v.run(BT_START, timeout=120)
        _, out = v.run("python3 -I /run/bs5/guest.py 2>&1", timeout=1500)
        v.poweroff()
    try:
        cases = json.loads(out.strip().splitlines()[-1])["cases"]
    except (ValueError, IndexError, KeyError):
        cases = {}
    kinds = {"compare": "compare", "type-on-device": "shows-number", "type-here": "wants-number", "old-code": "wants-code"}
    ok = all(cases.get(n, {}).get("end") == "paired"
             and any(a[:2] == ["computer", k] for a in cases[n].get("asked", [])) for n, k in kinds.items())
    ok = ok and all(cases.get(n, {}).get("end") not in ("paired", None)
                    for n in ("refused", "compare-unanswered", "type-on-device-unanswered"))
    record("BS5", title, crit, ok, f"{up}\n{out}")


def t_bluetooth_service():
    """BS1 to BS4, BS6 to BS13: rouge-bluetooth with the virtual controllers
    (task T2252, os/docs/bluetooth-service.md). The guest's part is in
    bluetooth-service-guest.py."""
    titles = {
        "BS1": ("The file and Watch say how the computer's Bluetooth is", "On with one adapter, the list to the person at the screen; "
                "switched off is in the file when the call is answered"),
        "BS2": ("Switched off stays off", "Over a restart of the service and of bluetoothd, and after another switches the adapter on; "
                "the person switches it on again"),
        "BS6": ("A pairing that nobody asked for is refused", "With no Add open a second virtual controller pairs with the computer, as "
                "it is and made pairable by root: it fails and nothing is kept"),
        "BS3": ("A pairing with a number to compare asks the person", "Nothing is paired before the answer; no pairs nothing and leaves the "
                "row; yes pairs, trusted, and the device is in the list"),
        "BS4": ("No, Cancel and no answer pair nothing", "After Cancel and after 30 s without an answer nothing is paired, and the "
                "adapter is neither pairable nor searching"),
        "BS7": ("A pairing is given up with its caller", "The caller goes away, the screen locks, another person comes, the computer sleeps, "
                "each in the middle of a question: nothing paired, pairable or searching"),
        "BS12": ("Nothing wakes by the clock with nobody watching", "With an adapter on and nothing under way the service gives up "
                 "the processor at most 5 times in 10 s, and more with a Watch open"),
        "BS11": ("Connect, Disconnect and Forget", "Each is so when it is answered; a forgotten device is in no list"),
        "BS8": ("Only the person at the screen and root are served", "Somebody behind, a sandboxed app and a system service are refused and "
                "change nothing"),
        "BS13": ("A device is its pairer's to forget", "Another person is refused unless an administrator; paired anew, the old name does "
                 "nothing; with the account gone it is nobody's"),
        "BS9": ("The service and BlueZ may be killed and started again", "Switched off stays off; after each kill a pairing works, with "
                "the service's agent"),
        "BS10": ("No name and no address is written down", "After a pairing neither is in the state file or the service's log"),
    }
    with vm(overlay("BS1"), "BS1") as v:
        v.login(300)
        v.run("mkdir -p /run/bsg")
        for f in ("bluetooth-pair-guest.py", "bluetooth-service-guest.py"):
            push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), f), f"/run/bsg/{f}")
        _, up = v.run(BT_START, timeout=120)
        _, out = v.run("python3 -I /run/bsg/bluetooth-service-guest.py run 2>&1", timeout=900)
        # The sleep in the middle of a question. A key on the serial console
        # wakes the machine, as for SL1: its clock's alarm does not.
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup 2>/dev/null; echo s2idle > /sys/power/mem_sleep; true")
        v.run("systemd-run -q --unit=rouge-test-bs-sleep sh -c 'python3 -I /run/bsg/bluetooth-service-guest.py sleep > /run/bsg/sleep.out 2>&1'")
        for _ in range(12):
            time.sleep(5)
            v.send("\n")
        v.run("true", timeout=60)
        _, slept = v.run("while systemctl is-active -q rouge-test-bs-sleep; do sleep 1; done; cat /run/bsg/sleep.out", timeout=200)
        _, log = v.run("journalctl -b -u rouge-bluetooth -u bluetooth --no-pager -o short-monotonic | cut -c1-200 | tail -60")
        v.poweroff()
    try:
        results = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        results = {}
    try:
        woke = json.loads(slept.strip().splitlines()[-1])["BS7"]
    except (ValueError, IndexError, KeyError):
        woke = {"sleep: an answer from the guest": False}
    results.setdefault("BS7", {}).update(woke)
    ev = f"{up}\n{out}\n[the sleep]\n{slept}\n[the logs]\n{log}"
    for tid, (title, crit) in titles.items():
        checks = results.get(tid, {})
        record(tid, title, crit, bool(checks) and all(checks.values()), ev if tid == "BS1" else "as BS1's evidence")


def t_battery_history():
    """BH1: UPower's battery history, and its folder for the charge limit's
    choice, are in the machine area: they survive a restart and a kill, an
    account with no rights reads the history, a full folder leaves the battery
    shown, and with no area UPower runs as before (task T1537)."""
    crit = ("The battery is a virtual HID mouse's (os/tests/battery-history-guest.py). Its levels 50, 9 and 8 are in "
            "the history that GetHistory gives nobody, and in the machine area (services/upower and "
            "services/upower-state, root's, 0700); after UPower is killed with SIGKILL they still are. With the "
            "history's folder filled to its limit, UPower is the same process and shows the new level 7, not saved. "
            "After a restart of the machine the history holds 50, 9 and 8 and a file put in the state folder is there. "
            "Started with another TPM, so that the area is closed: UPower is active, shows the battery, saves "
            "history and can write its state folder, holds neither from before, and nothing is made at the area's paths. The charge "
            "limit itself needs a real battery and is not tested")
    d = overlay("BH1")
    script = os.path.join(os.path.dirname(os.path.abspath(__file__)), "battery-history-guest.py")

    def step(v, name):
        push_file(v, script, "/run/bh1.py")
        _, out = v.run(f"python3 -I /run/bh1.py {name} 2>&1", timeout=300)
        return out

    one = two = three = ""
    with vm(d, "BH1") as v:
        v.login(300)
        one = step(v, "before")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        again = relogin(v, mark)
        if again:
            two = step(v, "after")
            v.poweroff()
    # Another name, so another TPM (and a serial log of its own).
    with vm(d, "BH1-noarea") as v:
        v.login(300)
        three = step(v, "noarea")
        v.poweroff()
    a = vmtest.Facts(one)
    checks = {"the battery is there": a.get("device") == "yes",
              "saved in the area": a.get("saved") == "yes" and a.get("folders") == "700:0 700:0",
              "there after a kill": a.get("restarted") == "yes" and {"50", "9", "8"} <= set(a.get("after_kill").split()),
              "shown with a full folder": a.get("filled") == "122" and a.get("full_shown") == "yes"
              and a.get("full_saved") == "no" and a.get("full_same_process") == "yes",
              "restarted": again}
    b = vmtest.Facts(two)
    checks["there after a restart"] = (again and {"50", "9", "8"} <= set(b.get("levels").split())
                                       and b.get("state_kept") == "yes" and a.get("state_written") == "yes")
    c = vmtest.Facts(three)
    checks["no area: as before"] = (c.get("area") == "closed" and c.get("service") == "active"
                                    and c.get("levels") == "70 9 8" and c.get("history_saved") == "yes"
                                    and c.get("state_written") == "yes"
                                    and c.get("in_place") == "nothing")
    record("BH1", "Battery history and the charge limit's choice survive a restart", crit,
           all(checks.values()), f"{checks}\n[first start]\n{one}\n[after the restart]\n{two or tail(v)}\n"
                                 f"[with no area]\n{three}")


def t_machine_secret():
    """MS1: the machine area through machine-secret on a machine with a TPM
    (os/tests/machine-secret-guest.sh): a fresh area has the new key alone
    (slot 1); an area made the way the code before machine-secret made it
    (slot 0, state A) is migrated to slots 0 and 1 and the old key still
    opens it; B is left as it is; a slot 1 the keeper's key does not open
    is replaced, slot 0 kept. Each with the real unit."""
    crit = ("On a fresh TEST disk with a TPM: machine-secret probe says tpm2, describe exits 0 and names tpm2; the "
            "area made at the first start has key slot 1 only. Every set-up step below checked, and the slots before "
            "each case compared exactly. State A (slot 0 only, its key made as the code before T260 made it: "
            "tpm2_hmac --hex to a file, given whole): the unit opens it, adds the new key to slot 1 and keeps slot 0; "
            "the old key file still opens slot 0, the new key opens slot 1, a marker in the area is still there. "
            "While the unit runs, a sample of every process's command line and environment taken from /proc in a "
            "loop holds neither key, and neither key is in the journal. State B: opened, left as it is. Slot 1 "
            "holding a key that is not the keeper's: replaced, authorised by the old key; both keys open after. A "
            "mapping left open by a failed start is closed by the next start, which opens the area; a second start of "
            "an open area exits 0. The maker's name (machine.area.keeper) says tpm2; none, listed after tpm2 on the "
            "TEST image, is never reached (its state folder is never made); 'none' planted as the maker's name "
            "changes nothing: tpm2 is the keeper and the area opens")
    d = overlay("MS1")
    with vm(d, "MS1") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "machine-secret-guest.sh"), "/run/ms1.sh")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "area-holders.py"), "/run/area-holders.py")
        _, out = v.run("bash /run/ms1.sh 2>&1", timeout=600)
        v.poweroff()
    got = dict(re.findall(r"^result (\S+) (yes|no)", out, re.M))
    want = ["probe-tpm2", "describe", "fresh-slot1-only", "previous-image-still-opens", "migrated-from-A",
            "no-key-seen", "resting-B", "wrong-slot1-replaced", "stale-mapping-closed", "second-start-ok",
            "maker-recorded", "none-never-reached", "maker-chooses-nothing"]
    ok = all(got.get(k) == "yes" for k in want) and "setup" not in got
    record("MS1", "The machine area through machine-secret; the migration of an area made before it",
           crit, ok, f"results: {got}\n{out}")


TRANSLATE_32 = {
    "unit-file": "static", "unit-before": "inactive", "entry-before": "none", "kernel-alone": "ran32:7",
    "off-before": "ended-by:SIGSYS", "start": "0",
    "entry-on": "enabled,/usr/libexec/rouge-translate-32/rouge-translate-32", "on": "ran32:7",
    "stop": "0", "entry-after": "none", "off-after": "ended-by:SIGSYS",
    "product-start": "1", "product-entry": "none", "product-said": "yes"}


def t_translate_32():
    """G40: the translator for 32-bit programs is off until its one unit is
    started, and off again when it is stopped (os/tests/translate-32-guest.py,
    task T2408)."""
    crit = ("Under a filter that ends whoever makes a 32-bit request, as a sandbox's does, a 32-bit program is ended "
            "(SIGSYS) and /proc/sys/fs/binfmt_misc has no entry of ours; after `systemctl start rouge-translate-32` it "
            "runs and ends as written; after stop it is ended again and the entry is gone. The unit cannot be enabled. "
            "Without the test image's own file the start fails, says why, and registers nothing")
    d = overlay("G40")
    with vm(d, "G40") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "translate-32-guest.py"), "/run/g40.py")
        _, out = v.run("python3 -I -B /run/g40.py 2>&1", timeout=120)
        v.poweroff()
    got = dict(line.split(" ", 1) for line in out.replace("\r", "").splitlines() if line.split(" ", 1)[0] in TRANSLATE_32)
    wrong = {k: got.get(k) for k, want in TRANSLATE_32.items() if got.get(k) != want}
    record("G40", "32-bit programs go through the translator only while its one unit is started", crit, not wrong,
           f"not as expected: {wrong}\n{out}" if wrong else out)


def t_clock_stop():
    """CK1: the clock service ends at once although its name lookup gets no
    answer (os/tests/clock-stop-guest.sh, task T1193)."""
    crit = ("With resolved stopped and a socket that never answers at its DNS address: a lookup by getent takes at "
            "least 4 s (the trap is real), and systemd-timesyncd, running and looking its servers up, stops in under 1 s")
    d = overlay("CK1")
    with vm(d, "CK1") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "clock-stop-guest.sh"), "/run/ck1.sh")
        _, out = v.run("bash /run/ck1.sh 2>&1", timeout=300)
        v.poweroff()
    got = dict(re.findall(r"^(control|state|stop) (\w+)", out.replace("\r", ""), re.M))
    ok = got.get("state") == "active" and int(got.get("control", 0)) >= 4000 and int(got.get("stop", 10**9)) < 1000
    record("CK1", "The clock service stops at once when its name lookup gets no answer", crit, ok, f"results: {got}\n{out}")


def t_idle_wakes():
    """IW1: a computer that does nothing is not woken by services that look
    for a folder every 4 s (os/tests/idle-wakes-guest.sh, task T2279)."""
    crit = ("polkit, NetworkManager, udisks2 and fwupd run; every folder that one of them watches and no package brings is "
            "there, root's and written by root alone; and over 20 s, 45 s after they were started, the thread of each that "
            "watches files (gmain) wakes at most twice, where looking for a missing folder wakes it five times")
    d = overlay("IW1")
    with vm(d, "IW1") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "idle-wakes-guest.sh"), "/run/iw1.sh")
        _, out = v.run("bash /run/iw1.sh 2>&1", timeout=300)
        names = auth_actions()
        push_file(v, AUTH_LINT, "/run/auth-actions-lint")
        _, asked = v.run(
            "python3 -I -B /run/auth-actions-lint check / 2>&1; echo \"lint $?\"; " + " ".join(
                f"echo \"== {n}\"; pkaction --verbose --action-id {n} 2>&1; "
                # A program of nobody's, in no session: allowed nothing.
                f"setpriv --reuid=65534 --regid=65534 --clear-groups sh -c 'pkcheck --action-id {n} --process $$; "
                "echo \"pkcheck $?\"' 2>&1;" for n, _ in names), timeout=120)
        v.poweroff()
    got = dict(re.findall(r"^result (\S+) (yes|no)", out, re.M))
    want = ["folders", "polkit", "NetworkManager", "udisks2", "fwupd"]
    record("IW1", "No service wakes to look for a folder that is not there", crit,
           all(got.get(w) == "yes" for w in want), f"results: {got}\n{out}")
    record_auth_actions(names, asked.replace("\r", ""))


def t_idle_wakes_person():
    """IW2: our own services with a person signed in and nobody doing anything
    (os/tests/idle-wakes-person-guest.py, task T2279)."""
    crit = ("A person is signed in, and a program of theirs holds rouge-permissions as the desktop and the microphone rule "
            "do. 105 s later, over 60 s, the threads of each of our services' main process wake at most as often as "
            "os/tests/idle-wakes-person-guest.py says for it, with the reason beside each limit; rouge-accounts, "
            "rouge-memory, rouge-idle-guard, rouge-network, rouge-permissions and rouge-person-net run")
    d = overlay("IW2")
    with vm(d, "IW2") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "idle-wakes-person-guest.py"), "/run/iw2.py")
        v.run("chmod 644 /run/iw2.py", check=True)
        _, out = v.run("python3 -I /run/iw2.py count 2>&1", timeout=600)
        v.poweroff()
    got = re.findall(r"^result (\S+) (yes|no)", out.replace("\r", ""), re.M)
    want = {"desktop", "rouge-accounts", "rouge-memory", "rouge-idle-guard", "rouge-network", "rouge-permissions", "rouge-person-net"}
    ok = want <= {name for name, _ in got} and all(said == "yes" for _, said in got)
    record("IW2", "With a person signed in, our services wake no more often than each has a reason to", crit, ok, out)


AUTH_LINT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "auth-actions-lint")
AUTH_LIST = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "auth-actions", "auth-actions.list")


def auth_actions():
    """[(name, its description and message)] of the repository's list."""
    loader = importlib.machinery.SourceFileLoader("auth_actions_lint", AUTH_LINT)
    lint = importlib.util.module_from_spec(importlib.util.spec_from_loader(loader.name, loader))
    loader.exec_module(lint)
    with open(AUTH_LIST) as f:
        return [(name, lint.WORDS[word]) for name, _, word in lint.parse_list(f.read())]


def record_auth_actions(names, out):
    """AQ1, from IW1's machine: what polkit itself holds of the "is it really
    you?" actions (T2530), and that it says no."""
    shown = dict(re.findall(r"^== (\S+)\n(.*?)(?=^== |\Z)", out, re.M | re.S))
    wrong = [] if re.search(r"^lint 0$", out, re.M) else ["the image's own files are refused"]
    for name, (description, message) in names:
        text = shown.get(name, "")
        got = {k: v.strip() for k, v in re.findall(r"^  ([a-z_ ]+):(.*)$", text, re.M)}
        # polkit may print a vendor and an icon that no one set, empty.
        got = {k: v for k, v in got.items() if v or k not in ("vendor", "vendor_url", "icon")}
        want = {"description": description, "message": message, "implicit any": "no",
                "implicit inactive": "no", "implicit active": "auth_self"}
        if got != want or not text.startswith(f"{name}:"):
            wrong.append(f"{name}: pkaction shows {got}")
        if not re.search(r"^pkcheck 1$", text, re.M):
            wrong.append(f"{name}: a program of nobody's is not refused")
    record("AQ1", "polkit holds the actions that ask whether it is you as written, and refuses them",
           "pkaction shows each action of os/files/auth-actions/auth-actions.list with its words, no to anyone "
           "outside the session at the screen, auth_self to that session, and no annotation; pkcheck for a program "
           "of nobody's ends 1 (refused); the image's polkit files pass os/tools/auth-actions-lint",
           bool(names) and not wrong, "; ".join(wrong) + "\n" + out)


def t_keeper_hook():
    """MS2: the hook through which a hardware variant brings its keeper of
    the machine's secret (T260 stage 4), proven with a test keeper put at
    run time where a variant's element would install it, in /usr (bind
    mounts from /run, gone at the next start): no image carries it, and
    nothing on the disk turns it on (os/tests/keeper-hook-guest.sh)."""
    crit = ("On a TEST disk with a TPM whose area tpm2 made (a marker written inside it): with a keeper at "
            "/usr/libexec/rouge/variants/hooktest/machine-secret and its one-line conf, machine-secret probe names "
            "hooktest (the variant's keeper first, before tpm2); the area made by tpm2 stays closed and the unit says "
            "'made by tpm2; hooktest answers now'; with that area moved aside, a new one is made with hooktest (its "
            "maker file says hooktest, describe is logged, its key file is in keeper/hooktest/), and the account "
            "service's main process, started at the same moment, starts only after the area's start finished, though "
            "the keeper takes 2 s to answer; a second start opens that area with a marker written in it; a keeper "
            "that answers its probe and then gives no key stops the start with that reason, the key slots the same "
            "before and after and no 'does not open'; a keeper whose describe fails stops the start; with the "
            "variant's keeper here but broken (probe exit 2) and a TPM present, the start stops, says why, and tpm2 "
            "is not asked; with the hook removed and the old area back, tpm2 is the keeper, it opens with its marker, "
            "and its missing maker's name is recorded as tpm2 without writing through a link planted at the "
            "temporary name (the link's target unchanged)")
    d = overlay("MS2")
    with vm(d, "MS2") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "keeper-hook-guest.sh"), "/run/ms2.sh")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "area-holders.py"), "/run/area-holders.py")
        _, out = v.run("bash /run/ms2.sh 2>&1", timeout=600)
        v.poweroff()
    got = dict(re.findall(r"^result (\S+) (yes|no)", out, re.M))
    want = ["variant-keeper-first", "other-makers-area-named", "made-with-variant-keeper", "order-holds",
            "variant-area-reopens", "no-key-stops-unchanged", "describe-failure-stops",
            "broken-variant-keeper-stops", "back-to-tpm2", "maker-link-not-followed"]
    ok = all(got.get(k) == "yes" for k in want) and "setup" not in got
    record("MS2", "A hardware variant's keeper through the hook: first, its own area, the order of the units",
           crit, ok, f"results: {got}\n{out}")


def t_leave():
    """LV1: a restart asked of the login service while a person is signed in
    and working closes that person's folder in time, with everything written
    up to the end (task T878, os/tests/leave-guest.sh)."""
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "leave-guest.sh")
    d = overlay("LV1")
    with vm(d, "LV1") as v:
        v.login(300)
        push_file(v, guest, "/run/lv1.sh")
        _, before = v.run("bash /run/lv1.sh before 2>&1", timeout=300)
        mark, t0 = v.mark(), time.time()
        v.send("\nbash /run/lv1.sh restart\n")
        up = relogin(v, mark, timeout=600)
        took = time.time() - t0
        after = f"no login after the restart\n{tail(v)}"
        if up:
            push_file(v, guest, "/run/lv1.sh")
            _, after = v.run("bash /run/lv1.sh after 2>&1", timeout=300)
            v.poweroff()
    b, a = esp_fields(before), esp_fields(after)

    def num(s):
        try:
            return float(s)
        except (TypeError, ValueError):
            return None
    asked, last, stopped = num(a.get("asked")), num((a.get("stubborn") or "").split(" ")[-1]), num(a.get("stopped"))
    # The image's limits: 5 s for a program of the person's, 30 s for all of
    # them (os/files/presets/50-rouge-user-stop.conf and its neighbours).
    told = num(a.get("told"))
    wrote_on = (last - told) / 1000 if told and last else None
    closed_in = stopped - asked / 1000 if asked and stopped else None
    ok = (b.get("signin") == "0" and b.get("session") == "1" and b.get("programs") == "active active" and up
          and a.get("signin") == "0" and wrote_on is not None and 4 <= wrote_on <= 8
          and (a.get("stubborn-lines") or "x").split(" ")[-1] == "0" and a.get("saved") == "whole" and a.get("big") == "whole"
          and '"signed_out":["lv1"]' in (a.get("closed") or "") and '"data_may_be_lost":false' in (a.get("closed") or "")
          and a.get("timeouts") == "0" and closed_in is not None and closed_in <= 20)
    record("LV1", "A restart while a person is signed in closes their folder in time, with a program that ignores the order to end",
           "A person is signed in, with a program that ignores SIGTERM and writes a line every 50 ms, one that takes 3 s to "
           "save when it is told to end, and 150 MB just written. The login service is asked for a restart over its Varlink "
           "socket. The first program is ended by force 4 to 8 s after it is told to end (the image's limit is 5 s), and the "
           "account service closes the folder within 20 s of the request, says that nothing may be lost, and "
           "does not reach its own stop limit. At the next start its lines are there without a gap up to its end, "
           "and the saved file and the 150 MB are whole", ok,
           f"wrote on for {wrote_on} s after it was told to end; folder closed {closed_in} s after it; login again after {took:.0f} s\n"
           f"before:\n{before}\nafter:\n{after}")


def t_leave_service():
    """LV2: the service rouge-leave on the image, called by the programs of
    two people at one screen (task T878, os/tests/leave-service-guest.sh)."""
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "leave-service-guest.sh")
    d = overlay("LV2")
    with vm(d, "LV2") as v:
        v.login(300)
        push_file(v, guest, "/run/lv2.sh")
        _, calls = v.run("bash /run/lv2.sh calls 2>&1", timeout=600)
        mark = v.mark()
        v.send("\nbash /run/lv2.sh restart\n")
        up = relogin(v, mark, timeout=600)
        after = f"no login after the restart\n{tail(v)}"
        if up:
            push_file(v, guest, "/run/lv2.sh")
            _, after = v.run("bash /run/lv2.sh after 2>&1", timeout=120)
            v.poweroff()
    c, a = esp_fields(calls), esp_fields(after)
    no = r"[01]\.\d NotAllowed {}(; .*)?"
    bob = re.escape('AdministratorNeeded {"people":["bob"],"more":0}')
    firmware = re.escape('Held {"lines":[{"who":"firmware","why":"Being written"}]}')
    others, held = r"[01]\.\d " + bob, r"[01]\.\d " + firmware
    # What each line has to be, whole. The seconds are the design's: at once,
    # within a second of the login service taking it back (5 s), 45 s.
    want = {
        "signin-ann": "0", "signin-bob": "0", "sessions": "ann bob",
        "root": no, "service": no, "behind": no, "behind-signout": no, "sandbox": no,
        "others": others, "others-off": others, "others-past": r"[01]\.\d BadRequest {}",
        "both-stay": "ann bob open open b false", "held": held, "bob-out": "0 closed",
        "crashed": "0 1 active " + others, "bob-left": r"0 after \d{1,4} ms",
        "refused": r'[01]\.\d Failed {"reason":"refused"}',
        "taken-back": r'0\.\d begun; [456]\.\d Failed {"reason":"takenBack"}',
        "unit-by-ann": "[1-9][0-9]*", "unit-stop": "[1-9][0-9]*", "unit-other": "[1-9][0-9]*",
        "signout-fails": r'0\.\d begun; [0-4]\.\d Failed {"reason":"signOutFailed"}',
        "silent": "4 open", "silent-fifth": no, "silent-ann": others, "signout-fails-on": "6",
        "unit-made-up": r".*rouge-leave-signout@x\.service was already loaded or has a fragment file\.", "signout-starts": "7",
        "signout-frozen": r'2[56]\.\d Failed {"reason":"refused"}', "restart-frozen": r'1[01]\.\d Failed {"reason":"notYet"}',
        "frozen-later": "open b false",
        "signout-hangs": r'0\.\d begun; 4[56]\.\d Failed {"reason":"notYet"}',
        "signout-later": "closed", "signin-again": "0", "signin-during": r"0 \d+ ms", "signout-finished": "2", "failed-stays": "failed", "failed-gone": "inactive", "gone": "0", "last-word": r"rouge-leave: uid \d+: SignOut", "big": "whole",
        "service-is": "active 0 .*",
        # Prepared first: the same answers, and what comes after "ready".
        # An administrator would be asked; this image's desktop cannot put the question.
        "prepare-others": r"[01]\.\d asking; \d\.\d " + bob, "prepare-behind": no, "prepare-held": held,
        "ready-front": r"[01]\.\d ready; [0-4]\.\d closed", "ready-held": r"[01]\.\d ready; \d+\.\d " + firmware,
        "ready-second": r"[01]\.\d ready; \d+\.\d " + bob, "ready-alone": r"[01]\.\d ready; [89]\.\d closed, open b false",
        # The sign-in screen's session: in front with both signed in, behind Ann's, and alone.
        "greeter-others": r"[01]\.\d " + re.escape('AdministratorNeeded {"people":["ann","bob"],"more":0}'),
        "greeter-beside": no, "greeter-beside-prepares": no, "greeter-beside-alone": no,
        "greeter-signout": no, "greeter-hides": no, "greeter-behind": no, "greeter-alone": r'[01]\.\d Failed {"reason":"refused"}',
        "ready-restart": r'[01]\.\d ready; [0-2]\.\d begun; [4-7]\.\d Failed {"reason":"takenBack"}',
    }
    wrong = [f"{k}: {c.get(k)!r}, not {w}" for k, w in want.items() if not re.fullmatch(w, c.get(k) or "")]
    closed = a.get("closed") or ""
    try:
        first, last = int(a.get("leave-stopped-ms") or -1), int(a.get("folder-closed-ms") or -1)
    except ValueError:
        first = last = -1
    # Taken three times before that start, each past Ann's own line: the two
    # taken back, and the last. None of those asked while Bob was signed in,
    # and none that was only prepared.
    good = (up and a.get("taken") == "3" and '"signed_out":["ann"]' in closed
            and '"data_may_be_lost":false' in closed and 0 < first <= 3000 and 0 < last <= 20000)
    record("LV2", "One call to sign out or restart, for the person at the screen alone, says when it did not work",
           "Ann is at the screen, Bob signed in behind her, each with a line that keeps the computer from stopping. "
           "rouge-leave answers NotAllowed to root, a system service, Bob (and while four "
           "connections of his that say nothing are open, to a fifth of his, and serves Ann), and to a sandboxed app of Ann's, by whichever sign. To Ann it says that a restart and a shutdown take an administrator, with Bob's name and nothing "
           "of his line; a parameter does not go past that, and 7 s later both are signed in still. To a session like the sign-in "
           "screen's it says both names while that is in front, to the program that leads it and to no other there, and NotAllowed behind Ann's and for a sign-out; with nobody signed in its restart is ordered. The same "
           "once Bob's desktop has crashed and only his service manager runs; once he is signed out nothing of his counts. It names a line of the "
           "system's. Once Bob has signed out, Ann's own line holds nothing: it says at once that a masked restart is refused, within 7 s that the "
           "login service took one back, within 5 s that the sign-out's unit failed (and six times more in a row, each one really started), and after 45 s that a "
           "sign-out that takes 50 s has not happened yet (and it does). With an account service that stands still altogether it says "
           "after 25 s that the sign-out was refused, never that it began, and after 10 s that a restart has not happened; neither "
           "happens later. A person may not start that unit, "
           "nor its own user stop it, start another or make one up under its name. A sign-out ends her session and keeps 100 MB just written, and a "
           "sign-in that comes during it waits and succeeds. Asked first whether it may (Prepare), the answers are the same and nothing happens by it; "
           "a restart then sent on that connection goes through, one after a line of the system's or after Bob has signed in from afar does not, "
           "and the connection ends when Bob was in front for a moment and when its time is over. A restart, with nobody else signed in, goes through: it stops rouge-leave "
           "within 3 s and closes her folder within 20 s, with nothing lost", not wrong and good,
           "\n".join(["not as wanted: " + w for w in wrong] or ["every call as wanted"])
           + f"\nafter the restart: rouge-leave stopped {first} ms and her folder closed {last} ms after it\ncalls:\n{calls}\nafter:\n{after}")


def t_ending():
    """LV3: the compositor is told before the first program is ended at a
    sign-out, costs a second at most whatever it does, and is told at a
    restart by the login service (task T1223, os/tests/ending-guest.sh, with
    a stand-in for the compositor's socket, os/tests/ending-standin.py)."""
    here = os.path.dirname(os.path.abspath(__file__))
    d = overlay("LV3")
    with vm(d, "LV3") as v:
        v.login(300)
        push_file(v, os.path.join(here, "ending-guest.sh"), "/run/lv3.sh")
        push_file(v, os.path.join(here, "ending-standin.py"), "/run/lv3-standin.py")
        _, outs = v.run("bash /run/lv3.sh signouts 2>&1", timeout=600)
        mark = v.mark()
        v.send("\nbash /run/lv3.sh reboot\n")
        up = relogin(v, mark, timeout=600)
        after = f"no login after the restart\n{tail(v)}"
        before = v.text(mark).replace("\r", "")
        if up:
            push_file(v, os.path.join(here, "ending-guest.sh"), "/run/lv3.sh")
            _, after = v.run("bash /run/lv3.sh after 2>&1", timeout=300)
            v.poweroff()
    # What a slow sign-out left, first in the evidence.
    slow = "".join(f"\n{line}" for line in outs.splitlines() if line.startswith("slow| "))
    outs = "\n".join(line for line in outs.splitlines() if not line.startswith("slow| "))
    seen = {}
    for line in outs.splitlines():
        words = line.split()
        if len(words) > 1 and words[1].startswith("setup="):
            seen[words[0]] = dict(w.partition("=")[::2] for w in words[1:])

    def ms(s):
        return int(s) if (s or "").isdigit() else None

    checks, times = {}, []
    # The stand-ins the compositor's place holds; "gone" is a socket nobody
    # listens on, and the last three are no socket: nothing of ours runs.
    for how in ("answer", "silent", "junk", "flood", "close", "gone", "none", "file", "link"):
        r = seen.get(how, {})
        called, told, took = ms(r.get("called")), ms(r.get("told")), ms(r.get("took"))
        gap = told - called if told is not None and called is not None else None
        ran = r.get("setup") == "ok" and r.get("rc") == "0" and r.get("left") == "0" and r.get("failed") == "0"
        ran = ran and told is not None and took is not None and took <= 5000
        if how in ("none", "file", "link"):
            good = called is None and r.get("unit") == "0"
        elif how == "gone":
            good = called is None and r.get("unit") != "0" and took is not None and took < 1000
        else:
            good = gap is not None and r.get("by") == r.get("uid") and 0 <= gap <= 1800
            # Given up by the call's own limit, and the unit is gone before
            # the first program is told to end.
            if how == "silent":
                over = ms(r.get("over"))
                good = good and gap >= 700 and over is not None and over <= told
            # The whole sign-out of an answered case is under a second, so
            # that a unit that has become slow to start is seen.
            if how == "answer":
                good = good and gap <= 800 and took < 1000
        checks[how] = ran and good
        times.append(f"{how}: sign-out {took} ms, told {gap} ms after the call")
    end = seen.get("end", {})
    checks["the session's end alone"] = (end.get("setup") == "ok" and ms(end.get("told")) is not None
                                        and end.get("called") == "" and end.get("unit") == "0")
    a = esp_fields(after)
    word, told = ms(a.get("word")), ms(a.get("told"))
    checks["a restart: the login service's word first"] = (
        up and a.get("signin") == "0" and word is not None and told is not None and word <= told)
    times.append(f"restart: told {told - word if word and told else None} ms after the login service's word")
    record("LV3", "A person's compositor is told before their first program is ended at a sign-out",
           "A stand-in listens on the compositor's socket (XDG_RUNTIME_DIR/rouge-compositor/session) of a signed-in "
           "person. At a sign-out it is called, by that person's user ID, before a program of theirs gets SIGTERM, and when "
           "it answers the sign-out takes under 1 s; one that never answers costs about a second, the call over before the first SIGTERM; one that answers no Varlink, sends bytes without end or closes at "
           "once costs no more; each sign-out succeeds within its limit of 5 s and leaves nothing of the person's and "
           "no failed unit. A socket nobody listens on costs under 1 s. With no socket, a plain file or a link there, nothing is called. The end of the session "
           "alone calls nothing. At systemctl reboot a program of the person's service manager that holds a delay line "
           "of the login service gets its word before a program of theirs is ended", all(checks.values()),
           "\n".join(times) + f"\nfailed: {[k for k, ok in checks.items() if not ok]}{slow}\n{outs}\nrestart:\n{before}\nafter:\n{after}")


def t_keeper_dump():
    """MS3: a keeper of the machine's secret that crashes while it holds
    what it would answer leaves no core dump when machine-secret started it
    (task T362), against a control: the same keeper started by hand leaves
    one that holds the marker (os/tests/keeper-dump-guest.sh)."""
    crit = ("On the TEST image, a test keeper put at run time where a variant's keeper goes, holding a random marker "
            "read from a root-only file in memory (never an argument or the environment), crashes with SIGSEGV in "
            "derive (a read at address 0). Started by hand with its soft core limit raised to its hard one (the control): systemd-coredump "
            "keeps its dump and the dump holds the marker. Started by `machine-secret key machine-area`, from a shell "
            "whose soft core limit is raised the same way: the key is refused (derive: exit -11, no byte of key out), "
            "the keeper read its own core limit as 0/0, systemd-coredump logged the crash 'without generating a "
            "coredump', coredumpctl has no dump of it, no file appeared under /var/lib/systemd/coredump nor in the "
            "keeper's working folder, and the marker is nowhere in the journal since the crash. The machine area's unit, "
            "which reads the key, has its core limit at 0/0. kernel.print-fatal-signals is 0, and on aarch64 "
            "debug.exception-trace is 0 (the kernels' defaults). The image's core_pattern, the handler's unit and its "
            "configuration are printed as evidence")
    d = overlay("MS3")
    with vm(d, "MS3") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "keeper-dump-guest.sh"), "/run/ms3.sh")
        _, out = v.run("bash /run/ms3.sh 2>&1", timeout=600)
        v.poweroff()
    got = dict(re.findall(r"^result (\S+) (yes|no)", out, re.M))
    want = ["control-dump-holds-marker", "refused", "keeper-limit-zero", "no-dump-kept", "handler-saw-the-crash",
            "marker-not-in-journal", "unit-limit-zero", "crash-logging-default"]
    ok = all(got.get(k) == "yes" for k in want) and "setup" not in got
    record("MS3", "A keeper that crashes while it holds its answer leaves no core dump through machine-secret",
           crit, ok, f"results: {got}\n{out}")
