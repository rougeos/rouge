"""The signing key of a generation, and its withdrawal (spec 21 section 5,
D440, task T1937). rouge-update calls this; it decides nothing else.

A release is signed by the key of a generation, whose certificate one of the
two offline keys in the firmware's db issued. To stop older releases for
good, a later image carries a notice: the firmware's own signed append to
dbx that names the older generation's certificate (os/tools/revoke-signer
makes it). This computer hands a notice to its firmware only when every
program it needs to start is of another generation: the running version's
start file and the kept one's, the boot loader in both places and the stop
screen. A program this computer does not need to start does not hold the
notice back. A computer INSTALLED from an image that carries a notice has no
kept version, so it waits until its first update; the installer that enrols
the keys is to put the notices into dbx with them (D428, not built).

A generation is named by what dbx names it by: the SHA-256 of its
certificate's to-be-signed part (EFI_CERT_X509_SHA256). Reading it from a
signed program does not check the signature: that is the firmware's to do.

Pure functions first (read a signed program, read signature lists, decide);
then the one step that touches the computer.

    python3 -I rouge_signer.py signer FILE     the generation of a signed program
    python3 -I rouge_signer.py notice FILE...  refused unless each is a notice
    python3 -I rouge_signer.py self-test
"""
import hashlib
import json
import os
import re
import stat
import struct
import subprocess
import sys

# The image's label: the generation its programs are signed with.
LABEL = "org.rouge.boot.signer"
NOTICES = "/usr/lib/rouge/update/dbx"
NOTICE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*\.auth", re.ASCII)
# A signed program is read whole; ours are about 150 MiB.
PE_MAX = 512 << 20
SIGNATURES_MAX = 128 << 10
LIST_MAX = 1 << 20
# EFI_CERT_X509_SHA256_GUID, as stored.
X509_SHA256 = bytes.fromhex("92a4d23bc0967940b420fcf98ef103ed")
# EFI_CERT_TYPE_PKCS7_GUID, as stored.
PKCS7_GUID = bytes.fromhex("9dd2af4adf68ee498aa9347d375665a7")
OID_SIGNED_DATA = bytes.fromhex("2a864886f70d010702")
# NON_VOLATILE, BOOTSERVICE_ACCESS, RUNTIME_ACCESS,
# TIME_BASED_AUTHENTICATED_WRITE_ACCESS, APPEND_WRITE.
APPEND = struct.pack("<I", 0x67)
DBX = "dbx-d719b2cb-3d3a-4596-a3bc-dad00e67656f"
SECURE_BOOT = "SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"


class Unreadable(ValueError):
    pass


class NotWritten(OSError):
    """A file on the EFI partition could not be replaced; it is as it was."""


def need(condition, what):
    if not condition:
        raise Unreadable(what)


# -- a signed program ----------------------------------------------------------

def certificate_table(data):
    """The signatures of the PE program `data`: the PKCS#7 blobs of its
    certificate table. Unreadable when it is not a whole PE program, or the
    table is cut short, overlaps a section or is followed by anything."""
    need(len(data) >= 0x40 and data[:2] == b"MZ", "not a program")
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    need(pe + 24 <= len(data) and data[pe:pe + 4] == b"PE\0\0", "not a program")
    count, optional = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    opt = pe + 24
    need(optional >= 2 and opt + optional + 40 * count <= len(data) and count <= 96, "headers cut short")
    magic = struct.unpack_from("<H", data, opt)[0]
    need(magic in (0x10B, 0x20B), "not a program")
    dirs = opt + (96 if magic == 0x10B else 112)
    need(dirs + 8 * 5 <= opt + optional and struct.unpack_from("<I", data, dirs - 4)[0] >= 5, "not signed")
    start, size = struct.unpack_from("<II", data, dirs + 8 * 4)
    need(start and size, "not signed")
    need(size <= SIGNATURES_MAX and start % 8 == 0 and start + size <= len(data), "signatures cut short")
    need(len(data) - (start + size) < 8, "something follows the signatures")
    for i in range(count):
        rsize, ptr = struct.unpack_from("<II", data, opt + optional + 40 * i + 16)
        need(ptr + rsize <= len(data), "a section is cut short")
        need(not rsize or ptr + rsize <= start, "the signatures overlap a section")
    out, at = [], start
    while at < start + size:
        need(at + 8 <= start + size, "signatures cut short")
        length, revision, kind = struct.unpack_from("<IHH", data, at)
        need(length >= 8 and at + length <= start + size and revision == 0x200 and kind == 2,
             "a signature of an unknown form")
        out.append(data[at + 8:at + length])
        at += (length + 7) & ~7
    return out


