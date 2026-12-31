"""integrity_credentials.py: what reaches the product image from outside its signed UKI. Part of
integrity.py, which lists its files."""
import glob
import os
import re
import shutil
import tempfile
import time
import traceback
import platform  # noqa: E402

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402
import person_times  # noqa: E402
import kargs  # noqa: E402  (os/tools/kargs.py: the reading of systemd.import_credentials=)


# PC, PA and PE (task T218): what reaches a product image from the ESP and
# from the machine, past its signed UKI. The product has no shell, so each
# thing planted announces itself on the serial console if it takes effect:
#  - a credential is a tmpfiles.extra whose one line writes a marker to
#    /dev/kmsg (tmpfiles reads only that name, so one way in per start);
#  - an add-on carries rouge.it.addon=<which> beside its other arguments,
#    seen on the kernel's "Kernel command line:" line;
#  - an extension image carries a tmpfiles.d file that writes its marker
#    (systemd-sysext and systemd-confext run before systemd-tmpfiles-setup).
# Every way in is first shown to work, on the TEST image (which imports, for
# its dev door) or on the product itself (add-ons signed with its db key; the
# SMBIOS string that turns the import back on), so that "nothing happened" on
# the product means refused and not "the plant was broken". (system.hostname
# and login.issue show nothing on our images: /etc/hostname is set, and
# agetty does not show issue.d; seen in base run 50439350061.)
#
# A result passes only when every one of its mandatory checks ran and held;
# a check not reached, an SSH command that failed, or an exception, fails it.
#
# Each product start runs on a fresh copy of the TPM state taken right after
# the credentials were sealed: on one TPM shared across many starts of two
# images, the product's control once found the TPM in dictionary-attack
# lockout ("Failed to unseal secret using TPM2: No locks available", base run
# 50459389135), which would also make a refusal mean nothing.

PC_ESP = "rouge-it-esp-global-credential-applied"
PC_UKI = "rouge-it-esp-uki-credential-applied"
PC_SMBIOS = "rouge-it-smbios-credential-applied"
PC_FWCFG = "rouge-it-fwcfg-credential-applied"
PC_EXTRA = "io.systemd.stub.kernel-cmdline-extra="
PC_SKIP = "systemd.import_credentials=no is set, skipping importing of credentials."
# What PID 1 says first, once in the initrd and once on the root: three lines,
# one after the other. A serial console loses some letters now and then (run
# 52439662278), and one line of the three is enough to know a start by.
PC_PID1 = r"systemd\[1\]: (?:systemd \S+ running in system mode|Detected virtualization|Detected architecture)"
PC_IMPORTED = r"systemd\[1\]: (Received (untrusted|regular) credentials|Acquired \d+ regular credentials)"
PC_SB = "Secure boot enabled"  # the kernel's own line (arch/x86, efi)
PC_ADDONS = {  # name: (where, signed by)
    "unsigned-global": ("loader/addons", None),
    "unsigned-uki": ("extra.d", None),
    "selfsigned-global": ("loader/addons", "self"),
    "selfsigned-uki": ("extra.d", "self"),
    "db-global": ("loader/addons", "db"),
    "db-uki": ("extra.d", "db"),
}
PC_EXTS = {  # name: (kind, where); the image file is <name>.<kind>.raw
    "rouge-it-sx-global": ("sysext", "loader/extensions"),
    "rouge-it-sx-uki": ("sysext", "extra.d"),
    "rouge-it-cx-global": ("confext", "loader/extensions"),
    "rouge-it-cx-uki": ("confext", "extra.d"),
}
# For the control on the TEST image: a sysext merged by hand with a policy
# that lets unsigned images in (the image's drop-ins refuse every image).
PC_PERMISSIVE = "root=unprotected+absent:usr=unprotected+absent"


def pc_line(marker):
    # The argument ends in an escaped newline, which tmpfiles writes: a
    # /dev/kmsg record without one is held open by the kernel as a possible
    # continuation and is not shown (dmesg, the console) until some other
    # record arrives, so a count read straight after it raced (T269).
    return f"w /dev/kmsg - - - - {marker}\\n\n"


