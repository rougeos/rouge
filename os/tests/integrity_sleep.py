"""integrity_sleep.py: sleep, and the rest of the group that bears its name. Part of integrity.py,
which lists its files."""
import json
import os
import re
import time

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402
import person_times  # noqa: E402


# The check of the EFI system partition (task T308). systemd-gpt-auto-
# generator mounts the ESP at /boot through an automount whose mount requires
# systemd-fsck@<device>.service, and systemd-fsck runs `fsck` found in its
# PATH. A unit drop-in given as a credential (SMBIOS type 11, which the TEST
# image imports; systemd-debug-generator installs it) puts a fake `fsck` in
# front of the real one, so nothing on the disk changes.
ESP_FAKE_FSCK = {
    # Never ends, and lives through SIGTERM, as a check stuck on a disk that
    # stopped answering would (only SIGKILL ends it).
    "hang": "trap : TERM; while :; do sleep 1; done",
    # fsck's exit status 4: errors left uncorrected.
    "error": "echo rouge-test fake fsck: errors left uncorrected >&2; exit 4",
}
# A start whose ESP check hangs must reach the login within this. A healthy
# start reaches it in well under a minute here; the bound in
# 50-rouge-fsck-limit.conf adds 30 s, and 10 s more for a check that has to be
# killed.
ESP_HANG_LOGIN = 150
ESP_CRIT = "did not succeed"
ESP_STATE = (
    "u=$(systemctl list-units --all --no-legend --plain 'systemd-fsck@*' | awk '{print $1}' | head -1); "
    "echo \"check-unit $u\"; "
    "echo \"check $(systemctl show -P ActiveState \"$u\") $(systemctl show -P Result \"$u\")\"; "
    "echo \"check-starts $(journalctl -b -o cat --no-pager -u \"$u\" | grep -c '^Starting File System Check')\"; "
    "echo \"crit-lines $(journalctl -b -p crit -o cat --no-pager | grep -c '" + ESP_CRIT + "')\"; "
    "for x in boot.mount systemd-boot-update.service systemd-boot-random-seed.service; do "
    "echo \"unit $x $(systemctl show -P ActiveState $x) $(systemctl show -P Result $x)\"; done; "
    "echo \"vfat-at-boot $(findmnt -nro SOURCE -t vfat /boot | head -1)\"; "
    "echo \"fake-fsck-processes $(pgrep -fc rouge-test-fsck)\"; "
    "echo \"emergency $(systemctl is-active emergency.target)\"")


def esp_fake_fsck(kind):
    """QEMU arguments that make the ESP's check run a fake fsck of `kind`."""
    body = ESP_FAKE_FSCK[kind]
    dropin = ("[Service]\nEnvironment=PATH=/run/rouge-test-fsck:/usr/bin\n"
              "ExecStartPre=/bin/sh -c 'mkdir -p /run/rouge-test-fsck; "
              "printf \"%%s\\n\" \"#!/bin/sh\" \"" + body + "\" > /run/rouge-test-fsck/fsck; "
              "chmod 755 /run/rouge-test-fsck/fsck'\n")
    return smbios_cred("systemd.unit-dropin.systemd-fsck@.service~70-rouge-test-fake-fsck", dropin)


def t_esp_check():
    """S2, S3, S4: a check of the EFI system partition that hangs, that ends
    in an error, and a partition left dirty by a power cut (task T308)."""
    ESP_LOG = ("journalctl -b -o short-monotonic --no-pager -u boot.automount -u boot.mount -u 'systemd-fsck@*' "
               "-u systemd-boot-update.service -u systemd-boot-random-seed.service | tail -30; "
               "echo '[critical]'; journalctl -b -p crit -o cat --no-pager | tail -3; "
               "echo '[failed units]'; systemctl --failed --no-legend --plain")
    # A read of /boot after the start: the mount is refused at once (the check
    # is not tried again in this start) and nothing is mounted.
    READ = ("s=$(date +%s%N); ls /boot >/dev/null 2>/tmp/esp-ls; rc=$?; e=$(date +%s%N); "
            "echo \"read rc=$rc ms=$(( (e - s) / 1000000 )) $(cat /tmp/esp-ls)\"")
    for tid, kind, title, crit in (
            ("S2", "hang", "Start-up: a check of the EFI system partition that never ends",
             f"With the ESP's check made to hang (a fake fsck that never ends and lives through SIGTERM), the "
             f"automatic login appears within {ESP_HANG_LOGIN} s (main before T308: no login in 300 s); the check's "
             "unit has failed (timeout, then start-limit-hit), was started once, and none of its processes is left; "
             "a critical journal line says it did not succeed; /boot has no file system mounted and a read of it "
             "fails within 5 s; no emergency mode"),
            ("S3", "error", "Start-up: a check of the EFI system partition that ends in an error (exit 4)",
             f"With the ESP's check ending in exit status 4 (errors left uncorrected), the automatic login appears "
             f"within {ESP_HANG_LOGIN} s; the check's unit has failed and was started once; a critical journal line "
             "says it did not succeed; /boot has no file system mounted and a read of it fails within 5 s; no "
             "emergency mode")):
        d = overlay(tid)
        with vm(d, tid, extra_args=esp_fake_fsck(kind)) as v:
            p, _ = v.wait([LOGIN], ESP_HANG_LOGIN)
            if p is None:
                record(tid, title, crit, False, f"no login within {ESP_HANG_LOGIN} s\n"
                       f"start jobs on the console:\n{grep(v, r'A start job is running', 6)}\n{tail(v)}")
                continue
            secs = time.time() - v.start_time
            v.login(30)
            _, st = v.run(ESP_STATE)
            _, rd = v.run(READ, timeout=60)
            _, logs = v.run(ESP_LOG)
            _, bootc = v.run("timeout 60 bootc status 2>&1 | tail -3; echo rc=$?", timeout=90)
            if kind == "hang":
                person_times.slow(v, "the check of the ESP is made to hang (S2)")
            v.poweroff()
        f = esp_fields(st)
        m = re.search(r"read rc=(\d+) ms=(\d+)", rd)
        read_ok = bool(m) and m.group(1) != "0" and int(m.group(2)) < 5000
        check = f.get("check", "").split()
        ok = (check[:1] == ["failed"] and f.get("check-starts") == "1" and f.get("crit-lines", "0") not in ("", "0")
              and not f.get("vfat-at-boot") and f.get("fake-fsck-processes") == "0" and read_ok
              and f.get("emergency") != "active")
        record(tid, title, crit, ok,
               f"login after {secs:.0f} s\n{st}\n{rd}\n[bootc status, recorded]\n{bootc}\n{logs}",
               login_seconds=round(secs, 1))

    # S4: the common case, a power cut while the ESP is mounted. An
    # immediate reset (sysrq b: no sync, no unmount) leaves the disk as a
    # power cut does, in the same QEMU.
    title = "Start-up: the EFI system partition left dirty by a power cut is repaired and mounted"
    crit = ("After an immediate reset (as a power cut) while the ESP was mounted and written (its dirty bit set), the "
            "next start reaches the login; the check reports the dirty bit and removes it, and its unit succeeds; "
            "/boot is the ESP (vfat) with the file written before the reset; the boot loader's update and random seed "
            "succeed; no critical line about the check")
    d = overlay("S4")
    with vm(d, "S4") as v:
        v.login(300)
        _, before = v.run("ls /boot >/dev/null; echo rouge-s4 > /boot/rouge-s4-marker && sync; "
                          "dev=$(findmnt -nro SOURCE -t vfat /boot); echo \"esp $dev\"; "
                          "echo \"state byte (FAT32 offset 65) $(dd if=$dev bs=1 skip=65 count=1 2>/dev/null | od -An -tx1)\"")
        mark = v.mark()
        person_times.cut(v, "S4: reset as a power cut")
        v.send("\necho b > /proc/sysrq-trigger\n")
        if not relogin(v, mark):
            record("S4", title, crit, False, f"before the reset:\n{before}\nno login after the reset\n{tail(v)}")
            return
        _, marker = v.run("cat /boot/rouge-s4-marker")
        _, st = v.run(ESP_STATE)
        _, fsck = v.run("journalctl -b -o cat --no-pager -t systemd-fsck | tail -12")
        _, logs = v.run(ESP_LOG)
        v.poweroff()
    f = esp_fields(st)
    units = [l.split() for l in st.splitlines() if l.startswith("unit ")]
    ok = ("Dirty bit is set" in fsck and "removing dirty bit" in fsck and f.get("check", "").split()[:2] == ["active", "success"]
          and f.get("vfat-at-boot", "").startswith("/dev/") and marker.strip() == "rouge-s4"
          and all(u[2:4] == ["active", "success"] for u in units) and len(units) == 3
          and f.get("crit-lines") == "0")
    record("S4", title, crit, ok,
           f"before the reset:\n{before}\nmarker after the reset: {marker}\n{st}\n"
           f"[the check's output]\n{fsck}\n{logs}")


