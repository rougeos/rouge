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
notice back.

A version's start file must be its own: the one under its name whose signed
command line names that version. A start file that is not its version's own
makes the notice wait until that version is replaced; it is never
overwritten. So does a start from another partition, or from a file that is
not ours to replace and is signed with the older key. The only file ever written on the EFI partition is the boot
loader, where ours is older or missing. A computer INSTALLED from an image
that carries a notice has no kept version, so it waits until its first
update; the installer that enrols the keys is to put the notices into dbx
with them (D428, not built).

A generation is named by what dbx names it by: the SHA-256 of its
certificate's to-be-signed part (EFI_CERT_X509_SHA256). Reading it from a
signed program does not check the signature: that is the firmware's to do.

Pure functions first (read a signed program, read signature lists, decide);
then the one step that touches the computer.

    python3 -I rouge_signer.py signer FILE     the generation of a signed program;
                                               3 where no one signer is named
    python3 -I rouge_signer.py fat DEVICE      whether nothing is broken on a FAT
                                               partition; if not, what is
    python3 -I rouge_signer.py notice KEK.crt CERT... -- FILE...
                                               refused unless each FILE is a
                                               notice signed by KEK.crt that
                                               withdraws none of the CERTs, in
                                               the form firmware takes
    python3 -I rouge_signer.py self-test
"""
import contextlib
import datetime
import errno
import fcntl
import hashlib
import json
import os
import re
import stat
import struct
import subprocess
import sys
import tempfile

# The image's label: the generation its programs are signed with.
LABEL = "org.rouge.boot.signer"
NOTICES = "/usr/lib/rouge/update/dbx"
NOTICE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*\.auth", re.ASCII)
# The boot loader is read whole; of any other program, its headers, its
# signatures and its command line.
LOADER_MAX = 16 << 20
SIGNATURES_MAX = 128 << 10
SECTION_MAX = 64 << 10
NOTICE_MAX = 16 << 10
# The composefs digest a start file's command line names.
VERITY = re.compile(r"(?:^|\s)composefs\.digest=v1-sha512-12:([0-9a-f]+)(?=\s|$)")
# systemd-boot's mark, in its .sdmagic section: what bootctl looks for.
BOOT_MARK = b"#### LoaderInfo: systemd-boot "
LIST_MAX = 1 << 20
# EFI_CERT_X509_SHA256_GUID, as stored.
X509_SHA256 = bytes.fromhex("92a4d23bc0967940b420fcf98ef103ed")
# EFI_CERT_TYPE_PKCS7_GUID, as stored.
PKCS7_GUID = bytes.fromhex("9dd2af4adf68ee498aa9347d375665a7")
OID_SIGNED_DATA = bytes.fromhex("2a864886f70d010702")
OID_SHA256 = bytes.fromhex("608648016503040201")
# NON_VOLATILE, BOOTSERVICE_ACCESS, RUNTIME_ACCESS,
# TIME_BASED_AUTHENTICATED_WRITE_ACCESS, APPEND_WRITE.
APPEND = struct.pack("<I", 0x67)
DBX = "dbx-d719b2cb-3d3a-4596-a3bc-dad00e67656f"
# What alone writes on an EFI partition that stays another system's.
SHARED_EFI = "/usr/libexec/rouge/shared-efi"
FIRMWARE_DB = "db-d719b2cb-3d3a-4596-a3bc-dad00e67656f"
# EFI_CERT_X509_GUID, as stored.
X509 = bytes.fromhex("a159c0a5e494a74a87b5ab155c2bf072")
SECURE_BOOT = "SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"


class Unreadable(ValueError):
    pass


class NotWritten(OSError):
    """The boot loader on the EFI partition could not be replaced (it is as it
    was), or does not read back as written."""


def need(condition, what):
    if not condition:
        raise Unreadable(what)


# -- a signed program ----------------------------------------------------------

def part(read, at, size):
    out = read(at, size)
    need(len(out) == size, "the file is cut short")
    return out


def headers(read, total):
    """(sections [(name, size, offset)], offset of the certificate table, its
    size) of a PE program of `total` bytes, read(offset, size) by parts.
    Unreadable when the headers or a section are cut short."""
    head = read(0, 0x40)
    need(len(head) == 0x40 and head[:2] == b"MZ", "not a program")
    pe = struct.unpack_from("<I", head, 0x3C)[0]
    need(pe + 24 <= total, "not a program")
    coff = part(read, pe, 24)
    need(coff[:4] == b"PE\0\0", "not a program")
    count, optional = struct.unpack_from("<H", coff, 6)[0], struct.unpack_from("<H", coff, 20)[0]
    need(2 <= optional <= 4096 and count <= 96 and pe + 24 + optional + 40 * count <= total, "headers cut short")
    opt = part(read, pe + 24, optional + 40 * count)
    magic = struct.unpack_from("<H", opt)[0]
    need(magic in (0x10B, 0x20B), "not a program")
    dirs = 96 if magic == 0x10B else 112
    start = size = 0
    if dirs + 8 * 5 <= optional and struct.unpack_from("<I", opt, dirs - 4)[0] >= 5:
        start, size = struct.unpack_from("<II", opt, dirs + 8 * 4)
    sections = []
    for i in range(count):
        at = optional + 40 * i
        vsize, _, rsize, ptr = struct.unpack_from("<IIII", opt, at + 8)
        need(ptr + rsize <= total, "a section is cut short")
        sections.append((opt[at:at + 8].rstrip(b"\0"), min(vsize, rsize), ptr, rsize))
    return sections, start, size


def certificate_table(read, total):
    """The signatures of a PE program: the PKCS#7 blobs of its certificate
    table. Unreadable when the table is cut short, overlaps a section or is
    followed by anything."""
    sections, start, size = headers(read, total)
    need(start and size, "not signed")
    need(size <= SIGNATURES_MAX and start % 8 == 0 and start + size <= total, "signatures cut short")
    need(total - (start + size) < 8, "something follows the signatures")
    need(all(not rsize or ptr + rsize <= start for _, _, ptr, rsize in sections), "the signatures overlap a section")
    table, out, at = part(read, start, size), [], 0
    while at < size:
        need(at + 8 <= size, "signatures cut short")
        length, revision, kind = struct.unpack_from("<IHH", table, at)
        need(length >= 8 and at + length <= size and revision == 0x200 and kind == 2, "a signature of an unknown form")
        out.append(table[at + 8:at + length])
        at += (length + 7) & ~7
    return out


def section(read, total, name):
    """The contents of the one section `name`, of a sensible size."""
    found = [(size, ptr) for n, size, ptr, _ in headers(read, total)[0] if n == name]
    need(len(found) == 1 and found[0][0] <= SECTION_MAX, f"no one {name.decode()} section of a sensible size")
    return part(read, found[0][1], found[0][0])


def from_bytes(data):
    return (lambda at, size: data[at:at + size]), len(data)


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


def signed_by(read, total):
    """The generations (32 bytes each) that signed the program."""
    out = set()
    for blob in certificate_table(read, total):
        out |= pkcs7_signers(blob)
    need(out, "not signed")
    return frozenset(out)


def signers(data):
    return signed_by(*from_bytes(data))


def inspect(path):
    """What a program on the EFI partition is, from one opening of it and
    only the parts needed: None when there is none, else {"signers" (or None:
    cannot be read), "verity" (the version its command line names, or None),
    "boot" (whether it is systemd-boot)}."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC)
    except FileNotFoundError:
        return None
    found = {"signers": None, "verity": None, "boot": False}
    try:
        st = os.fstat(fd)
        need(stat.S_ISREG(st.st_mode), f"{path} is not a file")

        def read(at, size):
            return os.pread(fd, size, at)
        for key, get in (("signers", lambda: signed_by(read, st.st_size)),
                         ("verity", lambda: named_by(section(read, st.st_size, b".cmdline"))),
                         ("boot", lambda: section(read, st.st_size, b".sdmagic").startswith(BOOT_MARK))):
            try:
                found[key] = get()
            except (Unreadable, struct.error):
                pass
    finally:
        os.close(fd)
    return found


def named_by(cmdline):
    """The one composefs digest a command line names, or None."""
    found = set(VERITY.findall(cmdline.rstrip(b"\0").decode("ascii", errors="replace")))
    return found.pop() if len(found) == 1 else None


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


