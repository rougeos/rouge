"""I21 (task T1619): both systems start after an installation beside another
one, with Secure Boot on. Run by os/tests/updates.py in part IW.

The firmware holds another maker's certificate, a throwaway one that stands
for Microsoft's, and our throwaway keys. The other system is a stand-in for
Windows signed with the maker's key: a small EFI program that says the
registers Windows' encryption looks at (PCR 4, 7 and 11) and switches the
machine off. No Windows runs.

Two computers, each installed by rouge-install: c1 with the other system on
the same disk, c2 with it on a second disk. On each, ours starts, and the
other one starts from our list and from the firmware's own list with the same
registers, before an update of ours, after it and after going back. A third
computer is one as it is bought, with the maker's keys alone.

Each computer is installed on firmware in setup mode that holds the maker's
certificate in db and KEK and a digest in dbx, and no platform key. The
installer writes our keys itself (--protect, T2625), beside those, which stay.
Our entry in the firmware's list is the installer's own too (T2624); the other
system's, which Windows would have written, is the test's. The installed
system's keys are read from the firmware's variables afterwards. The image
carries this job's public certificates in /usr/lib/rouge/firmware-keys.

ROUGE_BOTH_FAULT puts faults in, comma-separated, to see the rows fail:
  unsigned    the stand-in has no signature
  no-ours     the firmware of c1 and c2 has the maker's certificate alone
  chain       from our list, the other system is started by our loader itself
  lost        after the update the firmware no longer holds the maker's
              certificate, and after going back no longer ours
  bought-ours the computer as it is bought holds our certificates too
"""
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import time
import uuid

FAULTS = frozenset(os.environ.get("ROUGE_BOTH_FAULT", "").split(",")) - {""}
MIB = 1 << 20
ESP = "C12A7328-F81F-11D2-BA4B-00A0C93EC93B"
WINDOWS = "/EFI/Microsoft/Boot/bootmgfw.efi"
LOADER = "/usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed"
GLOBAL = "8be4df61-93ca-11d2-aa0d-00e098032b8c"
SECDB = "d719b2cb-3d3a-4596-a3bc-dad00e67656f"
# A dbx of one SHA-256 digest of nothing: it must be there afterwards.
FORBIDDEN = (uuid.UUID("c1c41626-504c-4092-aca9-41f936934328").bytes_le + struct.pack("<III", 76, 0, 48)
             + uuid.UUID(int=1).bytes_le + hashlib.sha256(b"forbidden").digest())


def certificates(data):
    """The certificates (DER) of a firmware's signature lists."""
    out, at = set(), 0
    while at + 28 <= len(data):
        length, header, each = struct.unpack_from("<III", data, at + 16)
        for i in range(at + 28 + header, at + length - each + 1, each):
            out.add(data[i + 16:i + each])
        at += length
    return out