# --- what the computer itself remembers (task T863) -----------------------------

CA_FOLDER = "/var/lib/rouge/area/shared/computer"

# The list's beginning once all four are answered; the values follow.
CA_ALL = '{"answered": ["language", "keyboard", "timeZone", "name"], "kept": {'
CA_GET = "busctl --timeout=20 get-property org.freedesktop.{0} /org/freedesktop/{0} org.freedesktop.{0} {1} 2>&1"
CA_CALL = "busctl --timeout=20 call org.freedesktop.{0} /org/freedesktop/{0} org.freedesktop.{0} {1} 2>&1"
# What the services answer, what is applied, and what is kept.
CA_STATE = "; ".join(
    [f'echo "list $(cat {CA_LIST} 2>/dev/null || echo none)"',
     f'echo "list-mode $(stat -c %a:%U {CA_LIST} 2>/dev/null)"',
     f'echo "folder-mode $(stat -c %a:%U {CA_FOLDER} 2>/dev/null || echo none)"',
     f'echo "files $(ls -A {CA_FOLDER} 2>/dev/null | tr "\\n" " ")"']
    + [f'echo "{k} $({CA_GET.format(s, p)})"' for k, s, p in (
        ("language", "locale1", "Locale"), ("layout", "locale1", "X11Layout"), ("variant", "locale1", "X11Variant"),
        ("zone", "timedate1", "Timezone"), ("static-name", "hostname1", "StaticHostname"))]
    + ['echo "running-name $(cat /proc/sys/kernel/hostname)"',
       'echo "localtime $(readlink /etc/localtime) $(date +%Z)"',
       'echo "unit $(systemctl show -P Result rouge-computer.service) $(systemctl show -P ActiveState rouge-computer.path)"',
       'echo "area $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)"',
       'echo "log $(journalctl -b -o cat --no-pager -u rouge-computer.service | grep rouge-computer: | tail -4 | tr "\\n" "|")"',
       'echo "failed $(systemctl --failed --no-legend --plain | cut -d" " -f1 | tr "\\n" " ")"'])


def ca_set(language, layout, variant, zone, name):
    """The four answers, written one right after the other, as root."""
    return "; ".join([
        CA_CALL.format("locale1", f"SetLocale asb 1 LANG={language} false"),
        CA_CALL.format("locale1", f"SetX11Keyboard ssssbb {layout} '' '{variant}' '' true false"),
        CA_CALL.format("timedate1", f"SetTimezone sb {zone} false"),
        CA_CALL.format("hostname1", f"SetStaticHostname sb {name} false")])