def tlv(data, at, end, tag=None):
    """(tag, start of the contents, end) of the DER value at `at`."""
    need(at + 2 <= end, "certificate data cut short")
    t, n, at2 = data[at], data[at + 1], at + 2
    if n & 0x80:
        k = n & 0x7F
        need(0 < k <= 4 and at2 + k <= end, "a length of an unknown form")
        n, at2 = int.from_bytes(data[at2:at2 + k], "big"), at2 + k
    need(at2 + n <= end, "certificate data cut short")
    need(tag is None or t == tag, "certificate data of an unknown shape")
    return t, at2, at2 + n


def children(data, at, end):
    """The DER values from `at` to `end`: (tag, start, contents, end) each."""
    out = []
    while at < end:
        t, body, stop = tlv(data, at, end)
        out.append((t, at, body, stop))
        at = stop
        need(len(out) <= 64, "certificate data with too many parts")
    return out


def certificate(data):
    """(issuer, serial, hash of the to-be-signed part) of a DER certificate."""
    _, body, end = tlv(data, 0, len(data), 0x30)
    _, tbs_body, tbs_end = tlv(data, body, end, 0x30)
    parts = children(data, tbs_body, tbs_end)
    if parts and parts[0][0] == 0xA0:
        parts = parts[1:]
    need(len(parts) >= 3 and parts[0][0] == 0x02 and parts[2][0] == 0x30, "a certificate of an unknown shape")
    serial, issuer = data[parts[0][1]:parts[0][3]], data[parts[2][1]:parts[2][3]]
    return issuer, serial, hashlib.sha256(data[body:tbs_end]).digest()


def pkcs7_signers(data):
    """The generations that signed, from one PKCS#7 SignedData."""
    _, body, end = tlv(data, 0, len(data), 0x30)
    _, oid_body, oid_end = tlv(data, body, end, 0x06)
    need(data[oid_body:oid_end] == OID_SIGNED_DATA, "not a signature")
    _, body, end = tlv(data, oid_end, end, 0xA0)
    _, body, end = tlv(data, body, end, 0x30)
    certs, signers = {}, None
    for t, start, inner, stop in children(data, body, end)[3:]:
        if t == 0xA0:
            for _, c_start, _, c_stop in children(data, inner, stop):
                issuer, serial, digest = certificate(data[c_start:c_stop])
                certs[(issuer, serial)] = digest
        elif t == 0x31:
            signers = []
            for _, _, s_body, s_end in children(data, inner, stop):
                parts = children(data, s_body, s_end)
                need(len(parts) >= 2 and parts[1][0] == 0x30, "a signer of an unknown shape")
                two = children(data, parts[1][2], parts[1][3])
                need(len(two) == 2, "a signer of an unknown shape")
                signers.append((data[two[0][1]:two[0][3]], data[two[1][1]:two[1][3]]))
    need(signers, "a signature without a signer")
    need(all(s in certs for s in signers), "a signer's certificate is not there")
    return {certs[s] for s in signers}


def signers(data):
    """The generations (32 bytes each) that signed the program `data`."""
    out = set()
    for blob in certificate_table(data):
        out |= pkcs7_signers(blob)
    need(out, "not signed")
    return frozenset(out)


# -- signature lists -----------------------------------------------------------

