#!/usr/bin/python3
"""rouge-enroll (task T2361) against a made-up firmware: what it writes and in
which order, what a cut at each write leaves, and what it refuses. The real
certificates of a throwaway set are made with openssl; the programs are
made-up ones signed as Authenticode signs, with real signatures. Virtual firmware is
os/tests/updates.py's part, not this one's.

    python3 -I os/tests/test_enroll.py
"""
import hashlib
import importlib.machinery
import importlib.util
import io
import json
import os
import struct
import subprocess
import sys
import tempfile
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.realpath(__file__))
os.environ["ROUGE_LIBRARY"] = os.path.join(HERE, "..", "files", "update")
sys.dont_write_bytecode = True
loader = importlib.machinery.SourceFileLoader("rouge_enroll",
                                              os.path.join(HERE, "..", "files", "test-install", "rouge-enroll"))
E = importlib.util.module_from_spec(importlib.util.spec_from_loader("rouge_enroll", loader))
loader.exec_module(E)
S = E.rouge_signer

failed = []


def check(what, got, want):
    if got == want:
        print(f"ok   {what}")
    else:
        failed.append(what)
        print(f"FAIL {what}: {got!r}, want {want!r}")


def openssl(*args, **kw):
    return subprocess.run(["openssl", *args], check=True, capture_output=True, **kw).stdout


def certificate(d, name, subject, issuer=None):
    key, crt = os.path.join(d, f"{name}.key"), os.path.join(d, f"{name}.crt")
    if issuer is None:
        openssl("req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "30", "-subj", subject,
                "-keyout", key, "-out", crt)
    else:
        csr = os.path.join(d, f"{name}.csr")
        openssl("req", "-newkey", "rsa:2048", "-nodes", "-subj", subject, "-keyout", key, "-out", csr)
        openssl("x509", "-req", "-in", csr, "-CA", os.path.join(d, f"{issuer}.crt"),
                "-CAkey", os.path.join(d, f"{issuer}.key"), "-set_serial", "7", "-days", "30", "-out", crt)
    return crt