def t_computer():
    """CA1 to CA4: the computer's language, keyboard, time zone and name are
    kept over a restart, hold through power cuts while they are written, are
    neither made up nor taken when the machine area does not open, and are
    applied also when they change while the program that applies them ends
    (task T863, os/docs/computer-answers.md)."""
    A1 = ("fr_FR.UTF-8", "fr", "oss", "Europe/Paris", "marie-laptop")
    B1 = ("ja_JP.UTF-8", "us", "", "Asia/Tokyo", "study")

    def wait_for(text):
        return f"for i in $(seq 100); do grep -qF '{text}' {CA_LIST} 2>/dev/null && break; sleep 0.1; done; "

    def keyboard(layout, variant):
        """As the list has it."""
        return json.dumps({"keyboard": {"layout": layout, "variant": variant}})[1:-1]

    def has_all(f):
        return f.get("list", "").startswith(CA_ALL)

    def answers(st, a):
        """Which of the four are `a`'s, said by the services, applied, and in the list."""
        f = esp_fields(st)
        try:
            kept = json.loads(f.get("list", ""))["kept"]
        except (ValueError, KeyError):
            kept = {}
        return {"language": f.get("language") == f'as 1 "LANG={a[0]}"' and kept.get("language") == a[0],
                "keyboard": f.get("layout") == f's "{a[1]}"' and f.get("variant") == f's "{a[2]}"'
                and kept.get("keyboard") == {"layout": a[1], "variant": a[2]},
                "zone": f.get("zone") == f's "{a[3]}"' and f.get("localtime", "").split()[:1] == [f"/usr/share/zoneinfo/{a[3]}"]
                and kept.get("timeZone") == a[3],
                "name": f.get("static-name") == f's "{a[4]}"' and f.get("running-name") == a[4] and kept.get("name") == a[4]}

    d = overlay("CA1")
    with vm(d, "CA1") as v:
        v.login(300)
        _, new = v.run(CA_STATE)
        # What a new computer runs with, chosen all the same: kept like any other.
        own = '"kept": {"language": "en_US.UTF-8", "timeZone": "Etc/UTC"}'
        _, default = v.run(f"{CA_CALL.format('locale1', 'SetLocale asb 1 LANG=en_US.UTF-8 false')}; "
                           f"{CA_CALL.format('timedate1', 'SetTimezone sb Etc/UTC false')}; {wait_for(own)}echo \"list $(cat {CA_LIST})\"", timeout=120)
        _, calls = v.run(ca_set(*A1), timeout=120)
        _, then = v.run(wait_for(CA_ALL) + "sleep 1; " + CA_STATE)
        # A second answer to the same question, and the first one again.
        layout = CA_CALL.format("locale1", "SetX11Keyboard ssssbb {} '' '{}' '' true false")
        _, second = v.run("; ".join(f"{layout.format(*k)}; {wait_for(keyboard(*k))}echo \"list $(cat {CA_LIST})\""
                                    for k in (("ch", ""), A1[1:3])), timeout=120)
        follows = [keyboard(*k) in line for k, line in zip((("ch", ""), A1[1:3]), second.splitlines())]
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        up = relogin(v, mark)
        _, back = v.run(CA_STATE) if up else (None, f"no login after the restart\n{tail(v)}")
        fn, ft, fb = esp_fields(new), esp_fields(then), esp_fields(back)
        ok = (fn.get("list", "").startswith('{"answered": [], "kept": {}, "looked": ') and fn.get("area") == "open" and fn.get("folder-mode") == "700:root"
              # The set name below replaces this one, and holds over the restart.
              and bool(re.fullmatch(DEFAULT_NAME, fn.get("running-name", "")))
              and fn.get("language") == "as 0" and own in default
              and not calls.strip() and has_all(ft) and ft.get("list-mode") == "644:root"
              and all(answers(then, A1).values()) and follows == [True, True]
              and up and has_all(fb) and all(answers(back, A1).values())
              and fb.get("folder-mode") == "700:root" and fb.get("unit") == "success active")
        record("CA1", "The computer's language, keyboard, time zone and name are kept over a restart",
               "On a new disk the list of answered questions is empty, localed names no language and the folder is root's "
               "alone, and the computer is called rouge- and four hex digits. en_US.UTF-8 and Etc/UTC, which the computer runs with already, are in the list once they are chosen. "
               "The four are set through localed, timedated and hostnamed, one right after the other: each call succeeds, the list then "
               "has all four with their values, and the zone and the name are applied at once. Another keyboard with no "
               "variant is then in the list, and the first one again after it. After a restart the three services answer "
               "the same, /etc/localtime and the running name are the kept ones, and the list has all four",
               ok, f"new:\n{new}\nits own language and zone chosen:\n{default}\ncalls: {calls or '(no error)'}\nset:\n{then}\nanother keyboard and back:\n{second}\n"
               f"after the restart:\n{back}")
        if not up:
            return

        # CA4: the program held at its end, on purpose, by a drop-in of this
        # start only. Without it the moment is a few hundredths of a second.
        zone = CA_CALL.format("timedate1", "SetTimezone sb {} false")
        state = "$(systemctl show -P SubState rouge-computer.service)"
        _, held = v.run(
            "d=/run/systemd/system/rouge-computer.service.d; mkdir -p $d; "
            "printf '[Service]\\nExecStopPost=/bin/sleep 5\\n' > $d/50-test-slow-end.conf; systemctl daemon-reload; "
            f"{zone.format('Asia/Tokyo')}; for i in $(seq 200); do [ {state} = stop-post ] && break; sleep 0.05; done; "
            f"echo \"first $(readlink /etc/localtime)\"; {zone.format('America/New_York')}; echo \"end {state}\"; "
            "for i in $(seq 150); do [ $(readlink /etc/localtime) = /usr/share/zoneinfo/America/New_York ] && break; sleep 0.1; done; "
            f"echo \"second $(readlink /etc/localtime)\"; rm -r $d; systemctl daemon-reload; {zone.format(A1[3])}; "
            f"for i in $(seq 150); do [ $(readlink /etc/localtime) = /usr/share/zoneinfo/{A1[3]} ] && break; sleep 0.1; done; sleep 1; {CA_STATE}",
            timeout=120)
        fh = esp_fields(held)
        record("CA4", "A change of the computer's answers that comes while the last one is still being finished is applied",
               "The program that applies the answers is held at its end for 5 s, and the time zone is changed in that time: "
               "/etc/localtime follows all the same, within 15 s, and nothing has failed. The list still has all four",
               fh.get("first") == "/usr/share/zoneinfo/Asia/Tokyo" and fh.get("end") == "stop-post"
               and fh.get("second") == "/usr/share/zoneinfo/America/New_York" and has_all(fh)
               and all(answers(held, A1).values()) and fh.get("unit") == "success active" and not fh.get("failed"), held)

        # CA2: cut while the four are being written, over and over. This is the
        # only proof on the image's own mount: the 80 cuts tried by hand while
        # the step was written (the name lost in 2 of 40 before the good copy
        # was kept, in none of 40 after) were on a small btrfs mounted with
        # flushoncommit, which the machine area's mount does not have.
        writes = f"nohup sh -c \"while :; do {ca_set(*B1)}; {ca_set(*A1)}; done\" >/dev/null 2>&1 &"
        ev, good = [], True
        for n, secs in enumerate((2.0, 3.3, 4.1), 1):
            v.run(writes)
            time.sleep(secs)
            mark = v.mark()
            person_times.cut(v, "CA2: reset as a power cut")
            v.send("\necho b > /proc/sysrq-trigger\n")
            if not relogin(v, mark):
                ev.append(f"cut {n}: no login after it\n{tail(v)}")
                good = False
                break
            _, st = v.run(CA_STATE)
            f, a, b = esp_fields(st), answers(st, A1), answers(st, B1)
            held = {k: ("first" if a[k] else "second" if b[k] else "NEITHER") for k in a}
            good = good and has_all(f) and "NEITHER" not in held.values() and ".#" not in f.get("files", "")
            ev.append(f"cut {n}, {secs} s into the writes: {held}\n{st}")
        record("CA2", "The computer's four answers hold through a power cut while they are written",
               "Three times, an immediate reset (as a power cut) while the four are written over and over with two sets "
               "of values: after each, every answer is there and is one of the two that were written, the list has all "
               "four, and no half-written file is left", good, "\n".join(ev))
        v.poweroff()

    # CA3: the same disk with another TPM: its key does not open the area.
    with vm(d, "CA3") as v:
        v.login(300)
        _, st = v.run(CA_STATE)
        _, calls = v.run(ca_set(*B1), timeout=120)
        _, after = v.run("sleep 2; " + CA_STATE)
        v.poweroff()
    f, g = esp_fields(st), esp_fields(after)
    refused = [l for l in calls.splitlines() if l.startswith("Call failed")]
    ok = (f.get("area") == "closed" and all(x.get("list") == "none" and x.get("zone") == 's "UTC"'
          and x.get("static-name") == 's ""' and x.get("localtime", "").startswith("/usr/share/zoneinfo/UTC") for x in (f, g))
          and g.get("running-name") == f.get("running-name") and len(refused) == 3)
    record("CA3", "With a machine area that does not open, the computer's answers are not known and none is taken",
           "The same disk started with another TPM: the login comes, the machine area is closed, there is no list (not "
           "known, and not \"nothing answered\"), the three services answer as the image does (localed names no language), "
           "and a new language, time "
           "zone and name are each refused with an error and change nothing (localed gives no error for a keyboard it "
           "could not keep: the list, still absent, is what says so)", ok,
           f"at the start:\n{st}\nthe four calls:\n{calls}\nafter them:\n{after}")