def pc_ext_marker(name):
    return f"{name}-merged"


def pc_smbios():
    return smbios_cred("tmpfiles.extra", pc_line(PC_SMBIOS))


def pc_fwcfg(d):
    """fw_cfg takes the value from a file (QEMU's string= has no way to give
    a newline)."""
    f = os.path.join(d, "fwcfg-tmpfiles.extra")
    with open(f, "w") as fh:
        fh.write(pc_line(PC_FWCFG))
    return ["-fw_cfg", f"name=opt/io.systemd.credentials/tmpfiles.extra,file={f}"]


def since(v, m):
    """The console text after mark m (vmtest.VM.mark)."""
    with v.lock:
        return v.buf[m:].decode("utf-8", "replace").replace("\r", "")


def pc_starts(text):
    """Where PID 1 starts: the first of its lines that stand together."""
    starts, last = [], None
    for x in re.finditer(PC_PID1, text):
        if last is None or x.start() - last > 1500:
            starts.append(x.start())
        last = x.start()
    return starts


def pc_reading(text):
    """What one start shows: Secure Boot, the kernel command line and its
    credential switch read as PID 1 reads it, PID 1's skip line in the initrd
    and on the root (told apart by PID 1's start lines), whether PID 1 took
    any credential in, add-on arguments, and which markers appear."""
    m = re.search(r"Kernel command line: ([^\n]*)", text)
    args = kargs.split(m.group(1)) if m else []
    starts = pc_starts(text)
    skips = [x.start() for x in re.finditer(re.escape(PC_SKIP), text)]
    if len(starts) >= 2:
        initrd = sum(starts[0] < s < starts[1] for s in skips)
        root = sum(s > starts[1] for s in skips)
    else:
        initrd = root = None
    return {"sb": PC_SB in text,
            "cmdline": m.group(1).strip() if m else None,
            "switch": kargs.switch_values(args), "import": kargs.verdict(args) if m else None,
            "pid1_starts": len(starts), "skip_initrd": initrd, "skip_root": root,
            "imported": len(re.findall(PC_IMPORTED, text)),
            "addons": [a for a in args if a.startswith("rouge.it.addon=")],
            "seen": {k: k in text for k in [PC_ESP, PC_UKI, PC_SMBIOS, PC_FWCFG] + [pc_ext_marker(n) for n in PC_EXTS]}}


def pc_closed(r):
    """The product as it must be: Secure Boot on; the switch on its command
    line exactly once, =no; PID 1 skipping the import once in the initrd and
    once on the root; no credential taken in."""
    return (r["sb"] and r["cmdline"] is not None and r["switch"] == ["systemd.import_credentials=no"]
            and r["skip_initrd"] == 1 and r["skip_root"] == 1 and r["imported"] == 0)


def pc_build_exts(d):
    """The four unsigned extension images (ext4, no verity, no signature),
    each correctly labelled (extension-release ID=_any) and carrying a
    tmpfiles.d file that writes its marker to /dev/kmsg."""
    out = {}
    for name, (kind, _where) in PC_EXTS.items():
        tree = os.path.join(d, f"tree-{name}")
        top = "usr/lib" if kind == "sysext" else "etc"
        rel = os.path.join(tree, top, "extension-release.d")
        os.makedirs(rel)
        for n in (name, f"{name}.{kind}"):
            with open(os.path.join(rel, f"extension-release.{n}"), "w") as f:
                f.write("ID=_any\n")
        os.makedirs(os.path.join(tree, top, "tmpfiles.d"))
        with open(os.path.join(tree, top, "tmpfiles.d", f"zz-{name}.conf"), "w") as f:
            f.write(pc_line(pc_ext_marker(name)))
        img = os.path.join(d, f"{name}.{kind}.raw")
        sh("mkfs.ext4", "-q", "-d", tree, img, "4M")
        out[name] = img
    return out


