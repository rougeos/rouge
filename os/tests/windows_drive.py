"""A made-up drive as Windows encrypts it (BitLocker), with nothing in it, for the
tests of the installer (task T2185). cryptsetup and blkid read it as one."""
import binascii
import struct


def windows_drive(*ways, damaged=(), to_go=False, second_id=False):
    """{offset: bytes}. ways: the numbers of what opens the drive (0 a key that
    lies open on it, 0x100 the chip, 0x800 a recovery key, 0x2000 a password).
    damaged: which of the header's three copies have a wrong byte. to_go: a
    stick's kind of first sector. second_id: with the other id that Windows
    writes there."""
    places = [(1 + n) << 20 for n in range(3)]
    entries = b"".join(struct.pack("<4H16s8s2H", 36, 2, 8, 1, bytes([n + 1]) * 16, b"", 0, way) for n, way in enumerate(ways))
    entries += struct.pack("<4H", 80, 3, 5, 1) + b"\0" * 72    # the drive's own key, sealed
    size = 48 + len(entries)
    copy = struct.pack("<8s4HQ2I4Q", b"-FVE-FS-", (64 + size + 15) // 16, 2, 4, 4, 64 << 20, 0, 0, *places, 0)
    copy += struct.pack("<4I16sI2HQ", size, 1, 48, size, b"\7" * 16, 1, 0x8004, 0, 0) + entries
    # A copy gives its size in units of 16 bytes; its checksum stands behind it.
    copy += b"\0" * (-len(copy) % 16)
    copy += struct.pack("<2HI4H", 88, 2, binascii.crc32(copy), 80, 0, 5, 1) + b"\0" * 72
    first = bytearray(512)
    first[:13] = b"\xebX\x90-FVE-FS-\0\2"
    if to_go:
        first[3:11] = b"MSWIN4.1"
    at = 424 if to_go else 160
    first[at:at + 40] = bytes.fromhex("3b4da89280dd0e4d9e4eb1e3284eaed8" if second_id else "3bd66749292ed84a8399f6a339e3d001") \
        + struct.pack("<3Q", *places)
    first[510:] = b"\x55\xaa"
    return {0: bytes(first), **{at: copy[:100] + (b"!" if n in damaged else copy[100:101]) + copy[101:]
                                for n, at in enumerate(places)}}