def certificate_hashes(data, only=False):
    """The certificate hashes of EFI_SIGNATURE_LISTs one after another, with
    their revocation times. `only`: nothing but such lists may be there."""
    out, at = [], 0
    need(len(data) <= LIST_MAX, "a signature list too large")
    while at < len(data):
        need(at + 28 <= len(data), "a signature list cut short")
        length, header, each = struct.unpack_from("<III", data, at + 16)
        need(length >= 28 + header and at + length <= len(data), "a signature list cut short")
        if data[at:at + 16] == X509_SHA256:
            # An owner's GUID, the hash, an EFI_TIME.
            need(each == 16 + 32 + 16 and header == 0 and (length - 28) % each == 0, "a list of an unknown shape")
            for i in range(at + 28, at + length, each):
                out.append((data[i + 16:i + 48], data[i + 48:i + 64]))
        else:
            need(not only, "a list of another kind")
        at += length
    return out


def notice_hashes(data):
    """The generations a notice (an authenticated append) withdraws."""
    need(len(data) >= 16 + 24, "a notice cut short")
    length, revision, kind = struct.unpack_from("<IHH", data, 16)
    need(revision == 0x200 and kind == 0x0EF1 and data[24:40] == PKCS7_GUID, "not a signed append")
    need(24 <= length <= len(data) - 16, "a notice cut short")
    entries = certificate_hashes(data[16 + length:], only=True)
    need(entries, "a notice that withdraws nothing")
    need(all(when == bytes(16) for _, when in entries), "a notice with a revocation time")
    return frozenset(h for h, _ in entries)


# -- decisions -----------------------------------------------------------------

def next_notice(notices, revoked):
    """The oldest of `notices` ([(name, hashes, bytes)]) that the firmware
    does not hold whole, or None."""
    for notice in sorted(notices):
        if not notice[1] <= revoked:
            return notice
    return None


def holds_back(withdrawn, parts):
    """Why the notice waits, or None: `parts` is [(what, signers or None)] of
    everything this computer needs to start; None: it cannot be read."""
    for what, who in parts:
        if who is None:
            return f"the signature of {what} cannot be read"
        if who & withdrawn:
            return f"{what} is still signed with the older key"
    return None


# -- the computer ---------------------------------------------------------------

def read(path, limit=PE_MAX):
    """A regular file whole, None when it is not there."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC)
    except FileNotFoundError:
        return None
    with os.fdopen(fd, "rb") as f:
        st = os.fstat(fd)
        need(stat.S_ISREG(st.st_mode) and st.st_size <= limit, f"{path} is not a file of a sensible size")
        return f.read(limit)


def signers_or_none(data):
    try:
        return None if data is None else signers(data)
    except (Unreadable, struct.error):
        return None


def secure_boot(efivars):
    data = read(os.path.join(efivars, SECURE_BOOT), 16)
    return data is not None and len(data) == 5 and data[4] == 1


def revoked(efivars):
    """The generations dbx lists; Unreadable when it cannot be read."""
    data = read(os.path.join(efivars, DBX), LIST_MAX + 4)
    if data is None:
        return frozenset()
    need(len(data) >= 4, "dbx cut short")
    return frozenset(h for h, _ in certificate_hashes(data[4:]))


def notices(folder):
    """The notices the image carries: [(name, hashes, bytes)]."""
    try:
        names = os.listdir(folder)
    except FileNotFoundError:
        return []
    out = []
    for name in names:
        if NOTICE.fullmatch(name):
            data = read(os.path.join(folder, name), LIST_MAX)
            out.append((name, notice_hashes(data), data))
    return sorted(out)


def replace(path, data, sync_folder):
    """Put `data` at `path` on the EFI partition: the folder opened first, a
    name nothing starts, synced, renamed over, the file system and the folder
    synced, and read back."""
    folder = os.path.dirname(path)
    fd = os.open(folder, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
    try:
        temporary = path + ".new"
        try:
            with open(temporary, "wb") as f:
                f.write(data)
                f.flush()
                os.fsync(f.fileno())
            os.rename(temporary, path)
        except OSError as e:
            raise NotWritten(f"{os.path.basename(path)} on the EFI partition cannot be replaced "
                             f"({e.strerror or e}); the file there is as it was") from e
        finally:
            if os.path.lexists(temporary):
                os.unlink(temporary)
        sync_folder(fd)
    finally:
        os.close(fd)
    if read(path) != data:
        raise OSError(f"{path} does not read back as written")


def image_program(dump, objects):
    """The start file of a version, from its own image in the system's store:
    `dump` yields the lines of the image's listing (composefs dump format),
    `objects` is the store's folder."""
    found = []
    for line in dump:
        fields = line.split(" ", 9)
        if len(fields) > 8 and re.fullmatch(r"/boot/EFI/Linux/[A-Za-z0-9._+-]+\.efi", fields[0]):
            need(re.fullmatch(r"[0-9a-f]{2}/[0-9a-f]+", fields[8]), "the image's start file is of an unknown shape")
            found.append(fields[8])
    need(len(found) == 1, f"the image holds {len(found)} start files")
    data = read(os.path.join(objects, found[0]))
    need(data is not None, "the image's start file is not in the store")
    return data