# The firmware's tables by their offsets, so that no header is needed. The
# registers are read with the chip's own command (TPM2_PCR_Read, SHA-256),
# through the firmware's TCG2 protocol.
STAND_IN = r"""
typedef unsigned long long u64;
typedef unsigned short c16;
typedef unsigned char u8;
struct guid { unsigned a; unsigned short b, c; u8 d[8]; };
static const struct guid global = {0x8be4df61, 0x93ca, 0x11d2, {0xaa, 0x0d, 0x00, 0xe0, 0x98, 0x03, 0x2b, 0x8c}};
static const struct guid tcg2 = {0x607f766c, 0x7455, 0x42be, {0x93, 0x0b, 0xe4, 0xd7, 0x6d, 0xb2, 0x72, 0x0f}};
typedef u64 (*output_t)(void *, const c16 *);
typedef u64 (*get_t)(const c16 *, const struct guid *, unsigned *, u64 *, void *);
typedef void (*reset_t)(int, u64, u64, void *);
typedef u64 (*locate_t)(const struct guid *, void *, void **);
typedef u64 (*submit_t)(void *, unsigned, u8 *, unsigned, u8 *);
static void *out;
static void say(const c16 *s) { (*(output_t *) ((char *) out + 8))(out, s); }
static void hex(const u8 *b, int n) {
    static c16 two[3];
    for (int i = 0; i < n; i++) {
        two[0] = u"0123456789abcdef"[b[i] >> 4];
        two[1] = u"0123456789abcdef"[b[i] & 15];
        say(two);
    }
}
u64 efi_main(void *image, char *table) {
    out = *(void **) (table + 64);
    char *runtime = *(char **) (table + 88), *boot = *(char **) (table + 96);
    unsigned short current = 0xffff;
    u64 size = sizeof(current);
    u8 secure = 9, number[2];
    (*(get_t *) (runtime + 72))(u"BootCurrent", &global, 0, &size, &current);
    size = 1;
    (*(get_t *) (runtime + 72))(u"SecureBoot", &global, 0, &size, &secure);
    number[0] = current >> 8;
    number[1] = current;
    say(u"\r\nSTAND-IN WINDOWS entry=");
    hex(number, 2);
    say(u" secureboot=");
    hex(&secure, 1);
    say(u"\r\n");
    void *tpm = 0;
    static u8 ask[20] = {0x80, 0x01, 0, 0, 0, 20, 0, 0, 0x01, 0x7e, 0, 0, 0, 1, 0x00, 0x0b, 3, 0x90, 0x08, 0};
    static u8 got[256];
    if (!(*(locate_t *) (boot + 320))(&tcg2, 0, &tpm) && !(*(submit_t *) ((char *) tpm + 24))(tpm, sizeof(ask), ask, sizeof(got), got)
        && !got[6] && !got[7] && !got[8] && !got[9] && got[27] == 3) {
        static const c16 *const name[3] = {u"PCR04=", u"PCR07=", u"PCR11="};
        for (int i = 0; i < 3; i++) {
            say(name[i]);
            hex(got + 30 + 34 * i, 32);
            say(u"\r\n");
        }
    }
    say(u"STAND-IN-END\r\n");
    (*(reset_t *) (runtime + 104))(2, 0, 0, 0);
    return 0;
}
"""