# --- sleep: the suspend watchdog and crash logs (spec 22) ---------------------
#
# Tests SL1 to SL3 (S1 is the start-up test).
# Under QEMU only suspend-to-idle (s2idle, "freeze") can be tested: Secure
# Boot needs SMM, and the VM is started with S3 turned off
# (ICH9-LPC.disable_s3=1, os/tools/vmtest.py), as S3 is on the lab desktop.
# The tests use the TEST image's test-only module (kernel/linux.bst,
# os/files/kernel/test-sleep-hang), which adds a device whose suspend or
# resume callback never returns when asked to.

HANG_KO = "/usr/lib/modules/$(uname -r)/rouge-test/rouge_test_sleep_hang.ko"
CRASH_DIR = "/var/lib/rouge/area/crash"
SLEEP_STATE = ("echo \"mem_sleep: $(cat /sys/power/mem_sleep 2>&1)\"; echo \"state: $(cat /sys/power/state 2>&1)\"; "
               "echo \"watchdog enabled: $(cat /sys/module/pm/parameters/dpm_watchdog_enabled 2>&1)\"; "
               "echo \"watchdog timeout: $(cat /proc/sys/kernel/dpm_watchdog_timeout_secs 2>&1) s, warning after "
               "$(cat /proc/sys/kernel/dpm_watchdog_warning_timeout_secs 2>&1) s\"; "
               "echo \"panic: $(cat /proc/sys/kernel/panic) s ($(tr ' ' '\\n' < /proc/cmdline | grep '^panic=' || echo 'no panic= on the command line'))\"; "
               "echo \"pstore backend: $(cat /sys/module/pstore/parameters/backend 2>&1); kmsg_bytes: $(cat /sys/module/pstore/parameters/kmsg_bytes 2>&1)\"; "
               "echo \"pstore records: $(ls /sys/fs/pstore 2>&1 | grep -c .)\"; "
               f"echo \"crash logs: $(ls {CRASH_DIR} 2>/dev/null | grep -c .)\"")
STATS = "echo $(cat /sys/power/suspend_stats/success /sys/power/suspend_stats/fail)"


def sleep_vars(st):
    """Parse SLEEP_STATE output into a dict of a few numbers."""
    out = {}
    m = re.search(r"watchdog timeout: (\d+) s, warning after (\d+) s", st)
    if m:
        out["timeout"], out["warning"] = int(m.group(1)), int(m.group(2))
    m = re.search(r"panic: (-?\d+) s", st)
    if m:
        out["panic"] = int(m.group(1))
    out["enabled"] = "watchdog enabled: Y" in st
    return out


def sleep_once(v, seconds, timeout):
    """One s2idle cycle, asked of rtcwake with a clock alarm. Under QEMU the
    alarm does not end suspend-to-idle: the RTC's ACPI wake event is only
    raised while the VM is in a firmware sleep state, and s2idle is not one,
    so the alarm interrupt is not a wake event. A key on the serial console
    is (the port is made a wake source), so it wakes the VM instead."""
    t0 = time.time()
    try:
        rc, out = v.run(f"rtcwake -m freeze -s {seconds} 2>&1", timeout=timeout)
        how = "clock alarm"
    except vmtest.Timeout:
        v.send("\n")
        _, out = v.run("true", timeout=60)
        rc, how = None, "a key on the serial console (the clock alarm did not wake it)"
    return rc, out, how, time.time() - t0