def pe(*sections):
    """An unsigned PE program of the named sections."""
    opt = bytearray(112 + 16 * 8)
    struct.pack_into("<H", opt, 0, 0x20B)
    struct.pack_into("<I", opt, 60, 1024)
    struct.pack_into("<I", opt, 108, 16)
    table, body = b"", b""
    for name, data in sections:
        raw = data.ljust((len(data) + 511) // 512 * 512, b"\0")
        table += name.ljust(8, b"\0") + struct.pack("<IIII", len(data), 0x1000, len(raw), 1024 + len(body)) + bytes(16)
        body += raw
    head = bytearray(b"MZ".ljust(0x40, b"\0"))
    struct.pack_into("<I", head, 0x3C, 0x40)
    coff = b"PE\0\0" + struct.pack("<HHIIIHH", 0x8664, len(sections), 0, 0, 0, len(opt), 0)
    return bytes(head + coff + bytes(opt) + table).ljust(1024, b"\0") + body


def oid(text):
    return S.der(0x06, bytes.fromhex(text))


SHA_256 = S.der(0x30, oid("608648016503040201"), S.der(0x05))


def sign(d, data, signer, carried=()):
    """`data` with a signature by `signer`, in the form sbsign writes; `carried`:
    certificates (DER) that the signature brings along."""
    out = bytearray(data)
    # Room for the directory entry, which the digest leaves out.
    struct.pack_into("<II", out, 0x40 + 24 + 112 + 8 * 4, len(data), 8)
    digest = E.program_digest(bytes(out) + bytes(8))
    spc = S.der(0x30, S.der(0x30, oid("2b06010401823702010f"), S.der(0x30)),
                S.der(0x30, SHA_256, S.der(0x04, digest)))
    content = S.tlv(spc, 0, len(spc), 0x30)
    attributes = [S.der(0x30, oid("2a864886f70d010903"), S.der(0x31, oid("2b060104018237020104"))),
                  S.der(0x30, oid("2a864886f70d010904"),
                        S.der(0x31, S.der(0x04, hashlib.sha256(spc[content[1]:content[2]]).digest())))]
    said = os.path.join(d, "said")
    put(said, S.der(0x31, *attributes))
    value = openssl("dgst", "-sha256", "-sign", os.path.join(d, f"{signer}.key"), said)
    cert = openssl("x509", "-in", os.path.join(d, f"{signer}.crt"), "-outform", "DER")
    issuer, serial, _ = S.certificate(cert)
    info = S.der(0x30, S.der(0x02, b"\1"), S.der(0x30, issuer, serial), SHA_256, S.der(0xA0, *attributes),
                 S.der(0x30, oid("2a864886f70d010101"), S.der(0x05)), S.der(0x04, value))
    signed = S.der(0x30, S.der(0x02, b"\1"), S.der(0x31, SHA_256),
                   S.der(0x30, oid("2b060104018237020104"), S.der(0xA0, spc)), S.der(0xA0, cert, *carried), S.der(0x31, info))
    blob = S.der(0x30, S.der(0x06, S.OID_SIGNED_DATA), S.der(0xA0, signed))
    entry = struct.pack("<IHH", 8 + len(blob), 0x200, 2) + blob
    table = entry.ljust((len(entry) + 7) // 8 * 8, b"\0")
    struct.pack_into("<II", out, 0x40 + 24 + 112 + 8 * 4, len(data), len(table))
    return bytes(out) + table


def loader_program(d, signer, name=b"loader"):
    return sign(d, pe((b".text", name), (b".sdmagic", b"#### LoaderInfo: systemd-boot 261 ####\0")), signer)


def kernel_program(d, signer, name=b"kernel"):
    return sign(d, pe((b".text", name), (b".linux", b"a kernel")), signer)


class Made(E.Firmware):
    """A firmware in setup mode that keeps what it is given, as a real one
    does: without the signature in front. `cut`: the power goes after that
    many writes."""

    def __init__(self, cut=None, refuse=None):
        self.kept = {"SetupMode": b"\x01", "SecureBoot": b"\x00"}
        self.writes, self.cut, self.refuse, self.payloads = [], cut, refuse, {}

    def read(self, name):
        return self.kept.get(name)

    def raw(self, name):
        data = self.read(name)
        return struct.pack("<I", E.ATTRIBUTES) + data if data else b""

    def write(self, name, attributes, payload):
        if self.cut is not None and len(self.writes) >= self.cut:
            raise Cut()
        if name == self.refuse:
            raise OSError("no room")
        self.writes.append((name, bool(attributes & E.APPEND)))
        self.payloads[name] = payload
        length = struct.unpack_from("<I", payload, 16)[0]
        content = payload[16 + length:]
        self.kept[name] = (self.kept.get(name, b"") if attributes & E.APPEND else b"") + content
        if name == "PK":
            self.leave_setup()

    def leave_setup(self):
        self.kept["SetupMode"] = b"\x00"


class Reorders(Made):
    """Gives a list back in one EFI_SIGNATURE_LIST where the entries are of one
    size, else list by list, the last first."""

    def read(self, name):
        data = self.kept.get(name)
        if name not in ("db", "KEK") or not data:
            return data
        return b"".join(E.signature_list([e]) for _, _, e in reversed(E.entries(data)))


class Timed(Made):
    """Refuses a write whose time is not newer than the variable's last."""

    def write(self, name, attributes, payload):
        if not attributes & E.APPEND and name in self.payloads and payload[:12] <= self.payloads[name][:12]:
            raise OSError("an old time stamp")
        super().write(name, attributes, payload)


class AfterRestart(Made):
    def leave_setup(self):
        pass


class Loses(Made):
    """Takes the platform key and does not keep it."""

    def write(self, name, attributes, payload):
        super().write(name, attributes, payload)
        if name == "PK":
            del self.kept["PK"]


class Forgets(Made):
    """An append to dbx replaces what was there."""

    def write(self, name, attributes, payload):
        if name == "dbx":
            self.kept.pop("dbx", None)
        super().write(name, attributes, payload)


class Cut(BaseException):
    pass


def put(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    return path


def i10_over_restarts(folder):
    """I10 itself (os/tests/updates.py), against a machine that only keeps
    count of files: /var and /run are new at every start (D102), so what
    rouge-enroll is run with has to be there in each start that runs it, and a
    power cut has to be said to person_times."""
    import re

    for more in ("tools", "files/update"):
        sys.path.insert(0, os.path.join(HERE, "..", more))
    sys.path.insert(0, HERE)
    spec = importlib.util.spec_from_file_location("updates", os.path.join(HERE, "updates.py"))
    U = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(U)
    there, missing, said = set(), [], []
    needed = ("enroll-keys/offline-1.crt", "enroll-keys/offline-2.crt", "enroll-keys/KEK.crt",
              "enroll-notices/20000101-retired.auth")

    class VM:
        def run(self, command, **kw):
            used = set(re.findall(r"/var/tmp/[\w./-]+", command))
            # What the command itself makes.
            made = set(re.findall(r"(?:: >|>>|touch) (/var/tmp/[\w./-]+)", command))
            for line in command.split("&&"):
                words = line.split()
                if words and words[0] in ("mkdir", "cp", "unpack"):
                    made |= set(w for w in (words[1:] if words[0] == "mkdir" else words[-1:])
                                if w.startswith("/var/tmp/"))
            if "rouge-enroll" in command or "cut-at-pk.py " in command:
                used |= {f"/var/tmp/{n}" for n in needed}
            missing.extend(f"start {self.number}: {path}" for path in sorted(used - made - there))
            there.update(made)
            return 0, ""

        def login(self):
            pass

        def poweroff(self):
            pass

        def wait(self, *a, **kw):
            return None, ""

        def text(self):
            return ""

    class Machine:
        vars = os.path.join(folder, "i10.vars")
        starts = 0

        def __init__(self, *a):
            self.vm = None

        def start(self):
            there.clear()
            self.vm = VM()
            Machine.starts += 1
            self.vm.number = Machine.starts
            return self.vm

        def power_cycle(self):
            said.append("cycle")
            self.start()

        def stop(self):
            pass

    U.A = type("A", (), {"work": folder, "keys": folder, "out": folder})
    for name in ("offline-1.crt", "offline-2.crt", "KEK.crt"):
        open(os.path.join(folder, name), "w").close()

    def revoke(command, **kw):
        # openssl makes the retired key, revoke-signer the notice.
        for path in ([command[-1]] if command[0].endswith("revoke-signer") else
                     [command[command.index(o) + 1] for o in ("-keyout", "-out")]):
            open(path, "w").close()

    U.subprocess = type("subprocess", (), {"run": staticmethod(revoke)})
    U.shutil = type("shutil", (), {"copyfile": staticmethod(lambda *a: None)})
    U.vmtest = type("vmtest", (), {"LOGIN": "login", "firmware_x86": staticmethod(lambda x: ("", "")),
                                   "packed": staticmethod(lambda raw, dst: ("", f"unpack > /dev/null && unpack {dst}"))})
    U.person_times = type("person_times", (), {"cut": staticmethod(lambda v, why: said.append("cut"))})
    U.Machine, U.overlay, U.record = Machine, lambda *a: None, lambda *a: None
    with redirect_stdout(io.StringIO()) as out:
        U.t_enroll()
    check("I10 runs to its end", "harness error" in out.getvalue(), False)
    check("I10 gives each start what it runs rouge-enroll with", missing, [])
    check("I10 says the power cut beforehand", said, ["cut", "cycle"])


def main(d):
    keys = os.path.join(d, "keys")
    os.makedirs(keys)
    for n in ("offline-1", "offline-2"):
        certificate(keys, n, f"/CN=TEST {n} - DO NOT TRUST/")
    certificate(keys, "KEK", "/CN=TEST KEK - DO NOT TRUST/")
    certificate(keys, "db", "/CN=TEST db - DO NOT TRUST/", issuer="offline-1")
    certificate(keys, "stranger", "/CN=TEST stranger/")
    maker = certificate(d, "maker", "/O=Some Maker Inc./CN=Some Maker Platform CA")
    microsoft = certificate(d, "ms", "/O=Microsoft Corporation/CN=Microsoft Corporation UEFI CA 2011")
    other = certificate(d, "canonical", "/O=Canonical Ltd./CN=Canonical Master CA")

    esp = os.path.join(d, "esp")
    good = loader_program(keys, "db")
    kernel = kernel_program(keys, "db")
    like = [put(os.path.join(d, "tree", "loader.efi"), good), put(os.path.join(d, "tree", "kernel.efi"), kernel)]
    loader_at = put(os.path.join(esp, "EFI", "BOOT", "BOOTX64.EFI"), good)
    kernel_at = put(os.path.join(esp, "EFI", "Linux", "bootc", "bootc_composefs-1.efi"), kernel)
    notices = os.path.join(d, "notices")
    os.makedirs(notices)

    # Another system's boot manager, as Windows' is signed: the signer's
    # certificate, one above it that the file carries, and a root that only
    # the firmware's db holds (here the maker's).
    certificate(d, "w-inter", "/CN=TEST other system CA/", issuer="maker")
    certificate(d, "w-leaf", "/CN=TEST other system signer/", issuer="w-inter")
    inter = openssl("x509", "-in", os.path.join(d, "w-inter.crt"), "-outform", "DER")
    windows_data = sign(d, pe((b".text", b"boot manager")), "w-leaf", [inter])
    windows = put(os.path.join(d, "windows", "bootmgfw.efi"), windows_data)

    def run(firmware, *args, command="write", lock=lambda: None, esps=(esp,), loader=windows):
        out = io.StringIO()
        argv = [command, "--keys", keys, "--notices", notices, *args]
        if command == "write" and "--beside" in args and loader:
            argv += ["--other-loader", loader]
        if command == "write":
            for one in esps:
                argv += ["--esp", one]
            argv += ["--like", *like]
        with redirect_stdout(out):
            status = E.main(argv, firmware=firmware, lock=lock)
        return status, json.loads(out.getvalue())

    def names(firmware):
        return [n for n, _ in firmware.writes]

    fw = Made()
    status, said = run(fw, command="look")
    check("look: setup mode, and nothing written", (status, said["state"], fw.writes), (0, "setup", []))

    order = []
    status, said = run(fw, lock=lambda: order.append(len(fw.writes)))
    check("write: done", (status, said.get("state"), said.get("setup_mode")), (0, "ours_off", False))
    check("write: db, KEK, then the platform key", names(fw), ["db", "KEK", "PK"])
    check("write: memory is locked before anything is written", order, [0])
    for name in ("db", "KEK", "PK"):
        payload = fw.payloads[name]
        try:
            S.firmware_form(payload)
            form = "bare, SHA-256, no attributes"
        except S.Unreadable as e:
            form = str(e)
        check(f"the signature of the write of {name}", (form, S.OID_SIGNED_DATA in payload[40:60]),
              ("bare, SHA-256, no attributes", False))
    status, said = run(fw)
    check("a second run: success, nothing written", (status, said["wrote"], len(fw.writes)), (0, [], 3))
    fw.kept["SecureBoot"] = b"\x01"
    status, said = run(fw, command="check")
    check("check: protected", (status, said["state"]), (0, "protected"))
    fw.kept["db"] = E.signature_list([b"another's" * 4])
    status, said = run(fw)
    check("write: not outside setup mode", (status, said["why"], said["setup_mode"], len(fw.writes)),
          (1, "not_setup", False, 3))

    # What a firmware verifies of the platform key: signed by itself.
    pk = Made()
    run(pk)
    pk = pk.payloads["PK"]
    length = struct.unpack_from("<I", pk, 16)[0]
    said_over = ("PK".encode("utf-16-le") + E.GLOBAL.bytes_le + struct.pack("<I", E.ATTRIBUTES) + pk[:16]
                 + pk[16 + length:])
    crt = put(os.path.join(d, "pk.pem"), openssl("x509", "-inform", "DER", input=E.entries(pk[16 + length:])[0][2]))
    sig = put(os.path.join(d, "pk.sig"), S.der(0x30, S.der(0x06, S.OID_SIGNED_DATA), S.der(0xA0, pk[40:16 + length])))
    content = put(os.path.join(d, "pk.content"), said_over)
    checked = subprocess.run(["openssl", "smime", "-verify", "-binary", "-inform", "DER", "-in", sig, "-content",
                              content, "-CAfile", crt, "-purpose", "any"], capture_output=True)
    check("the platform key's write is signed by itself", checked.returncode, 0)

    for cut in range(3):
        fw = Made(cut=cut)
        try:
            run(fw)
        except Cut:
            pass
        check(f"a cut after {cut} writes leaves setup mode", fw.kept["SetupMode"], b"\x01")
        fw.cut, before = None, len(fw.writes)
        status, said = run(fw)
        check(f"a new run after a cut at {cut} writes the rest", (status, said.get("state"), names(fw)[before:]),
              (0, "ours_off", ["db", "KEK", "PK"][cut:]))

    class CutAfterPK(Made):
        def leave_setup(self):
            super().leave_setup()
            raise Cut()

    fw = CutAfterPK()
    try:
        run(fw)
    except Cut:
        pass
    status, said = run(fw)
    check("after a cut right after the platform key: success, nothing written",
          (status, said.get("state"), said["wrote"]), (0, "ours_off", []))

    fw = AfterRestart()
    status, said = run(fw)
    check("a firmware that leaves setup mode at its next start", (status, said.get("state"), names(fw)),
          (0, "after_restart", ["db", "KEK", "PK"]))
    status, said = run(fw)
    check("and a further run writes nothing", (status, said.get("state"), said["wrote"]), (0, "after_restart", []))

    status, said = run(Loses())
    check("a platform key that is not kept", (status, said.get("why")), (2, "read_back"))
    for fw, what in ((Reorders(), "a firmware that reorders its lists"), (Timed(), "one that refuses an old time")):
        status, said = run(fw, "--keep-db", maker)
        check(what, (status, said.get("state")), (0, "ours_off"))
    fw = Timed(cut=2)
    now = E.datetime.datetime(2027, 1, 1, tzinfo=E.datetime.timezone.utc)
    crypto = E.Crypto()
    loaded = E.Keys(crypto, keys)
    likes = {hashlib.sha256(good).digest(), hashlib.sha256(kernel).digest()}
    try:
        E.write(fw, crypto, loaded, [], [esp], likes, lock=lambda: None, now=now)
    except Cut:
        pass
    fw.cut = None
    check("a retry within the same second", E.write(fw, crypto, loaded, [], [esp], likes, lock=lambda: None, now=now),
          ["PK"])

    fw = Made(refuse="KEK")
    status, said = run(fw)
    check("a refused write: no platform key", (status, said["why"], names(fw), said["setup_mode"]),
          (2, "refused_by_firmware", ["db"], True))
    for name, value in (("SetupMode", b"\x02"), ("SecureBoot", b"\x02"), ("SecureBoot", b"\x00\x00")):
        fw = Made()
        fw.kept[name] = value
        status, said = run(fw)
        check(f"{name} of {value!r} is not known", (status, said["why"], fw.writes, said["setup_mode"]),
              (1, "not_known", [], None if name == "SetupMode" else True))

    def refused(what, why, *args, firmware=None, **kw):
        fw = firmware or Made()
        status, said = run(fw, *args, **kw)
        check(what, (status, said.get("why"), fw.writes, said.get("setup_mode")), (1, why, [], True))

    def locked_out():
        raise E.Refused("memory", "cannot")
    refused("memory that cannot be locked", "memory", lock=locked_out)

    def changed(data, at):
        out = bytearray(data)
        out[at] ^= 1
        return bytes(out)

    for what, why, data in (("a loader that another key signed", "not_ours", loader_program(keys, "stranger")),
                            ("a changed loader", "not_ours", good + b"x")):
        put(loader_at, data)
        refused(what, why)
    # One of the files named as ours, and still not to be trusted.
    for what, why, data in (
            ("a like file signed by a stranger", "other_signer", loader_program(keys, "stranger")),
            ("a like file not signed", "unsigned", pe((b".text", b"bare"))),
            ("a like file with one byte of the program changed", "changed", changed(good, 1030)),
            ("a like file with one byte of the signature changed", "other_signer", changed(good, len(good) - 40))):
        put(loader_at, data)
        put(like[0], data)
        refused(what, why)
    put(loader_at, good)
    put(like[0], good)

    for what, where in (("a driver", "EFI/systemd/drivers/x.efi"), ("an add-on", "loader/addons/x.addon.efi"),
                        ("an extra file of a program", "EFI/Linux/bootc/bootc_composefs-1.efi.extra.d/x.raw")):
        at = put(os.path.join(esp, *where.split("/")), b"x")
        refused(what, "unwanted")
        os.remove(at)
    entry = os.path.join(esp, "loader", "entries", "a.conf")
    for what, text in (("an entry that names another file", "linux /EFI/other/vmlinuz\n"),
                       ("an entry with an initrd of its own", "efi /EFI/Linux/bootc/bootc_composefs-1.efi\ninitrd /i\n"),
                       ("an entry that fetches", "uki-url http://x/y.efi\n"),
                       ("an entry with a key nobody knows", "later-key /EFI/other/x\n"),
                       ("a key with nothing after it", "efi\n")):
        put(entry, text.encode())
        refused(what, "entry")
    put(entry, b"# ours\ntitle ours\nversion 1\nsort-key bootc-x-0\nuki /efi/linux/bootc/bootc_composefs-1.efi\noptions a b\n")
    status, said = run(Made())
    check("an entry that names a checked program", (status, said.get("state")), (0, "ours_off"))
    os.remove(entry)
    one, two = os.path.join(d, "one"), os.path.join(d, "two")
    put(os.path.join(one, "EFI", "BOOT", "BOOTX64.EFI"), good)
    put(os.path.join(two, "EFI", "Linux", "bootc", "k.efi"), kernel)
    refused("a loader and no kernel", "nothing_to_start", esps=(one,))
    refused("a kernel and no loader", "nothing_to_start", esps=(two,))
    status, said = run(Made(), esps=(one, two))
    check("the two over two partitions", (status, said.get("state")), (0, "ours_off"))

    def tbs(name):
        return S.certificate(openssl("x509", "-in", os.path.join(keys, f"{name}.crt"), "-outform", "DER"))[2]

    def listed(kind, value):
        return kind + struct.pack("<III", 28 + 16 + len(value), 0, 16 + len(value)) + bytes(16) + value

    def with_dbx(data):
        fw = Made()
        fw.kept["dbx"] = data
        return fw

    der_of = openssl("x509", "-in", os.path.join(keys, "db.crt"), "-outform", "DER")
    refused("dbx holds the signer's certificate whole", "withdrawn", firmware=with_dbx(listed(E.X509, der_of)))
    refused("dbx holds a program's digest", "withdrawn",
            firmware=with_dbx(listed(E.SHA256, E.program_digest(kernel))))
    other_kind = bytes(range(16))
    fw = with_dbx(listed(E.SHA256, bytes(32)) + listed(other_kind, bytes(48)) + listed(E.X509, openssl("x509", "-in", maker, "-outform", "DER")))
    status, said = run(fw, command="look")
    check("look says what dbx holds", (said["lists"]["dbx"]["programs"], len(said["lists"]["dbx"]["certificates"]),
                                        said["lists"]["dbx"]["other"]), (1, 1, [str(E.uuid.UUID(bytes_le=other_kind))]))
    before = fw.kept["dbx"]
    status, said = run(fw)
    check("a factory's dbx stops nothing of ours and stays", (status, said.get("state"), fw.kept["dbx"]),
          (0, "ours_off", before))

    leaf = tbs("db")
    put(os.path.join(notices, "20270101-old.auth"), S.made_notice(leaf))
    refused("a notice that withdraws what the programs are signed with", "withdrawn")
    put(os.path.join(notices, "20270101-old.auth"), S.made_notice(tbs("offline-2")))
    refused("a notice that withdraws a certificate to be trusted", "withdrawn")
    put(os.path.join(notices, "20270101-old.auth"), S.made_notice(bytes(32)))
    fw = with_dbx(S.made_list(bytes([1]) * 32))
    status, said = run(fw)
    check("notices are added to dbx after KEK, keeping what it had",
          (status, names(fw), fw.writes[2], len(S.certificate_hashes(fw.kept["dbx"]))),
          (0, ["db", "KEK", "dbx", "PK"], ("dbx", True), 2))
    status, said = run(fw)
    check("and are not added again", (status, said["wrote"]), (0, []))
    fw = Forgets()
    fw.kept["dbx"] = S.made_list(bytes([1]) * 32)
    status, said = run(fw)
    check("a firmware that loses what dbx held: no platform key",
          (status, said.get("why"), names(fw), said["setup_mode"]), (2, "read_back", ["db", "KEK", "dbx"], True))
    os.remove(os.path.join(notices, "20270101-old.auth"))

    fw = Made()
    status, said = run(fw, "--keep-db", maker, "--keep-db", os.path.join(keys, "offline-1.crt"), "--keep-db", maker)
    check("what the caller keeps goes into db beside ours, each once",
          (status, said.get("state"), len(E.entries(fw.kept["db"])), len(E.entries(fw.kept["KEK"]))),
          (0, "ours_off", 3, 1))
    status, said = run(fw, command="check")
    check("check: lists without what the caller kept are not this set", (status, said["state"]), (1, "older_off"))

    # What the firmware holds stays (--keep-held, --beside; T2625).
    def der(path):
        return openssl("x509", "-in", path, "-outform", "DER")

    ms, mk = der(microsoft), der(maker)
    ours_db = {der(os.path.join(keys, f"offline-{n}.crt")) for n in (1, 2)}
    ours_kek = der(os.path.join(keys, "KEK.crt"))
    forbidden = S.made_list(bytes([7]) * 32)
    a_hash = listed(E.SHA256, bytes([9]) * 32)

    class Holding(Made):
        """A firmware in setup mode with the maker's and Microsoft's keys."""

        def __init__(self, *args, **kw):
            super().__init__(*args, **kw)
            self.kept.update(db=E.signature_list([mk, ms]) + a_hash, KEK=E.signature_list([ms]), dbx=forbidden)

    def lists_of(fw):
        return {n: E.contents(fw, n) for n in ("db", "KEK", "dbx")}

    before = lists_of(Holding())
    fw = Holding()
    status, said = run(fw, "--keep-held")
    check("kept: db, KEK, then the platform key, the two appended to",
          (status, said.get("state"), fw.writes), (0, "ours_off", [("db", True), ("KEK", True), ("PK", False)]))
    check("kept: everything that was there is there, bytes and all",
          [fw.kept["db"].startswith(Holding().kept["db"]), fw.kept["KEK"].startswith(Holding().kept["KEK"]),
           fw.kept["dbx"]], [True, True, forbidden])
    check("kept: and ours are added",
          [ours_db | {mk, ms} == E.certificates(fw.kept["db"]), {ms, ours_kek} == E.certificates(fw.kept["KEK"])],
          [True, True])
    status, said = run(fw, "--keep-held")
    check("kept: a second run writes nothing", (status, said["wrote"]), (0, []))
    fw.kept["SecureBoot"] = b"\x01"
    check("kept: protected, where it is asked so", run(fw, "--keep-held", command="check")[1]["state"], "protected")
    check("kept: without it these lists are not this set", run(fw, command="check")[1]["state"], "older_on")
    for cut in range(3):
        fw = Holding(cut=cut)
        try:
            run(fw, "--beside")
        except Cut:
            pass
        now = lists_of(fw)
        check(f"beside, a cut after {cut} writes: setup mode, and nothing that was there is gone",
              (fw.kept["SetupMode"], all(before[n] <= now[n] for n in before)), (b"\x01", True))
        fw.cut, done = None, len(fw.writes)
        status, said = run(fw, "--beside")
        check(f"beside, a new run after a cut at {cut} writes the rest",
              (status, said.get("state"), names(fw)[done:]), (0, "ours_off", ["db", "KEK", "PK"][cut:]))
    fw = Holding()
    fw.kept["db"] += E.signature_list([der(os.path.join(keys, "offline-1.crt"))])
    run(fw, "--keep-held")
    check("kept: one of ours that is there is not added again",
          [e for _, _, e in E.entries(fw.kept["db"])].count(der(os.path.join(keys, "offline-1.crt"))), 1)

    class Replaces(Holding):
        """An append to the list `of` replaces what was there."""
        of = "db"

        def write(self, name, attributes, payload):
            if name == self.of:
                self.kept.pop(name, None)
            super().write(name, attributes, payload)

    for of in ("db", "KEK"):
        fw = Replaces()
        fw.of = of
        status, said = run(fw, "--keep-held")
        check(f"a firmware that loses what {of} held: no platform key",
              (status, said.get("why"), "PK" in names(fw)), (2, "read_back", False))
    fw = Replaces()
    fw.of = "dbx"
    fw.kept["dbx"] = a_hash + listed(bytes(range(16)), bytes(48))
    put(os.path.join(notices, "20270101-old.auth"), S.made_notice(bytes(32)))
    status, said = run(fw, "--keep-held")
    check("nor one that loses an entry of dbx of a kind that is not read", (status, said.get("why"), "PK" in names(fw)),
          (2, "read_back", False))
    os.remove(os.path.join(notices, "20270101-old.auth"))

    for what, db in (("emptied", None), ("holding ours alone", E.signature_list(sorted(ours_db))),
                     ("holding a program's digest alone", a_hash)):
        fw = Made()
        if db:
            fw.kept["db"] = db
        status, said = run(fw, "--beside", command="look")
        check(f"beside, db {what}: keys gone", (status, said["state"], fw.writes), (0, "keys_gone", []))
        status, said = run(fw, "--beside")
        check(f"beside, db {what}: nothing is written", (status, said.get("why"), fw.writes, said.get("setup_mode")),
              (1, "nothing_to_keep", [], True))
    check("alone, an emptied firmware is setup mode as ever", run(Made(), "--keep-held", command="look")[1]["state"],
          "setup")
    status, said = run(Made(), "--keep-held")
    check("alone, on an emptied firmware: written whole, nothing appended", (status, said.get("state")), (0, "ours_off"))

    # The other system's boot manager is to start under the lists as they are
    # (nothing of ours signs it), or nothing is written.
    def would_not(what, why="other_would_not_start", fw=None, data=None, loader=windows):
        fw = fw or Holding()
        if data is not None:
            put(windows, data)
        status, said = run(fw, "--beside", loader=loader)
        check(f"beside, {what}: nothing is written", (status, said.get("why"), fw.writes, said.get("setup_mode")),
              (1, why, [], True))
        put(windows, windows_data)

    def holding(db=None, dbx=None):
        fw = Holding()
        fw.kept.update({k: v for k, v in (("db", db), ("dbx", dbx)) if v is not None})
        return fw

    certificate(d, "other-root", "/CN=TEST other root/")
    would_not("db's root is not the one above the boot manager",
              fw=holding(db=E.signature_list([der(os.path.join(d, "other-root.crt"))])))
    would_not("db holds only another of Microsoft's", fw=holding(db=E.signature_list([ms])))
    would_not("dbx holds the boot manager's digest",
              fw=holding(dbx=listed(E.SHA256, E.program_digest(windows_data))))
    for which in ("w-leaf", "w-inter", "maker"):
        path = os.path.join(d, f"{which}.crt")
        would_not(f"dbx holds {which} whole", fw=holding(dbx=listed(E.X509, der(path))))
        would_not(f"dbx holds {which} by its hash",
                  fw=holding(dbx=listed(S.X509_SHA256, S.certificate(der(path))[2] + bytes(16))))
    would_not("a boot manager that is not there", "other_unreadable", loader=os.path.join(d, "none.efi"))
    would_not("a boot manager that is no program", "other_unreadable", data=b"not a program")
    would_not("a boot manager not signed", "other_unreadable", data=pe((b".text", b"bare")))
    would_not("a boot manager changed after it was signed", "other_unreadable", data=changed(windows_data, 1030))
    would_not("a boot manager with a broken signature", "other_unreadable",
              data=changed(windows_data, len(windows_data) - 40))
    would_not("no boot manager that can be judged", "other_not_read", loader=None)
    # What the readings found (T2625).
    would_not("dbx holds whole the issuer of the one db holds",
              fw=holding(db=E.signature_list([inter]), dbx=listed(E.X509, mk)))
    sha384 = E.uuid.UUID("ff3e5307-9fd0-48c9-85f1-8ad56c701e01").bytes_le
    would_not("dbx holds a kind of refusal that is not read", "other_unreadable",
              fw=holding(dbx=forbidden + listed(sha384, bytes(48))))
    would_not("dbx holds a certificate that is not read", "other_unreadable",
              fw=holding(dbx=forbidden + listed(E.X509, b"not a certificate")))
    # Two certificates for the same signing key above the signer: one that
    # leads to a root db does not hold, carried first, and the one db's root issued.
    again = os.path.join(d, "w-again.crt")
    openssl("x509", "-req", "-in", os.path.join(d, "w-inter.csr"), "-CA", os.path.join(d, "other-root.crt"),
            "-CAkey", os.path.join(d, "other-root.key"), "-set_serial", "9", "-days", "30", "-out", again)
    put(windows, sign(d, pe((b".text", b"boot manager")), "w-leaf", [der(again), inter]))
    status, said = run(holding(), "--beside")
    check("beside, the second of two certificates above the signer leads to db", (status, said.get("state")),
          (0, "ours_off"))
    would_not("dbx holds the one of the two that does not lead to db", data=sign(d, pe((b".text", b"m")), "w-leaf",
              [inter, der(again)]), fw=holding(dbx=listed(E.X509, der(again))))

    class Grows(Holding):
        """A refusal is in dbx once db was written that was not there before."""

        def write(self, name, attributes, payload):
            super().write(name, attributes, payload)
            if name == "db":
                self.kept["dbx"] += S.made_list(bytes([5]) * 32)

    fw = Grows()
    status, said = run(fw, "--beside")
    check("a refusal that shows up in dbx after the programs were judged: no platform key",
          (status, said.get("why"), "PK" in names(fw)), (2, "read_back", False))
    fw = Holding()
    fw.kept["PK"] = E.signature_list([b"another's key, in force at the next start" * 2])
    status, said = run(fw, "--beside")
    check("setup mode with a platform key already there, and other lists: nothing is written",
          (status, said.get("why"), fw.writes), (1, "not_setup", []))

    class Blinks(Holding):
        """db reads as not there, twice, right before it is written."""
        blink = 0

        def read(self, name):
            if name == "db" and self.blink:
                self.blink -= 1
                return None
            return super().read(name)

    fw = Blinks()
    status, said = run(fw, "--keep-held", lock=lambda: setattr(fw, "blink", 2))
    check("a list that reads as empty for a moment is still appended to",
          (status, said.get("state"), fw.writes[0], {mk, ms} <= E.certificates(fw.kept["db"])),
          (0, "ours_off", ("db", True), True))

    status, said = run(holding(db=E.signature_list([inter])), "--beside")
    check("beside, db holds the certificate the file carries", (status, said.get("state")), (0, "ours_off"))
    status, said = run(holding(db=listed(E.SHA256, E.program_digest(windows_data)) + E.signature_list([ms])),
                       "--beside")
    check("beside, db holds the boot manager's digest", (status, said.get("state")), (0, "ours_off"))

    # Another system's start-up partition, with our loader in our folder.
    theirs, boot = os.path.join(d, "theirs"), os.path.join(d, "boot")
    put(os.path.join(theirs, "EFI", "BOOT", "BOOTX64.EFI"), b"Windows' own")
    theirs_windows = put(os.path.join(theirs, "EFI", "Microsoft", "Boot", "bootmgfw.efi"), windows_data)
    ours_there = put(os.path.join(theirs, "EFI", "ROUGE", "BOOTX64.EFI"), good)
    put(os.path.join(boot, "EFI", "Linux", "bootc", "k.efi"), kernel)
    status, said = run(Holding(), "--beside", "--beside-esp", theirs, esps=(boot,), loader=None)
    check("beside a start-up partition of another system: its programs are not judged",
          (status, said.get("state")), (0, "ours_off"))
    put(ours_there, loader_program(keys, "stranger"))
    refused("our folder there holds another loader than ours", "not_ours", "--beside-esp", theirs,
            firmware=Holding(), esps=(boot,))
    put(ours_there, good)
    driver = put(os.path.join(theirs, "EFI", "systemd", "drivers", "x.efi"), b"x")
    refused("a driver on the other system's partition", "unwanted", "--beside-esp", theirs, firmware=Holding(), esps=(boot,))
    os.remove(driver)
    put(theirs_windows, b"Windows' own")
    refused("the boot manager on the other system's partition cannot be read", "other_unreadable", "--beside-esp",
            theirs, firmware=Holding(), esps=(boot,))
    put(theirs_windows, windows_data)
    real = E.os.stat, E.os.lstat

    def broken(function):
        def asked(path, *a, **kw):
            if str(path) == theirs_windows:
                raise OSError(5, "Input/output error")
            return function(path, *a, **kw)
        return asked

    E.os.stat, E.os.lstat = broken(real[0]), broken(real[1])
    try:
        status, said = run(Holding(), "--beside", "--beside-esp", theirs, esps=(boot,))
    finally:
        E.os.stat, E.os.lstat = real
    check("an input error on the shared partition's boot manager, another one passing: nothing is written",
          (status, said.get("why")), (1, "other_unreadable"))

    # The other system's later updates of the lists are signed under KEK: with
    # it emptied of all but ours, nothing is written beside that system.
    for what, kek in (("emptied", b""), ("holding ours alone", E.signature_list([ours_kek]))):
        for args, other_ in ((("--beside",), windows), (("--keep-held", "--other-loader", windows), None)):
            fw = holding()
            fw.kept["KEK"] = kek
            status, said = run(fw, *args, loader=other_)
            check(f"{args[0]}, KEK {what}: nothing is written", (status, said.get("why"), fw.writes,
                  said.get("setup_mode")), (1, "kek_gone", [], True))
    fw = holding()
    fw.kept["KEK"] = b""
    status, said = run(fw, "--keep-held")
    check("KEK emptied and no other system: written", (status, said.get("state")), (0, "ours_off"))

    # --save: the four variables as they are, on the disk before the first write.
    names_ = {n: f"{n}-{E.VARIABLES[n]}" for n in ("PK", "KEK", "db", "dbx")}

    class Saved(Holding):
        at = None

        def write(self, name, attributes, payload):
            if not self.writes:
                self.first = copies(self.at)
            super().write(name, attributes, payload)

    def copies(folder):
        out = {}
        for n in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
            with open(os.path.join(folder, n), "rb") as f:
                out[n] = f.read()
        return out

    fw = Saved()
    fw.at = os.path.join(d, "machine", "firmware-keys-before")
    os.makedirs(os.path.dirname(fw.at))
    was = {file: fw.raw(n) for n, file in names_.items()}
    status, said = run(fw, "--beside", "--save", fw.at)
    check("save: done", (status, said.get("state")), (0, "ours_off"))
    check("save: attributes and bytes of all four, there before the first write; one that is not there is empty",
          (fw.first, was[names_["PK"]], was[names_["db"]][:4]), (was, b"", struct.pack("<I", E.ATTRIBUTES)))
    check("save: root's alone, and unchanged by the writes",
          (os.stat(fw.at).st_mode & 0o777, {os.stat(os.path.join(fw.at, n)).st_mode & 0o777 for n in copies(fw.at)},
           copies(fw.at)), (0o700, {0o600}, was))
    refused("save: an earlier copy is never written over", "not_saved", "--beside", "--save", fw.at, firmware=Holding())
    check("  and it is still the first", copies(fw.at), was)
    refused("save: a folder that cannot be made", "not_saved", "--save", os.path.join(like[0], "x"), firmware=Holding())
    real_read = S.read
    S.read = lambda path, limit: b"other" if str(path).startswith(os.path.join(d, "unsound")) else real_read(path, limit)
    try:
        refused("save: a copy that does not read back", "not_saved", "--save", os.path.join(d, "unsound"),
                firmware=Holding())
    finally:
        S.read = real_read

    # A set of ours that other roots signed: the lists differ, the platform
    # key has the name that `write` gives it. Under another name it is not ours.
    def held(platform):
        fw = Made()
        run(fw)
        fw.kept.update(db=E.signature_list([b"an older root" * 4]), SecureBoot=b"\x01")
        if platform:
            fw.kept["PK"] = E.signature_list([b"x" * 16 + platform])
        return fw
    for what, platform, want in (("an older set of ours, enforced", None, "older_on"),
                                 ("older lists under another platform key", b"not a certificate", "foreign_on")):
        fw = held(platform)
        before = len(fw.writes)
        status, said = run(fw, command="look")
        check(what, (status, said["state"], len(fw.writes)), (0, want, before))
    fw = held(None)
    fw.kept["SecureBoot"] = b"\x00"
    check("an older set of ours, not enforced", run(fw, command="look")[1]["state"], "older_off")
    fw = Made()
    run(fw)
    fw.kept.update(PK=E.signature_list([b"another platform key" * 4]), SecureBoot=b"\x01")
    status, said = run(fw, command="check")
    check("our db under another platform key is not ours", (status, said["state"]), (1, "foreign_on"))

    # The factory's lists, named with whose they are.
    fw = Made()
    ders = [openssl("x509", "-in", p, "-outform", "DER")
            for p in (os.path.join(keys, "offline-1.crt"), maker, microsoft, other)]
    fw.kept["dbDefault"] = E.signature_list(ders)
    status, said = run(fw, command="look")
    check("look names the four kinds", [e["kind"] for e in said["lists"]["dbDefault"]],
          ["ours", "maker", "microsoft", "other_system"])
    check("look says their names and whose",
          (said["lists"]["dbDefault"][1]["name"], said["lists"]["dbDefault"][1]["by"]),
          ("Some Maker Platform CA", "Some Maker Inc."))

    # The real Firmware, over a folder of files in efivarfs's place.
    folder = os.path.join(d, "efivars")
    os.makedirs(folder)
    real = E.Firmware(folder)
    check("no variable", real.read("db"), None)
    open(real.path("db"), "wb").close()
    check("an empty file is no variable", real.read("db"), None)
    real.write("db", E.ATTRIBUTES, b"abc")
    with open(real.path("db"), "rb") as f:
        check("one write: the attributes, then the value", f.read(), struct.pack("<I", E.ATTRIBUTES) + b"abc")
    real.write("db", E.ATTRIBUTES | E.APPEND, b"de")
    check("read gives the value, and an append comes after it", real.read("db")[:3], b"abc")
    check("raw gives the attributes too, and nothing for no variable",
          (real.raw("db")[:7], real.raw("KEK")), (struct.pack("<I", E.ATTRIBUTES) + b"abc", b""))

    # lock_memory as it is, in a process of its own.
    lock = subprocess.run([sys.executable, "-I", "-c", f"""
import ctypes, importlib.machinery, importlib.util, os, sys
os.environ["ROUGE_LIBRARY"] = {os.environ["ROUGE_LIBRARY"]!r}
sys.dont_write_bytecode = True
l = importlib.machinery.SourceFileLoader("e", {loader.path!r})
E = importlib.util.module_from_spec(importlib.util.spec_from_loader("e", l))
l.exec_module(E)
try:
    E.lock_memory()
except E.Refused as e:
    print("refused", e.code)
    sys.exit()
status = dict(x.split(":", 1) for x in open("/proc/self/status"))
print("locked", int(status["VmLck"].split()[0]) > 1000, ctypes.CDLL(None).prctl(3, 0, 0, 0, 0))
"""], capture_output=True, text=True).stdout.strip()
    # Root may lock; who may not is refused.
    check("memory is locked, or that is said", lock in ("locked True 0", "refused memory")
          and (os.geteuid() != 0 or lock.startswith("locked")), True)

    i10_over_restarts(folder)

    print(f"{len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        sys.exit(main(folder))