def stored_program(manifest, bootc="/usr/bin/bootc", objects="/sysroot/composefs/objects", timeout=600):
    """image_program() of the version with the manifest `manifest`."""
    p = subprocess.Popen([bootc, "internals", "cfs", "--system", "oci", "dump", f"localhost/bootc-{manifest}"],
                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True, errors="surrogateescape")
    try:
        data = image_program(p.stdout, objects)
        need(p.wait(timeout) == 0, "the image's listing did not complete")
        return data
    finally:
        if p.poll() is None:
            p.kill()
        p.stdout.close()
        p.wait()


def withdraw(dep, c):
    """withdraw_now(), where a file that cannot be replaced makes the notice
    wait."""
    try:
        return withdraw_now(dep, c)
    except NotWritten as e:
        return "waits", str(e)


def withdraw_now(dep, c):
    """One start's work, after it is known good. `dep`: rouge-update's
    deployments(). `c`: esp, efivars, tree (the running root), arch (x64 or
    aa64), program(manifest) -> bytes, sync_folder, make_writable, say.
    Returns (state, why): "none" (nothing to do), "waits", "refused" (the
    firmware did not take it) or "given". One notice at most."""
    carried = notices(os.path.join(c["tree"], NOTICES.lstrip("/")))
    if not carried or not secure_boot(c["efivars"]):
        return "none", None
    held = revoked(c["efivars"])
    ever = held.union(*(n[1] for n in carried))
    esp, replace_ = c["esp"], lambda path, data: replace(path, data, c["sync_folder"])

    # The boot loader in both places: ours, when the one there is of a
    # withdrawn generation or cannot be read.
    own = read(os.path.join(c["tree"], f"usr/lib/systemd/boot/efi/systemd-boot{c['arch']}.efi.signed"))
    need(own is not None, "this version holds no signed boot loader")
    if signers(own) & ever:
        return "waits", "this version itself is signed with the older key"
    places = [os.path.join(esp, "EFI", "systemd", f"systemd-boot{c['arch']}.efi"),
              os.path.join(esp, "EFI", "BOOT", f"BOOT{c['arch'].upper()}.EFI")]
    for path in places:
        there = read(path)
        who = signers_or_none(there)
        if there is not None and (who is None or who & ever):
            replace_(path, own)
            c["say"](f"the boot loader at {path[len(esp):]} is replaced with this version's")

    notice = next_notice(carried, held)
    if notice is None:
        return "none", None
    name, withdrawn, data = notice
    if dep["staged"]:
        return "waits", "an update is staged"
    if not dep["kept"]:
        return "waits", "there is no version to go back to yet"
    parts = []
    for what, v in (("the version that runs", dep["running"]), ("the version kept to go back to", dep["kept"])):
        need(v and v["files"], f"bootc's status does not name the files of {what}")
        right = c["program"](v["digest"])
        path = os.path.join(esp, "EFI", "Linux", "bootc", f"bootc_composefs-{v['files']}.efi")
        if read(path) != right:
            replace_(path, right)
            c["say"](f"the start file of {what} was not its own; it is put back")
        parts.append((what, signers_or_none(right)))
    for path in places:
        there = read(path)
        if there is not None or path == places[0]:
            parts.append((f"the boot loader at {path[len(esp):]}", signers_or_none(there)))
    screen = read(os.path.join(esp, "EFI", "Linux", "rouge-cannot-start.efi"))
    if screen is not None:
        parts.append(("the screen of a computer that cannot start", signers_or_none(screen)))
    why = holds_back(withdrawn, parts)
    if why:
        return "waits", why

    path = os.path.join(c["efivars"], DBX)
    c["make_writable"](path)
    try:
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o644)
        try:
            written = os.write(fd, APPEND + data)
        finally:
            os.close(fd)
        if written != 4 + len(data):
            raise OSError("written in part")
    except OSError as e:
        return "refused", f"the firmware did not take it ({str(e)[:200]})"
    if not withdrawn <= revoked(c["efivars"]):
        return "refused", "the firmware took it and does not list it"
    return "given", name