def t_sleep_normal():
    """SL1: sleep and wake still work with the suspend watchdog on."""
    crit = ("Suspend-to-idle three times, woken by the clock alarm or, as QEMU does not let the alarm end "
            "suspend-to-idle, by a key on the serial port: each returns, /sys/power/suspend_stats/success "
            "rises by 3 and fail does not; no DPM watchdog message; the watchdog is on (our kernel)")
    d = overlay("SL1")
    with vm(d, "SL1") as v:
        v.login(300)
        _, st = v.run(SLEEP_STATE)
        sv = sleep_vars(st)
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup 2>/dev/null; true")
        _, before = v.run(STATS)
        cycles, ok = [], True
        for i in range(3):
            rc, out, how, secs = sleep_once(v, 10, 40)
            cycles.append(f"cycle {i + 1}: rc={rc}, woken by {how}, {secs:.1f} s\n{out}")
            # Woken by the alarm: rtcwake must have succeeded. Woken from the
            # serial port: the cycle is judged by suspend_stats below.
            ok = ok and (rc == 0 if how == "clock alarm" else "serial console" in how)
        _, after = v.run(STATS)
        _, pm = v.run("dmesg | grep -E 'PM: suspend (entry|exit)|DPM device timeout|PM: .*(failed|error)|Freezing' | tail -20")
        v.poweroff()
    b, a = [int(x) for x in before.split()], [int(x) for x in after.split()]
    stats_ok = a[0] - b[0] == 3 and a[1] == b[1]
    wd_ok = sv.get("enabled") and sv.get("timeout") == 60 if A.kernel == "rouge" else True
    ok = ok and stats_ok and "DPM device timeout" not in pm and wd_ok
    record("SL1", "Sleep and wake (s2idle) with the suspend watchdog on", crit, ok,
           f"{st}\nsuspend_stats success/fail before: {before}; after: {after}\n" + "\n".join(cycles) + f"\nkernel:\n{pm}")


def t_sleep_stuck():
    """SL2: a device whose suspend never returns. The watchdog must panic within
    its timeout, the machine restart by itself, and the panic's log be kept in
    the machine area, naming the device, across later restarts."""
    crit = ("With the test device's suspend never returning: the kernel log saved by pstore shows the DPM watchdog "
            "firing for rouge-test-sleep-hang no earlier than the configured timeout and no later than 15 % + 1.5 s "
            "after it (timer-wheel slack), counted from its suspend callback being entered, and the panic; the VM starts again by itself, with nothing done from outside, within timeout + "
            "panic delay + 120 s of the sleep request; after the restart the records are in "
            f"{CRASH_DIR}/<id>/ (log.txt and meta naming the device) and pstore is empty; after one more restart "
            "the crash log is still there and nothing new was recorded")
    if A.kernel != "rouge":
        record("SL2", "Stuck suspend: watchdog, restart, crash log", crit, "recorded", "not run: needs our kernel")
        return
    d = overlay("SL2")
    ev = []
    with vm(d, "SL2") as v:
        v.login(300)
        _, st = v.run(SLEEP_STATE)
        sv = sleep_vars(st)
        ev.append(st)
        rc, o = v.run(f"insmod {HANG_KO} hang=1 && dmesg | grep rouge-test-sleep-hang | tail -2")
        ev.append(f"insmod rc={rc}: {o}")
        v.run("journalctl --sync")
        timeout, panic = sv.get("timeout", 60), sv.get("panic", 0)
        mark = v.mark()
        t0 = time.time()
        v.send("rtcwake -m freeze -s 300\n")
        p, _ = v.wait([KERNEL_UP], timeout + max(panic, 0) + 120, since=mark)
        restart_s = time.time() - t0 if p else None
        ev.append(f"sleep requested; new kernel started after: {restart_s and round(restart_s, 1)} s (host clock)")
        logged = p is not None and relogin(v, mark)
        found, log, meta, left, collector, prev = "", "", "", "", "", ""
        if logged:
            for _ in range(60):
                rc, found = v.run(f"ls -d {CRASH_DIR}/*/ 2>/dev/null")
                if rc == 0 and found.strip():
                    break
                time.sleep(2)
            _, meta = v.run(f"cat {CRASH_DIR}/*/meta; ls -l {CRASH_DIR}/*/")
            _, log = v.run(f"cat {CRASH_DIR}/*/log.txt")
            _, left = v.run("ls -la /sys/fs/pstore")
            _, collector = v.run("journalctl -b -o cat -u rouge-crash-logs.service --no-pager | tail -5; "
                                 "journalctl -b -o cat -u systemd-pstore.service --no-pager | tail -3")
            _, prev = v.run("journalctl --list-boots --no-pager | tail -3; journalctl -b -1 -o short-monotonic --no-pager | tail -6")
            # One more restart: the crash log stays, nothing new appears.
            mark2 = v.mark()
            v.send("\nsystemctl reboot\n")
            again = relogin(v, mark2)
            _, after = v.run(f"ls {CRASH_DIR}; ls /sys/fs/pstore | grep -c .") if again else (1, "no login after the second restart")
        else:
            after = "no login after the restart"
        v.poweroff()
    # Kernel timestamps in the saved log: the callback entered, the watchdog fired.
    def ts(pattern):
        m = re.search(r"\[\s*(\d+\.\d+)\][^\n]*" + pattern, log)
        return float(m.group(1)) if m else None
    t_enter = ts(r"rouge-test-sleep-hang: suspend callback entered")
    # The warning (after the warning timeout) and the fatal message (after
    # the timeout) are two different lines.
    t_warn = ts(r"rouge-test-sleep-hang: (?:PM: )?\*\*\*\* DPM device timeout after \d+ seconds")
    t_fire = ts(r"rouge-test-sleep-hang: (?:PM: )?\*\*\*\* DPM device timeout \*\*\*\*")
    delta = (t_fire - t_enter) if t_enter is not None and t_fire is not None else None
    wdelta = (t_warn - t_enter) if t_enter is not None and t_warn is not None else None
    panic_line = re.search(r"Kernel panic - not syncing: [^\n]*", log)
    names = bool(re.search(r"rouge-test-sleep-hang rouge-test-sleep-hang: unrecoverable failure", log))
    # The watchdog is an ordinary kernel timer; the timer wheel lets timers
    # this long expire late by up to about an eighth of their delay
    # (kernel/time/timer.c), so "within the timeout" means between the
    # timeout and 15 % over it, plus a second.
    fired_ok = delta is not None and timeout <= delta + 0.5 <= timeout * 1.15 + 1.5
    restart_ok = restart_s is not None and restart_s <= timeout + max(panic, 0) + 120
    dirs = [l for l in found.splitlines() if l.strip()]
    kept_ok = len(dirs) == 1 and names and "rouge-test-sleep-hang" in meta
    empty_ok = "dmesg-" not in left
    stays_ok = bool(re.search(r"^\d{8}T\d{6}Z-[0-9a-f]{8}\s*\n0\s*$", after.strip(), re.M))
    ok = fired_ok and restart_ok and kept_ok and empty_ok and stays_ok
    key = [l for l in log.splitlines() if re.search(r"rouge-test-sleep-hang|DPM device timeout|Kernel panic|PM: suspend entry|Freezing", l)]
    record("SL2", "Stuck suspend: the watchdog panics, the machine restarts, the crash log is kept and names the device",
           crit, ok,
           "\n".join(ev) + f"\ncallback entered at {t_enter} s, watchdog warned at {t_warn} s "
           f"({wdelta and round(wdelta, 2)} s, configured {sv.get('warning')} s) and fired at {t_fire} s (kernel clock): "
           f"{delta and round(delta, 2)} s, configured {timeout} s\npanic line: {panic_line and panic_line.group(0)}\n"
           f"crash log directory: {found}\nmeta and files:\n{meta}\nkey lines of log.txt:\n" + "\n".join(key[:25]) +
           f"\npstore after collection:\n{left}\ncollector:\n{collector}\nprevious boot in the journal:\n{prev}\n"
           f"after one more restart (crash directories; pstore records):\n{after}\n"
           f"checks: fired_in_time={fired_ok} restarted={restart_ok} kept_and_named={kept_ok} pstore_empty={empty_ok} still_there={stays_ok}",
           watchdog_delta_s=delta and round(delta, 2), restart_s=restart_s and round(restart_s, 1))