def t_both_systems(U):
    """U: the module of os/tests/updates.py."""
    from integrity import Verdicts
    A, vmtest, person_times, sh = U.A, U.vmtest, U.person_times, U.sh
    follow = f"{U.REGISTRY}/rouge-test:follow"
    cases = ["c1", "c2"]
    rows = [f"{c}: {r}" for c in cases for r in (
        "keys", "ours", "from our list", "from the firmware's list", "same registers", "a direct start would differ",
        "updated: ours", "updated: the other", "back: ours", "back: the other")]
    V = Verdicts({"I21": ["set up", "installed", "the firmware's list after an installation", *rows,
                          "c2: the other disk as it was", "bought: refused", "bought: ours alone in the list",
                          "bought: the stick", "bought: Secure Boot off"]})
    note = lambda key, good, line: (print(f"[I21] {'ok' if good else 'FAIL'} {key}: {line}", flush=True),  # noqa: E731
                                    V.note("I21", key, good, line))
    work = os.path.join(A.work, "both")
    os.makedirs(work)
    enrolled_guid = open(os.path.join(A.keys, "guid")).read().strip()
    empty = vmtest.firmware_x86(True)[1]

    # -- the other maker, its stand-in, and the two kinds of firmware ---------
    maker = f"{work}/maker"
    sh("openssl", "req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-sha256", "-days", "2", "-batch",
       "-subj", "/CN=THROWAWAY TEST other maker/", "-keyout", maker + ".key", "-out", maker + ".crt")
    with open(f"{work}/w.c", "w") as f:
        f.write(STAND_IN)
    sh("clang", "-target", "x86_64-unknown-windows", "-ffreestanding", "-fshort-wchar", "-mno-red-zone",
       "-fno-stack-protector", "-c", f"{work}/w.c", "-o", f"{work}/w.obj")
    sh("lld-link", "/subsystem:efi_application", "/entry:efi_main", "/nodefaultlib", f"/out:{work}/unsigned.efi",
       f"{work}/w.obj")
    sh("sbsign", "--key", maker + ".key", "--cert", maker + ".crt", "--output", f"{work}/signed.efi",
       f"{work}/unsigned.efi")
    stand_in = f"{work}/{'unsigned' if 'unsigned' in FAULTS else 'signed'}.efi"

    def firmware(name, pk, kek, db):
        path = f"{work}/vars-{name}.fd"
        args = ["virt-fw-vars", "--input", empty, "--output", path, "--set-pk", enrolled_guid, pk]
        for flag, certs in (("--add-kek", kek), ("--add-db", db)):
            args += [a for c in certs for a in (flag, enrolled_guid, c)]
        sh(*args, "--sb")
        return path

    ours_db = [os.path.join(A.keys, f"offline-{n}.crt") for n in (1, 2)]
    ours_kek, ours_pk = os.path.join(A.keys, "KEK.crt"), os.path.join(A.keys, "PK.crt")
    maker_alone = firmware("maker", maker + ".crt", [maker + ".crt"], [maker + ".crt"])
    bought = (firmware("bought-ours", maker + ".crt", [maker + ".crt"], [maker + ".crt", *ours_db])
              if "bought-ours" in FAULTS else maker_alone)
    ours_alone = firmware("ours", ours_pk, [ours_kek], ours_db)

    def in_setup_mode(name):
        """No platform key: the maker's certificate and the digest stay from
        before, as where a person deleted the platform key alone."""
        path = f"{work}/vars-{name}.fd"
        sh("virt-fw-vars", "--input", empty, "--output", path, "--add-kek", enrolled_guid, maker + ".crt",
           "--add-db", enrolled_guid, maker + ".crt", "--sb")
        with open(f"{work}/dbx.json", "w") as f:
            json.dump({"version": 2, "variables": [{"name": "dbx", "guid": SECDB, "attr": 0x27,
                                                    "data": FORBIDDEN.hex()}]}, f)
        sh("virt-fw-vars", "--inplace", path, "--set-json", f"{work}/dbx.json")
        return path

    def der(path):
        return subprocess.run(["openssl", "x509", "-in", path, "-outform", "DER"], check=True,
                              capture_output=True).stdout

    def keys_in(variables):
        out = f"{work}/keys.json"
        sh("virt-fw-vars", "--input", variables, "--output-json", out)
        with open(out) as f:
            return {v["name"]: bytes.fromhex(v["data"]) for v in json.load(f)["variables"]
                    if v["name"] in ("PK", "KEK", "db", "dbx")}

    def keys_row(c, variables, said):
        """What the installation left in the firmware, read from outside."""
        held = keys_in(variables)
        theirs, mine = der(maker + ".crt"), {der(p) for p in ours_db}
        good = {"db": certificates(held.get("db", b"")) == mine | {theirs},
                "KEK": certificates(held.get("KEK", b"")) == {der(ours_kek), theirs},
                "dbx": held.get("dbx", b"").startswith(FORBIDDEN),
                "PK": bool(held.get("PK")) and theirs not in certificates(held["PK"]),
                "said": '"PK"' in said}
        note(f"{c}: keys", all(good.values()), f"after the installation: {good}; {said[-600:]}")

    # -- the disks ------------------------------------------------------------
    ids = {n: f"{n * 8}-aaaa-4bbb-8ccc-0123456789ab" for n in "1459"}

    def disk(name, mib, table=None):
        path = f"{work}/{name}.raw"
        with open(path, "wb") as f:
            f.truncate(mib * MIB)
        if table:
            subprocess.run(["sfdisk", "-q", path], text=True, check=True, input="label: gpt\n" + "".join(
                f"start={a * 2048}, size={n * 2048}, type={t}" + (f", uuid={ids[i]}" if i else "") + "\n"
                for a, n, t, i in table))
        return path

    def windows_files(path):
        """The other system's start-up partition, at 1 MiB and of 100 MiB."""
        part = f"{work}/esp.img"
        with open(part, "wb") as f:
            f.truncate(100 * MIB)
        sh("mkfs.vfat", "-F", "32", part)
        for folder in ("EFI", "EFI/Boot", "EFI/Microsoft", "EFI/Microsoft/Boot"):
            sh("mmd", "-i", part, "::" + folder)
        bcd = f"{work}/BCD"
        with open(bcd, "wb") as f:
            f.write(os.urandom(40000))
        for source, to in ((stand_in, "EFI/Microsoft/Boot/bootmgfw.efi"), (stand_in, "EFI/Boot/bootx64.efi"),
                           (bcd, "EFI/Microsoft/Boot/BCD")):
            sh("mcopy", "-i", part, source, "::" + to)
        with open(path, "r+b") as f, open(part, "rb") as p:
            f.seek(MIB)
            shutil.copyfileobj(p, f)
        os.unlink(part)

    # c1: as I19's: the other system's partitions, a boot partition and a root.
    same = disk("same", 1653 + (23 << 10) + 16, [
        (1, 100, ESP, "1"), (101, 16, "E3C9E316-0B5C-4DB8-817D-F92DF00215AE", ""),
        (117, 512, "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7", ""), (629, 1024, "BC13C2FF-59E6-4262-A352-B275FD6F7172", "4"),
        (1653, 23 << 10, "4F68BCE3-E8CD-4DB1-96E7-FBCAF984B709", "5")])
    windows_files(same)
    other = disk("other", 200, [(1, 100, ESP, "9")])
    windows_files(other)
    own = disk("own", 24 << 10)
    other_before = U.content_hash(other)

    # -- the installations, from the installer's system -----------------------
    def nvme(path, serial):
        return ["-drive", f"file={path},format=raw,if=none,id={serial},discard=unmap",
                "-device", f"nvme,serial={serial},drive={serial}"]

    # The installer's own entry of each installation, as it wrote it, and
    # the firmware's variables as the installation left them.
    made, kept_vars = {}, {}

    def installation(c, target):
        setup = in_setup_mode(f"setup-{c}")
        m = U.Machine(f"I21-install-{c}", U.overlay(f"I21-install-{c}"), extra_args=[
            *nvme(same, "bssame"), *nvme(own, "bsown"), *nvme(other, "bsother"),
            "-global", "virtio-blk-pci.bootindex=0"])
        try:
            shutil.copyfile(setup, m.vars)
            v = m.start()
            v.login(300)
            names = dict(re.findall(r"^(nvme\w+) (bs\w+)", v.run("lsblk -dno NAME,SERIAL")[1].replace("\r", ""), re.M))
            dev = {serial: name for name, serial in names.items()}
            was = U.start_list(v)
            if c == "c1":
                into = f"--from-self --into-esp {ids['1']} --into-boot {ids['4']} --into-root {ids['5']}"
                rc, out = U.typed(v, f"rouge-install --follow {follow} --protect {into} /dev/{dev['bssame']}",
                                  f"{dev['bssame']}p5")
                where = "c1, beside the other system"
            else:
                rc, out = U.typed(v, f"rouge-install --follow {follow} --from-self --protect /dev/{dev['bsown']}",
                                  dev["bsown"])
                where = "c2, a disk of its own"
            note("installed", rc == 0 and "Installed on" in out, f"{where}: status {rc}\n{out[-900:]}")
            now = U.start_list(v)
            part = ids["1"] if c == "c1" else v.run(f"lsblk -dno PARTUUID /dev/{dev['bsown']}p1")[1].strip().split()[-1]
            path = "/EFI/ROUGE/BOOTX64.EFI" if c == "c1" else "/EFI/systemd/systemd-bootx64.efi"
            good, said, made[c] = U.ours_added(was, now, part, path)
            note("the firmware's list after an installation", good, f"{c}: {said}")
            v.poweroff()
        finally:
            m.stop()
        kept_vars[c] = f"{work}/vars-{c}.fd"
        shutil.copyfile(m.vars, kept_vars[c])
        keys_row(c, kept_vars[c], "".join(line for line in out.splitlines() if "start-up protection" in line))

    def put(m, variables, order, boot_next=None):
        """The machine's firmware: these keys, this list and, for a person who
        picks an entry in the firmware's own menu, that entry as the next."""
        if variables:
            shutil.copyfile(variables, m.vars)
        U.start_entry(m, *order[0], then=order[1:])
        if boot_next is not None:
            spec = f"{work}/next.json"
            with open(spec, "w") as f:
                f.write('{"version": 2, "variables": [{"name": "BootNext", "guid": "%s", "attr": 7, "data": "%s"}]}'
                        % (GLOBAL, boot_next.to_bytes(2, "little").hex()))
            sh("virt-fw-vars", "--inplace", m.vars, "--set-json", spec)

    def stand_in_said(text):
        text = re.sub(r"\x1b\[[0-9;=?]*[A-Za-z]", "", text)
        said = re.search(r"STAND-IN WINDOWS entry=([0-9a-f]{4}) secureboot=([0-9a-f]{2})", text)
        if not said or "STAND-IN-END" not in text:
            return None
        return dict(re.findall(r"(PCR\d\d)=([0-9a-f]{64})", text), entry=said[1], secureboot=said[2])

    def refusals(text):
        text = "".join(re.sub(r"\x1b\[[0-9;=?]*[A-Za-z]", "", text).split())
        return re.findall(r"BdsDxe:(?:failedtoload|failedtostart|starting)Boot[0-9A-F]{4}|AccessDenied|SecurityViolation", text)

    def until_end(m, keys=None):
        """A start that is to end in the other system, or not at all: (what it
        said or None, the text). keys: typed when our list is shown."""
        v = m.start()
        try:
            if keys:
                # The row's letter marks it and stops the count; Enter starts it.
                p, _ = v.wait(["Windows Boot Manager", "STAND-IN-END", vmtest.LOGIN], 180)
                if p == "Windows Boot Manager":
                    time.sleep(0.5)
                    v.send(keys)
                    time.sleep(1)
                    v.send("\r")
            p, _ = v.wait(["STAND-IN-END", vmtest.LOGIN], 180)
            person_times.cut(v, "this start is to end in the other system, or in nothing")
            return stand_in_said(v.text()), v.text()
        finally:
            m.stop()

    def up(m):
        v = m.start()
        v.login(300)
        v.run(U.INSECURE)
        return v

    def down(v, m):
        v.poweroff()
        m.stop()

    def computer(c, m, variables, order, other_dev):
        """Both starts on one computer, before an update, after it and after
        going back. other_dev: the command that brings the other system's
        start-up program into /var/tmp/w.efi, for the control."""
        put(m, variables, order)

        def ours(key, v=None):
            v = v or up(m)
            _, out = v.run("bootctl status 2>/dev/null | grep 'Secure Boot:'; findmnt -no SOURCE /sysroot")
            note(f"{c}: {key}", "enabled" in out, f"ours starts: {out.strip()}")
            return v

        def both_ways(key_list, key_firmware, want_entry="0078"):
            put(m, None, order)
            if "chain" in FAULTS:
                listed, text = None, ""
                v = up(m)
                v.run("bootctl set-oneshot zz-chain.conf", check=True)
                mark = v.mark()
                v.send("\nsystemctl reboot\n")
                v.wait(["STAND-IN-END", vmtest.LOGIN], 240, since=mark)
                person_times.cut(v, "this restart is to end in the other system")
                text = v.text()[mark:]
                listed = stand_in_said(text)
                m.stop()
            else:
                listed, text = until_end(m, keys="w")
            good = bool(listed) and listed["secureboot"] == "01" and listed["entry"] == want_entry
            note(key_list, good, f"our list, the key w: {listed or refusals(text) or text[-600:]}")
            put(m, None, order, boot_next=0x78)
            direct, text = until_end(m)
            note(key_firmware, bool(direct) and direct["secureboot"] == "01" and direct["entry"] == want_entry,
                 f"the firmware's own list: {direct or refusals(text) or text[-600:]}")
            put(m, None, order)
            return listed, direct

        def equal(listed, direct):
            return bool(listed and direct) and all(listed.get(f"PCR{n}") and listed.get(f"PCR{n}") == direct.get(f"PCR{n}")
                                                   for n in ("04", "07", "11"))

        v = ours("ours")
        # The control: an entry of ours that starts the other system's program
        # itself, so that the other way about is seen to show in the registers.
        _, out = v.run(f"{other_dev} && cp /var/tmp/w.efi /boot/chain.efi && printf 'title Chain\\nefi /chain.efi\\n' "
                       ">/boot/loader/entries/zz-chain.conf && sync && echo MADE")
        if "MADE" not in out:
            raise RuntimeError(f"the control's entry: {out}")
        down(v, m)
        listed, direct = both_ways(f"{c}: from our list", f"{c}: from the firmware's list")
        note(f"{c}: same registers", equal(listed, direct),
             f"PCR 4, 7 and 11 from our list and from the firmware's list: {listed} / {direct}")
        v = up(m)
        v.run("bootctl set-oneshot zz-chain.conf", check=True)
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        v.wait(["STAND-IN-END", vmtest.LOGIN], 240, since=mark)
        person_times.cut(v, "this restart is to end in the other system")
        chained = stand_in_said(v.text()[mark:])
        m.stop()
        differs = [n for n in ("04", "07", "11") if chained and direct and chained.get(f"PCR{n}") != direct.get(f"PCR{n}")]
        note(f"{c}: a direct start would differ", "04" in differs,
             f"started by our loader itself, as no entry for Windows of ours does: registers that differ: {differs}; {chained}")
        v = up(m)
        if "chain" not in FAULTS:
            v.run("rm /boot/loader/entries/zz-chain.conf /boot/chain.efi", check=True)
        a = U.image_digest(v)
        ev = []
        staged = U.follow_to(v, "two", ev)
        came = U.reboot_until_login(v)[0]
        U.uncounted(v)
        ran = U.image_digest(v)
        if not came:
            raise RuntimeError(f"no start after the update: {v.text()[-800:]}")
        ours("updated: ours", v)
        note(f"{c}: updated: ours", staged and ran != a, f"the update ran: staged {staged}, {a} -> {ran}")
        down(v, m)
        kept = f"{work}/vars-kept-{c}.fd"
        shutil.copyfile(m.vars, kept)
        if "lost" in FAULTS:
            put(m, ours_alone, order)
        now, now_direct = both_ways(f"{c}: updated: the other", f"{c}: updated: the other")
        note(f"{c}: updated: the other", equal(now, listed) and equal(now_direct, direct),
             f"registers as before the update: {equal(now, listed)} from our list, {equal(now_direct, direct)} from the firmware's")
        shutil.copyfile(kept, m.vars)
        v = up(m)
        rc, out = v.run("rouge-update back 2>&1", timeout=900)
        came = U.reboot_until_login(v)[0]
        if not came:
            raise RuntimeError(f"no start after going back: {v.text()[-800:]}")
        ran = U.image_digest(v)
        ours("back: ours", v)
        note(f"{c}: back: ours", rc == 0 and ran == a, f"rouge-update back: status {rc}, runs {ran}, before the update {a}")
        down(v, m)
        if "lost" in FAULTS:
            # Our certificates gone: ours is not to start either.
            put(m, maker_alone, order)
            v = m.start()
            p, _ = v.wait([vmtest.LOGIN, "STAND-IN-END"], 120)
            person_times.cut(v, "a fault put in")
            note(f"{c}: back: ours", p == vmtest.LOGIN, f"with our certificates gone: {p}")
            m.stop()
            shutil.copyfile(kept, m.vars)
        now, now_direct = both_ways(f"{c}: back: the other", f"{c}: back: the other")
        note(f"{c}: back: the other", equal(now, listed) and equal(now_direct, direct),
             f"registers as at the start: {equal(now, listed)} from our list, {equal(now_direct, direct)} from the firmware's")

    def step(name, fn):
        try:
            return fn()
        except Exception as e:  # noqa: BLE001
            note(name, False, f"harness error: {e!r}")

    stick = None
    try:
        note("set up", True, f"stand-in signed by the maker: {'unsigned' not in FAULTS}; faults: {sorted(FAULTS) or 'none'}")
        installation("c1", same)
        installation("c2", own)
        variables = {c: maker_alone if "no-ours" in FAULTS else kept_vars[c] for c in cases}
        # Ours first, as the installer wrote it, and the other system's as
        # Windows would have it.
        order2 = [(made["c2"], own, 1, ""), ("Windows Boot Manager", WINDOWS, other)]
        order1 = [(made["c1"], same, 1, ""), ("Windows Boot Manager", WINDOWS)]
        m1 = U.Machine("I21-c1", same, extra_args=["-vga", "none"])
        m2 = U.Machine("I21-c2", own, extra_args=["-drive", f"file={other},format=raw,if=virtio", "-vga", "none"])
        step("c1: ours", lambda: computer("c1", m1, variables["c1"], order1,
                                          "ls /efi >/dev/null; cp /efi/EFI/Microsoft/Boot/bootmgfw.efi /var/tmp/w.efi"))
        step("c2: ours", lambda: computer(
            "c2", m2, variables["c2"], order2,
            "mkdir -p /run/w && mount -o ro $(blkid -t PARTUUID=" + ids["9"] + " -o device) /run/w && "
            "cp /run/w/EFI/Microsoft/Boot/bootmgfw.efi /var/tmp/w.efi && umount /run/w"))
        now = U.content_hash(other)
        note("c2: the other disk as it was", now == other_before, f"its hash unchanged: {now == other_before}")

        # A computer as it is bought, with c2's installed disks.
        def bought_case():
            put(m2, bought, order2)
            got, text = until_end(m2)
            seen = refusals(text)
            note("bought: refused", bool(got) and got["entry"] == "0078" and "AccessDenied" in seen,
                 f"ours first in the list, the maker's keys alone: {seen}; then the other system: {got}")
            put(m2, None, order2[:1])
            v = m2.start()
            p, _ = v.wait([vmtest.LOGIN], 90)
            text = v.text()
            person_times.cut(v, "nothing is to start")
            m2.stop()
            words = [w.strip() for w in re.sub(r"\x1b\[[0-9;=?]*[A-Za-z]", "\n", text).splitlines() if w.strip()]
            note("bought: ours alone in the list", p is None,
                 f"ours alone in the list: no login in 90 s: {p is None}; on the screen: {words[-12:]}")
        step("bought: refused", bought_case)

        def bought_stick():
            nonlocal stick
            stick = U.Machine("I21-stick", U.overlay("I21-stick"), extra_args=["-vga", "none"])
            shutil.copyfile(bought, stick.vars)
            v = stick.start()
            p, _ = v.wait([vmtest.LOGIN], 90)
            seen = refusals(v.text())
            person_times.cut(v, "nothing is to start")
            stick.stop()
            note("bought: the stick", p is None and "AccessDenied" in seen, f"the installer's system: login {p}; {seen}")
        step("bought: the stick", bought_stick)

        def bought_off():
            # The same keys with Secure Boot switched off in the firmware.
            shutil.copyfile(bought, m2.vars)
            sh("virt-fw-vars", "--inplace", m2.vars, "--set-false", "SecureBootEnable")
            U.start_entry(m2, *order2[0], then=order2[1:])
            v = up(m2)
            _, out = v.run("bootctl status 2>/dev/null | grep 'Secure Boot:'; rouge-enroll look | head -c 200; echo; "
                           "systemctl --failed --no-legend; journalctl -b -o cat --no-pager | grep -i 'secure boot' | tail -5")
            down(v, m2)
            listed, _ = until_end(m2, keys="w")
            note("bought: Secure Boot off", "disabled" in out and bool(listed),
                 f"ours starts: {out.strip()[-600:]}\nand the other system from our list: {listed}")
        step("bought: Secure Boot off", bought_off)
    except Exception as e:  # noqa: BLE001
        note("set up", False, f"harness error: {e!r}")
    finally:
        if stick:
            stick.stop()
    U.record("I21", "Beside another system, both start with Secure Boot on",
             "rouge-install puts the system beside a stand-in for Windows, on the same disk and on a disk of its own, on "
             "firmware in setup mode that holds the other maker's keys, and writes ours beside them: theirs and the dbx "
             "stay. Then ours starts, and the stand-in starts from our list and "
             "from the firmware's own list with PCR 4, 7 and 11 the same (a start of it by our loader itself would differ), "
             "before an update, after it and after going back. With the maker's keys alone ours is refused and the other "
             "system starts",
             "pass" if V.passed("I21") else "fail", "\n".join(V.ev["I21"]))