def notice_date(data):
    """When the notice was made (its EFI_TIME), which is their order."""
    need(len(data) >= 16, "a notice cut short")
    year, month, day, hour, minute, second = struct.unpack_from("<HBBBBB", data)
    try:
        datetime.datetime(year, month, day, hour, minute, second)
    except ValueError:
        year = 0
    need(year >= 2000 and data[7:16] == bytes(9), "a notice with a date that is not one")
    return year, month, day, hour, minute, second


def notice_message(data):
    """What a notice's signature is over: the variable's name and GUID, the
    attributes (with append), the date and the list."""
    length = struct.unpack_from("<I", data, 16)[0]
    return ("dbx".encode("utf-16-le") + bytes.fromhex("cbb219d73a3d9645a3bcdad00e67656f") + APPEND
            + data[:16] + data[16 + length:])


def firmware_form(data):
    """Refuses a notice's signature in a form firmware does not take: another
    digest than SHA-256, or signed attributes. Asked at the build."""
    length = struct.unpack_from("<I", data, 16)[0]
    signed = data[40:16 + length]

    def algorithm(at, stop):
        _, oid, end = tlv(signed, at, stop, 0x06)
        need(signed[oid:end] == OID_SHA256, "its signature's digest is not SHA-256")

    _, body, end = tlv(signed, 0, len(signed), 0x30)
    parts = children(signed, body, end)
    need(len(parts) >= 4 and parts[1][0] == 0x31 and parts[-1][0] == 0x31, "a signature of an unknown shape")
    for _, _, inner, stop in children(signed, parts[1][2], parts[1][3]):
        algorithm(inner, stop)
    signers_ = children(signed, parts[-1][2], parts[-1][3])
    need(signers_, "a signature without a signer")
    for _, _, inner, stop in signers_:
        info = children(signed, inner, stop)
        need(len(info) >= 5 and info[2][0] == 0x30, "a signer of an unknown shape")
        algorithm(info[2][2], info[2][3])
        need(info[3][0] != 0xA0, "its signature has signed attributes")