def t_sleep_hang_power_cut():
    """SL3: a resume that never returns, with the watchdog turned off, and a
    power cut: what the TEST image's persistent journal keeps."""
    crit = ("With the watchdog off and the test device's resume never returning, the VM does not come back; after a "
            "power cut and a cold start the previous boot's journal is readable (journalctl -b -1) and ends with the "
            "marker written just before sleeping; pstore holds nothing (no panic, nothing saved)")
    if A.kernel != "rouge":
        record("SL3", "Hung resume and a power cut: the previous boot's journal", crit, "recorded", "not run: needs our kernel")
        return
    d = overlay("SL3")
    v = vm(d, "SL3")
    v.start()
    ev = []
    try:
        v.login(300)
        v.run("echo N > /sys/module/pm/parameters/dpm_watchdog_enabled")
        rc, o = v.run(f"insmod {HANG_KO} hang=2 && dmesg | grep rouge-test-sleep-hang | tail -1")
        ev.append(f"watchdog off; insmod rc={rc}: {o}")
        _, boot = v.run("cat /proc/sys/kernel/random/boot_id")
        v.run("echo 'rouge-test: going to sleep, resume will hang' > /dev/kmsg; journalctl --sync")
        mark = v.mark()
        v.send("rtcwake -m freeze -s 10\n")
        p, _ = v.wait([KERNEL_UP, r"__END"], 90, since=mark)
        ev.append(f"90 s after the sleep request: {'came back: ' + p if p else 'no answer, no restart'}")
        vars_file, tpm_dir = v.vars_file, v.tpm_dir
        v.power_cut()
        time.sleep(3)
        v = vmtest.VM(d, os.path.join(A.out, "serial-SL3-after.log"), vars_file=vars_file, code=vmtest.firmware_x86(True)[0],
                      secure_boot=True, tpm_dir=tpm_dir)
        v.start()
        v.login(300)
        _, boots = v.run("journalctl --list-boots --no-pager | tail -3")
        _, prev = v.run("journalctl -b -1 -o short-monotonic --no-pager | tail -8")
        _, prevk = v.run("journalctl -b -1 -k -o short-monotonic --no-pager | tail -4")
        _, mk = v.run("journalctl -b -1 -o cat --no-pager | grep -c 'going to sleep, resume will hang'")
        _, pst = v.run("ls /sys/fs/pstore | grep -c .")
        v.poweroff()
    finally:
        v.stop()
    ok = p is None and mk.strip().isdigit() and int(mk.strip()) >= 1 and pst.strip() == "0"
    record("SL3", "Hung resume, watchdog off, power cut: the previous boot's journal survives", crit, ok,
           "\n".join(ev) + f"\nboot id before the cut: {boot}\nboots:\n{boots}\nprevious boot, last journal lines:\n{prev}\n"
           f"previous boot, last kernel lines:\n{prevk}\nmarker lines in the previous boot's journal: {mk!r}\npstore records after the cut: {pst!r}")


