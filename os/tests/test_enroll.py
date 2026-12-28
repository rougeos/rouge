#!/usr/bin/python3
"""rouge-enroll (task T2361) against a made-up firmware: what it writes and in
which order, what a cut at each write leaves, and what it refuses. The real
certificates of a throwaway set are made with openssl; the programs are
made-up ones carrying real signatures' certificates. Virtual firmware is
os/tests/updates.py's part, not this one's.

    python3 -I os/tests/test_enroll.py
"""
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


def program(d, name, signer):
    """A program whose certificate table holds a real signature by `signer`."""
    data = S.made_program(name.encode())
    content = os.path.join(d, "content")
    with open(content, "wb") as f:
        f.write(data)
    blob = openssl("smime", "-sign", "-binary", "-md", "sha256", "-signer", os.path.join(d, f"{signer}.crt"),
                   "-inkey", os.path.join(d, f"{signer}.key"), "-in", content, "-outform", "DER")
    entry = struct.pack("<IHH", 8 + len(blob), 0x200, 2) + blob
    table = entry.ljust((len(entry) + 7) // 8 * 8, b"\0")
    out = bytearray(data)
    # The fifth data directory: where the table starts, and its size.
    struct.pack_into("<II", out, 0x40 + 24 + 112 + 8 * 4, len(data), len(table))
    return bytes(out) + table


class Made(E.Firmware):
    """A firmware in setup mode that keeps what it is given, as a real one
    does: without the signature in front. `cut`: the power goes after that
    many writes."""

    def __init__(self, cut=None, refuse=None):
        self.kept = {"SetupMode": b"\x01", "SecureBoot": b"\x00"}
        self.writes, self.cut, self.refuse, self.payloads = [], cut, refuse, {}

    def read(self, name):
        return self.kept.get(name)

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
            self.kept["SetupMode"] = b"\x00"


class Cut(BaseException):
    pass


def put(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    return path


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
    good = program(keys, "loader", "db")
    kernel = program(keys, "kernel", "db")
    like = [put(os.path.join(d, "tree", "loader.efi"), good), put(os.path.join(d, "tree", "kernel.efi"), kernel)]
    loader_at = put(os.path.join(esp, "EFI", "BOOT", "BOOTX64.EFI"), good)
    put(os.path.join(esp, "EFI", "Linux", "bootc", "bootc_composefs-1.efi"), kernel)
    notices = os.path.join(d, "notices")
    os.makedirs(notices)

    def run(firmware, *args, command="write", lock=lambda: None):
        out = io.StringIO()
        argv = [command, "--keys", keys, "--notices", notices, *args]
        if command == "write":
            argv += ["--esp", esp, "--like", *like]
        with redirect_stdout(out):
            status = E.main(argv, firmware=firmware, lock=lock)
        return status, json.loads(out.getvalue())

    fw = Made()
    status, said = run(fw, command="look")
    check("look: setup mode, and nothing written", (status, said["state"], fw.writes), (0, "setup", []))

    order = []
    status, said = run(fw, lock=lambda: order.append(len(fw.writes)))
    check("write: done", (status, said["state"], said["setup_mode"]), (0, "ours_off", False))
    check("write: db, KEK, then the platform key", [n for n, _ in fw.writes], ["db", "KEK", "PK"])
    check("write: memory is locked before anything is written", order, [0])
    fw.kept["SecureBoot"] = b"\x01"
    status, said = run(fw, command="check")
    check("check: protected", (status, said["state"]), (0, "protected"))
    status, said = run(fw)
    check("write: not outside setup mode", (status, said["why"], len(fw.writes)), (1, "not_setup", 3))

    # What a firmware verifies of the platform key: signed by itself.
    pk = fw.payloads["PK"]
    length = struct.unpack_from("<I", pk, 16)[0]
    said_over = ("PK".encode("utf-16-le") + E.GLOBAL.bytes_le + struct.pack("<I", E.ATTRIBUTES) + pk[:16]
                 + pk[16 + length:])
    pk_der = E.entries(pk[16 + length:])[0][1]
    sig, content, crt = (os.path.join(d, n) for n in ("pk.sig", "pk.content", "pk.pem"))
    put(crt, openssl("x509", "-inform", "DER", input=pk_der))
    signed = pk[40:16 + length]
    wrapped = S.der(0x30, S.der(0x06, S.OID_SIGNED_DATA), S.der(0xA0, signed))
    # The signature is kept as a whole ContentInfo or bare: take it as given.
    put(sig, signed if signed[:1] == b"\x30" and S.OID_SIGNED_DATA in signed[:20] else wrapped)
    put(content, said_over)
    checked = subprocess.run(["openssl", "smime", "-verify", "-binary", "-inform", "DER", "-in", sig, "-content",
                              content, "-CAfile", crt, "-purpose", "any"], capture_output=True)
    check("the platform key's write is signed by itself", (checked.returncode, checked.stderr[-200:]),
          (0, checked.stderr[-200:]))

    for cut in range(3):
        fw = Made(cut=cut)
        try:
            run(fw)
        except Cut:
            pass
        check(f"a cut after {cut} writes leaves setup mode", fw.kept["SetupMode"], b"\x01")
        fw.cut = None
        status, said = run(fw)
        check(f"a new run after a cut at {cut} finishes", (status, said["state"]), (0, "ours_off"))

    fw = Made(refuse="KEK")
    status, said = run(fw)
    check("a refused write: no platform key", (status, said["why"], [n for n, _ in fw.writes], said["setup_mode"]),
          (2, "refused_by_firmware", ["db"], True))

    def refused(what, why, *args, firmware=None, **kw):
        fw = firmware or Made()
        status, said = run(fw, *args, **kw)
        check(what, (status, said.get("why"), fw.writes), (1, why, []))

    def locked_out():
        raise E.Refused("memory", "cannot")
    refused("memory that cannot be locked", "memory", lock=locked_out)

    for what, why, data in (("a loader that another key signed", "not_ours", program(keys, "other", "stranger")),
                            ("a changed loader", "not_ours", good + b"x")):
        put(loader_at, data)
        refused(what, why)
    # One of the files named as ours, and still not to be trusted.
    for what, why, data in (("a like file signed by a stranger", "other_signer", program(keys, "x", "stranger")),
                            ("a like file not signed", "unsigned", S.made_program(b"bare"))):
        put(loader_at, data)
        put(like[0], data)
        refused(what, why)
    put(loader_at, good)
    put(like[0], good)

    leaf = S.certificate(openssl("x509", "-in", os.path.join(keys, "db.crt"), "-outform", "DER"))[2]
    put(os.path.join(notices, "20270101-old.auth"), S.made_notice(leaf))
    refused("a notice that withdraws what the programs are signed with", "withdrawn")
    issuer = S.certificate(openssl("x509", "-in", os.path.join(keys, "offline-2.crt"), "-outform", "DER"))[2]
    put(os.path.join(notices, "20270101-old.auth"), S.made_notice(issuer))
    refused("a notice that withdraws a certificate to be trusted", "withdrawn")
    put(os.path.join(notices, "20270101-old.auth"), S.made_notice(bytes(32)))
    fw = Made()
    fw.kept["dbx"] = S.made_list(bytes([1]) * 32)
    status, said = run(fw)
    check("notices are added to dbx first, keeping what it had",
          (status, fw.writes[0], len(S.certificate_hashes(fw.kept["dbx"]))), (0, ("dbx", True), 2))
    os.remove(os.path.join(notices, "20270101-old.auth"))

    fw = Made()
    status, said = run(fw, "--keep-db", maker)
    check("what the caller keeps goes into db beside ours",
          (status, said["state"], len(E.entries(fw.kept["db"])), len(E.entries(fw.kept["KEK"]))),
          (0, "ours_off", 3, 1))
    status, said = run(fw, command="check")
    check("check: a certificate nobody named is another's", (status, said["state"]), (1, "foreign_off"))

    # The factory's lists, named with whose they are.
    fw = Made()
    ders = [openssl("x509", "-in", p, "-outform", "DER")
            for p in (os.path.join(keys, "offline-1.crt"), maker, microsoft, other)]
    fw.kept["dbDefault"] = E.signature_list(ders)
    status, said = run(fw, command="look")
    check("look names the four kinds", [e["kind"] for e in said["lists"]["dbDefault"]],
          ["ours", "maker", "microsoft", "other_system"])
    check("look says their names and whose", (said["lists"]["dbDefault"][1]["name"], said["lists"]["dbDefault"][1]["by"]),
          ("Some Maker Platform CA", "Some Maker Inc."))

    print(f"{len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        sys.exit(main(folder))