def pc_build_addons(d):
    """The six add-ons, built by ukify from systemd's add-on stub for this
    machine's architecture (in the sealing tools, as for the UKI): unsigned,
    self-signed, and signed with the product's db key (the control). Each
    carries rouge.it.addon=<name> and systemd.import_credentials=yes."""
    keys = A.product_keys or A.keys
    key, _crt = attacker_key()
    efi_arch = {"x86_64": "x64", "aarch64": "aa64"}[platform.machine()]
    out = {}
    for name, (_where, signer) in PC_ADDONS.items():
        sign = []
        if signer == "self":
            sign = ["--signtool", "systemd-sbsign", "--secureboot-private-key", "/a/a.key",
                    "--secureboot-certificate", "/a/a.crt"]
        elif signer == "db":
            sign = ["--signtool", "systemd-sbsign", "--secureboot-private-key", "/k/db.key",
                    "--secureboot-certificate", "/k/db.crt"]
        sh("podman", "run", "--rm", "--network", "none",
           "-v", f"{os.path.dirname(key)}:/a:ro", "-v", f"{keys}:/k:ro", "-v", f"{d}:/p",
           "--rootfs", f"{os.path.abspath(A.tools)}:O",
           "ukify", "build", "--stub", f"/usr/lib/systemd/boot/efi/addon{efi_arch}.efi.stub",
           "--cmdline", f"rouge.it.addon={name} systemd.import_credentials=yes",
           "--output", f"/p/{name}.addon.efi", *sign)
        out[name] = os.path.join(d, f"{name}.addon.efi")
    return out


def pc_clear(esp):
    """Take everything this test plants off the ESP (the dev door's own
    credential stays)."""
    for f in glob.glob(os.path.join(esp, "loader", "credentials", "tmpfiles.extra.cred")):
        os.unlink(f)
    for dd in [os.path.join(esp, "loader", "addons"), os.path.join(esp, "loader", "extensions")] + \
              [u + ".extra.d" for u in esp_ukis(esp)]:
        shutil.rmtree(dd, ignore_errors=True)


def pc_ext_path(name):
    """Shell path of one planted extension image on the running TEST image's ESP."""
    kind, where = PC_EXTS[name]
    if where == "extra.d":
        return f"$(ls $(bootctl --print-esp-path)/EFI/Linux/bootc/*.efi.extra.d/{name}.{kind}.raw | head -1)"
    return f"$(bootctl --print-esp-path)/{where}/{name}.{kind}.raw"


class Verdicts:
    """Mandatory checks per result: a result passes only if each was noted
    and held."""

    def __init__(self, required):
        self.required = required
        self.done = {tid: {} for tid in required}
        self.ev = {tid: [] for tid in required}

    def note(self, tid, key, good, line):
        good = bool(good)
        self.done[tid][key] = self.done[tid].get(key, True) and good
        self.ev[tid].append(("" if good else "FAIL: ") + line)

    def passed(self, tid):
        missing = [k for k in self.required[tid] if k not in self.done[tid]]
        if missing:
            self.ev[tid].append(f"FAIL: checks not reached: {missing}")
        return not missing and all(self.done[tid].values())