def t_sleep_record():
    """SR1: the record of each sleep and the list of wake devices (D166).
    Each sleep is asked of systemd: rtcwake writes /sys/power/state itself,
    so sleep.target is never started and nothing is recorded. No network card
    of QEMU's can wake (it has no power/wakeup file), so that a card loses the
    right, and a .link file with WakeOnLan= gives it back, is not shown here:
    wake-holders on a real machine shows it. Here the card's rule is run
    without the two keys that need that file, to see that its program gets
    the .link file and its drop-ins and answers."""
    crit = ("With a USB keyboard, mouse, tablet and hub, os/tools/wake-holders finds no device with the right to wake "
            "that its list does not name, and names a USB keyboard; a sleep leaves one line end=woke and no mark; a "
            "refused one end=failed; with the store read-only a sleep still ends, and the unit has failed; a power cut "
            "during a sleep one line end=lost after the next start; the store is root's alone (0700) and every user "
            "reads /run/rouge/sleep/history; the network card's udev rule passes udevadm verify, and its program answers "
            "disabled with no .link file that asks and enabled with a drop-in that does; with no TPM, and so no machine area, a sleep still leaves end=woke; "
            "the switch against the firmware's sleep calls (T1574) is off on an ordinary computer and on where the VM is given a listed maker and product, "
            "and a sleep with it on still ends")
    store = "/var/lib/rouge/area/services/sleep"
    # The history's lines, the mark's presence, and the copy read as another user.
    read = (f"cat {store}/history; test -e {store}/mark && echo MARK; echo \"dir $(stat -c '%a %U' {store})\"; "
            "setpriv --reuid=65534 --regid=65534 --clear-groups cat /run/rouge/sleep/history | tail -n 1 | sed 's/^/public /'")
    devices = ["-device", "qemu-xhci,id=xhci", "-device", "usb-hub,bus=xhci.0,port=1", "-device", "usb-kbd,bus=xhci.0,port=1.1",
               "-device", "usb-mouse,bus=xhci.0,port=1.2", "-device", "usb-tablet,bus=xhci.0,port=2"]
    d = overlay("SR1")
    ev, checks = [], {}
    # What a unit for one maker's computers reads, and what it left (T1574;
    # os/files/hardware). The last start says it is one of the listed models.
    switch = ("cat /sys/module/acpi_x86/parameters/sleep_no_lps0; "
              "systemctl show -P ConditionResult -P ActiveState rouge-sleep-alienware.service")
    listed = ["-smbios", "type=1,manufacturer=Alienware,product=Alienware Aurora ACT1250"]

    def lines(out):
        return [l for l in out.splitlines() if l.startswith("v=1 ")]

    def serial_wake(v):
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup")

    def sleep(v):
        """One sleep, ended by a key on the serial port (the clock alarm does
        not end suspend-to-idle under QEMU). The line is written just after."""
        try:
            v.run("systemctl start systemd-suspend.service", timeout=20)
        except vmtest.Timeout:
            v.send("\n")
        v.run("sleep 3", timeout=60)

    v = vm(d, "SR1", extra_args=devices)
    v.start()
    try:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "wake-holders"), "/run/wake-holders")
        rc, held = v.run("udevadm settle; python3 -I /run/wake-holders")
        ev.append(f"wake-holders rc={rc}:\n{held}")
        checks["only_listed"] = rc == 0 and "USB keyboard" in held
        _, out = v.run(switch)
        ev.append(f"the firmware's sleep calls, an ordinary computer:\n{out}")
        checks["switch_off"] = sorted(out.split()) == ["N", "inactive", "no"]
        rc, out = v.run(
            "r=/usr/lib/udev/rules.d/81-rouge-wake.rules; udevadm verify $r && echo VERIFIED; "
            "mkdir -p /run/udev/rules.d /run/systemd/network/10-sr1.link.d; "
            "sed -n 's/ ATTR{device\\/power\\/wakeup}==\"?\\*\",//; s/ATTR{device\\/power\\/wakeup}=\"%c\"/ENV{SR1}=\"%c\"/p' "
            "$r > /run/udev/rules.d/81-rouge-wake.rules; n=$(ls /sys/class/net | grep -v '^lo$' | head -n 1); "
            "printf '[Match]\\nOriginalName=*\\n[Link]\\nNamePolicy=keep kernel\\n' > /run/systemd/network/10-sr1.link; "
            "a() { udevadm control --reload; udevadm trigger --settle --action=add /sys/class/net/$n; "
            "udevadm info -q property /sys/class/net/$n | grep '^SR1='; }; a; "
            "printf '[Link]\\nWakeOnLan=magic\\n' > /run/systemd/network/10-sr1.link.d/wake.conf; a; "
            "rm -r /run/udev/rules.d/81-rouge-wake.rules /run/systemd/network/10-sr1.link*; udevadm control --reload", timeout=60)
        ev.append(f"the network card's rule:\n{out}")
        checks["card_rule"] = "VERIFIED" in out and re.findall(r"SR1=(\w+)", out) == ["disabled", "enabled"]
        serial_wake(v)
        sleep(v)
        _, out = v.run(f"systemctl is-active rouge-sleep-record.service; {read}")
        ev.append(f"after a sleep:\n{out}")
        got = lines(out)
        checks["woke"] = (len(got) == 1 and " end=woke " in got[0] and "MARK" not in out and "dir 700 root" in out
                          and "public v=1 " in out)
        rc, out = v.run("mount --bind /dev/full /sys/power/state; systemctl start systemd-suspend.service; "
                        f"echo \"suspend rc $?\"; umount /sys/power/state; sleep 2; {read}", timeout=60)
        ev.append(f"refused:\n{out}")
        got = lines(out)
        checks["failed"] = len(got) == 2 and " end=failed " in got[-1] and "MARK" not in out
        rc, out = v.run(f"mount --bind {store} {store} && mount -o remount,bind,ro {store}; wc -l < {store}/history",
                        timeout=60)
        sleep(v)
        _, out = v.run("systemctl show -P Result rouge-sleep-record.service; cat /sys/power/suspend_stats/success; "
                       f"umount {store}; systemctl reset-failed rouge-sleep-record.service; {read}", timeout=60)
        ev.append(f"with the store read-only:\n{out}")
        got = lines(out)
        # Two sleeps reached the kernel (the refused one did not), and the
        # third left no line.
        checks["read_only"] = out.split()[:2] == ["exit-code", "2"] and len(got) == 2
        _, times = v.run("journalctl -b -o short-monotonic --no-pager -u rouge-sleep-record.service | tail -n 12")
        ev.append(f"the unit's times:\n{times}")
        v.run("sync")
        v.send("systemctl start systemd-suspend.service\n")
        time.sleep(15)
        vars_file, tpm_dir = v.vars_file, v.tpm_dir
        v.power_cut()
        time.sleep(3)
        v = vmtest.VM(d, os.path.join(A.out, "serial-SR1-after.log"), vars_file=vars_file,
                      code=vmtest.firmware_x86(True)[0], secure_boot=True, tpm_dir=tpm_dir, extra_args=devices)
        v.start()
        v.login(300)
        _, out = v.run(f"systemctl is-system-running --wait >/dev/null; {read}", timeout=120)
        ev.append(f"after a power cut during a sleep:\n{out}")
        got = lines(out)
        checks["lost"] = len(got) == 3 and " end=lost " in got[-1] and "MARK" not in out and "public v=1 " in out
        v.poweroff()
        v.stop()
        # With the same devices: the firmware's boot entry names the disk's
        # slot, and with others it tries the network first, for minutes.
        v = vmtest.VM(d, os.path.join(A.out, "serial-SR1-no-area.log"), vars_file=vars_file,
                      code=vmtest.firmware_x86(True)[0], secure_boot=True, extra_args=devices + listed)
        v.start()
        v.login(300)
        _, out = v.run(switch)
        ev.append(f"the firmware's sleep calls, a listed computer:\n{out}")
        checks["switch_on"] = sorted(out.split()) == ["Y", "active", "yes"]
        serial_wake(v)
        sleep(v)
        _, out = v.run(f"mountpoint -q /var/lib/rouge/area && echo AREA; {read}")
        ev.append(f"with no TPM:\n{out}")
        got = lines(out)
        checks["no_area"] = len(got) == 1 and " end=woke " in got[0] and "AREA" not in out and "public v=1 " in out
        v.poweroff()
    finally:
        v.stop()
    record("SR1", "The record of each sleep, and what may wake the computer", crit,
           len(checks) == 9 and all(checks.values()), "\n".join(ev) + f"\nchecks: {checks}")