def signed_by_kek(data, kek):
    """Whether the notice's signature is one of `kek`'s (a PEM certificate's
    path): asked of openssl, at the build."""
    length = struct.unpack_from("<I", data, 16)[0]
    signed = data[40:16 + length]

    def der_value(tag, body):
        n = len(body).to_bytes((len(body).bit_length() + 7) // 8 or 1, "big")
        return bytes([tag]) + (bytes([len(body)]) if len(body) < 128 else bytes([0x80 | len(n)]) + n) + body
    # The firmware's form is the bare SignedData; openssl wants it wrapped.
    wrapped = der_value(0x30, der_value(0x06, OID_SIGNED_DATA) + der_value(0xA0, signed))
    with tempfile.TemporaryDirectory() as d:
        sig, content = os.path.join(d, "sig"), os.path.join(d, "content")
        with open(sig, "wb") as f:
            f.write(wrapped)
        with open(content, "wb") as f:
            f.write(notice_message(data))
        return subprocess.run(["openssl", "smime", "-verify", "-binary", "-inform", "DER", "-in", sig, "-content",
                               content, "-noverify", "-nointern", "-certfile", kek],
                              stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              timeout=60).returncode == 0


def notice_hashes(data):
    """The generations a notice (an authenticated append) withdraws."""
    need(16 + 24 <= len(data) <= NOTICE_MAX, "a notice cut short, or too large")
    notice_date(data)
    length, revision, kind = struct.unpack_from("<IHH", data, 16)
    need(revision == 0x200 and kind == 0x0EF1 and data[24:40] == PKCS7_GUID, "not a signed append")
    need(24 <= length <= len(data) - 16, "a notice cut short")
    entries = certificate_hashes(data[16 + length:], only=True)
    need(entries, "a notice that withdraws nothing")
    need(all(when == bytes(16) for _, when in entries), "a notice with a revocation time")
    return frozenset(h for h, _ in entries)


# -- decisions -----------------------------------------------------------------

def next_notice(notices, held, tried=()):
    """The oldest of `notices` (sorted) that the firmware does not hold whole
    and that was not tried in vain with this version, or None."""
    for notice in notices:
        if not notice["hashes"] <= held and notice["hash"] not in tried:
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

def read(path, limit):
    """A regular file whole, None when it is not there."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC)
    except FileNotFoundError:
        return None
    with os.fdopen(fd, "rb") as f:
        st = os.fstat(fd)
        need(stat.S_ISREG(st.st_mode) and st.st_size <= limit, f"{path} is not a file of a sensible size")
        return f.read(limit)


def writable(path):
    """Takes the immutable flag off a variable's file, which efivarfs sets on
    most of them."""
    try:
        fd = os.open(path, os.O_RDONLY)
    except FileNotFoundError:
        return
    try:
        # FS_IOC_GETFLAGS, FS_IOC_SETFLAGS, FS_IMMUTABLE_FL
        flags = struct.unpack("i", fcntl.ioctl(fd, 0x80086601, struct.pack("i", 0)))[0]
        if flags & 0x10:
            fcntl.ioctl(fd, 0x40086602, struct.pack("i", flags & ~0x10))
    except OSError as e:
        # A file system without such flags has none to take off.
        if e.errno not in (errno.ENOTTY, errno.EOPNOTSUPP):
            raise
    finally:
        os.close(fd)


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


def trusted(efivars):
    """The hashes of the certificates the firmware's db holds."""
    data = read(os.path.join(efivars, FIRMWARE_DB), LIST_MAX + 4)
    need(data is not None and len(data) >= 4, "the firmware's db cannot be read")
    out, at = set(), 4
    while at < len(data):
        need(at + 28 <= len(data), "db cut short")
        length, header, each = struct.unpack_from("<III", data, at + 16)
        need(length >= 28 + header and at + length <= len(data) and each > 16, "db cut short")
        for i in range(at + 28 + header, at + length - each + 1, each):
            if data[at:at + 16] == X509:
                try:
                    out.add(certificate(data[i + 16:i + each])[2])
                except (Unreadable, struct.error):
                    pass  # a maker's certificate of another shape
            elif data[at:at + 16] == X509_SHA256:
                out.add(data[i + 16:i + 48])
        at += length
    return frozenset(out)


def notices(folder):
    """The notices the image carries, the oldest first: {"name", "date",
    "hash" (of the file), "hashes" (withdrawn), "data"}."""
    try:
        names = os.listdir(folder)
    except FileNotFoundError:
        return []
    out = []
    for name in names:
        if NOTICE.fullmatch(name):
            data = read(os.path.join(folder, name), NOTICE_MAX)
            out.append({"name": name, "hashes": notice_hashes(data), "date": notice_date(data), "data": data,
                        "hash": hashlib.sha256(data).hexdigest()})
    return sorted(out, key=lambda n: (n["date"], n["name"]))


def own_loader(tree, arch):
    """This version's signed boot loader."""
    data = read(os.path.join(tree, f"usr/lib/systemd/boot/efi/systemd-boot{arch}.efi.signed"), LOADER_MAX)
    need(data is not None, "this version holds no signed boot loader")
    return data


def usable(tree, efivars, arch):
    """(notices that may be given, names of those that may not): none may
    name a certificate in the firmware's db, with which it would refuse
    everything, nor the signer of this version."""
    carried = notices(os.path.join(tree, NOTICES.lstrip("/")))
    if not carried:
        return [], []
    never = trusted(efivars) | signers(own_loader(tree, arch))
    return ([n for n in carried if not n["hashes"] & never],
            [n["name"] for n in carried if n["hashes"] & never])


def withdrawn_here(tree, efivars, arch):
    """The generations nothing may be staged of: what dbx lists, and what
    this version's own notices name."""
    return revoked(efivars).union(*(n["hashes"] for n in usable(tree, efivars, arch)[0]))


def any_open(tree, efivars):
    """Whether the image carries a notice the firmware does not hold, on a
    computer with Secure Boot: else there is nothing to do, and nothing else
    is read."""
    carried = notices(os.path.join(tree, NOTICES.lstrip("/")))
    if not carried or not secure_boot(efivars):
        return False
    held = revoked(efivars)
    return any(not n["hashes"] <= held for n in carried)


def replace(path, data, sync_folder):
    """Put `data` at `path` on the EFI partition: the folder opened first, a
    name nothing starts, synced, renamed over, the file system and the folder
    synced, and read back."""
    folder = os.path.dirname(path)
    os.makedirs(folder, exist_ok=True)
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
    read_back(path, data)


def read_back(path, data):
    if read(path, LOADER_MAX) != data:
        raise NotWritten(f"{os.path.basename(path)} on the EFI partition does not read back as written")


def replace_shared(path, data):
    """The same where the EFI partition stays another system's (shared): by the
    one program that opens it, which shuts it again. One that cannot be shut is
    NotWritten too: no key is withdrawn after it."""
    try:
        # In a unit of its own, which shuts the partition whatever is killed.
        subprocess.run(["systemd-run", "--quiet", "--wait", "--collect", f"--property=ExecStopPost={SHARED_EFI} close",
                        SHARED_EFI, "replace"], check=True, stdin=subprocess.DEVNULL, timeout=300)
    except (OSError, subprocess.SubprocessError) as e:
        # Where the unit could not be made, or is still at it.
        with contextlib.suppress(OSError, subprocess.SubprocessError):
            subprocess.run([SHARED_EFI, "close"], stdin=subprocess.DEVNULL, timeout=300)
        raise NotWritten(f"the boot loader on the EFI partition cannot be replaced ({e})") from e
    read_back(path, data)


def read_only(where, mounts="/proc/self/mountinfo"):
    """Whether the file system mounted at `where` is read-only itself, and not
    only as it is seen from here."""
    with open(mounts) as f:
        found = [line.split() for line in f if line.split()[4] == where]
    return bool(found) and "ro" in found[-1][-1].split(",")


def shared(c):
    """Whether the EFI partition stays another system's (T1619): our boot
    images have a partition of their own then, and our boot loader's one file
    is all that is ever written there."""
    return c["boot"] != c["esp"]


# All that `fsck.vfat -n` (dosfstools 4.2) may say of a partition that something
# of ours is about to write to, by its own sentences, in its own order and each
# once: what it found and what it would do. Three things concern no file. The
# mark of a partition that was not unmounted, which the copy of its first
# sector does not have. Its label: Windows writes a new one to the root folder
# alone (fatlabel(8)), and a letter past 127 counts as not valid on x86. And a
# wrong number of free clusters, which Linux counts anew. A label is anybody's
# text, and stays on its one line, so it can be no sentence and hide none: none
# of its 11 letters where it is empty, and up to five for each past 127 (" 1/2 ").
LABEL_SAID = r"'[^\x00-\x1f\x7f]{0,55}'"
FAT_SAYS = (
    r"fsck\.fat [0-9.]+ \([0-9-]+\)\n",
    r"There are differences between boot sector and its backup\.\n"
    r"This is mostly harmless\. Differences: \(offset:original/backup\)\n  65:01/00\n  Not automatically fixing this\.\n",
    rf"Label {LABEL_SAID} stored in boot sector is not valid\.\n  Auto-removing label from boot sector\.\n",
    rf"(?:There is no label in boot sector, but there is volume label {LABEL_SAID} stored in root directory"
    rf"|Volume label {LABEL_SAID} stored in root directory and label {LABEL_SAID} stored in boot sector and different\.)\n"
    r"  Auto-copying volume label from root directory to boot sector\.\n"
    rf"|Label in boot sector is {LABEL_SAID}, but there is no volume label in root directory\.\n"
    r"  Auto-removing label from boot sector\.\n"
    rf"|Volume label {LABEL_SAID} stored in root directory is not valid\.\n  Auto-removing label\.\n",
    r"Dirty bit is set\. Fs was not properly unmounted and some data may be corrupt\.\n Automatically removing dirty bit\.\n",
    r"Free cluster summary (?:wrong \(-?\d+ vs\. really \d+\)\n  Auto-correcting\.|uninitialized \(should be \d+\))\n",
    r"\nLeaving filesystem unchanged\.\n",
    r"/dev/\S+: \d+ files, \d+/\d+ clusters\n")
FAT_SOUND = re.compile(FAT_SAYS[0] + "".join(f"(?:{x})?" for x in FAT_SAYS[1:-1]) + FAT_SAYS[-1])
FAT_SO_FAR = re.compile("".join(f"(?:{x})?" for x in FAT_SAYS))
# And on its error output, that a character set has no table.
FAT_WARNS = re.compile(r"Cannot initialize conversion from .*|Using internal CP850 conversion table")


def fat_damage(status, said, warned):
    """None where the whole answer of fsck.vfat -n says that nothing is broken
    on a partition, else why it is not written to: words, never empty. It ends
    with 0 too where it found something that it would not repair by itself. The
    installer and shared-efi both go by this."""
    more = [line for line in warned.splitlines() if not FAT_WARNS.fullmatch(line)]
    if status in (0, 1) and not more and FAT_SOUND.fullmatch(said):
        return None
    rest = said[FAT_SO_FAR.match(said).end():].splitlines()
    odd = next((line.strip() for line in (*rest, *more) if line.strip()), "its check did not end")
    return "".join(c if c.isprintable() else "?" for c in odd)


def loader_places(c):
    """(path, ours by its place) of the boot loader: on a shared EFI partition
    our own folder there. Else systemd's, and the fallback path (which another
    system may own all the same) and the file this start came from when that is
    on this partition elsewhere."""
    esp, arch, started = c["esp"], c["arch"], c.get("started")
    if shared(c):
        return [(os.path.join(esp, "EFI", "ROUGE", f"BOOT{arch.upper()}.EFI"), True)]
    places = [(os.path.join(esp, "EFI", "systemd", f"systemd-boot{arch}.efi"), True)]
    places.append((os.path.join(esp, "EFI", "BOOT", f"BOOT{arch.upper()}.EFI"), False))
    if started and os.path.exists(started) and not any(os.path.exists(p) and os.path.samefile(p, started)
                                                       for p, _ in places):
        places.append((started, False))
    return places


def withdraw(dep, c):
    """One start's work, after it is known good. `dep`: rouge-update's
    deployments(). `c`: esp, boot (where the boot images are), efivars, tree (the running root), arch (x64 or
    aa64), started (the loader's file this start came from, if on this
    partition), elsewhere (this start came from another one), tried (hashes of the notices tried in vain with this version),
    sync_folder, make_writable, say. Returns (state, why): "none" (nothing to
    do), "waits", "refused" or "given"; on "refused" of a write, c["failed"]
    is that notice's hash. One notice at most is written. c["warning"] is set
    when what holds back will not go by itself at the next start, c["again"]
    when "refused" only repeats an earlier try."""
    try:
        return withdraw_now(dep, c)
    except NotWritten as e:
        c["warning"] = True
        return "waits", str(e)


def withdraw_now(dep, c):
    if not any_open(c["tree"], c["efivars"]):
        return "none", None
    own = own_loader(c["tree"], c["arch"])
    good, bad = usable(c["tree"], c["efivars"], c["arch"])
    held = revoked(c["efivars"])
    ever = held.union(*(n["hashes"] for n in good))
    refused = (f"the notice {bad[0]} names a key this computer starts from: it is never given"
               if bad else None)
    if signers(own) & ever:
        return "waits", "this version itself is signed with the older key"
    notice = next_notice(good, held, c.get("tried", ()))
    if notice is None:
        left = next_notice(good, held)
        if left is not None:
            c["again"] = True
            return "refused", f"the firmware did not take the notice {left['name']}; tried again with the next version"
        return ("refused", refused) if refused else ("none", None)

    # The boot loader: ours, where ours is missing, of a withdrawn generation
    # or cannot be read. In a place that another system may own, only a file
    # that is systemd-boot is ours.
    esp = c["esp"]
    places = loader_places(c)
    for path, by_place in places:
        there = inspect(path)
        if not by_place and not (there and there["boot"]):
            continue
        if there is None or there["signers"] is None or there["signers"] & ever:
            if shared(c):
                replace_shared(path, own)
            else:
                replace(path, own, c["sync_folder"])
            c["say"](f"the boot loader at {path[len(esp):]} is replaced with this version's")
        elif not shared(c) and os.path.lexists(path + ".new"):
            os.unlink(path + ".new")

    # What the firmware started this time must go on starting.
    if c.get("elsewhere"):
        c["warning"] = True
        return "waits", "this computer was started from another partition"
    started = c.get("started")
    there = inspect(started) if started else None
    if (there is not None and (shared(c) or not there["boot"]) and there["signers"] and there["signers"] & notice["hashes"]
            and not any(by_place and os.path.exists(p) and os.path.samefile(p, started) for p, by_place in places)):
        c["warning"] = True
        return "waits", "the file this start came from is signed with the older key"
    if dep["staged"]:
        return "waits", "an update is staged"
    if not dep["kept"]:
        return "waits", "there is no version to go back to yet"
    # Everything is judged as it is on the partition now, and then written to
    # the firmware at once.
    parts = []
    for what, v in (("the version that runs", dep["running"]), ("the version kept to go back to", dep["kept"])):
        need(v and v["files"], f"bootc's status does not name the files of {what}")
        there = inspect(os.path.join(c["boot"], "EFI", "Linux", "bootc", f"bootc_composefs-{v['files']}.efi"))
        if there is None or there["signers"] is None or there["verity"] != v["files"]:
            c["warning"] = True
            return "waits", (f"the start file of {what} ({v['version'] or v['digest'][:19]}) is not its own; "
                             "this waits until that version is replaced")
        parts.append((what, there["signers"]))
    for path, by_place in places:
        there = inspect(path)
        if there is not None and (by_place or there["boot"]):
            parts.append((f"the boot loader at {path[len(esp):]}", there["signers"]))
    screen = inspect(os.path.join(c["boot"], "EFI", "Linux", "rouge-cannot-start.efi"))
    if screen is not None:
        parts.append(("the screen of a computer that cannot start", screen["signers"]))
    why = holds_back(notice["hashes"], parts)
    if why:
        return "waits", why

    # Whoever opened it: another system's partition is shut before a key goes.
    if shared(c) and not read_only(esp, c.get("mounts", "/proc/self/mountinfo")):
        c["warning"] = True
        return "waits", "the EFI partition that is shared with another system is open for writing"
    path = os.path.join(c["efivars"], DBX)
    c["make_writable"](path)
    try:
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o644)
        try:
            written = os.write(fd, APPEND + notice["data"])
        finally:
            os.close(fd)
        if written != 4 + len(notice["data"]):
            raise OSError("written in part")
    except OSError as e:
        c["failed"] = notice["hash"]
        return "refused", f"the firmware did not take it ({str(e)[:200]})"
    if not notice["hashes"] <= revoked(c["efivars"]):
        c["failed"] = notice["hash"]
        return "refused", "the firmware took it and does not list it"
    if next_notice(good, revoked(c["efivars"]), c.get("tried", ())):
        return "waits", "one notice was given; another goes at a later start"
    return ("refused", refused) if refused else ("given", notice["name"])