def note(folder, state, why, at):
    """What `status` says of the last try, kept beside the record."""
    path = os.path.join(folder, "withdrawal.json")
    if state == "none":
        if os.path.lexists(path):
            os.unlink(path)
        return
    os.makedirs(folder, exist_ok=True)
    with open(path + ".new", "w") as f:
        json.dump({"state": state, "why": why, "at": at}, f)
        f.flush()
        os.fsync(f.fileno())
    os.rename(path + ".new", path)


def noted(folder):
    """note()'s last, or None."""
    try:
        data = read(os.path.join(folder, "withdrawal.json"), 4096)
        v = None if data is None else json.loads(data)
    except (OSError, ValueError):
        return None
    if not isinstance(v, dict) or v.get("state") not in ("waits", "refused", "given"):
        return None
    return {"state": v["state"], "why": str(v.get("why"))[:200], "at": str(v.get("at"))[:20]}


# -- the self-test: made-up programs, lists and computers ----------------------

def der(tag, *parts):
    body = b"".join(parts)
    size = len(body)
    if size < 128:
        return bytes([tag, size]) + body
    n = size.to_bytes((size.bit_length() + 7) // 8, "big")
    return bytes([tag, 0x80 | len(n)]) + n + body


def made_certificate(name):
    """(certificate, issuer, serial, hash)"""
    issuer = der(0x30, der(0x0C, b"issuer of " + name))
    serial = der(0x02, name[-1:])
    tbs = der(0x30, der(0xA0, der(0x02, b"\2")), serial, der(0x30), issuer, der(0x0C, name))
    return der(0x30, tbs, der(0x30), der(0x03, b"\0")), issuer, serial, hashlib.sha256(tbs).digest()


def made_program(name, contents=b"", key=None):
    """A PE program of one section, signed by the made-up key `key` (None: not
    signed)."""
    section = (b"text:" + name + contents).ljust(512, b"\0")
    section = section.ljust((len(section) + 511) // 512 * 512, b"\0")
    table = b""
    if key is not None:
        cert, issuer, serial, _ = made_certificate(key)
        info = der(0x30, der(0x02, b"\1"), der(0x30, issuer, serial))
        signed = der(0x30, der(0x02, b"\1"), der(0x31), der(0x30), der(0xA0, cert), der(0x31, info))
        blob = der(0x30, der(0x06, OID_SIGNED_DATA), der(0xA0, signed))
        entry = struct.pack("<IHH", 8 + len(blob), 0x200, 2) + blob
        table = entry.ljust((len(entry) + 7) // 8 * 8, b"\0")
    opt = bytearray(112 + 16 * 8)
    struct.pack_into("<H", opt, 0, 0x20B)
    struct.pack_into("<I", opt, 108, 16)
    if table:
        struct.pack_into("<II", opt, 112 + 8 * 4, 512 + len(section), len(table))
    head = bytearray(b"MZ".ljust(0x40, b"\0"))
    struct.pack_into("<I", head, 0x3C, 0x40)
    coff = b"PE\0\0" + struct.pack("<HHIIIHH", 0x8664, 1, 0, 0, 0, len(opt), 0)
    header = b".text".ljust(8, b"\0") + struct.pack("<IIII", len(section), 0x1000, len(section), 512) + bytes(16)
    return bytes(head + coff + bytes(opt) + header).ljust(512, b"\0") + section + table


def made_list(*hashes, when=bytes(16), kind=X509_SHA256):
    each = 16 + 32 + 16
    return b"".join(kind + struct.pack("<III", 28 + each, 0, each) + bytes(16) + h + when for h in hashes)


def made_notice(*hashes, **kw):
    cert = struct.pack("<IHH", 24 + 4, 0x200, 0x0EF1) + PKCS7_GUID + b"sign"
    return bytes(16) + cert + made_list(*hashes, **kw)


def self_test():
    import shutil
    import tempfile
    failed, count = [], [0]

    def check(what, ok):
        count[0] += 1
        try:
            good = ok()
        except Exception as e:  # noqa: BLE001 - a test reports it
            good = False
            what += f" ({type(e).__name__}: {e})"
        if not good:
            failed.append(what)
            print(f"FAILED: {what}")

    def unreadable(f):
        try:
            f()
        except (Unreadable, struct.error):
            return True
        return False

    old, new = made_certificate(b"key1")[3], made_certificate(b"key2")[3]
    program = made_program(b"a", key=b"key1")
    check("a signed program names its generation", lambda: signers(program) == {old} != {new})
    check("a program that is not signed", lambda: unreadable(lambda: signers(made_program(b"a"))))
    check("every cut short program is refused",
          lambda: all(unreadable(lambda: signers(program[:n])) for n in range(0, len(program) - 7)))
    check("something after the signatures", lambda: unreadable(lambda: signers(program + bytes(8))))

    def patched(at, value):
        b = bytearray(program)
        struct.pack_into("<I", b, at, value)
        return bytes(b)
    directory = 0x40 + 24 + 112 + 8 * 4
    check("a table that overlaps a section", lambda: unreadable(lambda: signers(patched(directory, 512))))
    check("a table past the end", lambda: unreadable(lambda: signers(patched(directory + 4, 1 << 30))))
    check("a section past the end", lambda: unreadable(lambda: signers(patched(0x40 + 24 + 240 + 16, 1 << 30))))
    start = struct.unpack_from("<I", program, directory)[0]
    check("a signature longer than the table", lambda: unreadable(lambda: signers(patched(start, 1 << 20))))
    check("any one byte changed is read or refused, nothing else", lambda: all(
        unreadable(lambda i=i: signers(program[:i] + bytes([program[i] ^ 0xFF]) + program[i + 1:]))
        or True for i in [*range(0, 512), *range(start, len(program))]))
    check("a list of hashes", lambda: {h for h, _ in certificate_hashes(made_list(old, new))} == {old, new})
    check("lists of another kind are passed over", lambda: certificate_hashes(made_list(old, kind=bytes(16))) == [])
    check("a cut short list", lambda: unreadable(lambda: certificate_hashes(made_list(old)[:-1])))
    check("a notice", lambda: notice_hashes(made_notice(old)) == {old})
    check("a notice with a time is refused", lambda: unreadable(lambda: notice_hashes(made_notice(old, when=b"\1" * 16))))
    check("a notice with another list", lambda: unreadable(lambda: notice_hashes(made_notice(old, kind=bytes(16)))))
    check("an empty notice", lambda: unreadable(lambda: notice_hashes(made_notice())))
    a, b = ("1.auth", frozenset({old}), b""), ("2.auth", frozenset({new}), b"")
    check("the oldest notice not yet held", lambda: next_notice([b, a], frozenset()) == a
          and next_notice([a, b], {old}) == b and next_notice([a, b], {old, new}) is None)
    check("what holds back", lambda: holds_back({old}, [("x", {new})]) is None
          and "older" in holds_back({old}, [("x", {new}), ("y", {old})])
          and "read" in holds_back({old}, [("x", None)]))
    listing = ["/ 0 40755 2 0 0 0 0.0 - - -\n", "/boot/EFI/Linux/6.1.efi 9 100644 1 0 0 0 0.0 ab/cdef - cdef\n"]
    d = tempfile.mkdtemp()
    try:
        os.makedirs(os.path.join(d, "o", "ab"))
        with open(os.path.join(d, "o", "ab", "cdef"), "wb") as f:
            f.write(b"the program")
        check("the start file from the image's listing",
              lambda: image_program(listing, os.path.join(d, "o")) == b"the program")
        check("a listing without one", lambda: unreadable(lambda: image_program(listing[:1], os.path.join(d, "o"))))
        for name, test in scenarios(os.path.join(d, "s"), shutil):
            check(name, test)
    finally:
        shutil.rmtree(d)
    print(f"rouge_signer self-test: {count[0]} checks, {len(failed)} failed")
    return 1 if failed else 0


def scenarios(d, shutil):
    """withdraw() on made-up computers."""
    old = made_certificate(b"key1")[3]
    one, two = (lambda name: made_program(name, key=b"key1")), (lambda name: made_program(name, key=b"key2"))

    def put(path, data):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)

    def computer(**over):
        shutil.rmtree(d, ignore_errors=True)
        s = dict(loader=one(b"loader"), other=one(b"loader"), running=two(b"run"), kept=two(b"kept"),
                 kept_file=None, screen=two(b"screen"), stray=None, secure=1, own=two(b"loader"),
                 dbx=b"", notice=made_notice(old), staged=None, has_kept=True)
        s.update(over)
        tree, esp, vars_ = (os.path.join(d, n) for n in ("tree", "esp", "vars"))
        put(os.path.join(tree, "usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed"), s["own"])
        os.makedirs(os.path.join(tree, NOTICES.lstrip("/")))
        if s["notice"]:
            put(os.path.join(tree, NOTICES.lstrip("/"), "20270101-a.auth"), s["notice"])
        put(os.path.join(vars_, SECURE_BOOT), bytes([6, 0, 0, 0, s["secure"]]))
        if s["dbx"]:
            put(os.path.join(vars_, DBX), bytes(4) + s["dbx"])
        for path, data in (("EFI/systemd/systemd-bootx64.efi", s["loader"]), ("EFI/BOOT/BOOTX64.EFI", s["other"]),
                           ("EFI/Linux/bootc/bootc_composefs-r.efi", s["running"]),
                           ("EFI/Linux/bootc/bootc_composefs-k.efi", s["kept_file"] or s["kept"]),
                           ("EFI/Linux/rouge-cannot-start.efi", s["screen"]), ("EFI/x/stray.efi", s["stray"])):
            if data is not None:
                put(os.path.join(esp, path), data)
        dep = {"running": {"digest": "r", "files": "r"}, "staged": s["staged"],
               "kept": {"digest": "k", "files": "k"} if s["has_kept"] else None}
        said = []
        c = {"tree": tree, "esp": esp, "efivars": vars_, "arch": "x64", "say": said.append,
             "program": lambda m: {"r": s["running"], "k": s["kept"]}[m],
             "sync_folder": os.fsync, "make_writable": lambda p: None}
        return dep, c, s

    def appended(c):
        data = read(os.path.join(c["efivars"], DBX))
        return data is not None and data.endswith(made_list(old))

    def run(**over):
        dep, c, s = computer(**over)
        # A made-up variable file is no firmware: what was appended is after
        # the attributes and the signature, not a list on its own.
        path = os.path.join(c["efivars"], DBX)

        def as_firmware(p):
            c["written"] = True
        c["make_writable"] = as_firmware
        real = globals()["revoked"]

        def listed(efivars):
            if not c.get("written"):
                return real(efivars)
            data = read(path) or b""
            return frozenset({old}) if data.endswith(made_list(old)) and not s.get("ignores") else frozenset()
        globals()["revoked"] = listed
        try:
            return withdraw(dep, c), c, s
        finally:
            globals()["revoked"] = real

    def waits(why, **over):
        (state, said), c, _ = run(**over)
        return state == "waits" and why in said and not appended(c)

    def given(**over):
        (state, _), c, _ = run(**over)
        return state == "given" and appended(c)

    def restored():
        (state, _), c, s = run(kept_file=one(b"kept"))
        return state == "given" and read(os.path.join(c["esp"], "EFI/Linux/bootc/bootc_composefs-k.efi")) == s["kept"]

    def loaders():
        (state, _), c, s = run(other=b"not a program")
        return state == "given" and all(read(os.path.join(c["esp"], p)) == s["own"] for p in
                                        ("EFI/systemd/systemd-bootx64.efi", "EFI/BOOT/BOOTX64.EFI"))

    def untouched_without(**over):
        (state, _), c, s = run(**over)
        return state == "none" and read(os.path.join(c["esp"], "EFI/systemd/systemd-bootx64.efi")) == s["loader"]

    def refused():
        dep, c, s = computer()
        os.makedirs(os.path.join(c["efivars"], DBX))
        real = globals()["revoked"]
        globals()["revoked"] = lambda e: frozenset()
        try:
            return withdraw(dep, c)[0] == "refused"
        finally:
            globals()["revoked"] = real

    def no_room():
        dep, c, s = computer(kept_file=one(b"kept"))
        path = os.path.join(c["esp"], "EFI/Linux/bootc/bootc_composefs-k.efi")
        real = os.fsync

        def full(fd):
            raise OSError(28, "No space left on device")
        os.fsync = full
        try:
            state, why = withdraw(dep, c)
        finally:
            os.fsync = real
        return (state == "waits" and "as it was" in why and not appended(c) and read(path) == s["kept_file"]
                and not os.path.exists(path + ".new"))

    return [
        ("no room to put a start file back: the old one stays whole, and it waits", no_room),
        ("all of the new generation: the loader is replaced and the notice given", loaders),
        ("an older program nothing needs does not hold it back", lambda: given(stray=one(b"stray"))),
        ("nor one that cannot be read", lambda: given(stray=b"junk")),
        ("the kept version of the older key holds it back", lambda: waits("kept to go back", kept=one(b"kept"))),
        ("the version that runs, likewise", lambda: waits("that runs", running=one(b"run"))),
        ("a file under the kept version's name that is not its own is put back", restored),
        ("an older screen holds it back", lambda: waits("cannot start", screen=one(b"screen"))),
        ("no kept version", lambda: waits("no version to go back", has_kept=False)),
        ("an update staged", lambda: waits("staged", staged={"digest": "s"})),
        ("this version is itself of the older key", lambda: waits("this version itself", own=one(b"loader"))),
        ("no Secure Boot: nothing", lambda: untouched_without(secure=0)),
        ("no notice: nothing", lambda: untouched_without(notice=None)),
        ("already held: nothing is written", lambda: run(dbx=made_list(old))[0][0] == "none"),
        ("a write the firmware refuses", refused),
    ]


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "signer":
        who = signers(read(sys.argv[2]) or b"")
        need(len(who) == 1, "signed by more than one key")
        print(next(iter(who)).hex())
    elif len(sys.argv) > 2 and sys.argv[1] == "notice":
        for name in sys.argv[2:]:
            try:
                need(NOTICE.fullmatch(os.path.basename(name)), "its name is not of a notice")
                notice_hashes(read(name, LIST_MAX) or b"")
            except (Unreadable, struct.error) as e:
                sys.exit(f"{name} is not a notice this system can read: {e}")
    elif sys.argv[1:] == ["self-test"]:
        sys.exit(self_test())
    else:
        sys.exit(__doc__.rsplit("\n\n", 1)[1])