def t_idle_sleep():
    """G23: idle sleep's system half (D166, D430), in idle-sleep-guest.sh. The
    suspend there is a stand-in, so nothing has to wake the machine; a real
    suspend is SL1's and SR1's."""
    checks = ["image_says_a_time", "logind_restart_noticed", "same_guard", "the_file", "in_use_stays", "idle_sleeps",
              "why_idle", "nobody_sleeps_again", "why_nobody", "hand_sleeps", "hand_has_no_why", "inhibitor_holds",
              "inhibitor_gone_waits", "brief_inhibitor_starts_again", "console_hint_true", "console_stays",
              "console_gone_waits", "killed_stays", "killed_no_file", "restarted_waits", "person_reads",
              "person_may_not_set", "admin_may", "sandbox_reads", "sandbox_may_not_set", "right_taken_in_its_session",
              "right_taken_watcher_told", "right_taken_may_not_set", "never_says_a_time", "never_stays",
              "never_hint_true", "never_wake_sleeps", "never_wake_why", "failed_sleep_is_no_wake", "never_after_a_console",
              "one_time_is_set", "the_other_stays", "watcher_is_told", "infinity_says_a_time", "infinity_stays",
              "finished"]
    crit = ("The TEST image's file says 1680, its logind wait being infinity. With logind's two minutes 8 s, times of "
            "14 s and every sign-in ended, the guard notices a restarted logind by itself; with a graphical sign-in it "
            "orders a sleep only once that one says idle, the record saying why=idle, again with why=nobody at a wake "
            "that nobody follows; a sleep by hand has an empty why; an idle inhibitor, a text console that says idle "
            "too and a killed guard keep it awake, and after an inhibitor, a console or a restart of the guard the two "
            "minutes pass before a sleep, also after an inhibitor held for under a second; never, chosen with the hint "
            "true, orders nothing but after a wake that nobody follows: not after a sleep that failed, and not once "
            "somebody has been at a console; with a wait of infinity nothing sleeps; the file is a number also then and with never; a person "
            "reads the times and may not set them, nor may an administrator in a sandbox; the right taken in a running session: a "
            "watcher's next message says no, and a change is refused; an administrator sets one "
            "time, the other stays, and the file and a watcher follow")
    d = overlay("G23")
    v = vm(d, "G23")
    v.start()
    try:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "idle-sleep-guest.sh"), "/run/g23.sh")
        v.run("systemctl is-system-running --wait >/dev/null; true", timeout=120)
        # The script ends every sign-in, this console's too, and starts the
        # console again when it is done.
        mark = v.mark()
        v.send("systemd-run --collect --unit=g23 sh /run/g23.sh\n")
        v.wait([r"g23: done"], 400, since=mark)
        v.login(200)
        _, result = v.run("systemctl is-active g23.service; cat /run/g23/result", timeout=60)
        _, log = v.run("tail -n 80 /run/g23/log", timeout=60)
        v.poweroff()
    finally:
        v.stop()
    got = dict(l.split("=", 1) for l in result.splitlines() if re.match(r"^[a-z_]+=(ok|fail)\s*$", l))
    record("G23", "Idle sleep: who is asked, and when", crit,
           all(got.get(c, "").strip() == "ok" for c in checks), f"{result}\n{log}")


def t_empty_battery():
    """EB1: the empty battery (spec 22, P6), in empty-battery-guest.py. The
    battery, the lid and the suspend are stand-ins; the turning off is real."""
    checks = ["charge_said", "alarm_set", "low_said", "system_line_holds", "two_batteries",
              "two_batteries_both_low", "weak_charger_seen",
              "charger_stops", "lid", "clock_slept",
              "woke_by_said", "woke_by_before_signal", "sleeps_again", "by_hand_no_word", "sleeps_once",
              "clock_slept_again", "opened_stays_awake", "early_slept", "early_wake_is_no_clock", "no_alarm_at_a_charger",
              "slept_unplugged", "alarm_set_before_sleep", "slept",
              "charger_in_sleep_stops", "slept_again", "too_low_to_sleep", "lid_open", "awake_at_4_stays",
              "persons_line_held"]
    crit = ("With a made-up battery in the kernel's shape: the guard says the charge, holds an alarm that would wake a "
            "sleeping computer, warns at 8 %, turns nothing off at 2 % while a block of the system's own is held, and "
            "forgets all at a charger; after a sleep with the lid closed it does nothing with a charger come, and "
            "at 4 % goes to turn off; opened and awake at 4 % it stays on; at 2 % it turns the computer off over a "
            "person's full block")
    d = overlay("EB1")
    v = vm(d, "EB1")
    v.start()
    result, off = "", False
    try:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "empty-battery-guest.py"), "/run/eb1.py")
        v.run("systemctl is-system-running --wait >/dev/null; true", timeout=120)
        v.run("mkdir -p /run/eb1", check=True)
        mark = v.mark()
        v.run("systemd-run --collect --unit=eb1 -p StandardOutput=file:/run/eb1/log -p StandardError=inherit "
              "python3 /run/eb1.py", check=True)
        p, _ = v.wait([r"eb1: emptying", r"eb1: still on"], 420, since=mark)
        if p is None:
            _, result = v.run("cat /run/eb1/result; tail -n 60 /run/eb1/log", timeout=60)
        else:
            result = grep(v, r"eb1: results|eb1-fail: ", n=30)
            end = time.time() + 120
            while time.time() < end and v.alive():
                p, _ = v.wait([r"eb1: still on"], 2, since=mark)
                if p:
                    break
            off = not v.alive()
    finally:
        v.stop()
    got = dict(re.findall(r"([a-z_0-9]+)=(ok|fail)", result))
    record("EB1", "An empty battery turns the computer off", crit,
           off and "setup" not in got and all(got.get(c) == "ok" for c in checks), f"off={off}\n{result}\n{tail(v)}")