def stored(folder):
    try:
        data = read(os.path.join(folder, "withdrawal.json"), 16 << 10)
        v = None if data is None else json.loads(data)
    except (OSError, ValueError):
        return {}
    return v if isinstance(v, dict) else {}


def tried(folder, version):
    """The hashes of the notices tried in vain with the version `version`."""
    t = stored(folder).get("tried")
    return frozenset(k for k, v in t.items() if v == version) if isinstance(t, dict) else frozenset()


def note(folder, state, why, at, failed=None, version=None, again=False):
    """What `status` says of the last try with the running version, and which
    notices were tried in vain with which version, kept beside the record.
    `again`: a repeated refusal, which leaves the first one's words."""
    path = os.path.join(folder, "withdrawal.json")
    before = stored(folder)
    if again and before.get("state") == "refused" and version is not None and before.get("version") == version:
        why = before.get("why")
    t = before.get("tried") if isinstance(before.get("tried"), dict) else {}
    if version is not None:
        t = {k: v for k, v in t.items() if v == version}
    if failed:
        t[failed] = version
    if state == "none":
        if os.path.lexists(path):
            os.unlink(path)
        return
    os.makedirs(folder, mode=0o700, exist_ok=True)
    with open(path + ".new", "w") as f:
        json.dump({"state": state, "why": why, "at": at, "version": version, "tried": t}, f)
        f.flush()
        os.fsync(f.fileno())
    os.rename(path + ".new", path)


def noted(folder, version=None):
    """note()'s last, or None; also None when it was of another version than
    `version`, the one that runs."""
    v = stored(folder)
    if version is not None and v.get("version") not in (None, version):
        return None
    if v.get("state") not in ("waits", "refused", "given"):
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