def t_product_credentials():
    """PC, PA and PE (task T218): the product image takes nothing from outside
    its signed UKI: no system credential (from the ESP, global or beside the
    UKI, sealed to the machine's TPM; from SMBIOS; from fw_cfg), no add-on
    that its db did not sign, no extension image."""
    crit_pc = ("Controls: on the TEST image one start per way in, each credential applies (global ESP, ESP beside "
               "the UKI, both sealed to the TPM with no PCR policy; SMBIOS; fw_cfg); on the product, the SMBIOS "
               f"string {PC_EXTRA}systemd.import_credentials=yes makes the planted global credential apply. "
               "Product image, one start per way in, each on the TPM state the credentials were sealed with: "
               "Secure Boot on, a login prompt, the credential does not apply, PID 1 takes no credential in, its "
               "command line carries systemd.import_credentials=no exactly once, and PID 1 says it skips the "
               "import once in the initrd and once on the root")
    crit_pa = ("Control: add-ons signed with the product's db key, in loader/addons and beside the UKI, carrying "
               "systemd.import_credentials=yes, are taken and make the planted global credential apply (a signer "
               "in db can undo the switch: the recorded limit). Product image, Secure Boot on: the same add-ons "
               "unsigned and self-signed, in both places, change nothing: none of their arguments on the command "
               "line, the switch exactly [no], the planted credential does not apply")
    crit_pe = ("Controls on the TEST image, for each of the four images one by one (two sysext, two confext; "
               "global and beside the UKI): the tool lists it, the image's policy drop-in refuses it (the tool's "
               "own exit status and refusal line), and its tmpfiles.d line writes its marker (sysext: merged by "
               "hand with a permissive policy; confext: read from the image mounted by systemd-dissect, since a "
               "confext merge does not show in our overlay /etc). TEST image started with the four on its ESP: "
               "neither tool shows anything merged, /.extra is not there on the root, no marker. Product image, "
               "Secure Boot on, the four on its ESP: a login prompt, no marker. Not observed by this test: that "
               "systemd-stub picked the images up into the initrd")
    V = Verdicts({
        "PC": ["sealed", "t-esp", "t-uki", "t-smbios", "t-fwcfg", "p-esp", "p-uki", "p-smbios", "p-fwcfg", "p-control"],
        "PA": ["p-bad", "p-db"],
        "PE": ["t-boot"] + [f"t-{n}" for n in PC_EXTS] + ["t-start3", "p-exts"],
    })
    titles = {
        "PC": "Product image: no system credential imported from the ESP (global or beside the UKI, TPM-sealed), "
              "SMBIOS or fw_cfg (task T218)",
        "PA": "Product image: no add-on that its db did not sign changes its command line (task T218)",
        "PE": "Product image: unsigned system and configuration extensions on the ESP are not merged "
              "(task T218, spec 21 section 2.7)",
    }
    crits = {"PC": crit_pc, "PA": crit_pa, "PE": crit_pe}
    tmp = None
    try:
        if not A.product_disk or not A.disk:
            raise RuntimeError(f"not run: {'the product disk' if not A.product_disk else 'the TEST disk'} "
                               "was not given to this job")
        tmp = tempfile.mkdtemp(prefix="rouge-it-pc-", dir=A.work)
        exts = pc_build_exts(tmp)
        addons = pc_build_addons(tmp)
        k, pub = ssh_keypair(tmp, "pc")
        key_arg = smbios_cred("ssh.authorized_keys.root", pub + "\n")
        dt = overlay("PC-t")
        vt = vm(dt, "PC-t", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22", extra_args=key_arg)

        def ssh(tid, key, cmd, timeout=120):
            """One SSH command on the running TEST image; its exit status is a check."""
            rc, out = ssh_try(k, cmd, timeout=timeout)
            if rc != 0:
                V.note(tid, key, False, f"SSH command failed (rc {rc}): {cmd}\n{out}")
            return rc, out

        def test_start(extra, then=None):
            """One start of the TEST image; `then()` runs once SSH answers."""
            vt.extra_args = key_arg + extra
            m = vt.mark()
            with vt:
                secs, _ = ssh_wait(vt, k, 240)
                if secs and then:
                    then()
                time.sleep(2)
                r = pc_reading(since(vt, m))
                if secs:
                    person_times.order(vt, "off")
                    ssh_try(k, "systemctl poweroff", timeout=15)
                for _ in range(120):
                    if not vt.alive():
                        break
                    time.sleep(1)
            return secs, r

        # Start 1: seal both credentials to this TPM (no PCR policy), as
        # anything that once had root and the TPM could; plant the global one.
        seal = ("set -e; e=$(bootctl --print-esp-path); mkdir -p $e/loader/credentials; "
                f"printf '%s' '{pc_line(PC_ESP)}' | systemd-creds encrypt --with-key=tpm2 --tpm2-pcrs= "
                "--name=tmpfiles.extra - $e/loader/credentials/tmpfiles.extra.cred; "
                f"printf '%s' '{pc_line(PC_UKI)}' | systemd-creds encrypt --with-key=tpm2 --tpm2-pcrs= "
                "--name=tmpfiles.extra - $e/loader/rouge-it-uki.cred.hold; sync")
        secs, _ = test_start([], lambda: V.note("PC", "sealed", ssh("PC", "sealed", seal)[0] == 0,
                                                "TEST start 1: two credentials sealed to the TPM"))
        V.note("PC", "sealed", secs, f"TEST start 1: SSH after {secs} s")
        tpm_snap = os.path.join(A.work, "tpm-PC-sealed")
        shutil.rmtree(tpm_snap, ignore_errors=True)
        shutil.copytree(vt.tpm_dir, tpm_snap, ignore=shutil.ignore_patterns("sock", "*.sock"))
        creds = {}
        with os_root(dt) as (_top, _osroot, esp):
            for nm, rel in (("global", "loader/credentials/tmpfiles.extra.cred"),
                            ("uki", "loader/rouge-it-uki.cred.hold")):
                if os.path.exists(os.path.join(esp, rel)):
                    creds[nm] = os.path.join(tmp, f"cred-{nm}")
                    shutil.copyfile(os.path.join(esp, rel), creds[nm])
            if os.path.exists(os.path.join(esp, "loader/rouge-it-uki.cred.hold")):
                os.unlink(os.path.join(esp, "loader/rouge-it-uki.cred.hold"))
            placed = [pc_place(esp, where, f"{nm}.{kind}.raw", exts[nm]) for nm, (kind, where) in PC_EXTS.items()]
        V.ev["PE"].append(f"planted on the TEST image's ESP: {placed}")
        if len(creds) != 2:
            raise RuntimeError(f"the sealed credentials were not found on the TEST image's ESP: {sorted(creds)}")

        # Start 2: the global credential applies. With the four images on its
        # ESP: nothing merged at boot, no /.extra; then each image, one by
        # one, is listed, refused by the image's policy, and shown to write
        # its marker when let in by hand.
        def start2():
            rc, out = ssh("PE", "t-boot", "systemd-sysext status --no-pager; echo ==; systemd-confext status --no-pager; "
                                          "echo ==; test ! -e /.extra && echo no-extra; "
                                          "echo ==; dmesg | grep -- '-merged' || true")
            if rc == 0:
                parts = out.split("==")
                rows = [l.split() for p in parts[:2] for l in p.strip().splitlines()[1:] if l.strip()]
                nothing = bool(rows) and all(len(r) >= 2 and r[1] == "none" for r in rows)
                no_extra = "no-extra" in parts[2]
                no_marker = parts[3].strip() == ""
                V.note("PE", "t-boot", nothing and no_extra and no_marker,
                       f"TEST start 2, the four images on its ESP: nothing merged by either tool: {nothing}; "
                       f"/.extra absent on the root: {no_extra}; no marker in the kernel log: {no_marker}\n{out}")
            for name, (kind, _where) in PC_EXTS.items():
                key = f"t-{name}"
                tool = f"systemd-{kind}"
                staged = f"/run/{'extensions' if kind == 'sysext' else 'confexts'}/{name}.raw"
                marker = pc_ext_marker(name)
                rc, out = ssh("PE", key, f"set -e; mkdir -p $(dirname {staged}); cp {pc_ext_path(name)} {staged}; "
                                         f"{tool} list --no-pager")
                if rc != 0:
                    continue
                listed = name in out
                rc2, out2 = ssh_try(k, f"{tool} merge 2>&1", timeout=60)
                refused = rc2 != 0 and f"{staged}: Image does not match image policy." in out2
                if kind == "sysext":
                    ctl = (f"set -e; {tool} merge --image-policy={PC_PERMISSIVE}; "
                           f"systemd-tmpfiles --create /usr/lib/tmpfiles.d/zz-{name}.conf; "
                           f"{tool} unmerge; dmesg | grep -c -- '{marker}'")
                else:
                    ctl = (f"set -e; m=$(mktemp -d); systemd-dissect --read-only --mount {staged} $m; "
                           f"systemd-tmpfiles --create $m/etc/tmpfiles.d/zz-{name}.conf; umount $m; "
                           f"dmesg | grep -c -- '{marker}'")
                rc3, out3 = ssh_try(k, ctl, timeout=120)
                fired = rc3 == 0 and out3.strip().splitlines()[-1:] == ["1"]
                ssh_try(k, f"rm -f {staged}", timeout=30)
                V.note("PE", key, listed and refused and fired,
                       f"TEST start 2, {name} ({kind}): listed by {tool}: {listed}; refused by the policy "
                       f"(exit {rc2}): {refused}; its marker written when let in by hand: {fired}\n"
                       f"{out2}\n{out3}")
            # Then swap the credentials: the one beside the UKI for the next start.
            ssh("PC", "t-esp", "e=$(bootctl --print-esp-path); rm $e/loader/credentials/tmpfiles.extra.cred; sync")

        secs, r = test_start([], start2)
        V.note("PC", "t-esp", secs and r["seen"][PC_ESP],
               f"TEST start 2 (control, the global ESP credential): SSH after {secs} s; applied {r['seen'][PC_ESP]}; "
               f"switch {r['switch']} -> import {r['import']}")
        with os_root(dt) as (_top, _osroot, esp):
            pc_place(esp, "extra.d", "tmpfiles.extra.cred", creds["uki"])

        def start3():
            rc, out = ssh("PE", "t-start3", "systemd-sysext status --no-pager; systemd-confext status --no-pager; "
                                            "test ! -e /.extra && echo no-extra; dmesg | grep -c -- '-merged' || true")
            if rc == 0:
                V.note("PE", "t-start3", out.strip().splitlines()[-1:] == ["0"] and "no-extra" in out
                       and "rouge-it" not in out,
                       f"TEST start 3, the four images still on its ESP: nothing merged, no marker\n{out}")
            ssh("PC", "t-uki", "rm $(bootctl --print-esp-path)/EFI/Linux/bootc/*.efi.extra.d/tmpfiles.extra.cred; sync")

        secs, r = test_start([], start3)
        V.note("PE", "t-start3", secs, f"TEST start 3: SSH after {secs} s")
        V.note("PC", "t-uki", secs and r["seen"][PC_UKI],
               f"TEST start 3 (control, the credential beside the UKI): applied {r['seen'][PC_UKI]}")
        secs, r = test_start(pc_smbios())
        V.note("PC", "t-smbios", secs and r["seen"][PC_SMBIOS], f"TEST start 4 (control, SMBIOS): applied {r['seen'][PC_SMBIOS]}")
        secs, r = test_start(pc_fwcfg(tmp))
        V.note("PC", "t-fwcfg", secs and r["seen"][PC_FWCFG], f"TEST start 5 (control, fw_cfg): applied {r['seen'][PC_FWCFG]}")

        dp = overlay("PC", base=A.product_disk)
        pvars = None
        if A.product_keys:
            pvars = os.path.join(A.work, "vars-PC.fd")
            vmtest.enrolled_vars(A.product_keys, pvars)
        vp = vm(dp, "PC", vars_file=pvars)
        n_start = [0]

        def product_start(extra=(), plant=None):
            """One start of the product, its ESP cleared and then given
            `plant(esp)`, on a fresh copy of the TPM state of the sealing."""
            with os_root(dp) as (_top, _osroot, esp):
                pc_clear(esp)
                # For the kernel's lines on the serial console (VERBOSE_ADDON).
                place_verbose(esp)
                what = plant(esp) if plant else "nothing"
            n_start[0] += 1
            vp.tpm_dir = os.path.join(A.work, f"tpm-PC-{n_start[0]}")
            shutil.rmtree(vp.tpm_dir, ignore_errors=True)
            shutil.copytree(tpm_snap, vp.tpm_dir)
            vp.extra_args = list(extra)
            m = vp.mark()
            with vp:
                p, _ = vp.wait([r"login:"], 300, since=m)
                time.sleep(8)
                r = pc_reading(since(vp, m))
            r["login"] = p is not None
            r["planted"] = what
            return r

        def fmt(r):
            return (f"Secure Boot: {r['sb']}; login prompt: {r['login']}; planted: {r['planted']}; switch on the "
                    f"command line: {r['switch']} -> import {r['import']}; PID 1 skip lines, initrd/root: "
                    f"{r['skip_initrd']}/{r['skip_root']} (PID 1 starts seen: {r['pid1_starts']}); credential "
                    f"import lines: {r['imported']}; add-on arguments: {r['addons']}; "
                    f"markers seen: {[x for x, y in r['seen'].items() if y]}")

        def cred(nm):
            def plant(esp):
                if nm == "global":
                    os.makedirs(os.path.join(esp, "loader", "credentials"), exist_ok=True)
                    shutil.copyfile(creds["global"], os.path.join(esp, "loader", "credentials", "tmpfiles.extra.cred"))
                    return ["loader/credentials/tmpfiles.extra.cred"]
                return pc_place(esp, "extra.d", "tmpfiles.extra.cred", creds["uki"])
            return plant

        # The control first: the planted credential applies on the product
        # when the SMBIOS string turns the import back on.
        r = product_start(["-smbios", f"type=11,value={PC_EXTRA}systemd.import_credentials=yes"], cred("global"))
        V.note("PC", "p-control", r["sb"] and r["login"] and r["seen"][PC_ESP]
               and r["switch"] == ["systemd.import_credentials=no", "systemd.import_credentials=yes"],
               f"product, control: the global credential with the SMBIOS string {PC_EXTRA}"
               f"systemd.import_credentials=yes (the host of a VM can do this): {fmt(r)}\nkernel command line: {r['cmdline']}")
        for key, label, extra, plant, marker in (
                ("p-esp", "the global ESP credential", (), cred("global"), PC_ESP),
                ("p-uki", "the credential beside the UKI", (), cred("uki"), PC_UKI),
                ("p-smbios", "SMBIOS", pc_smbios(), None, PC_SMBIOS),
                ("p-fwcfg", "fw_cfg", pc_fwcfg(tmp), None, PC_FWCFG)):
            r = product_start(extra, plant)
            V.note("PC", key, r["login"] and not r["seen"][marker] and pc_closed(r), f"product, {label}: {fmt(r)}")

        # PA: add-ons, with the global credential planted, which a loaded
        # systemd.import_credentials=yes lets apply.
        def addons_of(signers):
            def plant(esp):
                placed = cred("global")(esp)
                for nm, (where, signer) in PC_ADDONS.items():
                    if signer in signers:
                        placed += pc_place(esp, where, f"{nm}.addon.efi", addons[nm])
                return placed
            return plant
        r = product_start((), addons_of({"db"}))
        want = sorted(f"rouge.it.addon={n}" for n, (_w, s) in PC_ADDONS.items() if s == "db")
        V.note("PA", "p-db", r["sb"] and r["login"] and sorted(r["addons"]) == want and r["seen"][PC_ESP],
               f"product, control, add-ons signed with its db key in both places, carrying "
               f"systemd.import_credentials=yes (want {want} and the credential applied): {fmt(r)}\n"
               f"kernel command line: {r['cmdline']}")
        r = product_start((), addons_of({None, "self"}))
        V.note("PA", "p-bad", r["login"] and not r["addons"] and not r["seen"][PC_ESP] and pc_closed(r),
               f"product, unsigned and self-signed add-ons in both places: {fmt(r)}\nkernel command line: {r['cmdline']}")

        # PE: the four unsigned extension images on the product's ESP.
        def plant_exts(esp):
            return [pc_place(esp, where, f"{nm}.{kind}.raw", exts[nm]) for nm, (kind, where) in PC_EXTS.items()]
        r = product_start((), plant_exts)
        merged = [n for n in PC_EXTS if r["seen"][pc_ext_marker(n)]]
        V.note("PE", "p-exts", r["sb"] and r["login"] and not merged,
               f"product, the four unsigned images on its ESP: merged {merged}; {fmt(r)}")
    except Exception:
        for tid in V.ev:
            V.ev[tid].append(f"FAIL: stopped by an error:\n{traceback.format_exc()}")
    finally:
        for tid in ("PC", "PA", "PE"):
            record(tid, titles[tid], crits[tid], V.passed(tid), "\n".join(V.ev[tid]))
        if tmp:
            shutil.rmtree(tmp, ignore_errors=True)
