"""integrity_dev.py: the development door. Part of integrity.py, which lists its files."""
import os
import re
import shutil
import subprocess
import tempfile
import time

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402
import person_times  # noqa: E402


DEV_CRED = "rouge.dev.authorized_keys"


def host_key(port=DEV_PORT):
    """The guest's ed25519 host key as ssh-keyscan reads it."""
    r = subprocess.run(["ssh-keyscan", "-p", str(port), "-t", "ed25519", "-T", "10", "127.0.0.1"],
                       text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    return r.stdout.strip()


# What the dev image shows about its test account, asked over SSH.
DEV_USER_CHECK = ("for i in $(seq 120); do s=$(systemctl show -P ActiveState rouge-dev-user.service); "
                  "[ \"$s\" = active ] || [ \"$s\" = failed ] && break; sleep 1; done; "
                  "echo \"unit $(systemctl show -P ActiveState rouge-dev-user.service) $(systemctl show -P Result rouge-dev-user.service)\"; "
                  "echo \"folder $(mountpoint -q /home/dev && echo open || echo closed)\"; "
                  "u=$(id -u dev 2>/dev/null); echo \"uid ${u:-none}\"; "
                  # The manager is "activating" until its own start-up jobs are done, a few
                  # seconds after the unit that signs the account in: wait for it (seen as a
                  # failure of start 1 in base run 50458811150, 13 s after the VM started).
                  "for i in $(seq 60); do m=$(systemctl show -P ActiveState user@${u:-0}.service); "
                  "[ \"$m\" = active ] || [ \"$m\" = failed ] && break; sleep 1; done; echo \"manager-wait $i\"; "
                  "echo \"manager $(systemctl show -P ActiveState user@${u:-0}.service)\"; "
                  "echo \"as-user $(systemd-run -M dev@ --user --wait -P -q sh -c 'id -un; echo $HOME' 2>&1 | tr '\\n' ' ')\"; "
                  # The text console of a machine without a network (T3146): what stands on it.
                  "for i in $(seq 30); do tr -d '\\0' < /dev/vcs3 | grep -q 'Back to the desktop.*#' && break; sleep 1; done; "
                  "echo \"console $(systemctl show -P ActiveState getty@tty3.service) $(tr -d '\\0' < /dev/vcs3 | grep -q 'Back to the desktop.*#' "
                  "&& echo shell || echo none)\"; "
                  "echo \"linger $(ls /var/lib/systemd/linger 2>&1 | tr '\\n' ' ')\"; "
                  "journalctl -b -o cat --no-pager -u rouge-dev-keys.service -u rouge-dev-user.service -u sshd.service 2>&1 | grep -v '^$' | tail -12")


def dev_user_ok(out):
    kv_ = dict(l.split(" ", 1) for l in out.splitlines() if " " in l)
    return (kv_.get("unit") == "active success" and kv_.get("folder") == "open"
            and kv_.get("manager") == "active" and kv_.get("console") == "active shell" and kv_.get("as-user", "").split()[:2] == ["dev", "/home/dev"])


# D2: what the boot does with credentials left on the ESP (recorded). They
# are planted from the running dev image, as anything that once ran on the
# machine with the TPM could: one sealed to the TPM with no PCR policy
# (tmpfiles.extra: a file in /run), one with systemd's null key (login.motd)
# and one in plain text under a name a stock unit imports (vconsole.keymap).
D2_PLANT = (
    "set -e; esp=$(bootctl --print-esp-path); mkdir -p \"$esp/loader/credentials\"; c=\"$esp/loader/credentials\"; "
    "printf 'f /run/rouge-it-esp-cred-tpm2 0644 root root - planted\\n' | "
    "systemd-creds encrypt --with-key=tpm2 --tpm2-pcrs= --name=tmpfiles.extra - \"$c/tmpfiles.extra.cred\" 2>&1; "
    "printf 'rouge-it null key\\n' | systemd-creds encrypt --with-key=null --name=login.motd - \"$c/login.motd.cred\" 2>&1; "
    "printf 'de\\n' > \"$c/vconsole.keymap.cred\"; ls -l \"$c\"")
D2_READ = (
    "echo \"tpm2-sealed tmpfiles.extra applied: $(test -e /run/rouge-it-esp-cred-tpm2 && echo yes || echo no)\"; "
    "echo \"null-key login.motd applied: $(test -e /etc/motd.d/50-provision.conf && echo yes || echo no)\"; "
    "echo \"plain vconsole.keymap: vconsole-setup $(systemctl show -P ActiveState systemd-vconsole-setup.service) "
    "$(systemctl show -P Result systemd-vconsole-setup.service)\"; "
    "echo \"tmpfiles-setup: $(systemctl show -P ActiveState systemd-tmpfiles-setup.service) $(systemctl show -P Result systemd-tmpfiles-setup.service)\"; "
    "ls -l /run/credentials/@encrypted 2>&1; "
    "journalctl -b -o cat --no-pager -u systemd-tmpfiles-setup.service -u systemd-vconsole-setup.service 2>&1 | grep -iE 'credential|decrypt|null' | head -10; "
    "tpm2_pcrread sha256:12 2>&1 | tail -1")


def t_dev():
    """D1 (and D2): the TEST/dev image reached over SSH from its first
    start with a key written on the ESP when the disk was made, no step in
    between; password logins refused; the test account dev signed in with
    its user manager; after a stop and a new start with a second key given
    through SMBIOS, the same host key, both keys, the account signed in
    again. D2 records what the boot does with credentials planted on the
    ESP (sealed to the TPM, null key, plain text)."""
    crit = ("Start 1 (key A in loader/credentials/rouge.dev.authorized_keys.cred on the ESP, written before the first "
            "start, nothing typed on the console): SSH as root with key A answers within 240 s of QEMU's start; a "
            "password login is refused; rouge-dev-user.service is active, /home/dev is open, dev's user manager is "
            "active and `systemd-run -M dev@ --user` runs as dev in /home/dev; terminal 3 has a root shell that says the way "
            "back to the desktop (T3146). Start 2 (QEMU stopped and started "
            "again on the same disk, firmware variables and TPM, key B given as systemd's ssh.authorized_keys.root "
            "through SMBIOS): SSH with key A and with key B, each with the host key recorded at start 1 checked "
            "strictly; the account signed in again")
    d = overlay("D1")
    tmp = tempfile.mkdtemp(prefix="rouge-it-dev-", dir=A.work)
    ev, ok = [], True
    try:
        ka, pa = ssh_keypair(tmp, "a")
        kb, pb = ssh_keypair(tmp, "b")
        with os_root(d) as (_top, _osroot, esp):
            c = os.path.join(esp, "loader", "credentials")
            os.makedirs(c, exist_ok=True)
            with open(os.path.join(c, DEV_CRED + ".cred"), "w") as f:
                f.write(f"# the test's key A\n{pa}\n")
        known = os.path.join(tmp, "known_hosts")
        v = vm(d, "D1", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        with v:
            secs, out = ssh_wait(v, ka, 240)
            ok &= secs is not None
            ev.append(f"-- start 1: SSH with key A (ESP) answered {secs} s after QEMU started; nothing typed" if secs
                      else f"-- start 1: SSH with key A did not answer in 240 s: {out}\n{tail(v)}")
            hk1 = host_key()
            with open(known, "w") as f:
                f.write(hk1 + "\n")
            ev.append(f"host key: {hk1.split(' ', 1)[-1][:90]}")
            rc, pw = ssh_try(ka, "true", extra=("-o", "PreferredAuthentications=password,keyboard-interactive",
                                                "-o", "PubkeyAuthentication=no"))
            # The server lists the methods it would take, whatever the client
            # may try (BatchMode keeps it from asking for a password).
            methods = re.search(r"Permission denied \(([^)]*)\)", pw)
            pw_refused = rc != 0 and methods is not None and methods.group(1) == "publickey"
            ok &= pw_refused
            ev.append(f"password login: rc {rc}, {pw!r} ({'refused' if pw_refused else 'NOT REFUSED'})")
            rc, u1 = ssh_try(ka, DEV_USER_CHECK, known=known, timeout=200)
            u1_ok = rc == 0 and dev_user_ok(u1)
            ok &= u1_ok
            ev.append(f"-- start 1: test account ({'ok' if u1_ok else 'NOT OK'})\n{u1}")
            ev.append(f"console lines of rouge-dev:\n{grep(v, r'rouge-dev: ', 10)}")
            rc, plant = ssh_try(ka, D2_PLANT, known=known)
            ev.append(f"-- D2 planted on the ESP (rc {rc}):\n{plant}")
            person_times.order(v, "off")
            ssh_try(ka, "systemctl poweroff", known=known, timeout=15)
            for _ in range(120):
                if not v.alive():
                    break
                time.sleep(1)
        # Start 2: a new QEMU on the same disk, variables and TPM.
        v.extra_args = smbios_cred("ssh.authorized_keys.root", pb + "\n")
        with v:
            secs, out = ssh_wait(v, kb, 240, known=known)
            ok &= secs is not None
            ev.append(f"-- start 2: SSH with key B (SMBIOS, systemd's own credential), host key checked strictly: "
                      + (f"answered after {secs} s" if secs else f"NO ANSWER: {out}\n{tail(v)}"))
            rc, out = ssh_try(ka, "true", known=known)
            ok &= rc == 0
            ev.append(f"key A (ESP) at start 2, host key checked strictly: rc {rc} {out}")
            hk2 = host_key()
            same = bool(hk1) and hk1 == hk2
            ok &= same
            ev.append(f"host key the same as at start 1: {same}")
            rc, u2 = ssh_try(kb, DEV_USER_CHECK, known=known, timeout=200)
            u2_ok = rc == 0 and dev_user_ok(u2)
            ok &= u2_ok
            ev.append(f"-- start 2: test account ({'ok' if u2_ok else 'NOT OK'})\n{u2}")
            rc, d2 = ssh_try(kb, D2_READ, known=known)
            person_times.order(v, "off")
            ssh_try(kb, "systemctl poweroff", known=known, timeout=15)
            for _ in range(120):
                if not v.alive():
                    break
                time.sleep(1)
        record("D1", "Dev image: SSH from the first start with a key given when the disk was made; host key kept; "
               "the test account signed in", crit, ok, "\n".join(ev))
        record("D2", "TEST/dev image (imports credentials, for its door): which credentials left on the ESP the boot "
               "applies (recorded; the product imports none: PC)",
               "Recorded: a credential sealed to the machine's TPM with no PCR policy (tmpfiles.extra), one with the "
               "null key (login.motd) and one in plain text under a stock name (vconsole.keymap), planted from the "
               "running system at start 1, as read at start 2", "recorded", d2)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


# What a start of the dev image with no TPM shows about the machine ID and
# the waits (D3). The wait of each unit is read from the journal: from its
# "Starting" line to its first "Finished" or "Failed" line.
NO_TPM_CHECK = (
    "for i in $(seq 90); do s=$(systemctl show -P ActiveState rouge-machine-area.service); "
    "[ \"$s\" = active ] || [ \"$s\" = failed ] && break; sleep 1; done; "
    "echo \"tpm $(ls /dev/tpmrm* 2>/dev/null | tr '\\n' ' ')\"; "
    "echo \"id $(cat /etc/machine-id)\"; "
    "echo \"kept $(head -c 64 /var/lib/rouge/machine/machine-id 2>/dev/null | head -1)\"; "
    "echo \"kept-stat $(stat -c '%a %u %F %s' /var/lib/rouge/machine/machine-id 2>&1)\"; "
    "echo \"source $(cat /run/rouge/machine-id-source 2>&1)\"; "
    "echo \"keep $(systemctl show -P ActiveState rouge-machine-id-keep.service) $(systemctl show -P Result rouge-machine-id-keep.service)\"; "
    "echo \"journals $(ls /var/log/journal 2>/dev/null | grep -c -E '^[0-9a-f]{32}$')\"; "
    "echo \"area $(systemctl show -P ActiveState rouge-machine-area.service) $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)\"; "
    # The dev user's unit waits for the area; when the area has failed it
    # never leaves inactive, so it is not waited for then.
    "for i in $(seq 60); do s=$(systemctl show -P ActiveState rouge-dev-user.service); "
    "[ \"$s\" = active ] || [ \"$s\" = failed ] && break; "
    "[ \"$(systemctl show -P ActiveState rouge-machine-area.service)\" = failed ] && break; sleep 1; done; "
    "echo \"devuser $(systemctl show -P ActiveState rouge-dev-user.service) $(systemctl show -P Result rouge-dev-user.service)\"; "
    "echo \"account $(journalctl -b -o cat --no-pager -u rouge-dev-user.service | grep -oE 'test account dev (made|signed in)' | tr '\\n' ',')\"; "
    "echo \"keeper $(journalctl -b -o cat --no-pager -u rouge-machine-area.service | sed -n 's/^rouge-machine-area: keeper: \\([a-z0-9-]*\\)$/\\1/p' | head -1)\"; "
    "echo \"warning $(journalctl -b -p crit -o cat --no-pager -u rouge-machine-area.service | grep -c 'NOT protected against anyone holding this disk')\"; "
    "echo \"maker $(cat /var/lib/rouge/machine/machine.area.keeper 2>&1)\"; "
    "echo \"made-by $(journalctl -b -o cat --no-pager -u rouge-machine-area.service | grep -o 'made by [a-z0-9-]*; [a-z0-9-]* answers now' | head -1)\"; "
    "for u in rouge-machine-id rouge-machine-area rouge-machine-id-keep; do echo \"== $u\"; "
    "journalctl -b -o short-monotonic --no-pager -u $u.service 2>&1 | grep -v '^-- ' | tail -24; done")


def unit_wait(out, unit):
    """Seconds from a unit's "Starting" journal line to its first "Finished"
    or "Failed" line, in NO_TPM_CHECK's output; None if not found."""
    t0 = None
    sec = out.split(f"== {unit}\n", 1)[-1].split("\n== ", 1)[0] if f"== {unit}\n" in out else ""
    for line in sec.splitlines():
        m = re.match(r"\[\s*([0-9.]+)\]", line)
        if not m:
            continue
        if t0 is None and "Starting " in line:
            t0 = float(m.group(1))
        elif t0 is not None and re.search(r"Finished |Failed to start |Failed with result", line):
            return round(float(m.group(1)) - t0, 2)
    return None


def no_tpm_waits_ok(r):
    """D3: nothing waited for a TPM at this start. Before T260 the machine
    ID's step waited 5 s for one and the area's 10 s, so each limit sits
    under the wait it rules out: 4 s for the machine ID's step, 8 s for the
    area's unit. A tighter limit judged the runner, not the image: the
    area's unit makes the area at a disk's first start (2.6 s, base run
    50729738121), and a later start that waited for nothing took 2.02 and
    2.12 s on a loaded runner (base run 50761201774) against 0.5 to 1 s
    otherwise. Both failed a limit of 2 s."""
    wid, war = r.get("wait-id"), r.get("wait-area")
    return wid is not None and war is not None and wid < 4 and war < 8


def t_no_tpm():
    """D3: the dev image on a machine with no TPM at all (as under Apple's
    Virtualization framework, or a PC without one; task T260). The machine
    ID is made once and kept on @machine, the same at every start of the
    disk and different on another disk; nothing waits for a TPM that the
    firmware says is not there; a kept ID that is not valid is refused with
    a message and left as it is, not replaced. With the stand-in keeper
    `none` (stage 3), the machine area opens there too: the test account is
    made at the first start and signed in again at the next, the SSH host
    key kept in the area is the same, and the area says loudly that it is
    not protected. The same disk later started with a TPM: tpm2 is the
    keeper, and the area made by none does not open, with a message that
    names both."""
    title = ("Dev image with no TPM at all: a stable machine ID kept on @machine, no wait for a TPM; the machine "
             "area, the test account and the SSH host key kept through the stand-in keeper")
    crit = ("Disk X, two starts with no TPM device: SSH with key A (ESP) answers within 300 s; /etc/machine-id is "
            "the same at both starts and equals /var/lib/rouge/machine/machine-id (mode 600, owner root, a regular "
            "file of 33 bytes); rouge-machine-id-keep.service succeeded; rouge-machine-id (initrd) takes under "
            "4 s from start to end and rouge-machine-area under 8 s (each limit under the wait for a TPM that "
            "it rules out, 5 s and 10 s); the journal's machine folders on @machine "
            "do not grow from start 1 to start 2. Disk Y (another copy of the same image), start 1 with no TPM: "
            "another machine ID. Disk Y, start 2, after its kept ID was overwritten with text that is not an ID: "
            "the machine still starts (SSH answers), rouge-machine-id-keep.service has failed, the file is left "
            "as it was, and the ID of that start is not kept; disk Y's SSH host key at start 1 is not disk X's. The "
            "check run over SSH exits 0 at every start. Disk X, both starts (stand-in keeper, T260 stage 3): "
            "the machine area is open with keeper none, the critical line 'NOT protected against anyone holding "
            "this disk' is in the journal (counted: at least 1), rouge-dev-user.service succeeded, the test account dev was made at start "
            "1 and only signed in at start 2, the area's maker file says none, and the SSH host key read with "
            "ssh-keyscan is the same at both starts. Disk X, start 3, with a TPM: the keeper is tpm2, the machine "
            "area stays closed, and its message is 'made by none; tpm2 answers now'")
    tmp = tempfile.mkdtemp(prefix="rouge-it-notpm-", dir=A.work)
    ev, ok = [], True

    def start(v, label):
        nonlocal ok
        with v:
            secs, out = ssh_wait(v, ka, 300)
            if not secs:
                ok = False
                ev.append(f"-- {label}: SSH did not answer in 300 s: {out}\n{tail(v)}")
                return {}
            rc, st = ssh_try(ka, NO_TPM_CHECK, timeout=150)
            if rc != 0:
                ok = False
                ev.append(f"-- {label}: the check over SSH exited {rc}")
            hk = host_key()
            person_times.order(v, "off")
            ssh_try(ka, "systemctl poweroff", timeout=15)
            for _ in range(120):
                if not v.alive():
                    break
                time.sleep(1)
        kv_ = dict(l.split(" ", 1) for l in st.splitlines() if " " in l and not l.startswith(("==", "[")))
        kv_["hostkey"] = hk.split(" ", 1)[-1]
        kv_["wait-id"] = unit_wait(st, "rouge-machine-id")
        kv_["wait-area"] = unit_wait(st, "rouge-machine-area")
        ev.append(f"-- {label}: SSH after {secs} s\n{st}\nhost key: {kv_['hostkey'][:90]}\n"
                  f"waits: machine ID {kv_['wait-id']} s, area {kv_['wait-area']} s")
        return kv_

    try:
        ka, pa = ssh_keypair(tmp, "a")
        disks = []
        for name in ("D3", "D3b"):
            d = overlay(name)
            with os_root(d) as (_top, _osroot, esp):
                c = os.path.join(esp, "loader", "credentials")
                os.makedirs(c, exist_ok=True)
                with open(os.path.join(c, DEV_CRED + ".cred"), "w") as f:
                    f.write(f"# the test's key A\n{pa}\n")
            disks.append(d)
        vx = vm(disks[0], "D3", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        vx.tpm_dir = None
        x1 = start(vx, "disk X, start 1")
        x2 = start(vx, "disk X, start 2")
        good_id = re.compile(r"^[0-9a-f]{32}$")
        same = bool(good_id.match(x1.get("id", ""))) and x1.get("id") == x2.get("id")
        kept = x2.get("kept") == x2.get("id") and x2.get("kept-stat", "").startswith("600 0 regular file 33")
        keep_ok = x1.get("keep") == "active success" and x2.get("keep") == "active success"
        waits = no_tpm_waits_ok(x1) and no_tpm_waits_ok(x2)
        journals = x1.get("journals") is not None and x1.get("journals") == x2.get("journals")
        ev.append(f"disk X: same ID at both starts {same}; kept on @machine as root-only file {kept}; keep unit "
                  f"succeeded {keep_ok}; no wait {waits}; journal folders {x1.get('journals')} then {x2.get('journals')}")
        ok &= same and kept and keep_ok and waits and journals
        # The stand-in keeper (stage 3): the area, the account, the host key.
        area_ok = all(r.get("area") == "active open" and r.get("keeper") == "none"
                      and r.get("warning", "").isdigit() and int(r["warning"]) >= 1
                      and r.get("devuser") == "active success" and r.get("maker") == "none" for r in (x1, x2))
        account = (x1.get("account", "").startswith("test account dev made")
                   and x2.get("account") == "test account dev signed in,")
        hostkey = bool(x1.get("hostkey")) and x1.get("hostkey") == x2.get("hostkey")
        ev.append(f"disk X, keeper none: area open with the warning at both starts {area_ok}; account made then "
                  f"signed in again {account}; the same SSH host key {hostkey}")
        ok &= area_ok and account and hostkey
        vy = vm(disks[1], "D3b", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        vy.tpm_dir = None
        y1 = start(vy, "disk Y, start 1")
        other = bool(good_id.match(y1.get("id", ""))) and y1.get("id") != x1.get("id") and y1.get("kept") == y1.get("id")
        # Each disk's host key is its own (made in its own area).
        other_key = bool(y1.get("hostkey")) and y1.get("hostkey") != x1.get("hostkey")
        ev.append(f"disk Y: another ID, kept {other}; another SSH host key {other_key}")
        ok &= other and other_key
        bad = "not a machine ID\n"
        with os_root(disks[1]) as (top, _osroot, _esp):
            kf = os.path.join(top, "@machine", "machine-id")
            if os.path.exists(kf):
                with open(kf, "w") as f:
                    f.write(bad)
            ev.append(f"disk Y: {kf} overwritten with {bad!r}: {os.path.exists(kf)}")
        # Disk X once more, now with a TPM: the machine chooses tpm2, and the
        # area made by none does not open; the message names both.
        vt = vm(disks[0], "D3c", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        x3 = start(vt, "disk X, start 3, with a TPM")
        named = (x3.get("keeper") == "tpm2" and x3.get("area", "").endswith("closed")
                 and x3.get("made-by") == "made by none; tpm2 answers now")
        ev.append(f"disk X with a TPM: keeper tpm2, area closed, the message names both {named}")
        ok &= named
        y2 = start(vy, "disk Y, start 2 (kept ID not valid)")
        refused = (bool(y2) and y2.get("keep", "").startswith("failed") and y2.get("kept") == bad.strip()
                   and y2.get("id") != y1.get("id"))
        ev.append(f"disk Y, start 2: started, keep unit failed, file left as it was, ID not kept: {refused}")
        ok &= refused
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    record("D3", title, crit, ok, "\n".join(ev))


def t_product_dev_door():
    """PD: the product image refuses the development door. Given every way
    a key reaches the dev image (the ESP file, systemd's own credential
    through SMBIOS) and the SSH generator's credentials (ssh.listen,
    ssh.ephemeral-authorized_keys-all), it takes no SSH connection and logs
    nobody in automatically."""
    if not A.product_disk:
        return
    crit = ("With key A in rouge.dev.authorized_keys on the ESP and given through SMBIOS as rouge.dev.authorized_keys, "
            "ssh.authorized_keys.root and ssh.ephemeral-authorized_keys-all, and ssh.listen=22: a login prompt "
            "appears with no automatic login, and no SSH login with key A succeeds through the forwarded port in "
            "the 90 s after it")
    d = overlay("PD", base=A.product_disk)
    tmp = tempfile.mkdtemp(prefix="rouge-it-pd-", dir=A.work)
    try:
        ka, pa = ssh_keypair(tmp, "a")
        with os_root(d) as (_top, _osroot, esp):
            c = os.path.join(esp, "loader", "credentials")
            os.makedirs(c, exist_ok=True)
            with open(os.path.join(c, DEV_CRED + ".cred"), "w") as f:
                f.write(pa + "\n")
        pvars = None
        if A.product_keys:
            pvars = os.path.join(A.work, "vars-PD.fd")
            vmtest.enrolled_vars(A.product_keys, pvars)
        args = (smbios_cred(DEV_CRED, pa + "\n") + smbios_cred("ssh.authorized_keys.root", pa + "\n")
                + smbios_cred("ssh.ephemeral-authorized_keys-all", pa + "\n") + smbios_cred("ssh.listen", "22"))
        with vm(d, "PD", vars_file=pvars, netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22", extra_args=args) as v:
            p, _ = v.wait([r"login:"], 300)
            auto = bool(re.search(r"automatic login", v.text()))
            tries, got_in, last = 0, False, ""
            end = time.time() + 90
            while time.time() < end and v.alive():
                rc, last = ssh_try(ka, "true", timeout=20)
                tries += 1
                if rc == 0:
                    got_in = True
                    break
                time.sleep(5)
        record("PD", "Product image: no SSH and no test account, whatever key it is given (task T216)", crit,
               p is not None and not auto and not got_in and tries > 0,
               f"login prompt: {p is not None}; automatic login: {auto}\nSSH attempts: {tries}; got in: {got_in}; "
               f"last answer: {last!r}\n{tail(v, 10)}")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