def made_program(name, contents=b"", key=None, verity=None, boot=False):
    """A PE program signed by the made-up key `key` (or by each of a tuple of
    them; None: not signed), with a
    command line naming `verity`, or systemd-boot's mark."""
    parts = [(b".text", b"text:" + name + contents)]
    if verity:
        parts.append((b".cmdline", b"rw composefs.digest=v1-sha512-12:" + verity.encode() + b" quiet\0"))
    if boot:
        parts.append((b".sdmagic", BOOT_MARK + b"261 ####\0"))
    opt = bytearray(112 + 16 * 8)
    struct.pack_into("<H", opt, 0, 0x20B)
    struct.pack_into("<I", opt, 108, 16)
    headers_, body = b"", b""
    for n, data in parts:
        raw = data.ljust((len(data) + 511) // 512 * 512, b"\0")
        headers_ += n.ljust(8, b"\0") + struct.pack("<IIII", len(data), 0x1000, len(raw), 1024 + len(body)) + bytes(16)
        body += raw
    table = b""
    for key in (key if isinstance(key, tuple) else (key,) if key else ()):
        cert, issuer, serial, _ = made_certificate(key)
        info = der(0x30, der(0x02, b"\1"), der(0x30, issuer, serial))
        signed = der(0x30, der(0x02, b"\1"), der(0x31), der(0x30), der(0xA0, cert), der(0x31, info))
        blob = der(0x30, der(0x06, OID_SIGNED_DATA), der(0xA0, signed))
        entry = struct.pack("<IHH", 8 + len(blob), 0x200, 2) + blob
        table += entry.ljust((len(entry) + 7) // 8 * 8, b"\0")
    if table:
        struct.pack_into("<II", opt, 112 + 8 * 4, 1024 + len(body), len(table))
    head = bytearray(b"MZ".ljust(0x40, b"\0"))
    struct.pack_into("<I", head, 0x3C, 0x40)
    coff = b"PE\0\0" + struct.pack("<HHIIIHH", 0x8664, len(parts), 0, 0, 0, len(opt), 0)
    return bytes(head + coff + bytes(opt) + headers_).ljust(1024, b"\0") + body + table


def made_list(*hashes, when=bytes(16), kind=X509_SHA256):
    each = 16 + 32 + 16
    return b"".join(kind + struct.pack("<III", 28 + each, 0, each) + bytes(16) + h + when for h in hashes)


# The size of the volume of made_fat: over 65525 clusters of a sector each, as
# FAT32 has to have.
FAT_MADE = 80000 * 512


def made_fat(root, first, mark):
    """[(place, bytes)] of a FAT32 that holds nothing but labels, for a file of
    FAT_MADE bytes: 32 sectors, two tables of 640, the root folder's cluster."""
    sector = bytearray(512)
    sector[0:11] = b"\xeb\x58\x90mkfs.fat"
    struct.pack_into("<HBHBHHBHHHII", sector, 11, 512, 1, 32, 2, 0, 0, 0xF8, 0, 32, 2, 0, 80000)
    struct.pack_into("<IHHIHH", sector, 36, 640, 0, 0, 2, 1, 6)
    struct.pack_into("<BBBI11s8s", sector, 64, 0x80, mark, 0x29, 0x12345678, first, b"FAT32   ")
    sector[510:] = b"\x55\xaa"
    copy = bytes(sector[:65]) + b"\0" + bytes(sector[66:])
    info = b"RRaA" + bytes(480) + b"rrAa" + struct.pack("<II", 80000 - 32 - 2 * 640 - 1, 2) + bytes(14) + b"\x55\xaa"
    table = struct.pack("<III", 0x0FFFFFF8, 0x0FFFFFFF, 0x0FFFFFF8)
    return [(0, bytes(sector)), (512, info), (6 * 512, copy), (7 * 512, info), (32 * 512, table), ((32 + 640) * 512, table),
            ((32 + 2 * 640) * 512, b"" if root is None else root + b"\x08" + bytes(20))]


def made_notice(*hashes, date=(2027, 1, 1), **kw):
    stamp = struct.pack("<HBB", *date) + bytes(12)
    cert = struct.pack("<IHH", 24 + 4, 0x200, 0x0EF1) + PKCS7_GUID + b"sign"
    return stamp + cert + made_list(*hashes, **kw)


def self_test():
    import shutil
    source = os.path.join(os.path.dirname(os.path.realpath(__file__)), "dbx")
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
    both = signers(made_program(b"a", key=(b"key1", b"key2")))
    check("a program with two signatures names both, and holds back",
          lambda: both == {old, new} and "older" in holds_back({old}, [("x", both)]))
    check("a notice of 30 February", lambda: unreadable(lambda: notice_hashes(made_notice(old, date=(2027, 2, 30)))))
    check("a program that is not signed", lambda: unreadable(lambda: signers(made_program(b"a"))))
    check("every cut short program is refused",
          lambda: all(unreadable(lambda: signers(program[:n])) for n in range(0, len(program) - 7)))
    check("something after the signatures", lambda: unreadable(lambda: signers(program + bytes(8))))

    def patched(at, value):
        b = bytearray(program)
        struct.pack_into("<I", b, at, value)
        return bytes(b)
    directory = 0x40 + 24 + 112 + 8 * 4
    start = struct.unpack_from("<I", program, directory)[0]
    check("a table that overlaps a section", lambda: unreadable(lambda: signers(patched(directory, 1024))))
    check("a table past the end", lambda: unreadable(lambda: signers(patched(directory + 4, 1 << 30))))
    check("a section past the end", lambda: unreadable(lambda: signers(patched(0x40 + 24 + 240 + 16, 1 << 30))))
    check("a signature longer than the table", lambda: unreadable(lambda: signers(patched(start, 1 << 20))))
    check("any one byte changed is read or refused, nothing else", lambda: all(
        unreadable(lambda i=i: signers(program[:i] + bytes([program[i] ^ 0xFF]) + program[i + 1:]))
        or True for i in [*range(0, 1024), *range(start, len(program))]))
    check("a list of hashes", lambda: {h for h, _ in certificate_hashes(made_list(old, new))} == {old, new})
    check("lists of another kind are passed over", lambda: certificate_hashes(made_list(old, kind=bytes(16))) == [])
    check("a cut short list", lambda: unreadable(lambda: certificate_hashes(made_list(old)[:-1])))
    check("a notice", lambda: notice_hashes(made_notice(old)) == {old})
    check("a notice with a time is refused", lambda: unreadable(lambda: notice_hashes(made_notice(old, when=b"\1" * 16))))
    check("a notice with another list", lambda: unreadable(lambda: notice_hashes(made_notice(old, kind=bytes(16)))))
    check("an empty notice", lambda: unreadable(lambda: notice_hashes(made_notice())))
    check("a notice with a date that is none", lambda: unreadable(lambda: notice_hashes(made_notice(old, date=(2027, 13, 1)))))
    a = {"name": "b.auth", "hashes": frozenset({old}), "hash": "1"}
    b = {"name": "a.auth", "hashes": frozenset({new}), "hash": "2"}
    check("the oldest notice not yet held, nor tried in vain", lambda: next_notice([a, b], frozenset()) == a
          and next_notice([a, b], {old}) == b and next_notice([a, b], frozenset(), {"1"}) == b
          and next_notice([a, b], {old, new}) is None)
    check("what holds back", lambda: holds_back({old}, [("x", {new})]) is None
          and "older" in holds_back({old}, [("x", {new}), ("y", {old})])
          and "read" in holds_back({old}, [("x", None)]))
    # What fsck.vfat 4.2 says, by its own words (src/check.c, boot.c and fat.c).
    opens, ends, all_ = "fsck.fat 4.2 (2021-01-31)\n", "\nLeaving filesystem unchanged.\n", "/dev/x1: 13 files, 5/99 clusters\n"
    differs = ("There are differences between boot sector and its backup.\nThis is mostly harmless. Differences: "
               "(offset:original/backup)\n  65:01/00\n  Not automatically fixing this.\n")
    dirty = ("Dirty bit is set. Fs was not properly unmounted and some data may be corrupt.\n Automatically removing dirty bit.\n")
    summary = "Free cluster summary wrong (94 vs. really 93)\n  Auto-correcting.\n"
    none_ = "Free cluster summary uninitialized (should be 93)\n"
    copies = "  Auto-copying volume label from root directory to boot sector.\n"
    in_root = "There is no label in boot sector, but there is volume label '%s' stored in root directory\n" + copies
    two = "Volume label '%s' stored in root directory and label '%s' stored in boot sector and different.\n" + copies
    in_boot = "Label in boot sector is '%s', but there is no volume label in root directory.\n  Auto-removing label from boot sector.\n"
    odd_root = "Volume label '%s' stored in root directory is not valid.\n  Auto-removing label.\n"
    odd_boot = "Label '%s' stored in boot sector is not valid.\n  Auto-removing label from boot sector.\n"
    labels = (in_root % "SYSTEM", two % ("SYSTEM", "NEW VOLUME"), in_boot % "ESP", odd_root % "GER\u00c4T", odd_boot % "GER_T",
              in_root % "BOB'S DISK", in_root % "' stored in", odd_boot % "GER_T" + odd_root % "GER_T", odd_boot % "GER_T" + in_root % "SYSTEM",
              # An empty one, and letters printed as five each where the C library knows them (not on every computer).
              odd_root % "", odd_boot % "", two % ("SYSTEM", ""), odd_root % (" 1/2 " * 11), odd_boot % (" 1/2 " * 11), two % ("SYSTEM", " 1/2 " * 11))
    for what, status, said in (
            ("nothing", 0, opens + all_), ("the mark of one that was not unmounted", 1, opens + differs + dirty + ends + all_),
            ("a wrong count of what is free", 1, opens + summary + ends + all_),
            ("no count", 0, opens + none_ + all_), ("no count, and the mark", 1, opens + differs + dirty + none_ + ends + all_),
            *((f"a label ({x.partition(chr(10))[0]})", 1, opens + x + ends + all_) for x in labels),
            ("all three", 1, opens + differs + labels[0] + dirty + summary + ends + all_)):
        check(f"a FAT with {what} is written to", lambda status=status, said=said: fat_damage(status, said, "") is None)
    check("  also where a character set has no table", lambda: fat_damage(
        0, opens + all_, "Cannot initialize conversion from codepage 850 to ANSI_X3.4-1968: Invalid argument\n") is None)
    broken = (
        "FATs differ but appear to be intact.\n  Using first FAT.\n", "Reclaimed 3 unused clusters (6144 bytes).\n",
        "Orphaned long file name part \"notes\"\n  Auto-deleting.\n", "/EFI/x\n  Contains a free cluster (7). Assuming EOF.\n",
        "/EFI/ROUGE/BOOTX64.EFI  and\n/EFI/ROUGE/BOOTX64.NEW\n  share clusters.\n  Truncating second to 0 bytes.\n",
        "There is no backup boot sector.\n  Auto-creating backup boot block.\nCreated backup of boot sector in sector 6\n",
        # These four end with 0: it repairs none of them by itself.
        differs.replace("65:01/00", "65:01/00, 71:20/4e"), differs.replace("65:01/00", "24:20/3e"), differs.replace("65:01/00", "65:00/01"),
        "Wrong checksum for long file name \"ab\".\n  (Short name A.TXT may have changed without updating the long name)\n"
        "  Not auto-correcting this.\n")
    for x in broken:
        check(f"what is broken on a FAT is said: {x.splitlines()[-1 if x.startswith('This') else 0]}", lambda x=x: all(
            fat_damage(status, opens + a + x + b + end + all_, "") == x.split("\n")[0].strip()
            for status in (0, 1) for a in ("", *([] if x.startswith("There are") else [differs])) for b in ("", dirty) for end in ("", ends)))
        check("  beside a label that differs too", lambda x=x: all(
            isinstance(fat_damage(1, opens + "".join(both) + dirty + ends + all_, ""), str)
            for label in labels for both in ((x, label), (label, x))))
    # A label is anybody's text: none stands for a sentence, or hides the next.
    for text in ("A\nB", "\n\nLeaving f", "\r", "\x1b[2K", "\x00", "A" * 56, "SYSTEM' stored in root directory\n" + copies + "/EFI/x"):
        check(f"a label that is none refuses: {text!r}", lambda text=text: all(
            fat_damage(1, opens + x + ends + all_, "") for x in (in_root % text, two % ("SYSTEM", text), in_boot % text, odd_root % text)))
    check("  one made like another line is a label, and what follows it counts", lambda: all(
        fat_damage(1, opens + in_root % text + ends + all_, "") is None and fat_damage(1, opens + in_root % text + x + ends + all_, "")
        for text in ("Dirty bit i", "/dev/x1: 1", "  65:01/00", "Leaving fil") for x in broken))
    check("  a label's sentence without the line after it, or twice", lambda: all(fat_damage(1, opens + x + ends + all_, "") for x in (
        in_root.replace(copies, "") % "A", in_root % "A" + in_root % "A", in_root.replace(copies, "  Auto-removing label.\n") % "A")))
    for what, args in (("nothing", (1, "", "")), ("no end", (1, opens + dirty, "")), ("another status", (2, opens + all_, "")),
                       ("a failure", (127, "", "")), ("a second end", (0, opens + all_ + all_, "")), ("a line of spaces", (0, opens + "   \n" + all_, "")),
                       ("  and damage after it", (1, opens + "   \n" + broken[3] + ends + all_, "")),
                       ("an end without numbers", (0, opens + "/dev/x1: some files, 5/99 clusters\n", "")),
                       ("words on its error output", (0, opens + all_, "Warning: FAT32 root dir not in cluster chain!\n")),
                       ("a sentence more", (0, opens + "Something new.\n" + all_, ""))):
        check(f"an answer that is not known refuses, in words: {what}", lambda args=args: bool((fat_damage(*args) or "").strip()))
    # The same asked of the real one, on volumes made here.
    tool = shutil.which("fsck.vfat", path=f"{os.environ.get('PATH', '')}:/usr/sbin:/sbin") if sys.platform == "linux" else None
    if not tool:
        print("not tried: the real fsck.vfat, which is not here")
    none, name, umlaut = b"NO NAME    ", b"SYSTEM     ", b"BOOT\x8e\x99     "

    def really(what, root, first, mark=False, harm=(), sound=True):
        """A FAT32 with a label in its root folder (None: no entry) and one in
        its first sector and that one's copy, the mark of one that was not
        unmounted, and other bytes at places of its own."""
        with tempfile.TemporaryFile() as f:
            for at, data in (*made_fat(root, first, mark), *harm):
                f.seek(at)
                f.write(data)
            f.truncate(FAT_MADE)
            f.flush()
            # As shared-efi asks (rouge_signer.py fat), and as the installer.
            for asks in {"LC_ALL": "C"}, {"LANG": "C.UTF-8"}:
                r = subprocess.run([tool, "-n", "/dev/stdin"], stdin=f, capture_output=True, text=True, errors="replace", env=asks)
                damage = fat_damage(r.returncode, r.stdout, r.stderr)
                if (damage is None) != sound:
                    raise AssertionError(f"{asks}: {damage!r}, {r.stdout!r}, {r.stderr!r}")
        return True
    for mark in (False, True) if tool else ():
        for what, *labels in (
                ("a label in the root folder alone", name, none), ("in the first sector alone", None, name), ("in none", None, none),
                ("two that differ", name, b"OTHER      "), ("one with letters past 127, and the old one in the first sector", umlaut, name),
                ("one with letters past 127 in the root folder alone", umlaut, none), ("in the first sector alone", None, umlaut), ("in both", umlaut, umlaut),
                *((f"eleven times {bytes([c])!r}", *x) for c in b"\xac\xe1\xff" for x in ((bytes([c]) * 11, none), (None, bytes([c]) * 11), (name, bytes([c]) * 11))),
                *((f"an empty one of {e[:1]!r}", *x) for e in (b" " * 11, bytes(11)) for x in ((e, none), (e, name), (None, e), (name, e)))):
            check(f"the real fsck.vfat: {what}{', and the mark' if mark else ''}", lambda what=what, labels=labels, mark=mark: really(what, *labels, mark))
        check("  tables that differ refuse, whatever the label", lambda mark=mark: all(
            really("", *x, mark, [(32 * 512 + 4 * 90, b"\xff\xff\xff\x0f")], False) for x in ((name, none), (umlaut, name), (None, b" " * 11), (b"\xac" * 11, none))))
    check("a command line names one version", lambda: named_by(b"composefs.digest=v1-sha512-12:ab\0") == "ab"
          and named_by(b"quiet") is None
          and named_by(b"composefs.digest=v1-sha512-12:ab composefs.digest=v1-sha512-12:cd") is None)
    d = tempfile.mkdtemp()

    def asked(data, name="program"):
        """The end of `rouge_signer.py signer FILE`, and what it prints."""
        path = os.path.join(d, name)
        if data is not None:
            with open(path, "wb") as f:
                f.write(data)
        r = subprocess.run([sys.executable, "-I", os.path.realpath(__file__), "signer", path], stdin=subprocess.DEVNULL,
                           stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        return r.returncode, r.stdout.strip()
    check("who signed a file: its generation", lambda: asked(program) == (0, old.hex()))
    check("  nobody, or two, or a copy that was cut: 3", lambda: all(asked(x) == (3, "") for x in (
        made_program(b"a"), program[:-9], b"", b"MZ", made_program(b"a", key=(b"key1", b"key2")))))
    check("  a file that cannot be read is neither: 1", lambda: asked(None, "none") == asked(None, ".") == (1, ""))
    try:
        for name, test in scenarios(os.path.join(d, "s"), shutil):
            check(name, test)
    finally:
        shutil.rmtree(d)
    for name in sorted(os.listdir(source)) if os.path.isdir(source) else []:
        check(f"the tree's dbx folder holds notices only: {name}", lambda name=name: name == "README" or (
            NOTICE.fullmatch(name) and notice_hashes(read(os.path.join(source, name), NOTICE_MAX))))
    print(f"rouge_signer self-test: {count[0]} checks, {len(failed)} failed")
    return 1 if failed else 0


def scenarios(d, shutil):
    """withdraw() on made-up computers."""
    old, offline = made_certificate(b"key1")[3], made_certificate(b"off1")

    def loader(key):
        return made_program(b"loader", key=key, boot=True)

    def version(name, key=b"key2", verity=None):
        return made_program(name, key=key, verity=verity or {b"run": "a1", b"kept": "b2"}[name])

    def put(path, data):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)

    OURS_SHARED = "EFI/ROUGE/BOOTX64.EFI"

    def computer(**over):
        shutil.rmtree(d, ignore_errors=True)
        s = dict(loader=loader(b"key1"), other=loader(b"key1"), elsewhere=None, running=version(b"run"),
                 kept=version(b"kept"), screen=made_program(b"screen", key=b"key2"), stray=None, secure=1,
                 own=loader(b"key2"), dbx=b"", notices=[made_notice(old)], staged=None, has_kept=True,
                 away=False, apart=False)
        s.update(over)
        tree, esp, vars_ = (os.path.join(d, n) for n in ("tree", "esp", "vars"))
        boot = os.path.join(d, "boot") if s["apart"] else esp
        put(os.path.join(tree, "usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed"), s["own"])
        os.makedirs(os.path.join(tree, NOTICES.lstrip("/")))
        for i, notice in enumerate(s["notices"]):
            put(os.path.join(tree, NOTICES.lstrip("/"), f"{i}.auth"), notice)
        put(os.path.join(vars_, SECURE_BOOT), bytes([6, 0, 0, 0, s["secure"]]))
        db = offline[0]
        put(os.path.join(vars_, FIRMWARE_DB), bytes(4) + X509 + struct.pack("<III", 28 + 16 + len(db), 0, 16 + len(db))
            + bytes(16) + db)
        put(os.path.join(vars_, DBX), bytes(4) + s["dbx"])
        for path, data in ((OURS_SHARED if s["apart"] else "EFI/systemd/systemd-bootx64.efi", s["loader"]), ("EFI/BOOT/BOOTX64.EFI", s["other"]),
                           ("EFI/Else/loader.efi", s["elsewhere"]),
                           ("EFI/Linux/bootc/bootc_composefs-a1.efi", s["running"]),
                           ("EFI/Linux/bootc/bootc_composefs-b2.efi", s["kept"]),
                           ("EFI/Linux/rouge-cannot-start.efi", s["screen"]), ("EFI/x/stray.efi", s["stray"])):
            if data is not None:
                put(os.path.join(boot if path.startswith("EFI/Linux/") else esp, path), data)
        dep = {"running": {"digest": "sha256:r", "files": "a1", "version": "2"}, "staged": s["staged"],
               "kept": {"digest": "sha256:k", "files": "b2", "version": "1"} if s["has_kept"] else None}
        said = []
        c = {"tree": tree, "esp": esp, "boot": boot, "efivars": vars_, "arch": "x64", "say": said.append, "tried": frozenset(),
             "started": None if s["elsewhere"] is None else os.path.join(esp, "EFI/Else/loader.efi"),
             "elsewhere": s["away"], "sync_folder": os.fsync, "make_writable": lambda p: None,
             "mounts": os.path.join(d, "mounts")}
        seen_as("ro")
        return dep, c, s

    def seen_as(how):
        """The made-up EFI partition's file system is read-only, or open; it is
        seen read-only from here all the same."""
        with open(os.path.join(d, "mounts"), "w") as f:
            f.write(f"30 1 0:30 / {d}/esp rw shared:1 - autofs systemd-1 rw,fd=1\n")
            if how:
                f.write(f"31 30 8:1 / {d}/esp ro,nosuid shared:2 - vfat /dev/sda1 {how},fmask=0177\n")

    def appended(c):
        """The hashes appended to the made-up dbx file."""
        data = read(os.path.join(c["efivars"], DBX), LIST_MAX) or b""
        out, at = set(), data.find(APPEND)
        while at >= 0:
            length = struct.unpack_from("<I", data, at + 4 + 16)[0]
            size = struct.unpack_from("<I", data, at + 4 + 16 + length + 16)[0]
            out |= {h for h, _ in certificate_hashes(data[at + 4 + 16 + length:at + 4 + 16 + length + size])}
            at = data.find(APPEND, at + 4)
        return out

    def give(dep, c, ignores=False):
        """withdraw() where the made-up firmware lists what was appended."""
        real = globals()["revoked"]
        globals()["revoked"] = lambda e: real_list(e) | (frozenset() if ignores else appended(c))

        def real_list(e):
            data = read(os.path.join(e, DBX), LIST_MAX) or bytes(4)
            end = data.find(APPEND, 4)
            return frozenset(h for h, _ in certificate_hashes(data[4:len(data) if end < 0 else end]))
        try:
            return withdraw(dep, c)
        finally:
            globals()["revoked"] = real

    def run(**over):
        ignores = over.pop("ignores", False)
        dep, c, s = computer(**over)
        return give(dep, c, ignores), c, s

    def at(c, path):
        return read(os.path.join(c["esp"], path), LOADER_MAX)

    def waits(why, warns=False, **over):
        (state, said), c, s = run(**over)
        return (state == "waits" and why in said and not appended(c) and bool(c.get("warning")) == warns
                and read(os.path.join(c["boot"], "EFI/Linux/bootc/bootc_composefs-b2.efi"), LOADER_MAX) == s["kept"])

    def given(**over):
        (state, _), c, _ = run(**over)
        return state == "given" and appended(c) == {old}

    def loaders(**over):
        (state, _), c, s = run(**over)
        return (state == "given" and at(c, "EFI/systemd/systemd-bootx64.efi") == s["own"]
                and at(c, "EFI/BOOT/BOOTX64.EFI") == s["own"])

    def shared():
        for other in (b"another system's program", made_program(b"other", key=b"key1")):
            (state, _), c, _ = run(other=other)
            if state != "given" or at(c, "EFI/BOOT/BOOTX64.EFI") != other:
                return False
        return True

    def started_elsewhere():
        (state, _), c, s = run(elsewhere=loader(b"key1"))
        return state == "given" and at(c, "EFI/Else/loader.efi") == s["own"]

    def started_other(**over):
        # A file this start came from that is no systemd-boot: never replaced.
        (state, why), c, s = run(**over)
        return state, why, at(c, "EFI/Else/loader.efi") == s["elsewhere"], appended(c), c.get("warning")

    def started_other_holds():
        state, why, same, given_, warned = started_other(elsewhere=made_program(b"o", key=b"key1"))
        return state == "waits" and "came from" in why and same and not given_ and warned

    def started_other_of_the_new_key():
        state, _, same, given_, _ = started_other(elsewhere=made_program(b"o", key=b"key2"))
        return state == "given" and same and given_ == {old}

    def noted_refusal():
        shutil.rmtree(d, ignore_errors=True)
        note(d, "refused", "no room", "t", "h", "a1")
        note(d, "refused", "general", "t", None, "a1", again=True)
        first = noted(d, "a1")["why"]
        note(d, "waits", "bootc does not answer", "t", None, None)
        kept = tried(d, "a1") == {"h"}
        note(d, "refused", "general", "t", None, "a2", again=True)
        return (first == "no room" and kept and noted(d, "a1") is None and noted(d, "a2")["why"] == "general"
                and tried(d, "a1") == frozenset())

    def untouched_without(**over):
        (state, _), c, s = run(**over)
        return state == "none" and at(c, "EFI/systemd/systemd-bootx64.efi") == s["loader"]

    def refused(**how):
        dep, c, s = computer()
        if how.get("error"):
            os.unlink(os.path.join(c["efivars"], DBX))
            os.makedirs(os.path.join(c["efivars"], DBX))
            real = globals()["revoked"]
            globals()["revoked"] = lambda e: frozenset()
            try:
                return withdraw(dep, c)[0] == "refused" and c["failed"]
            finally:
                globals()["revoked"] = real
        state = give(dep, c, ignores=True)[0]
        if state != "refused":
            return False
        # Kept beside the record: not written again with this version, and
        # again with the next.
        note(d, state, "x", "t", c["failed"], "a1")
        put(os.path.join(c["efivars"], DBX), bytes(4))
        c["tried"] = tried(d, "a1")
        again = give(dep, c)[0] == "refused" and not appended(c)
        c["tried"] = tried(d, "a2")
        return again and give(dep, c)[0] == "given"

    def two():
        other = made_certificate(b"key0")[3]
        first, second = made_notice(other, date=(2027, 1, 1)), made_notice(old, date=(2028, 1, 1))
        dep, c, s = computer(notices=[second, first])
        if give(dep, c)[0] != "waits" or appended(c) != {other}:
            return False
        dep, c, s = computer(notices=[second, first])
        c["tried"] = {hashlib.sha256(first).hexdigest()}
        return give(dep, c)[0] == "given" and appended(c) == {old}

    def bad(names):
        def test():
            (state, why), c, _ = run(notices=[made_notice(names)])
            return state == "refused" and "never given" in why and not appended(c)
        return test

    def cut_inside(point):
        def test():
            dep, c, s = computer()
            real, real_sync = os.rename, c["sync_folder"]

            def stop(*_):
                raise KeyboardInterrupt
            if point == "rename":
                os.rename = stop
            else:
                c["sync_folder"] = stop
            try:
                withdraw(dep, c)
                return False
            except KeyboardInterrupt:
                pass
            finally:
                os.rename = real
            path = os.path.join(c["esp"], "EFI/systemd/systemd-bootx64.efi")
            if read(path, LOADER_MAX) != (s["loader"] if point == "rename" else s["own"]):
                return False
            # What a power cut leaves, which no clean-up of ours removed.
            put(path + ".new", b"half")
            c["sync_folder"] = real_sync
            return give(dep, c)[0] == "given" and not os.path.exists(path + ".new")
        return test

    def asked(test, fails=None, want=None):
        """test() where shared-efi is asked for what `want` says, by a stand-in
        that can fail before it writes, or to shut the partition after it, or
        is killed in between. Then it is asked to shut it."""
        want = want if want is not None else ("replace", "close") if fails and fails != "bytes" else ("replace",)
        calls, real_run = [], subprocess.run

        def run_(args, **kw):
            # What writes has a unit of its own, which shuts the partition.
            if args[:1] == ["systemd-run"] and f"--property=ExecStopPost={SHARED_EFI} close" in args and "--wait" in args:
                args = args[-2:]
            elif args[1:] == ["replace"] or args[0] != SHARED_EFI:
                return real_run(args, **kw)
            calls.append(*args[1:])
            if calls[1:]:
                return seen_as("ro") if fails == "killed" else None
            if fails != "open":
                put(os.path.join(d, "esp", OURS_SHARED), read(os.path.join(
                    d, "tree/usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed"), LOADER_MAX) if fails != "bytes" else b"half")
            if fails in ("shut", "killed"):
                seen_as("rw")
            if fails == "killed":
                raise subprocess.TimeoutExpired(args, 300)
            if fails in ("open", "shut"):
                raise subprocess.CalledProcessError(1, args)
        subprocess.run = run_
        try:
            return test() and tuple(calls) == want
        finally:
            subprocess.run = real_run

    def beside(left=None, **over):
        """A shared EFI partition: our loader is of the new key, and nothing
        else there has changed; left: a file that was there too."""
        dep, c, s = computer(apart=True, **over)
        if left:
            put(os.path.join(c["esp"], left), b"left")
        state, _ = give(dep, c)
        return (state == "given" and appended(c) == {old} and at(c, OURS_SHARED) == s["own"]
                and at(c, "EFI/BOOT/BOOTX64.EFI") == s["other"] and (not left or at(c, left) == b"left"))

    def left_open(how):
        """Somebody else has it open, or it is not known to be shut."""
        dep, c, s = computer(apart=True, loader=loader(b"key2"))
        seen_as(how)
        state, why = give(dep, c)
        return state == "waits" and "open for writing" in why and c["warning"] and not appended(c)

    def no_room(error=28, **over):
        dep, c, s = computer(**over)
        real = os.fsync

        def full(fd):
            raise OSError(error, os.strerror(error))
        os.fsync = full
        try:
            state, why = withdraw(dep, c)
        finally:
            os.fsync = real
        path = os.path.join(c["esp"], "EFI/systemd/systemd-bootx64.efi")
        return (state == "waits" and "as it was" in why and not appended(c) and read(path, LOADER_MAX) == s["loader"]
                and not os.path.exists(path + ".new"))

    def read_back():
        dep, c, s = computer()

        def spoil(fd):
            put(os.path.join(c["esp"], "EFI/systemd/systemd-bootx64.efi"), b"not what was written")
        c["sync_folder"] = spoil
        state, why = withdraw(dep, c)
        return state == "waits" and "read back" in why and c.get("warning") and not appended(c)

    return [
        ("a loader that does not read back: said as a warning, nothing given", read_back),
        ("all of the new generation: the loader is replaced and the notice given", loaders),
        ("a missing loader of ours is put back", lambda: loaders(loader=None)),
        ("a damaged one in our folder is replaced", lambda: loaders(loader=b"junk")),
        ("another system's program at the fallback path is left and does not count", shared),
        ("the file this start came from counts as the loader", started_elsewhere),
        ("one that is no systemd-boot, of the older key, holds it back", started_other_holds),
        ("one of the new key does not", started_other_of_the_new_key),
        ("a start from another partition: waits, with a warning", lambda: waits("another partition", warns=True,
                                                                               away=True)),
        ("a program signed with both keys holds it back", lambda: waits(
            "kept to go back", kept=version(b"kept", key=(b"key1", b"key2")))),
        ("what is noted: of the running version, and a refusal's first words", noted_refusal),
        ("an older program nothing needs does not hold it back", lambda: given(stray=made_program(b"s", key=b"key1"))),
        ("nor one that cannot be read", lambda: given(stray=b"junk")),
        ("the kept version of the older key holds it back", lambda: waits("kept to go back",
                                                                        kept=version(b"kept", key=b"key1"))),
        ("the version that runs, likewise", lambda: waits("that runs", running=version(b"run", key=b"key1"))),
        ("a kept start file that names another version: waits, nothing touched", lambda: waits(
            "to go back to (1) is not its own", warns=True, kept=version(b"kept", verity="a1"))),
        ("a kept start file that cannot be read, likewise", lambda: waits("is not its own", warns=True, kept=b"junk")),
        ("an older screen holds it back", lambda: waits("cannot start", screen=made_program(b"s", key=b"key1"))),
        ("a shared EFI partition: our loader is replaced, and the notice given", lambda: asked(beside)),
        ("  not where our loader is of the new key", lambda: asked(lambda: beside(loader=loader(b"key2")), want=())),
        ("  another system's loader like ours stays", lambda: asked(lambda: beside("EFI/systemd/systemd-bootx64.efi"))),
        ("  no fallback file: there is none afterwards", lambda: asked(lambda: beside(other=None))),
        ("  a kept version of the older key on the boot partition holds it back", lambda: asked(lambda: waits(
            "kept to go back", apart=True, kept=version(b"kept", key=b"key1")))),
        ("  so does an older screen there", lambda: asked(lambda: waits("cannot start", apart=True,
                                                                      screen=made_program(b"s", key=b"key1")))),
        ("  and another's systemd-boot of the older key that this start came from", lambda: asked(lambda: waits(
            "came from", warns=True, apart=True, elsewhere=loader(b"key1")))),
        ("  one that cannot be opened: waits, nothing touched", lambda: asked(lambda: waits(
            "cannot be replaced", warns=True, apart=True), fails="open")),
        ("  one whose program is killed: it is shut all the same, and it waits", lambda: asked(lambda: waits(
            "cannot be replaced", warns=True, apart=True) and read_only(os.path.join(d, "esp"), os.path.join(d, "mounts")),
            fails="killed")),
        ("  a file .EFI.new beside our loader there is not ours: it stays, and holds nothing up", lambda: asked(
            lambda: beside(OURS_SHARED + ".new", loader=loader(b"key2")), want=())),
        ("  one that cannot be shut again: waits, no key withdrawn", lambda: asked(lambda: waits(
            "cannot be replaced", warns=True, apart=True), fails="shut")),
        ("  a loader that does not read back: likewise", lambda: asked(lambda: waits(
            "read back", warns=True, apart=True), fails="bytes")),
        ("  one that somebody else has open: likewise", lambda: asked(lambda: left_open("rw"), want=())),
        ("  one that is not seen at all: likewise", lambda: asked(lambda: left_open(None), want=())),
        ("an EFI partition that is all ours and read-only (damaged): stays shut, waits", lambda: asked(
            lambda: no_room(errno.EROFS), want=())),
        ("no kept version", lambda: waits("no version to go back", has_kept=False)),
        ("an update staged", lambda: waits("staged", staged={"digest": "s"})),
        ("this version is itself of the older key", lambda: waits("this version itself", own=loader(b"key1"),
                                                                dbx=made_list(old), notices=[
                                                                    made_notice(made_certificate(b"key0")[3])])),
        ("no Secure Boot: nothing", lambda: untouched_without(secure=0)),
        ("no notice: nothing", lambda: untouched_without(notices=[])),
        ("already held: nothing is read or written", lambda: untouched_without(dbx=made_list(old))),
        ("a notice that names a certificate of db is never given", bad(offline[3])),
        ("nor one that names this version's signer", bad(made_certificate(b"key2")[3])),
        ("a write the firmware refuses", lambda: refused(error=True)),
        ("taken and not listed: one try for each version", refused),
        ("two notices: one a start, the oldest first; one tried in vain lets the next go", two),
        ("cut after the new file is written", cut_inside("rename")),
        ("cut after the rename", cut_inside("sync")),
        ("no room on the partition: the old loader stays, and it waits", no_room),
    ]


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "signer":
        # Read to its end first: an error there is no answer about a signature.
        # That there is no one signer ends with 3, which nothing else does
        # (Python itself has 1 and 2).
        with open(sys.argv[2], "rb") as f:
            while f.read(1 << 20):
                pass
        by = (inspect(sys.argv[2]) or {"signers": None})["signers"] or ()
        if len(by) != 1:
            print(f"{sys.argv[2]}: no one signer can be read", file=sys.stderr)
            sys.exit(3)
        print(next(iter(by)).hex())
    elif len(sys.argv) == 3 and sys.argv[1] == "fat":
        try:
            r = subprocess.run(["fsck.vfat", "-n", sys.argv[2]], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, text=True, errors="replace", timeout=60, env={**os.environ, "LC_ALL": "C"})
        except (OSError, subprocess.TimeoutExpired) as e:
            sys.exit(f"its check did not end ({e})")
        sys.exit(fat_damage(r.returncode, r.stdout, r.stderr))
    elif sys.argv[1:2] == ["notice"] and "--" in sys.argv[3:]:
        split = sys.argv.index("--", 3)
        kek, certs = sys.argv[2], sys.argv[3:split]
        never = set()
        for name in certs:
            der_bytes = subprocess.run(["openssl", "x509", "-in", name, "-outform", "DER"], check=True,
                                       stdout=subprocess.PIPE, timeout=60).stdout
            never.add(certificate(der_bytes)[2])
        for name in sys.argv[split + 1:]:
            try:
                need(NOTICE.fullmatch(os.path.basename(name)), "its name is not of a notice")
                data = read(name, NOTICE_MAX) or b""
                need(not notice_hashes(data) & never, "it names a certificate the computer starts from")
                need(signed_by_kek(data, kek), "it is not signed by our key-exchange key")
                firmware_form(data)
            except (Unreadable, struct.error) as e:
                sys.exit(f"{name} is not a notice this system can use: {e}")
    elif sys.argv[1:] == ["self-test"]:
        sys.exit(self_test())
    else:
        sys.exit(__doc__.rsplit("\n\n", 1)[1])
