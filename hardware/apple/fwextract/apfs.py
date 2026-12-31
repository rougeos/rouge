# SPDX-License-Identifier: GPL-3.0-only
"""Hardened, read-only APFS container and file reader (Python stdlib only).

All on-disk metadata and file data are treated as untrusted input:
- Block devices are opened strictly with O_RDONLY (never written).
- Every APFS object block is Fletcher-64 verified before parsing.
- All tree depths, node visits, extent counts, symlink depths, and output
  sizes are strictly bounded.
- Encrypted volumes and encrypted file extents are refused fail-closed.
- Transparent APFS file compression (com.apple.decmpfs types 3, 4, 7, 8)
  is decompressed in pure Python stdlib (zlib + LZVN) with strict bounds.
"""

from __future__ import annotations

from bisect import bisect_right
from collections import OrderedDict
import contextlib
from dataclasses import dataclass, field
import os
import stat
import hashlib
import struct
from typing import Callable, Iterator, Optional, Sequence
import uuid
import zlib


# Object types and storage masks.
OBJ_TYPE_MASK = 0x0000FFFF
OBJ_STORAGE_MASK = 0xC0000000
OBJ_PHYSICAL = 0x40000000

OBJ_TYPE_NX_SUPERBLOCK = 0x0001
OBJ_TYPE_BTREE = 0x0002
OBJ_TYPE_BTREE_NODE = 0x0003
OBJ_TYPE_OMAP = 0x000B
OBJ_TYPE_CHECKPOINT_MAP = 0x000C
OBJ_TYPE_FS = 0x000D

OBJ_SUBTYPE_OMAP = 0x000B
OBJ_SUBTYPE_FSTREE = 0x000E
OBJ_SUBTYPE_SNAP_META = 0x0010
OBJ_SUBTYPE_FEXT_TREE = 0x001F

# B-tree node flags.
BTNODE_ROOT = 0x0001
BTNODE_LEAF = 0x0002
BTNODE_FIXED_KV_SIZE = 0x0004
BTNODE_HASHED = 0x0008
BTNODE_NOHEADER = 0x0010

# OMAP value flags.
OMAP_VAL_DELETED = 0x0001
OMAP_VAL_ENCRYPTED = 0x0004
OMAP_VAL_NOHEADER = 0x0008

# Volume flags, incompatible features, and roles.
APFS_FS_UNENCRYPTED = 0x00000001
APFS_INCOMPAT_CASE_INSENSITIVE = 0x00000001
APFS_INCOMPAT_NORMALIZATION_INSENSITIVE = 0x00000008

APFS_VOL_ROLE_NONE = 0x0000
APFS_VOL_ROLE_SYSTEM = 0x0001
APFS_VOL_ROLE_RECOVERY = 0x0004
APFS_VOL_ROLE_PREBOOT = 0x0010
APFS_VOL_ROLE_HARDWARE = 5 << 6  # 0x0140

# FS B-tree key layout and record types.
KEY_TYPE_SHIFT = 60
OBJ_ID_MASK = (1 << KEY_TYPE_SHIFT) - 1

APFS_TYPE_SNAP_METADATA = 1
APFS_TYPE_INODE = 3
APFS_TYPE_XATTR = 4
APFS_TYPE_FILE_EXTENT = 8
APFS_TYPE_DIR_REC = 9

# Directory entry types.
DT_DIR = 4
DT_REG = 8
DT_LNK = 10

# Inode constants.
S_IFMT = 0o170000
S_IFDIR = 0o040000
S_IFREG = 0o100000
S_IFLNK = 0o120000
UF_COMPRESSED = 0x00000020
INODE_IS_SPARSE = 0x00000200
INODE_XFIELDS_OFFSET = 92
XFIELD_DSTREAM = 8

# Extended attribute flags.
XATTR_DATA_STREAM = 0x0001
XATTR_DATA_EMBEDDED = 0x0002

# decmpfs header and compression methods.
DECMPFS_MAGIC = 0x636D7066  # 'fpmc' little-endian
DECMPFS_TYPE_ZLIB_INLINE = 3
DECMPFS_TYPE_ZLIB_RSRC = 4
DECMPFS_TYPE_LZVN_INLINE = 7
DECMPFS_TYPE_LZVN_RSRC = 8
DECMPFS_CHUNK_SIZE = 65536
MAX_COMPRESSED_CHUNK_BYTES = DECMPFS_CHUNK_SIZE + 4096

# Fixed root inode number in APFS.
ROOT_DIR_INO = 2

# Hard safety limits against hostile or corrupt disk images.
FLETCHER_MOD = 0xFFFFFFFF
MIN_BLOCK_SIZE = 4096
MAX_BLOCK_SIZE = 65536
MAX_VOLUMES = 100
MAX_CHECKPOINT_BLOCKS = 1024
MAX_TREE_DEPTH = 16
MAX_OMAP_VISITS = 256
MAX_RANGE_VISITS = 4096
MAX_DIR_ENTRIES = 8192
MAX_EXTENTS = 4096
MAX_SYMLINK_DEPTH = 4
MAX_SNAP_RECORDS = 128
MAX_DECMPFS_XATTR = 128 * 1024
MAX_RSRC_FORK_BYTES = 16 * 1024 * 1024
MAX_READ_BYTES = 32 * 1024 * 1024
MAX_CHUNKS = 512

# Run-level shared resource budgets (enforced across an entire extraction run).
DEFAULT_MAX_NODE_VISITS = 8192
DEFAULT_MAX_BYTES_READ = 64 * 1024 * 1024
DEFAULT_MAX_BYTES_INFLATED = 32 * 1024 * 1024
DEFAULT_MAX_DECOMPRESSED_CHUNKS = MAX_CHUNKS
DEFAULT_MAX_STAGED_FILES = 64
DEFAULT_MAX_BLOCK_CACHE_BYTES = 4 * 1024 * 1024
MAX_CANDIDATE_VOLUMES = 16

# Random-access decmpfs method-8 disk image and GPT bounds.
MAX_DECMPFS8_RSRC_BYTES = 0xFFFFFFFF
MAX_DECMPFS8_UNCOMPRESSED_BYTES = 8 * 1024 * 1024 * 1024
MAX_DECMPFS8_TABLE_BYTES = 1 * 1024 * 1024
GPT_SECTOR_SIZE = 512
GPT_HEADER_SIGNATURE = b"EFI PART"
GPT_MIN_HEADER_SIZE = 92
GPT_MAX_PART_ENTRIES = 1024
GPT_MAX_PART_ARRAY_BYTES = 256 * 1024
MAX_GPT_TRAILING_PAD_BYTES = 64 * 1024 * 1024
APPLE_APFS_GPT_UUID = uuid.UUID("7c3457ef-0000-11aa-aa11-00306543ecac")


class APFSError(ValueError):
    """Base error for malformed, unsupported, or refused APFS structures."""


class APFSRefusal(APFSError):
    """Structured refusal carrying a machine-readable reason code."""

    def __init__(self, code: str, detail: str) -> None:
        super().__init__(f"{code}: {detail}")
        self.code = code
        self.detail = detail


class APFSFormatError(APFSRefusal):
    """Malformed or unordered APFS on-disk structure."""

    def __init__(self, detail: str) -> None:
        super().__init__("malformed", detail)


@dataclass
class RunBudget:
    """Shared run-level resource budget enforced across an entire extraction run."""

    max_node_visits: int = DEFAULT_MAX_NODE_VISITS
    max_bytes_read: int = DEFAULT_MAX_BYTES_READ
    max_bytes_inflated: int = DEFAULT_MAX_BYTES_INFLATED
    max_decompressed_chunks: int = DEFAULT_MAX_DECOMPRESSED_CHUNKS
    max_staged_files: int = DEFAULT_MAX_STAGED_FILES
    max_block_cache_bytes: int = DEFAULT_MAX_BLOCK_CACHE_BYTES
    node_visits: int = 0
    bytes_read: int = 0
    bytes_inflated: int = 0
    decompressed_chunks: int = 0
    staged_files: int = 0
    parent: Optional["RunBudget"] = field(default=None, repr=False, compare=False)

    def create_sub_budget(
        self,
        *,
        max_node_visits: Optional[int] = None,
        max_bytes_read: Optional[int] = None,
        max_bytes_inflated: Optional[int] = None,
        max_decompressed_chunks: Optional[int] = None,
        max_staged_files: Optional[int] = None,
    ) -> "RunBudget":
        """Create a per-subsystem sub-budget capped independently and linked to self."""
        return RunBudget(
            max_node_visits=self.max_node_visits if max_node_visits is None else min(max_node_visits, self.max_node_visits),
            max_bytes_read=self.max_bytes_read if max_bytes_read is None else min(max_bytes_read, self.max_bytes_read),
            max_bytes_inflated=self.max_bytes_inflated if max_bytes_inflated is None else min(max_bytes_inflated, self.max_bytes_inflated),
            max_decompressed_chunks=(
                self.max_decompressed_chunks
                if max_decompressed_chunks is None
                else min(max_decompressed_chunks, self.max_decompressed_chunks)
            ),
            max_staged_files=self.max_staged_files if max_staged_files is None else min(max_staged_files, self.max_staged_files),
            max_block_cache_bytes=self.max_block_cache_bytes,
            parent=self,
        )

    def _check_node_visit(self, count: int) -> None:
        if count < 0:
            raise APFSRefusal("malformed", "negative node visit charge")
        if self.node_visits + count > self.max_node_visits:
            raise APFSRefusal(
                "budget_exceeded",
                f"B-tree node visit budget exceeded ({self.node_visits + count} > {self.max_node_visits})",
            )
        if self.parent is not None:
            self.parent._check_node_visit(count)

    def _commit_node_visit(self, count: int) -> None:
        self.node_visits += count
        if self.parent is not None:
            self.parent._commit_node_visit(count)

    def charge_node_visit(self, count: int = 1) -> None:
        self._check_node_visit(count)
        self._commit_node_visit(count)

    def _check_bytes_read(self, nbytes: int) -> None:
        if nbytes < 0:
            raise APFSRefusal("malformed", "negative read charge")
        if self.bytes_read + nbytes > self.max_bytes_read:
            raise APFSRefusal(
                "budget_exceeded",
                f"media read budget exceeded ({self.bytes_read + nbytes} > {self.max_bytes_read} bytes)",
            )
        if self.parent is not None:
            self.parent._check_bytes_read(nbytes)

    def _commit_bytes_read(self, nbytes: int) -> None:
        self.bytes_read += nbytes
        if self.parent is not None:
            self.parent._commit_bytes_read(nbytes)

    def charge_bytes_read(self, nbytes: int) -> None:
        self._check_bytes_read(nbytes)
        self._commit_bytes_read(nbytes)

    def _check_bytes_inflated(self, nbytes: int) -> None:
        if nbytes < 0:
            raise APFSRefusal("malformed", "negative payload charge")
        if self.bytes_inflated + nbytes > self.max_bytes_inflated:
            raise APFSRefusal(
                "budget_exceeded",
                f"inflated payload budget exceeded ({self.bytes_inflated + nbytes} > {self.max_bytes_inflated} bytes)",
            )
        if self.parent is not None:
            self.parent._check_bytes_inflated(nbytes)

    def _commit_bytes_inflated(self, nbytes: int) -> None:
        self.bytes_inflated += nbytes
        if self.parent is not None:
            self.parent._commit_bytes_inflated(nbytes)

    def charge_bytes_inflated(self, nbytes: int) -> None:
        self._check_bytes_inflated(nbytes)
        self._commit_bytes_inflated(nbytes)

    def _check_decompressed_chunk(self, count: int) -> None:
        if count < 0:
            raise APFSRefusal("malformed", "negative decompressed chunk charge")
        if self.decompressed_chunks + count > self.max_decompressed_chunks:
            raise APFSRefusal(
                "budget_exceeded",
                f"decompressed chunk budget exceeded ({self.decompressed_chunks + count} > {self.max_decompressed_chunks})",
            )
        if self.parent is not None:
            self.parent._check_decompressed_chunk(count)

    def _commit_decompressed_chunk(self, count: int) -> None:
        self.decompressed_chunks += count
        if self.parent is not None:
            self.parent._commit_decompressed_chunk(count)

    def charge_decompressed_chunk(self, count: int = 1) -> None:
        self._check_decompressed_chunk(count)
        self._commit_decompressed_chunk(count)

    def _check_staged_file(self, count: int) -> None:
        if count < 0:
            raise APFSRefusal("malformed", "negative staged file charge")
        if self.staged_files + count > self.max_staged_files:
            raise APFSRefusal(
                "budget_exceeded",
                f"staged file count budget exceeded ({self.staged_files + count} > {self.max_staged_files})",
            )
        if self.parent is not None:
            self.parent._check_staged_file(count)

    def _commit_staged_file(self, count: int) -> None:
        self.staged_files += count
        if self.parent is not None:
            self.parent._commit_staged_file(count)

    def charge_staged_file(self, count: int = 1) -> None:
        self._check_staged_file(count)
        self._commit_staged_file(count)


def _case_fold_ascii(s: str) -> str:
    """Fold ASCII A-Z only; never fold non-ASCII characters onto ASCII."""
    return "".join(chr(ord(c) + 32) if "A" <= c <= "Z" else c for c in s)


def fletcher64_verify(block: bytes) -> bool:
    """Verify the APFS Fletcher-64 checksum stored in bytes [0:8]."""
    if len(block) < 32 or (len(block) & 3) != 0:
        return False
    stored = struct.unpack_from("<Q", block, 0)[0]
    if stored == 0 or stored == 0xFFFFFFFFFFFFFFFF:
        return False
    sum1 = 0
    sum2 = 0
    words = struct.unpack_from(f"<{len(block) // 4 - 2}I", block, 8)
    for word in words:
        sum1 = (sum1 + word) % FLETCHER_MOD
        sum2 = (sum2 + sum1) % FLETCHER_MOD
    check1 = FLETCHER_MOD - ((sum1 + sum2) % FLETCHER_MOD)
    check2 = FLETCHER_MOD - ((sum1 + check1) % FLETCHER_MOD)
    computed = (check2 << 32) | check1
    return computed == stored


def fletcher64_sign(block: bytearray) -> bytes:
    """Compute and write the APFS Fletcher-64 checksum into bytes [0:8]."""
    if len(block) < 32 or (len(block) & 3) != 0:
        raise ValueError("APFS block must be at least 32 bytes and 4-byte aligned")
    sum1 = 0
    sum2 = 0
    words = struct.unpack_from(f"<{len(block) // 4 - 2}I", block, 8)
    for word in words:
        sum1 = (sum1 + word) % FLETCHER_MOD
        sum2 = (sum2 + sum1) % FLETCHER_MOD
    check1 = FLETCHER_MOD - ((sum1 + sum2) % FLETCHER_MOD)
    check2 = FLETCHER_MOD - ((sum1 + check1) % FLETCHER_MOD)
    struct.pack_into("<Q", block, 0, (check2 << 32) | check1)
    return bytes(block)


def _lzvn_copy_match(out: bytearray, dist: int, match: int) -> None:
    """Append `match` bytes from `dist` bytes back, handling overlap via slice repetition."""
    if match <= dist:
        start = len(out) - dist
        out.extend(out[start : start + match])
        return
    chunk = out[-dist:]
    full, rem = divmod(match, dist)
    out.extend(chunk * full)
    if rem:
        out.extend(chunk[:rem])


def lzvn_decode(src: bytes | bytearray | memoryview, max_out: int) -> bytearray:
    """Decode an LZVN stream with strict input, backreference, and output bounds."""
    if max_out < 0:
        raise APFSRefusal("malformed", "negative LZVN output bound")
    if len(src) == 0:
        return bytearray()
    out = bytearray()
    i = 0
    n = len(src)
    dist = 0

    while i < n:
        op = src[i]
        hi = op & 0xF0

        if hi == 0xE0:
            if op == 0xE0:
                if i + 1 >= n:
                    raise APFSRefusal("malformed", "truncated LZVN large literal")
                lit = src[i + 1] + 16
                i += 2
            else:
                lit = op & 0x0F
                i += 1
            if i + lit > n:
                raise APFSRefusal("malformed", "LZVN literal past end of input")
            if len(out) + lit > max_out:
                raise APFSRefusal("too_large", "LZVN literal exceeds output bound")
            out.extend(src[i : i + lit])
            i += lit
            continue

        if hi == 0xF0:
            if op == 0xF0:
                if i + 1 >= n:
                    raise APFSRefusal("malformed", "truncated LZVN large match")
                match = src[i + 1] + 16
                i += 2
            else:
                match = op & 0x0F
                i += 1
            if dist <= 0 or dist > len(out):
                raise APFSRefusal("malformed", "LZVN match distance out of range")
            if len(out) + match > max_out:
                raise APFSRefusal("too_large", "LZVN match exceeds output bound")
            _lzvn_copy_match(out, dist, match)
            continue

        if op == 0x06:
            break
        if op in (0x0E, 0x16):
            i += 1
            continue
        if hi in (0x70, 0xD0):
            raise APFSRefusal("malformed", f"undefined LZVN opcode 0x{op:02x}")

        if hi in (0xA0, 0xB0):
            if i + 2 >= n:
                raise APFSRefusal("malformed", "truncated LZVN medium-distance op")
            b1 = src[i + 1]
            b2 = src[i + 2]
            i += 3
            lit = (op >> 3) & 0x03
            match = (((op & 0x07) << 2) | (b1 & 0x03)) + 3
            dist = (b1 >> 2) | (b2 << 6)
        else:
            lo = op & 0x07
            lit = (op >> 6) & 0x03
            match = ((op >> 3) & 0x07) + 3
            if lo == 0x07:
                if i + 2 >= n:
                    raise APFSRefusal("malformed", "truncated LZVN large-distance op")
                dist = src[i + 1] | (src[i + 2] << 8)
                i += 3
            elif lo == 0x06:
                if op < 0x40:
                    raise APFSRefusal("malformed", f"undefined LZVN opcode 0x{op:02x}")
                i += 1
            else:
                if i + 1 >= n:
                    raise APFSRefusal("malformed", "truncated LZVN small-distance op")
                dist = (lo << 8) | src[i + 1]
                i += 2

        if i + lit > n:
            raise APFSRefusal("malformed", "LZVN literal exceeds input")
        if len(out) + lit + match > max_out:
            raise APFSRefusal("too_large", "LZVN output exceeds bound")
        if lit:
            out.extend(src[i : i + lit])
            i += lit
        if dist <= 0 or dist > len(out):
            raise APFSRefusal("malformed", "LZVN match distance out of range")
        _lzvn_copy_match(out, dist, match)

    return out


def _zlib_decompress_bounded(src: bytes | bytearray | memoryview, max_out: int) -> bytes:
    """Decompress a zlib stream with a strict upper bound on output length."""
    if max_out < 0:
        raise APFSRefusal("malformed", "negative zlib output bound")
    decompressor = zlib.decompressobj()
    try:
        out = decompressor.decompress(src, max_out + 1)
        if len(out) > max_out or decompressor.unconsumed_tail:
            raise APFSRefusal("too_large", "zlib stream exceeds declared uncompressed size")
        rem = (max_out + 1) - len(out)
        tail = decompressor.flush(rem)
    except zlib.error as exc:
        raise APFSRefusal("malformed", f"invalid zlib stream: {exc}") from exc
    if len(out) + len(tail) > max_out or decompressor.unconsumed_tail:
        raise APFSRefusal("too_large", "zlib stream exceeds declared uncompressed size")
    if not decompressor.eof:
        raise APFSRefusal("malformed", "truncated zlib stream")
    if decompressor.unused_data:
        raise APFSRefusal("malformed", "trailing data in zlib stream")
    return out + tail


def decompress_decmpfs(
    decmpfs_xattr: bytes | bytearray,
    rsrc_loader: Optional[Callable[[int], bytes | bytearray]],
    max_bytes: int,
    budget: Optional[RunBudget] = None,
) -> bytes | bytearray:
    """Decompress a com.apple.decmpfs-encoded file."""
    if len(decmpfs_xattr) < 16:
        raise APFSRefusal("malformed", "truncated com.apple.decmpfs xattr")
    if len(decmpfs_xattr) > MAX_DECMPFS_XATTR:
        raise APFSRefusal("too_large", "com.apple.decmpfs xattr exceeds limit")
    magic, ctype, usize = struct.unpack_from("<IIQ", decmpfs_xattr, 0)
    if magic != DECMPFS_MAGIC:
        raise APFSRefusal("malformed", f"bad decmpfs magic 0x{magic:08x}")
    if usize > max_bytes:
        raise APFSRefusal("too_large", f"compressed file size {usize} exceeds limit {max_bytes}")
    if budget is not None:
        budget.charge_bytes_inflated(usize)
    if usize == 0:
        return b""

    payload = decmpfs_xattr[16:]

    if ctype == DECMPFS_TYPE_ZLIB_INLINE:
        if not payload:
            raise APFSRefusal("malformed", "empty inline zlib decmpfs payload")
        if (payload[0] & 0x0F) == 0x0F:
            out = payload[1:]
        else:
            out = _zlib_decompress_bounded(payload, usize)
        if len(out) != usize:
            raise APFSRefusal("malformed", "inline zlib decompressed size mismatch")
        return out

    if ctype == DECMPFS_TYPE_LZVN_INLINE:
        if not payload:
            raise APFSRefusal("malformed", "empty inline LZVN decmpfs payload")
        if payload[0] == 0x06:
            out = payload[1:]
        else:
            out = lzvn_decode(payload, usize)
        if len(out) != usize:
            raise APFSRefusal("malformed", "inline LZVN decompressed size mismatch")
        return out

    if ctype == DECMPFS_TYPE_LZVN_RSRC:
        if rsrc_loader is None:
            raise APFSRefusal("malformed", "missing resource fork for LZVN decmpfs")
        rsrc = rsrc_loader(MAX_RSRC_FORK_BYTES)
        if len(rsrc) > MAX_RSRC_FORK_BYTES:
            raise APFSRefusal("too_large", "LZVN resource fork exceeds limit")
        if len(rsrc) < 8:
            raise APFSRefusal("malformed", "truncated LZVN resource fork")
        first_off = struct.unpack_from("<I", rsrc, 0)[0]
        if first_off < 8 or (first_off & 3) != 0 or first_off > len(rsrc):
            raise APFSRefusal("malformed", "invalid LZVN chunk table offset")
        n_chunks = (first_off // 4) - 1
        if n_chunks <= 0 or n_chunks > MAX_CHUNKS:
            raise APFSRefusal("too_large", f"LZVN chunk count {n_chunks} out of range")
        offsets = struct.unpack_from(f"<{n_chunks + 1}I", rsrc, 0)
        rsrc_view = memoryview(rsrc)
        out = bytearray(usize)
        written = 0
        for idx in range(n_chunks):
            start = offsets[idx]
            end = offsets[idx + 1]
            if start < first_off or end <= start or end > len(rsrc):
                raise APFSRefusal("malformed", "LZVN chunk offsets out of bounds")
            if end - start > MAX_COMPRESSED_CHUNK_BYTES:
                raise APFSRefusal("too_large", "LZVN compressed chunk exceeds bound")
            rem = usize - written
            if rem <= 0:
                raise APFSRefusal("malformed", "extra LZVN chunks beyond declared size")
            chunk = rsrc_view[start:end]
            chunk_cap = min(DECMPFS_CHUNK_SIZE, rem)
            if chunk[0] == 0x06:
                dec = chunk[1:]
                if len(dec) > chunk_cap:
                    raise APFSRefusal("too_large", "raw LZVN chunk exceeds chunk bound")
            else:
                dec = lzvn_decode(chunk, chunk_cap)
            dec_len = len(dec)
            if dec_len > rem:
                raise APFSRefusal("malformed", "LZVN decompressed chunk exceeds declared size")
            out[written : written + dec_len] = dec
            written += dec_len
        rsrc_view.release()
        del rsrc
        if written != usize:
            raise APFSRefusal("malformed", "LZVN resource fork size mismatch")
        return out

    if ctype == DECMPFS_TYPE_ZLIB_RSRC:
        if rsrc_loader is None:
            raise APFSRefusal("malformed", "missing resource fork for zlib decmpfs")
        rsrc = rsrc_loader(MAX_RSRC_FORK_BYTES)
        if len(rsrc) > MAX_RSRC_FORK_BYTES:
            raise APFSRefusal("too_large", "zlib resource fork exceeds limit")
        if len(rsrc) < 260:
            raise APFSRefusal("malformed", "truncated zlib resource fork header")
        data_off, _map_off, data_len, _map_len = struct.unpack_from(">IIII", rsrc, 0)
        if data_off < 16 or data_len < 8 or data_off + data_len > len(rsrc):
            raise APFSRefusal("malformed", "zlib resource fork data section out of bounds")
        table_base = data_off + 4  # Skip 4-byte BE resource record length.
        if table_base + 4 > data_off + data_len:
            raise APFSRefusal("malformed", "truncated zlib chunk table")
        n_chunks = struct.unpack_from("<I", rsrc, table_base)[0]
        if n_chunks <= 0 or n_chunks > MAX_CHUNKS:
            raise APFSRefusal("too_large", f"zlib chunk count {n_chunks} out of range")
        entries_end = table_base + 4 + n_chunks * 8
        if entries_end > data_off + data_len:
            raise APFSRefusal("malformed", "zlib chunk table extends past data section")
        rsrc_view = memoryview(rsrc)
        prev_end = entries_end
        out = bytearray(usize)
        written = 0
        for idx in range(n_chunks):
            rel_off, csize = struct.unpack_from("<II", rsrc, table_base + 4 + idx * 8)
            start = table_base + rel_off
            end = start + csize
            if csize == 0 or start < prev_end or end > data_off + data_len:
                raise APFSRefusal("malformed", "zlib chunk bounds invalid or overlapping")
            if csize > MAX_COMPRESSED_CHUNK_BYTES:
                raise APFSRefusal("too_large", "zlib compressed chunk exceeds bound")
            prev_end = end
            rem = usize - written
            if rem <= 0:
                raise APFSRefusal("malformed", "extra zlib chunks beyond declared size")
            chunk = rsrc_view[start:end]
            chunk_cap = min(DECMPFS_CHUNK_SIZE, rem)
            if (chunk[0] & 0x0F) == 0x0F:
                dec = chunk[1:]
                if len(dec) > chunk_cap:
                    raise APFSRefusal("too_large", "raw zlib chunk exceeds chunk bound")
            else:
                dec = _zlib_decompress_bounded(chunk, chunk_cap)
            dec_len = len(dec)
            if dec_len > rem:
                raise APFSRefusal("malformed", "zlib decompressed chunk exceeds declared size")
            out[written : written + dec_len] = dec
            written += dec_len
        rsrc_view.release()
        del rsrc
        if written != usize:
            raise APFSRefusal("malformed", "zlib resource fork size mismatch")
        return out

    raise APFSRefusal("unsupported", f"unsupported decmpfs compression type {ctype}")


class Media:
    """Abstract read-only byte-addressable block media."""

    def size(self) -> int:
        raise NotImplementedError

    def read_at(self, offset: int, length: int) -> bytes:
        raise NotImplementedError

    def close(self) -> None:
        pass

    @contextlib.contextmanager
    def use_budget(self, budget: RunBudget) -> Iterator[None]:
        """Optionally bind underlying media reads/decompression to a RunBudget."""
        yield

    def __enter__(self) -> "Media":
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()


class SliceMedia(Media):
    """Read-only byte-range view over an inner Media.

    Optionally zero-pads reads past the underlying media's end ONLY up to the
    declared slice end (bounded by max_trailing_zeros), while refusing any read
    past the slice end.
    """

    def __init__(
        self,
        inner: Media,
        offset: int,
        length: int,
        *,
        allow_trailing_zeros: bool = False,
        max_trailing_zeros: int = 0,
    ) -> None:
        if offset < 0 or length <= 0:
            raise APFSRefusal("malformed", "invalid slice offset or length")
        if max_trailing_zeros < 0:
            raise APFSRefusal("malformed", "negative trailing zero bound")
        inner_size = inner.size()
        if offset >= inner_size:
            raise APFSRefusal("malformed", "slice starts past end of underlying media")
        end = offset + length
        if end > inner_size:
            if not allow_trailing_zeros or (end - inner_size) > max_trailing_zeros:
                raise APFSRefusal("malformed", "slice extends past end of underlying media")
        self._inner = inner
        self._offset = offset
        self._length = length
        self._inner_size = inner_size

    def size(self) -> int:
        return self._length

    def read_at(self, offset: int, length: int) -> bytes:
        if offset < 0 or length < 0 or offset + length > self._length:
            raise APFSRefusal("io", "read outside slice bounds")
        if length == 0:
            return b""
        abs_start = self._offset + offset
        abs_end = abs_start + length
        if abs_end <= self._inner_size:
            return self._inner.read_at(abs_start, length)
        if abs_start >= self._inner_size:
            return b"\x00" * length
        real_len = self._inner_size - abs_start
        pad_len = length - real_len
        return self._inner.read_at(abs_start, real_len) + (b"\x00" * pad_len)

    @contextlib.contextmanager
    def use_budget(self, budget: RunBudget) -> Iterator[None]:
        with self._inner.use_budget(budget):
            yield


class Decmpfs8Media(Media):
    """Random-access read-only Media over an APFS decmpfs method-8 LZVN file."""

    def __init__(
        self,
        decmpfs_xattr: bytes | bytearray,
        rsrc_media: Media,
        *,
        budget: Optional[RunBudget] = None,
        max_uncompressed_bytes: int = MAX_DECMPFS8_UNCOMPRESSED_BYTES,
        max_table_bytes: int = MAX_DECMPFS8_TABLE_BYTES,
        max_cache_bytes: Optional[int] = None,
    ) -> None:
        if len(decmpfs_xattr) < 16:
            raise APFSRefusal("malformed", "truncated com.apple.decmpfs xattr")
        if len(decmpfs_xattr) > MAX_DECMPFS_XATTR:
            raise APFSRefusal("too_large", "com.apple.decmpfs xattr exceeds limit")
        magic, ctype, usize = struct.unpack_from("<IIQ", decmpfs_xattr, 0)
        if magic != DECMPFS_MAGIC:
            raise APFSRefusal("malformed", f"bad decmpfs magic 0x{magic:08x}")
        if ctype != DECMPFS_TYPE_LZVN_RSRC:
            raise APFSRefusal("unsupported", f"expected decmpfs method 8, got {ctype}")
        if usize == 0:
            raise APFSRefusal("malformed", "empty decmpfs method-8 image")
        if usize > max_uncompressed_bytes:
            raise APFSRefusal(
                "too_large",
                f"decmpfs method-8 uncompressed size {usize} exceeds limit {max_uncompressed_bytes}",
            )

        rsrc_size = rsrc_media.size()
        if rsrc_size < 8:
            raise APFSRefusal("malformed", "truncated decmpfs method-8 resource fork")
        if rsrc_size > MAX_DECMPFS8_RSRC_BYTES:
            raise APFSRefusal("too_large", "decmpfs method-8 resource fork exceeds 32-bit offset limit")

        self.budget = budget if budget is not None else RunBudget()
        self._rsrc_media = rsrc_media
        self._usize = usize

        first_off = struct.unpack_from("<I", rsrc_media.read_at(0, 4), 0)[0]
        if first_off < 8 or (first_off & 3) != 0 or first_off > rsrc_size:
            raise APFSRefusal("malformed", "invalid decmpfs method-8 chunk table offset")
        if first_off > max_table_bytes:
            raise APFSRefusal(
                "too_large",
                f"decmpfs method-8 chunk table size {first_off} exceeds limit {max_table_bytes}",
            )

        n_chunks = (first_off // 4) - 1
        expected_chunks = (usize + DECMPFS_CHUNK_SIZE - 1) // DECMPFS_CHUNK_SIZE
        if n_chunks != expected_chunks:
            raise APFSRefusal(
                "malformed",
                f"decmpfs method-8 chunk count {n_chunks} disagrees with uncompressed size {usize}",
            )

        tail = rsrc_media.read_at(4, first_off - 4)
        offsets = (first_off,) + struct.unpack_from(f"<{n_chunks}I", tail, 0)
        for idx in range(n_chunks):
            start = offsets[idx]
            end = offsets[idx + 1]
            if start < first_off or end <= start or end > rsrc_size:
                raise APFSRefusal("malformed", "decmpfs method-8 chunk offsets non-monotonic or out of bounds")
            if end - start > MAX_COMPRESSED_CHUNK_BYTES:
                raise APFSRefusal("too_large", "decmpfs method-8 compressed chunk exceeds bound")

        self._n_chunks = n_chunks
        self._offsets = offsets
        cap = DEFAULT_MAX_BLOCK_CACHE_BYTES if max_cache_bytes is None else max(0, max_cache_bytes)
        self._cache_cap = min(cap, self.budget.max_block_cache_bytes, DEFAULT_MAX_BLOCK_CACHE_BYTES)
        self._cache: OrderedDict[int, bytes] = OrderedDict()
        self._cache_bytes = 0

    def size(self) -> int:
        return self._usize

    @contextlib.contextmanager
    def use_budget(self, budget: RunBudget) -> Iterator[None]:
        prev = self.budget
        self.budget = budget
        try:
            with self._rsrc_media.use_budget(budget):
                yield
        finally:
            self.budget = prev

    def _get_chunk(self, chunk_idx: int) -> bytes:
        cached = self._cache.get(chunk_idx)
        if cached is not None:
            self._cache.move_to_end(chunk_idx)
            return cached

        if chunk_idx < self._n_chunks - 1:
            expected_len = DECMPFS_CHUNK_SIZE
        else:
            expected_len = self._usize - chunk_idx * DECMPFS_CHUNK_SIZE
        if expected_len <= 0 or expected_len > DECMPFS_CHUNK_SIZE:
            raise APFSRefusal("malformed", "invalid decmpfs method-8 expected chunk length")

        self.budget.charge_decompressed_chunk(1)
        self.budget.charge_bytes_inflated(expected_len)

        start = self._offsets[chunk_idx]
        end = self._offsets[chunk_idx + 1]
        raw = self._rsrc_media.read_at(start, end - start)
        if not raw:
            raise APFSRefusal("malformed", "empty decmpfs method-8 compressed chunk")
        if raw[0] == 0x06:
            dec = raw[1:]
            if len(dec) > DECMPFS_CHUNK_SIZE or len(dec) > expected_len:
                raise APFSRefusal("too_large", "raw decmpfs method-8 chunk exceeds chunk bound")
            if len(dec) != expected_len:
                raise APFSRefusal("malformed", "raw decmpfs method-8 chunk size mismatch")
        else:
            dec_ba = lzvn_decode(raw, expected_len)
            if len(dec_ba) > DECMPFS_CHUNK_SIZE:
                raise APFSRefusal("too_large", "LZVN decmpfs method-8 chunk exceeds 64 KiB")
            if len(dec_ba) != expected_len:
                raise APFSRefusal("malformed", "LZVN decmpfs method-8 chunk size mismatch")
            dec = bytes(dec_ba)

        if len(dec) <= self._cache_cap:
            while self._cache and self._cache_bytes + len(dec) > self._cache_cap:
                _, evicted = self._cache.popitem(last=False)
                self._cache_bytes -= len(evicted)
            self._cache[chunk_idx] = dec
            self._cache_bytes += len(dec)
        return dec

    def read_at(self, offset: int, length: int) -> bytes:
        if offset < 0 or length < 0 or offset + length > self._usize:
            raise APFSRefusal("io", "read outside decmpfs method-8 media bounds")
        if length > MAX_READ_BYTES:
            raise APFSRefusal("too_large", f"decmpfs method-8 read length {length} exceeds bound")
        if length == 0:
            return b""
        first_chunk = offset // DECMPFS_CHUNK_SIZE
        last_chunk = (offset + length - 1) // DECMPFS_CHUNK_SIZE
        if first_chunk == last_chunk:
            chunk = self._get_chunk(first_chunk)
            rel = offset - first_chunk * DECMPFS_CHUNK_SIZE
            return chunk[rel : rel + length]
        pieces: list[bytes] = []
        pos = offset
        end = offset + length
        for cidx in range(first_chunk, last_chunk + 1):
            chunk = self._get_chunk(cidx)
            c_start = cidx * DECMPFS_CHUNK_SIZE
            lo = pos - c_start
            hi = min(len(chunk), end - c_start)
            pieces.append(chunk[lo:hi])
            pos += hi - lo
        return b"".join(pieces)


def parse_gpt_single_apfs_partition(
    media: Media,
    *,
    max_trailing_zeros: int = MAX_GPT_TRAILING_PAD_BYTES,
) -> tuple[int, int]:
    """Parse a 512-byte-sector GPT header and return the sole Apple APFS (offset, length)."""
    media_size = media.size()
    if media_size < GPT_SECTOR_SIZE * 2:
        raise APFSRefusal("malformed", "image too small for GPT header")

    hdr = media.read_at(GPT_SECTOR_SIZE, GPT_SECTOR_SIZE)
    if hdr[0:8] != GPT_HEADER_SIGNATURE:
        raise APFSRefusal("malformed", "missing GPT header signature")

    (
        _revision,
        header_size,
        header_crc32,
        reserved,
        my_lba,
        _alt_lba,
        first_usable_lba,
        last_usable_lba,
    ) = struct.unpack_from("<IIIIQQQQ", hdr, 8)
    (
        part_entry_lba,
        num_part_entries,
        part_entry_size,
        part_array_crc32,
    ) = struct.unpack_from("<QIII", hdr, 72)

    if header_size < GPT_MIN_HEADER_SIZE or header_size > GPT_SECTOR_SIZE:
        raise APFSRefusal("malformed", f"invalid GPT header size {header_size}")
    if reserved != 0 or my_lba != 1:
        raise APFSRefusal("malformed", "invalid GPT header LBA or reserved field")
    if first_usable_lba < 2 or last_usable_lba < first_usable_lba:
        raise APFSRefusal("malformed", "invalid GPT usable LBA range")

    hdr_check = bytearray(hdr[:header_size])
    hdr_check[16:20] = b"\x00\x00\x00\x00"
    if (zlib.crc32(hdr_check) & 0xFFFFFFFF) != header_crc32:
        raise APFSRefusal("malformed", "GPT header CRC32 mismatch")

    if part_entry_lba < 2:
        raise APFSRefusal("malformed", f"invalid GPT partition entry LBA {part_entry_lba}")
    if num_part_entries == 0 or num_part_entries > GPT_MAX_PART_ENTRIES:
        raise APFSRefusal("malformed", f"GPT partition entry count {num_part_entries} out of range")
    if (
        part_entry_size < 128
        or part_entry_size > 1024
        or (part_entry_size & (part_entry_size - 1)) != 0
    ):
        raise APFSRefusal("malformed", f"invalid GPT partition entry size {part_entry_size}")

    part_array_bytes = num_part_entries * part_entry_size
    if part_array_bytes > GPT_MAX_PART_ARRAY_BYTES:
        raise APFSRefusal("too_large", "GPT partition entry array exceeds bound")
    part_array_off = part_entry_lba * GPT_SECTOR_SIZE
    if part_array_off + part_array_bytes > media_size:
        raise APFSRefusal("malformed", "GPT partition entry array extends past media")

    part_array = media.read_at(part_array_off, part_array_bytes)
    if (zlib.crc32(part_array) & 0xFFFFFFFF) != part_array_crc32:
        raise APFSRefusal("malformed", "GPT partition array CRC32 mismatch")

    apfs_parts: list[tuple[int, int]] = []
    zero_guid = b"\x00" * 16
    for idx in range(num_part_entries):
        base = idx * part_entry_size
        raw_type = part_array[base : base + 16]
        if raw_type == zero_guid:
            continue
        if uuid.UUID(bytes_le=raw_type) != APPLE_APFS_GPT_UUID:
            continue
        first_lba, last_lba = struct.unpack_from("<QQ", part_array, base + 32)
        if first_lba < first_usable_lba or last_lba < first_lba or last_lba > last_usable_lba:
            raise APFSRefusal("malformed", "GPT APFS partition LBA range out of bounds")
        part_off = first_lba * GPT_SECTOR_SIZE
        part_len = (last_lba - first_lba + 1) * GPT_SECTOR_SIZE
        if part_off < part_array_off + part_array_bytes:
            raise APFSRefusal("malformed", "GPT APFS partition overlaps GPT partition array")
        if part_off >= media_size or part_len < MIN_BLOCK_SIZE:
            raise APFSRefusal("malformed", "GPT APFS partition offset or length invalid")
        if part_off + part_len > media_size + max_trailing_zeros:
            raise APFSRefusal("malformed", "GPT APFS partition extends beyond allowed trailing padding")
        apfs_parts.append((part_off, part_len))

    if not apfs_parts:
        raise APFSRefusal("absent", "GPT image contains no Apple APFS partition")
    if len(apfs_parts) > 1:
        raise APFSRefusal("ambiguous", "GPT image contains multiple Apple APFS partitions")
    return apfs_parts[0]


class _ExtentStreamMedia(Media):
    """Random-access read-only Media backed by validated APFS extents."""

    def __init__(
        self,
        container: "APFSContainer",
        extents: list[tuple[int, int, int]],
        logical_size: int,
    ) -> None:
        self._container = container
        self._extents = extents
        self._starts = [e[0] for e in extents]
        self._size = logical_size

    def size(self) -> int:
        return self._size

    @contextlib.contextmanager
    def use_budget(self, budget: RunBudget) -> Iterator[None]:
        with self._container.use_budget(budget):
            yield

    def read_at(self, offset: int, length: int) -> bytes:
        if offset < 0 or length < 0 or offset + length > self._size:
            raise APFSRefusal("io", "read outside APFS extent stream bounds")
        if length == 0:
            return b""
        out: list[bytes] = []
        pos = offset
        remaining = length
        read_chunk = 1024 * 1024
        while remaining > 0:
            idx = bisect_right(self._starts, pos) - 1
            if idx < 0:
                raise APFSRefusal("malformed", "logical offset missing from extent map")
            ext_start, ext_end, phys_start = self._extents[idx]
            if pos >= ext_end:
                raise APFSRefusal("malformed", "discontiguous extent map")
            take = min(remaining, ext_end - pos, read_chunk)
            phys_off = phys_start + (pos - ext_start)
            out.append(self._container._read_raw(phys_off, take))
            pos += take
            remaining -= take
        return b"".join(out)


class BytesMedia(Media):
    """In-memory read-only media for offline testing."""

    def __init__(self, data: bytes) -> None:
        self._data = bytes(data)

    def size(self) -> int:
        return len(self._data)

    def read_at(self, offset: int, length: int) -> bytes:
        if offset < 0 or length < 0 or offset + length > len(self._data):
            raise APFSRefusal("io", "read outside media bounds")
        return self._data[offset : offset + length]


class ReadOnlyFileMedia(Media):
    """Read-only file/block-device media opened strictly with O_RDONLY."""

    def __init__(self, path: str, require_block: bool = False) -> None:
        flags = os.O_RDONLY | getattr(os, "O_CLOEXEC", 0) | getattr(os, "O_NOFOLLOW", 0)
        try:
            fd = os.open(path, flags)
        except PermissionError as exc:
            raise APFSRefusal(
                "permission",
                f"permission denied opening source partition {path}: {exc}",
            ) from exc
        except OSError as exc:
            raise APFSRefusal("unavailable", f"cannot open {path} read-only: {exc}") from exc
        try:
            st = os.fstat(fd)
            if require_block and not stat.S_ISBLK(st.st_mode):
                raise APFSRefusal("unavailable", f"{path} is not a block device")
            if not (stat.S_ISBLK(st.st_mode) or stat.S_ISREG(st.st_mode)):
                raise APFSRefusal("unavailable", f"{path} is neither regular file nor block device")
            size = os.lseek(fd, 0, os.SEEK_END)
            if size <= 0:
                raise APFSRefusal("unavailable", f"{path} has zero size")
        except Exception:
            os.close(fd)
            raise
        self._fd: Optional[int] = fd
        self._size = size
        self.path = path

    def size(self) -> int:
        return self._size

    def read_at(self, offset: int, length: int) -> bytes:
        if self._fd is None:
            raise APFSRefusal("io", "media is closed")
        if offset < 0 or length < 0 or offset + length > self._size:
            raise APFSRefusal("io", "read outside device bounds")
        chunks: list[bytes] = []
        remaining = length
        pos = offset
        while remaining > 0:
            try:
                piece = os.pread(self._fd, remaining, pos)
            except OSError as exc:
                raise APFSRefusal("io", f"pread failed at {pos}: {exc}") from exc
            if not piece:
                raise APFSRefusal("io", f"unexpected EOF at {pos}")
            chunks.append(piece)
            pos += len(piece)
            remaining -= len(piece)
        return b"".join(chunks)

    def close(self) -> None:
        if self._fd is not None:
            try:
                os.close(self._fd)
            finally:
                self._fd = None


@dataclass(frozen=True)
class DirEntry:
    inode: int
    kind: int
    name: str


@dataclass(frozen=True)
class VolumeInfo:
    fs_index: int
    role: int
    name: str
    xid: int
    omap_paddr: int
    root_tree_oid: int
    snap_meta_tree_oid: int
    root_is_physical: bool
    hashed: bool
    case_insensitive: bool
    fext_tree_oid: int = 0


@dataclass(frozen=True)
class _BTreeNode:
    flags: int
    level: int
    nkeys: int
    toc_off: int
    toc_len: int
    key_base: int
    val_end: int
    buf: bytes

    @classmethod
    def parse(cls, buf: bytes, expect_root: bool) -> "_BTreeNode":
        if len(buf) < 56:
            raise APFSRefusal("malformed", "block too short for B-tree node")
        flags, level, nkeys, table_off, table_len = struct.unpack_from("<HHIHH", buf, 32)
        if expect_root and not (flags & BTNODE_ROOT):
            raise APFSRefusal("malformed", "expected root B-tree node")
        if level > MAX_TREE_DEPTH:
            raise APFSRefusal("malformed", f"B-tree level {level} exceeds bound")
        if bool(flags & BTNODE_LEAF) != (level == 0):
            raise APFSRefusal("malformed", "B-tree leaf flag disagrees with level")

        toc_off = 56 + table_off
        toc_end = toc_off + table_len
        val_end = len(buf) - (40 if (flags & BTNODE_ROOT) else 0)
        if toc_off > len(buf) or toc_end > val_end or val_end < toc_end:
            raise APFSRefusal("malformed", "B-tree TOC extends past node")

        entry_sz = 4 if (flags & BTNODE_FIXED_KV_SIZE) else 8
        if nkeys * entry_sz > table_len:
            raise APFSRefusal("malformed", "B-tree key count exceeds TOC")

        return cls(
            flags=flags,
            level=level,
            nkeys=nkeys,
            toc_off=toc_off,
            toc_len=table_len,
            key_base=toc_end,
            val_end=val_end,
            buf=buf,
        )

    def entry(self, idx: int, fixed_klen: int = 16, fixed_vlen: int = 16) -> tuple[bytes, bytes]:
        if idx < 0 or idx >= self.nkeys:
            raise APFSRefusal("malformed", "B-tree entry index out of bounds")
        if self.flags & BTNODE_FIXED_KV_SIZE:
            k_off, v_off = struct.unpack_from("<HH", self.buf, self.toc_off + idx * 4)
            k_len = fixed_klen
            v_len = fixed_vlen if self.level == 0 else 8
        else:
            k_off, k_len, v_off, v_len = struct.unpack_from("<HHHH", self.buf, self.toc_off + idx * 8)

        k_start = self.key_base + k_off
        k_end = k_start + k_len
        v_start = self.val_end - v_off
        v_end = v_start + v_len

        if k_start < self.key_base or k_end > self.val_end:
            raise APFSRefusal("malformed", "B-tree key outside node")
        if v_start < self.key_base or v_end > self.val_end:
            raise APFSRefusal("malformed", "B-tree value outside node")
        return self.buf[k_start:k_end], self.buf[v_start:v_end]


class APFSContainer:
    """Hardened read-only APFS container reader."""

    def __init__(self, media: Media, budget: Optional[RunBudget] = None) -> None:
        self._media = media
        self.budget = budget if budget is not None else RunBudget()
        self._media_size = media.size()
        if self._media_size < MIN_BLOCK_SIZE:
            raise APFSRefusal("not_apfs", "media smaller than one APFS block")

        block0 = self._read_raw(0, MIN_BLOCK_SIZE)
        if block0[32:36] != b"NXSB":
            raise APFSRefusal("not_apfs", "missing NXSB magic at block 0")
        bs = struct.unpack_from("<I", block0, 36)[0]
        if bs < MIN_BLOCK_SIZE or bs > MAX_BLOCK_SIZE or (bs & (bs - 1)) != 0:
            raise APFSRefusal("malformed", f"invalid APFS block size {bs}")

        if bs != MIN_BLOCK_SIZE:
            block0 = self._read_raw(0, bs)
        if not fletcher64_verify(block0):
            raise APFSRefusal("malformed", "block 0 NXSB checksum mismatch")

        self.block_size = bs
        total_blocks = struct.unpack_from("<Q", block0, 40)[0]
        max_media_blocks = self._media_size // bs
        if total_blocks == 0 or total_blocks > max_media_blocks:
            raise APFSRefusal("malformed", "NXSB block count exceeds media size")
        self.total_blocks = total_blocks

        sb = self._find_newest_superblock(block0)
        self.nx_xid = struct.unpack_from("<Q", sb, 16)[0]
        self.nx_omap_paddr = struct.unpack_from("<Q", sb, 160)[0]
        self.fs_oids: list[int] = [
            oid
            for oid in struct.unpack_from(f"<{MAX_VOLUMES}Q", sb, 184)
            if oid != 0
        ]
        self._block_cache: dict[int, bytes] = {}
        self._block_cache_bytes = 0
        self._omap_cache: dict[tuple[int, int, int], tuple[int, int]] = {}

    @contextlib.contextmanager
    def use_budget(self, budget: RunBudget) -> Iterator[None]:
        """Temporarily bind container and underlying media operations to a RunBudget."""
        prev = self.budget
        self.budget = budget
        try:
            with self._media.use_budget(budget):
                yield
        finally:
            self.budget = prev

    def _read_raw(self, offset: int, length: int) -> bytes:
        if length < 0 or length > MAX_READ_BYTES:
            raise APFSRefusal("too_large", f"raw read length {length} exceeds bound")
        self.budget.charge_bytes_read(length)
        return self._media.read_at(offset, length)

    def read_block(self, paddr: int, verify: bool = True) -> bytes:
        if paddr < 0 or paddr >= self.total_blocks:
            raise APFSRefusal("malformed", f"block address {paddr} out of bounds")
        if verify and paddr in self._block_cache:
            return self._block_cache[paddr]
        data = self._read_raw(paddr * self.block_size, self.block_size)
        if verify:
            if not fletcher64_verify(data):
                raise APFSRefusal("malformed", f"Fletcher-64 mismatch at block {paddr}")
            cap = self.budget.max_block_cache_bytes
            if len(data) <= cap:
                while self._block_cache and self._block_cache_bytes + len(data) > cap:
                    oldest_key = next(iter(self._block_cache))
                    evicted = self._block_cache.pop(oldest_key)
                    self._block_cache_bytes -= len(evicted)
                self._block_cache[paddr] = data
                self._block_cache_bytes += len(data)
        return data

    def _find_newest_superblock(self, sb0: bytes) -> bytes:
        best_sb = sb0
        best_xid = struct.unpack_from("<Q", sb0, 16)[0]
        max_media_blocks = self._media_size // self.block_size

        xp_desc_blocks = struct.unpack_from("<I", sb0, 104)[0]
        xp_desc_base = struct.unpack_from("<Q", sb0, 112)[0]
        if xp_desc_blocks & 0x80000000:
            raise APFSRefusal("malformed", "unsupported checkpoint descriptor tree flag")
        if xp_desc_blocks == 0 or xp_desc_blocks > MAX_CHECKPOINT_BLOCKS:
            raise APFSRefusal("malformed", f"invalid xp_desc_blocks {xp_desc_blocks}")
        if xp_desc_base + xp_desc_blocks > self.total_blocks:
            raise APFSRefusal("malformed", "checkpoint descriptor area extends past container")

        for i in range(xp_desc_blocks):
            paddr = xp_desc_base + i
            blk = self._read_raw(paddr * self.block_size, self.block_size)
            if blk[32:36] != b"NXSB":
                continue
            if not fletcher64_verify(blk):
                continue
            otype = struct.unpack_from("<I", blk, 24)[0] & OBJ_TYPE_MASK
            if otype != OBJ_TYPE_NX_SUPERBLOCK:
                continue
            blk_bs = struct.unpack_from("<I", blk, 36)[0]
            blk_cnt = struct.unpack_from("<Q", blk, 40)[0]
            if blk_bs != self.block_size or blk_cnt == 0 or blk_cnt > max_media_blocks:
                continue
            xid = struct.unpack_from("<Q", blk, 16)[0]
            if xid > best_xid and self._checkpoint_complete(blk, paddr, xp_desc_base, xp_desc_blocks):
                best_xid = xid
                best_sb = blk

        best_cnt = struct.unpack_from("<Q", best_sb, 40)[0]
        if best_cnt == 0 or best_cnt > max_media_blocks:
            raise APFSRefusal("malformed", "winning NXSB block count exceeds media size")
        self.total_blocks = best_cnt
        return best_sb

    def _checkpoint_complete(self, sb: bytes, sb_paddr: int, desc_base: int, desc_blocks: int) -> bool:
        """Check that the checkpoint descriptor referenced by sb is consistent."""
        sb_xid = struct.unpack_from("<Q", sb, 16)[0]
        desc_index = struct.unpack_from("<I", sb, 136)[0]
        desc_len = struct.unpack_from("<I", sb, 140)[0]
        if desc_len == 0 or desc_len > desc_blocks:
            return False
        # Verify the superblock sits at the end of its descriptor window.
        expected_sb_idx = (desc_index + desc_len - 1) % desc_blocks
        if desc_base + expected_sb_idx != sb_paddr:
            return False
        for step in range(desc_len - 1):
            idx = (desc_index + step) % desc_blocks
            blk = self._read_raw((desc_base + idx) * self.block_size, self.block_size)
            if not fletcher64_verify(blk):
                return False
            btype = struct.unpack_from("<I", blk, 24)[0] & OBJ_TYPE_MASK
            if btype != OBJ_TYPE_CHECKPOINT_MAP:
                return False
            if struct.unpack_from("<Q", blk, 16)[0] != sb_xid:
                return False
        return True

    def resolve_oid(self, omap_paddr: int, target_oid: int, max_xid: int) -> int:
        """Resolve a virtual OID via an OMAP B-tree in O(log N) steps."""
        return self.resolve_oid_ex(omap_paddr, target_oid, max_xid)[0]

    def resolve_oid_ex(self, omap_paddr: int, target_oid: int, max_xid: int) -> tuple[int, int]:
        """Resolve a virtual OID via an OMAP B-tree, returning (paddr, omap_val_flags)."""
        cache_key = (omap_paddr, target_oid, max_xid)
        if cache_key in self._omap_cache:
            return self._omap_cache[cache_key]

        omap_blk = self.read_block(omap_paddr)
        otype = struct.unpack_from("<I", omap_blk, 24)[0] & OBJ_TYPE_MASK
        if otype != OBJ_TYPE_OMAP:
            raise APFSRefusal("malformed", f"expected OMAP at block {omap_paddr}")
        tree_paddr = struct.unpack_from("<Q", omap_blk, 48)[0]

        cur_paddr = tree_paddr
        expect_root = True
        prev_level: Optional[int] = None
        seen: set[int] = set()
        visits = 0

        while True:
            visits += 1
            self.budget.charge_node_visit()
            if visits > MAX_OMAP_VISITS or visits > MAX_TREE_DEPTH + 1 or cur_paddr in seen:
                raise APFSRefusal("malformed", "OMAP lookup exceeded budget or cycled")
            seen.add(cur_paddr)

            blk = self.read_block(cur_paddr)
            btype = struct.unpack_from("<I", blk, 24)[0] & OBJ_TYPE_MASK
            bsub = struct.unpack_from("<I", blk, 28)[0]
            if btype not in (OBJ_TYPE_BTREE, OBJ_TYPE_BTREE_NODE) or bsub != OBJ_SUBTYPE_OMAP:
                raise APFSRefusal("malformed", "unexpected OMAP B-tree node type")

            node = _BTreeNode.parse(blk, expect_root=expect_root)
            expect_root = False
            if prev_level is not None and node.level + 1 != prev_level:
                raise APFSRefusal("malformed", "OMAP B-tree level discontinuity")
            prev_level = node.level

            if node.nkeys == 0:
                raise APFSRefusal("absent", f"OID {target_oid} not in OMAP")

            vlen = 16 if node.level == 0 else 8
            # Binary search for rightmost key <= (target_oid, max_xid). Returns
            # the same result as a linear walk on ordered trees; on unordered
            # trees it may find nothing or refuse, and never returns another
            # object's record.
            lo = 0
            hi = node.nkeys - 1
            best_idx = -1
            while lo <= hi:
                mid = (lo + hi) // 2
                k, _ = node.entry(mid, fixed_klen=16, fixed_vlen=vlen)
                if len(k) < 16:
                    raise APFSRefusal("malformed", "short OMAP key")
                k_oid, k_xid = struct.unpack_from("<QQ", k, 0)
                if (k_oid, k_xid) <= (target_oid, max_xid):
                    best_idx = mid
                    lo = mid + 1
                else:
                    hi = mid - 1

            if best_idx < 0:
                raise APFSRefusal("absent", f"OID {target_oid} not found in OMAP")

            k, v = node.entry(best_idx, fixed_klen=16, fixed_vlen=vlen)
            if node.level > 0:
                if len(v) < 8:
                    raise APFSRefusal("malformed", "short OMAP internal pointer")
                cur_paddr = struct.unpack_from("<Q", v, 0)[0]
                continue

            k_oid, k_xid = struct.unpack_from("<QQ", k, 0)
            if best_idx > 0:
                prev_k, _ = node.entry(best_idx - 1, fixed_klen=16, fixed_vlen=vlen)
                if len(prev_k) < 16:
                    raise APFSRefusal("malformed", "short OMAP key")
                if struct.unpack_from("<QQ", prev_k, 0) > (k_oid, k_xid):
                    raise APFSFormatError("unordered OMAP B-tree leaf node")
            if best_idx + 1 < node.nkeys:
                next_k, _ = node.entry(best_idx + 1, fixed_klen=16, fixed_vlen=vlen)
                if len(next_k) < 16:
                    raise APFSRefusal("malformed", "short OMAP key")
                if struct.unpack_from("<QQ", next_k, 0) < (k_oid, k_xid):
                    raise APFSFormatError("unordered OMAP B-tree leaf node")
            if k_oid != target_oid or k_xid > max_xid:
                raise APFSRefusal("absent", f"OID {target_oid} absent at xid <= {max_xid}")
            if len(v) < 16:
                raise APFSRefusal("malformed", "short OMAP leaf value")
            v_flags, _v_size, paddr = struct.unpack_from("<IIQ", v, 0)
            if v_flags & OMAP_VAL_DELETED:
                raise APFSRefusal("absent", f"OID {target_oid} marked deleted")
            if v_flags & OMAP_VAL_ENCRYPTED:
                raise APFSRefusal("encrypted", f"OID {target_oid} is encrypted")
            if paddr >= self.total_blocks:
                raise APFSRefusal("malformed", f"OMAP resolved block {paddr} out of bounds")
            if len(self._omap_cache) < 4096:
                self._omap_cache[cache_key] = (paddr, v_flags)
            return paddr, v_flags

    def list_volumes(self) -> list[VolumeInfo]:
        """Return metadata for all unencrypted volumes in the container."""
        volumes: list[VolumeInfo] = []
        for fs_oid in self.fs_oids:
            try:
                paddr = self.resolve_oid(self.nx_omap_paddr, fs_oid, self.nx_xid)
                blk = self.read_block(paddr)
            except APFSRefusal as exc:
                if exc.code in ("absent", "encrypted"):
                    continue
                raise
            vol = self._parse_volume_superblock(blk)
            if vol is not None:
                volumes.append(vol)
        return volumes

    def _parse_volume_superblock(self, blk: bytes, require_unencrypted: bool = True) -> Optional[VolumeInfo]:
        if len(blk) < 968 or blk[32:36] != b"APSB":
            raise APFSRefusal("malformed", "missing APSB magic in volume superblock")
        otype = struct.unpack_from("<I", blk, 24)[0] & OBJ_TYPE_MASK
        if otype != OBJ_TYPE_FS:
            raise APFSRefusal("malformed", f"unexpected volume superblock object type 0x{otype:x}")
        fs_flags = struct.unpack_from("<Q", blk, 0x108)[0]
        if require_unencrypted and not (fs_flags & APFS_FS_UNENCRYPTED):
            return None

        vol_xid = struct.unpack_from("<Q", blk, 16)[0]
        fs_index = struct.unpack_from("<I", blk, 36)[0]
        incompat = struct.unpack_from("<Q", blk, 56)[0]
        omap_paddr = struct.unpack_from("<Q", blk, 128)[0]
        root_tree_oid = struct.unpack_from("<Q", blk, 136)[0]
        snap_meta_oid = struct.unpack_from("<Q", blk, 152)[0]
        root_tree_type = struct.unpack_from("<I", blk, 0x74)[0]
        raw_name = blk[704:960].split(b"\x00", 1)[0]
        vol_name = raw_name.decode("utf-8", errors="replace")
        role = struct.unpack_from("<H", blk, 964)[0]
        fext_tree_oid = struct.unpack_from("<Q", blk, 0x408)[0] if len(blk) >= 0x414 else 0
        fext_tree_type = struct.unpack_from("<I", blk, 0x410)[0] if len(blk) >= 0x414 else 0
        if (fext_tree_type & OBJ_STORAGE_MASK) != OBJ_PHYSICAL or (fext_tree_type & OBJ_TYPE_MASK) != OBJ_TYPE_BTREE:
            fext_tree_oid = 0

        case_insensitive = bool(incompat & APFS_INCOMPAT_CASE_INSENSITIVE)
        hashed = bool(incompat & (APFS_INCOMPAT_CASE_INSENSITIVE | APFS_INCOMPAT_NORMALIZATION_INSENSITIVE))
        root_is_physical = (root_tree_type & OBJ_STORAGE_MASK) == OBJ_PHYSICAL

        return VolumeInfo(
            fs_index=fs_index,
            role=role,
            name=vol_name,
            xid=vol_xid,
            omap_paddr=omap_paddr,
            root_tree_oid=root_tree_oid,
            snap_meta_tree_oid=snap_meta_oid,
            root_is_physical=root_is_physical,
            hashed=hashed,
            case_insensitive=case_insensitive,
            fext_tree_oid=fext_tree_oid,
        )

    def find_volume_by_role(self, role: int) -> VolumeInfo:
        matches = [v for v in self.list_volumes() if v.role == role]
        if not matches:
            raise APFSRefusal("absent", f"no unencrypted volume with role 0x{role:x}")
        if len(matches) > 1:
            raise APFSRefusal("ambiguous", f"multiple unencrypted volumes with role 0x{role:x}")
        return matches[0]

    def snapshot_volumes(self, vol: VolumeInfo, max_snapshots: int = 1) -> list[VolumeInfo]:
        """Return up to max_snapshots newest snapshot superblocks (default: latest only)."""
        if vol.snap_meta_tree_oid == 0 or max_snapshots <= 0:
            return []
        snap_refs: list[tuple[int, int]] = []
        seen_nodes: set[int] = set()
        budget = [MAX_SNAP_RECORDS]

        def walk_snap(paddr: int, expect_root: bool, expected_level: Optional[int], depth: int = 0) -> None:
            if depth > MAX_TREE_DEPTH:
                raise APFSRefusal("malformed", f"snapshot metadata B-tree depth {depth} exceeds bound")
            if paddr in seen_nodes:
                raise APFSRefusal("malformed", "snapshot metadata B-tree cycle detected")
            self.budget.charge_node_visit()
            if budget[0] <= 0:
                raise APFSRefusal("budget_exceeded", "snapshot metadata B-tree exceeded visit bound")
            seen_nodes.add(paddr)
            budget[0] -= 1
            blk = self.read_block(paddr)
            btype = struct.unpack_from("<I", blk, 24)[0] & OBJ_TYPE_MASK
            bsub = struct.unpack_from("<I", blk, 28)[0]
            if btype not in (OBJ_TYPE_BTREE, OBJ_TYPE_BTREE_NODE) or bsub != OBJ_SUBTYPE_SNAP_META:
                raise APFSRefusal("malformed", "unexpected snapshot metadata B-tree node type")
            node = _BTreeNode.parse(blk, expect_root=expect_root)
            if expected_level is not None and node.level != expected_level:
                raise APFSRefusal("malformed", "snapshot metadata B-tree level mismatch")
            for i in range(node.nkeys):
                k, v = node.entry(i)
                if node.level > 0:
                    if len(v) < 8:
                        raise APFSRefusal("malformed", "short snapshot metadata internal pointer")
                    child = struct.unpack_from("<Q", v, 0)[0]
                    walk_snap(child, False, node.level - 1, depth + 1)
                    continue
                if len(k) < 8:
                    raise APFSRefusal("malformed", "short snapshot metadata key")
                hdr = struct.unpack_from("<Q", k, 0)[0]
                if (hdr >> KEY_TYPE_SHIFT) != APFS_TYPE_SNAP_METADATA:
                    continue
                if len(v) < 48:
                    raise APFSRefusal("malformed", "short snapshot metadata value")
                if len(snap_refs) >= MAX_SNAP_RECORDS:
                    raise APFSRefusal(
                        "budget_exceeded",
                        f"snapshot metadata record count exceeds limit ({MAX_SNAP_RECORDS})",
                    )
                snap_xid = hdr & OBJ_ID_MASK
                sblock_oid = struct.unpack_from("<Q", v, 8)[0]
                snap_refs.append((snap_xid, sblock_oid))

        walk_snap(vol.snap_meta_tree_oid, True, None)
        snap_refs.sort(key=lambda item: item[0], reverse=True)

        snaps: list[VolumeInfo] = []
        for snap_xid, sblock_oid in snap_refs[:max_snapshots]:
            if sblock_oid == 0:
                snaps.append(
                    VolumeInfo(
                        fs_index=vol.fs_index,
                        role=vol.role,
                        name=vol.name,
                        xid=snap_xid,
                        omap_paddr=vol.omap_paddr,
                        root_tree_oid=vol.root_tree_oid,
                        snap_meta_tree_oid=0,
                        root_is_physical=vol.root_is_physical,
                        hashed=vol.hashed,
                        case_insensitive=vol.case_insensitive,
                        fext_tree_oid=vol.fext_tree_oid,
                    )
                )
                continue
            sb_blk = self.read_block(sblock_oid)
            svol = self._parse_volume_superblock(sb_blk, require_unencrypted=True)
            if svol is not None:
                snaps.append(svol)
        return snaps

    def _fs_root_paddr(self, vol: VolumeInfo) -> tuple[int, bool]:
        if vol.root_is_physical:
            return vol.root_tree_oid, False
        paddr, flags = self.resolve_oid_ex(vol.omap_paddr, vol.root_tree_oid, vol.xid)
        return paddr, bool(flags & OMAP_VAL_NOHEADER)

    def is_volume_sealed(self, vol: VolumeInfo) -> bool:
        """Return True iff vol's FS-tree root is a sealed NOHEADER+HASHED virtual node."""
        if vol.root_is_physical:
            return False
        root_paddr, root_noheader = self._fs_root_paddr(vol)
        if not root_noheader:
            return False
        blk = self.read_block(root_paddr, verify=False)
        if blk[:32] != b"\x00" * 32:
            raise APFSRefusal("malformed", "OMAP_VAL_NOHEADER node has non-zero header bytes")
        node = _BTreeNode.parse(blk, expect_root=True)
        return bool((node.flags & BTNODE_NOHEADER) and (node.flags & BTNODE_HASHED))

    def iter_obj_records(
        self,
        vol: VolumeInfo,
        target_obj_id: int,
        target_rec_type: Optional[int] = None,
    ) -> Iterator[tuple[bytes, bytes]]:
        """Yield all FS B-tree leaf (key, val) records for target_obj_id in O(log N + K)."""
        root_paddr, root_noheader = self._fs_root_paddr(vol)
        visits = 0
        seen: set[int] = set()

        def key_tag(key_bytes: bytes) -> tuple[int, int]:
            if len(key_bytes) < 8:
                raise APFSRefusal("malformed", "short FS B-tree key")
            hdr = struct.unpack_from("<Q", key_bytes, 0)[0]
            return (hdr & OBJ_ID_MASK, hdr >> KEY_TYPE_SHIFT)

        def walk(
            paddr: int,
            expect_root: bool,
            expected_level: Optional[int],
            noheader: bool,
            expected_sha256: Optional[bytes] = None,
            depth: int = 0,
        ) -> Iterator[tuple[bytes, bytes]]:
            nonlocal visits
            visits += 1
            self.budget.charge_node_visit()
            if depth > MAX_TREE_DEPTH:
                raise APFSRefusal("malformed", f"FS B-tree depth {depth} exceeds bound")
            if visits > MAX_RANGE_VISITS or paddr in seen:
                raise APFSRefusal("malformed", "FS B-tree range scan exceeded budget or cycled")
            seen.add(paddr)

            if noheader:
                if not expect_root and expected_sha256 is None:
                    raise APFSRefusal(
                        "malformed",
                        f"non-root NOHEADER node at block {paddr} missing parent SHA-256",
                    )
                blk = self.read_block(paddr, verify=False)
                if blk[:32] != b"\x00" * 32:
                    raise APFSRefusal("malformed", "OMAP_VAL_NOHEADER node has non-zero header bytes")
            else:
                blk = self.read_block(paddr)
                btype = struct.unpack_from("<I", blk, 24)[0] & OBJ_TYPE_MASK
                bsub = struct.unpack_from("<I", blk, 28)[0]
                if btype not in (OBJ_TYPE_BTREE, OBJ_TYPE_BTREE_NODE) or bsub != OBJ_SUBTYPE_FSTREE:
                    raise APFSRefusal("malformed", "unexpected FS B-tree node type")

            if expected_sha256 is not None and hashlib.sha256(blk).digest() != expected_sha256:
                raise APFSRefusal("malformed", f"sealed B-tree node SHA-256 mismatch at block {paddr}")

            node = _BTreeNode.parse(blk, expect_root=expect_root)
            if noheader and not (node.flags & BTNODE_NOHEADER):
                raise APFSRefusal("malformed", "OMAP_VAL_NOHEADER node missing BTNODE_NOHEADER flag")
            if (node.flags & BTNODE_HASHED) and not noheader:
                raise APFSRefusal("malformed", "BTNODE_HASHED node missing OMAP_VAL_NOHEADER")
            if noheader and node.level > 0 and not (node.flags & BTNODE_HASHED):
                raise APFSRefusal("malformed", "NOHEADER internal B-tree node missing BTNODE_HASHED flag")
            if expected_level is not None and node.level != expected_level:
                raise APFSRefusal("malformed", "FS B-tree level mismatch")
            if node.nkeys == 0:
                return

            if node.level == 0:
                target_lo = (target_obj_id, 0 if target_rec_type is None else target_rec_type)
                target_hi = (target_obj_id, 15 if target_rec_type is None else target_rec_type)
                # Binary search to first entry with (obj_id, rec_type) >= target_lo.
                lo = 0
                hi = node.nkeys
                while lo < hi:
                    mid = (lo + hi) // 2
                    k, _ = node.entry(mid)
                    if key_tag(k) < target_lo:
                        lo = mid + 1
                    else:
                        hi = mid
                prev_tag: Optional[tuple[int, int]] = None
                if lo > 0:
                    prev_k, _ = node.entry(lo - 1)
                    prev_tag = key_tag(prev_k)
                for idx in range(lo, node.nkeys):
                    k, v = node.entry(idx)
                    kt = key_tag(k)
                    if prev_tag is not None and kt < prev_tag:
                        raise APFSFormatError("unordered FS B-tree leaf node")
                    prev_tag = kt
                    if kt < target_lo:
                        raise APFSFormatError("FS B-tree leaf key smaller than wanted key")
                    if kt > target_hi:
                        break
                    yield k, v
                return

            # Internal node: binary-search TOC entries in O(log N) without linearly
            # unpacking every separator key. Returns the same result as a linear
            # walk on ordered trees; on unordered trees it may find nothing or
            # refuse, and never returns another object's record.
            node_hashed = bool(node.flags & BTNODE_HASHED)
            sealed_hashed = node_hashed and noheader
            target_lo = (target_obj_id, 0 if target_rec_type is None else target_rec_type)
            target_hi = (target_obj_id, 15 if target_rec_type is None else target_rec_type)

            lo = 0
            hi = node.nkeys
            while lo < hi:
                mid = (lo + hi) // 2
                k, _ = node.entry(mid)
                if key_tag(k) < target_lo:
                    lo = mid + 1
                else:
                    hi = mid

            start_idx = max(0, lo - 1)
            for idx in range(start_idx, node.nkeys):
                k, v = node.entry(idx)
                if len(v) < 8:
                    raise APFSRefusal("malformed", "short FS internal node child pointer")
                k_obj, k_type = key_tag(k)
                if (k_obj, k_type) > target_hi:
                    break
                child_id = struct.unpack_from("<Q", v, 0)[0]
                if sealed_hashed:
                    if len(v) < 40:
                        raise APFSRefusal("malformed", "sealed hashed internal node value missing SHA-256")
                    child_hash: Optional[bytes] = v[8:40]
                else:
                    child_hash = None
                if vol.root_is_physical:
                    child_paddr, child_noheader = child_id, False
                else:
                    target_child_oid = (vol.root_tree_oid + child_id) if sealed_hashed else child_id
                    child_paddr, child_flags = self.resolve_oid_ex(vol.omap_paddr, target_child_oid, vol.xid)
                    child_noheader = bool(child_flags & OMAP_VAL_NOHEADER)
                yield from walk(child_paddr, False, node.level - 1, child_noheader, child_hash, depth + 1)

        yield from walk(root_paddr, True, None, root_noheader)

    def list_dir(self, vol: VolumeInfo, dir_ino: int, max_entries: int = MAX_DIR_ENTRIES) -> list[DirEntry]:
        hashed = vol.hashed
        entries: list[DirEntry] = []
        for k, v in self.iter_obj_records(vol, dir_ino, APFS_TYPE_DIR_REC):
            if len(entries) >= max_entries:
                raise APFSRefusal("too_large", f"directory {dir_ino} exceeds {max_entries} entries")
            if hashed:
                if len(k) < 13:
                    raise APFSRefusal("malformed", "short hashed dir_rec key")
                name_len = struct.unpack_from("<I", k, 8)[0] & 0x3FF
                name_off = 12
            else:
                if len(k) < 11:
                    raise APFSRefusal("malformed", "short unhashed dir_rec key")
                name_len = struct.unpack_from("<H", k, 8)[0]
                name_off = 10
            if name_len < 2 or name_off + name_len != len(k):
                raise APFSRefusal("malformed", "bad dir_rec name length")
            raw_name = k[name_off : name_off + name_len]
            if raw_name[-1] != 0 or b"\x00" in raw_name[:-1]:
                raise APFSRefusal("malformed", "malformed NUL in dir_rec name")
            if len(v) < 18:
                raise APFSRefusal("malformed", "short dir_rec value")
            file_id = struct.unpack_from("<Q", v, 0)[0]
            kind = struct.unpack_from("<H", v, 16)[0] & 0x0F
            name = raw_name[:-1].decode("utf-8", errors="surrogateescape")
            entries.append(DirEntry(inode=file_id, kind=kind, name=name))
        return entries

    def lookup_child(self, vol: VolumeInfo, dir_ino: int, name: str, case_insensitive: Optional[bool] = None) -> DirEntry:
        ci = vol.case_insensitive if case_insensitive is None else case_insensitive
        target = _case_fold_ascii(name) if ci else name
        found: Optional[DirEntry] = None
        for entry in self.list_dir(vol, dir_ino):
            candidate = _case_fold_ascii(entry.name) if ci else entry.name
            if candidate == target:
                if found is not None:
                    raise APFSRefusal("ambiguous", f"duplicate directory entry {name!r}")
                found = entry
        if found is None:
            raise APFSRefusal("absent", f"entry {name!r} not found in directory {dir_ino}")
        return found

    def lookup_path(self, vol: VolumeInfo, parts: list[str], case_insensitive: Optional[bool] = None) -> DirEntry:
        cur = DirEntry(inode=ROOT_DIR_INO, kind=DT_DIR, name="/")
        for idx, part in enumerate(parts):
            if cur.kind != DT_DIR:
                raise APFSRefusal("malformed", f"non-directory component before {part!r}")
            cur = self.lookup_child(vol, cur.inode, part, case_insensitive=case_insensitive)
            if idx + 1 < len(parts) and cur.kind != DT_DIR:
                raise APFSRefusal("malformed", f"expected directory at {part!r}")
        return cur

    def _read_inode(self, vol: VolumeInfo, ino: int) -> tuple[int, int, int, int, int]:
        """Return (private_id, mode, bsd_flags, internal_flags, dstream_size)."""
        records = list(self.iter_obj_records(vol, ino, APFS_TYPE_INODE))
        if not records:
            raise APFSRefusal("absent", f"inode {ino} absent")
        if len(records) > 1:
            raise APFSRefusal("malformed", f"duplicate inode {ino}")
        k, val = records[0]
        if len(k) != 8 or len(val) < INODE_XFIELDS_OFFSET:
            raise APFSRefusal("malformed", f"short inode record {ino}")
        private_id = struct.unpack_from("<Q", val, 8)[0]
        internal_flags = struct.unpack_from("<Q", val, 48)[0]
        bsd_flags = struct.unpack_from("<I", val, 68)[0]
        mode = struct.unpack_from("<H", val, 80)[0]

        dstream_size = 0
        xf = val[INODE_XFIELDS_OFFSET:]
        if len(xf) >= 4:
            xf_count, xf_used = struct.unpack_from("<HH", xf, 0)
            data_pos = 4 + xf_count * 4
            if data_pos > len(xf) or data_pos + xf_used > len(xf):
                raise APFSRefusal("malformed", f"invalid xfields on inode {ino}")
            off = data_pos
            for i in range(xf_count):
                xtype, _xflags, xsize = struct.unpack_from("<BBH", xf, 4 + i * 4)
                if off + xsize > len(xf):
                    raise APFSRefusal("malformed", f"xfield extends past inode {ino}")
                if xtype == XFIELD_DSTREAM:
                    if xsize < 8:
                        raise APFSRefusal("malformed", "short dstream xfield")
                    dstream_size = struct.unpack_from("<Q", xf, off)[0]
                off += (xsize + 7) & ~7
        return private_id, mode, bsd_flags, internal_flags, dstream_size

    def read_inode_mod_time(self, vol: VolumeInfo, ino: int) -> int:
        """Return the APFS inode modification timestamp (nanoseconds since epoch)."""
        records = list(self.iter_obj_records(vol, ino, APFS_TYPE_INODE))
        if not records:
            raise APFSRefusal("absent", f"inode {ino} absent")
        if len(records) > 1:
            raise APFSRefusal("malformed", f"duplicate inode {ino}")
        k, val = records[0]
        if len(k) != 8 or len(val) < INODE_XFIELDS_OFFSET:
            raise APFSRefusal("malformed", f"short inode record {ino}")
        return struct.unpack_from("<Q", val, 24)[0]

    def _iter_fext_extents(self, vol: VolumeInfo, stream_id: int) -> Iterator[tuple[int, int, int]]:
        """Yield (logical_addr, len_and_flags, phys_block) from a sealed volume's fext_tree."""
        if vol.fext_tree_oid == 0:
            return
        visits = 0
        seen: set[int] = set()

        def walk(
            paddr: int,
            expect_root: bool,
            expected_level: Optional[int],
            depth: int = 0,
        ) -> Iterator[tuple[int, int, int]]:
            nonlocal visits
            visits += 1
            self.budget.charge_node_visit()
            if depth > MAX_TREE_DEPTH:
                raise APFSRefusal("malformed", f"fext_tree depth {depth} exceeds bound")
            if visits > MAX_RANGE_VISITS or paddr in seen:
                raise APFSRefusal("malformed", "fext_tree scan exceeded budget or cycled")
            seen.add(paddr)

            blk = self.read_block(paddr)
            btype = struct.unpack_from("<I", blk, 24)[0] & OBJ_TYPE_MASK
            bsub = struct.unpack_from("<I", blk, 28)[0]
            if btype not in (OBJ_TYPE_BTREE, OBJ_TYPE_BTREE_NODE) or bsub != OBJ_SUBTYPE_FEXT_TREE:
                raise APFSRefusal("malformed", "unexpected fext_tree B-tree node type")

            node = _BTreeNode.parse(blk, expect_root=expect_root)
            if expected_level is not None and node.level != expected_level:
                raise APFSRefusal("malformed", "fext_tree level mismatch")
            if node.nkeys == 0:
                return

            if node.level == 0:
                lo, hi = 0, node.nkeys
                while lo < hi:
                    mid = (lo + hi) // 2
                    k, _ = node.entry(mid, fixed_klen=16, fixed_vlen=16)
                    if len(k) < 16:
                        raise APFSRefusal("malformed", "short fext_tree leaf key")
                    pid = struct.unpack_from("<Q", k, 0)[0]
                    if pid < stream_id:
                        lo = mid + 1
                    else:
                        hi = mid
                prev_key: Optional[tuple[int, int]] = None
                if lo > 0:
                    prev_k, _ = node.entry(lo - 1, fixed_klen=16, fixed_vlen=16)
                    if len(prev_k) < 16:
                        raise APFSRefusal("malformed", "short fext_tree leaf key")
                    prev_key = struct.unpack_from("<QQ", prev_k, 0)
                for idx in range(lo, node.nkeys):
                    k, v = node.entry(idx, fixed_klen=16, fixed_vlen=16)
                    if len(k) < 16 or len(v) < 16:
                        raise APFSRefusal("malformed", "short fext_tree leaf entry")
                    pid, logical = struct.unpack_from("<QQ", k, 0)
                    cur_key = (pid, logical)
                    if prev_key is not None and cur_key < prev_key:
                        raise APFSFormatError("unordered fext_tree leaf node")
                    prev_key = cur_key
                    if pid < stream_id:
                        raise APFSFormatError("fext_tree leaf key smaller than wanted stream")
                    if pid > stream_id:
                        break
                    len_and_flags, phys_block = struct.unpack_from("<QQ", v, 0)
                    yield logical, len_and_flags, phys_block
                return

            # Internal node: binary-search fext_tree TOC entries in O(log N).
            # Returns the same result as a linear walk on ordered trees; on
            # unordered trees it may find nothing or refuse, and never returns
            # another stream's extents.
            lo, hi = 0, node.nkeys
            while lo < hi:
                mid = (lo + hi) // 2
                k, _ = node.entry(mid, fixed_klen=16, fixed_vlen=8)
                if len(k) < 16:
                    raise APFSRefusal("malformed", "short fext_tree internal entry")
                pid = struct.unpack_from("<Q", k, 0)[0]
                if pid < stream_id:
                    lo = mid + 1
                else:
                    hi = mid

            start_idx = max(0, lo - 1)
            for idx in range(start_idx, node.nkeys):
                k, v = node.entry(idx, fixed_klen=16, fixed_vlen=8)
                if len(k) < 16 or len(v) < 8:
                    raise APFSRefusal("malformed", "short fext_tree internal entry")
                pid = struct.unpack_from("<Q", k, 0)[0]
                if pid > stream_id:
                    break
                child_paddr = struct.unpack_from("<Q", v, 0)[0]
                yield from walk(child_paddr, False, node.level - 1, depth + 1)

        yield from walk(vol.fext_tree_oid, True, None)

    def _read_extents(self, vol: VolumeInfo, stream_id: int, size: int, max_bytes: int) -> bytearray:
        if size < 0 or size > max_bytes:
            raise APFSRefusal("too_large", f"stream size {size} exceeds limit {max_bytes}")
        if size == 0:
            return bytearray()
        out = bytearray(size)
        covered = 0
        count = 0
        read_chunk = 1024 * 1024

        def consume(logical: int, len_and_flags: int, phys_block: int, crypto_id: int) -> None:
            nonlocal covered, count
            count += 1
            if count > MAX_EXTENTS:
                raise APFSRefusal("too_large", "file exceeds maximum extent count")
            ext_len = len_and_flags & ((1 << 56) - 1)
            ext_flags = len_and_flags >> 56
            if crypto_id != 0:
                raise APFSRefusal("encrypted", "encrypted file extent")
            if ext_flags != 0 or phys_block == 0:
                raise APFSRefusal("unsupported", "unsupported sparse or flagged extent")
            if logical != covered or ext_len == 0 or (ext_len % self.block_size) != 0:
                raise APFSRefusal("malformed", "discontiguous or unaligned extent")
            ext_blocks = ext_len // self.block_size
            if phys_block + ext_blocks > self.total_blocks:
                raise APFSRefusal("malformed", "extent points outside APFS container")
            if covered < size:
                take = min(ext_len, size - covered)
                src_off = phys_block * self.block_size
                dst_off = covered
                rem = take
                while rem > 0:
                    step = min(rem, read_chunk)
                    out[dst_off : dst_off + step] = self._read_raw(src_off, step)
                    src_off += step
                    dst_off += step
                    rem -= step
            covered += ext_len

        for k, v in self.iter_obj_records(vol, stream_id, APFS_TYPE_FILE_EXTENT):
            if len(k) != 16 or len(v) < 24:
                raise APFSRefusal("malformed", "short file extent record")
            logical = struct.unpack_from("<Q", k, 8)[0]
            len_and_flags, phys_block, crypto_id = struct.unpack_from("<QQQ", v, 0)
            consume(logical, len_and_flags, phys_block, crypto_id)

        if covered == 0 and vol.fext_tree_oid != 0:
            for logical, len_and_flags, phys_block in self._iter_fext_extents(vol, stream_id):
                consume(logical, len_and_flags, phys_block, 0)

        if covered < size:
            raise APFSRefusal("malformed", "file extents shorter than declared size")
        return out

    def _collect_extent_map(
        self,
        vol: VolumeInfo,
        stream_id: int,
        size: int,
        max_bytes: int,
    ) -> list[tuple[int, int, int]]:
        """Validate and return (logical_start, logical_end, phys_byte_start) extents."""
        if size < 0 or size > max_bytes:
            raise APFSRefusal("too_large", f"stream size {size} exceeds limit {max_bytes}")
        if size == 0:
            return []
        extents: list[tuple[int, int, int]] = []
        covered = 0
        count = 0

        def consume(logical: int, len_and_flags: int, phys_block: int, crypto_id: int) -> None:
            nonlocal covered, count
            count += 1
            if count > MAX_EXTENTS:
                raise APFSRefusal("too_large", "file exceeds maximum extent count")
            ext_len = len_and_flags & ((1 << 56) - 1)
            ext_flags = len_and_flags >> 56
            if crypto_id != 0:
                raise APFSRefusal("encrypted", "encrypted file extent")
            if ext_flags != 0 or phys_block == 0:
                raise APFSRefusal("unsupported", "unsupported sparse or flagged extent")
            if logical != covered or ext_len == 0 or (ext_len % self.block_size) != 0:
                raise APFSRefusal("malformed", "discontiguous or unaligned extent")
            ext_blocks = ext_len // self.block_size
            if phys_block + ext_blocks > self.total_blocks:
                raise APFSRefusal("malformed", "extent points outside APFS container")
            extents.append((logical, logical + ext_len, phys_block * self.block_size))
            covered += ext_len

        for k, v in self.iter_obj_records(vol, stream_id, APFS_TYPE_FILE_EXTENT):
            if len(k) != 16 or len(v) < 24:
                raise APFSRefusal("malformed", "short file extent record")
            logical = struct.unpack_from("<Q", k, 8)[0]
            len_and_flags, phys_block, crypto_id = struct.unpack_from("<QQQ", v, 0)
            consume(logical, len_and_flags, phys_block, crypto_id)

        if covered == 0 and vol.fext_tree_oid != 0:
            for logical, len_and_flags, phys_block in self._iter_fext_extents(vol, stream_id):
                consume(logical, len_and_flags, phys_block, 0)

        if covered < size:
            raise APFSRefusal("malformed", "file extents shorter than declared size")
        return extents

    def open_xattr_stream(
        self,
        vol: VolumeInfo,
        ino: int,
        name: str,
        max_bytes: int,
    ) -> Optional[Media]:
        """Open a random-access read-only Media for an extended attribute."""
        target_bytes = name.encode("utf-8")
        for k, v in self.iter_obj_records(vol, ino, APFS_TYPE_XATTR):
            if len(k) < 11:
                raise APFSRefusal("malformed", "short xattr key")
            name_len = struct.unpack_from("<H", k, 8)[0]
            if name_len < 1 or 10 + name_len != len(k):
                raise APFSRefusal("malformed", "bad xattr key name length")
            raw_name = k[10 : 10 + name_len]
            if raw_name.endswith(b"\x00"):
                raw_name = raw_name[:-1]
            if raw_name != target_bytes:
                continue
            if len(v) < 4:
                raise APFSRefusal("malformed", "short xattr value")
            flags, xdata_len = struct.unpack_from("<HH", v, 0)
            if 4 + xdata_len > len(v):
                raise APFSRefusal("malformed", "xattr data extends past record")
            if flags & XATTR_DATA_EMBEDDED:
                if xdata_len > max_bytes:
                    raise APFSRefusal("too_large", f"embedded xattr {name!r} exceeds limit")
                return BytesMedia(v[4 : 4 + xdata_len])
            if flags & XATTR_DATA_STREAM:
                if xdata_len < 48:
                    raise APFSRefusal("malformed", "short xattr dstream descriptor")
                xattr_oid = struct.unpack_from("<Q", v, 4)[0]
                dstream_size = struct.unpack_from("<Q", v, 12)[0]
                default_crypto = struct.unpack_from("<Q", v, 28)[0]
                if default_crypto != 0:
                    raise APFSRefusal("encrypted", f"encrypted xattr {name!r}")
                extents = self._collect_extent_map(vol, xattr_oid, dstream_size, max_bytes)
                return _ExtentStreamMedia(self, extents, dstream_size)
            raise APFSRefusal("unsupported", f"unsupported xattr flags 0x{flags:x}")
        return None

    def open_decmpfs8_media(
        self,
        vol: VolumeInfo,
        ino: int,
        *,
        max_uncompressed_bytes: int = MAX_DECMPFS8_UNCOMPRESSED_BYTES,
        max_table_bytes: int = MAX_DECMPFS8_TABLE_BYTES,
        max_cache_bytes: Optional[int] = None,
    ) -> Decmpfs8Media:
        """Open a decmpfs method-8 compressed regular file as a random-access Media."""
        _private_id, mode, bsd_flags, internal_flags, _dstream_size = self._read_inode(vol, ino)
        if (mode & S_IFMT) != S_IFREG:
            raise APFSRefusal("malformed", f"inode {ino} is not a regular file")
        if internal_flags & INODE_IS_SPARSE:
            raise APFSRefusal("unsupported", f"sparse file inode {ino} not supported")
        if not (bsd_flags & UF_COMPRESSED):
            raise APFSRefusal("unsupported", f"inode {ino} is not decmpfs-compressed")
        decmpfs = self.read_xattr(vol, ino, "com.apple.decmpfs", MAX_DECMPFS_XATTR)
        if decmpfs is None:
            raise APFSRefusal("malformed", f"UF_COMPRESSED inode {ino} missing com.apple.decmpfs")
        rsrc_media = self.open_xattr_stream(
            vol, ino, "com.apple.ResourceFork", MAX_DECMPFS8_RSRC_BYTES
        )
        if rsrc_media is None:
            raise APFSRefusal("malformed", f"inode {ino} missing com.apple.ResourceFork")
        return Decmpfs8Media(
            decmpfs,
            rsrc_media,
            budget=self.budget,
            max_uncompressed_bytes=max_uncompressed_bytes,
            max_table_bytes=max_table_bytes,
            max_cache_bytes=max_cache_bytes,
        )

    def read_xattr(self, vol: VolumeInfo, ino: int, name: str, max_bytes: int) -> Optional[bytes | bytearray]:
        target_bytes = name.encode("utf-8")
        for k, v in self.iter_obj_records(vol, ino, APFS_TYPE_XATTR):
            if len(k) < 11:
                raise APFSRefusal("malformed", "short xattr key")
            name_len = struct.unpack_from("<H", k, 8)[0]
            if name_len < 1 or 10 + name_len != len(k):
                raise APFSRefusal("malformed", "bad xattr key name length")
            raw_name = k[10 : 10 + name_len]
            if raw_name.endswith(b"\x00"):
                raw_name = raw_name[:-1]
            if raw_name != target_bytes:
                continue
            if len(v) < 4:
                raise APFSRefusal("malformed", "short xattr value")
            flags, xdata_len = struct.unpack_from("<HH", v, 0)
            if 4 + xdata_len > len(v):
                raise APFSRefusal("malformed", "xattr data extends past record")
            if flags & XATTR_DATA_EMBEDDED:
                if xdata_len > max_bytes:
                    raise APFSRefusal("too_large", f"embedded xattr {name!r} exceeds limit")
                return v[4 : 4 + xdata_len]
            if flags & XATTR_DATA_STREAM:
                if xdata_len < 48:
                    raise APFSRefusal("malformed", "short xattr dstream descriptor")
                xattr_oid = struct.unpack_from("<Q", v, 4)[0]
                dstream_size = struct.unpack_from("<Q", v, 12)[0]
                default_crypto = struct.unpack_from("<Q", v, 28)[0]
                if default_crypto != 0:
                    raise APFSRefusal("encrypted", f"encrypted xattr {name!r}")
                return self._read_extents(vol, xattr_oid, dstream_size, max_bytes)
            raise APFSRefusal("unsupported", f"unsupported xattr flags 0x{flags:x}")
        return None

    def read_symlink_target(self, vol: VolumeInfo, ino: int) -> str:
        raw = self.read_xattr(vol, ino, "com.apple.fs.symlink", 1024)
        if raw is None:
            raise APFSRefusal("malformed", f"symlink inode {ino} lacks com.apple.fs.symlink")
        raw = raw.split(b"\x00", 1)[0]
        if not raw:
            raise APFSRefusal("malformed", "empty symlink target")
        try:
            return raw.decode("utf-8", errors="strict")
        except UnicodeDecodeError as exc:
            raise APFSRefusal("malformed", "non-UTF-8 symlink target") from exc

    def read_file(
        self,
        vol: VolumeInfo,
        ino: int,
        max_bytes: int,
        allow_compressed: bool = True,
    ) -> bytes | bytearray:
        private_id, mode, bsd_flags, internal_flags, dstream_size = self._read_inode(vol, ino)
        if (mode & S_IFMT) != S_IFREG:
            raise APFSRefusal("malformed", f"inode {ino} is not a regular file")
        if internal_flags & INODE_IS_SPARSE:
            raise APFSRefusal("unsupported", f"sparse file inode {ino} not supported")

        if bsd_flags & UF_COMPRESSED:
            if not allow_compressed:
                raise APFSRefusal("compressed", f"compressed file inode {ino} refused")
            decmpfs = self.read_xattr(vol, ino, "com.apple.decmpfs", MAX_DECMPFS_XATTR)
            if decmpfs is None:
                raise APFSRefusal("malformed", f"UF_COMPRESSED inode {ino} missing com.apple.decmpfs")

            def load_rsrc(limit: int) -> bytes | bytearray:
                rf = self.read_xattr(vol, ino, "com.apple.ResourceFork", limit)
                if rf is None:
                    raise APFSRefusal("malformed", f"inode {ino} missing com.apple.ResourceFork")
                return rf

            return decompress_decmpfs(decmpfs, load_rsrc, max_bytes, budget=self.budget)

        if dstream_size < 0 or dstream_size > max_bytes:
            raise APFSRefusal("too_large", f"stream size {dstream_size} exceeds limit {max_bytes}")
        self.budget.charge_bytes_inflated(dstream_size)
        return self._read_extents(vol, private_id, dstream_size, max_bytes)

    def _index_dir_entries(
        self,
        vol: VolumeInfo,
        entries: Sequence[DirEntry] | dict[str, DirEntry],
    ) -> dict[str, DirEntry]:
        entry_list = list(entries.values()) if isinstance(entries, dict) else list(entries)
        exact_seen: set[str] = set()
        lookup: dict[str, DirEntry] = {}
        for item in entry_list:
            if item.name in exact_seen:
                raise APFSRefusal("malformed", f"duplicate directory entry {item.name!r}")
            exact_seen.add(item.name)
            key = _case_fold_ascii(item.name) if vol.case_insensitive else item.name
            if key in lookup:
                raise APFSRefusal("malformed", f"ambiguous case-folded directory entry {item.name!r}")
            lookup[key] = item
        return lookup

    def resolve_dir_entry(
        self,
        vol: VolumeInfo,
        entries: Sequence[DirEntry] | dict[str, DirEntry],
        entry: DirEntry,
        max_depth: int = MAX_SYMLINK_DEPTH,
    ) -> DirEntry:
        """Resolve a regular file or same-directory relative symlink chain to a DT_REG DirEntry."""
        if max_depth < 0:
            raise APFSRefusal("malformed", "negative symlink depth bound")
        lookup = self._index_dir_entries(vol, entries)

        cur = entry
        visited_inodes: set[int] = set()
        visited_keys: set[str] = set()
        hops = 0
        while True:
            if cur.kind == DT_REG:
                return cur
            if cur.kind != DT_LNK:
                raise APFSRefusal("malformed", f"unsupported entry kind {cur.kind} for {cur.name!r}")
            cur_key = _case_fold_ascii(cur.name) if vol.case_insensitive else cur.name
            if cur.inode in visited_inodes or cur_key in visited_keys:
                raise APFSRefusal("malformed", f"symlink loop starting at {entry.name!r}")
            visited_inodes.add(cur.inode)
            visited_keys.add(cur_key)

            if hops >= max_depth:
                raise APFSRefusal(
                    "malformed",
                    f"symlink depth exceeded ({max_depth}) starting at {entry.name!r}",
                )

            target = self.read_symlink_target(vol, cur.inode)
            if "/" in target or "\\" in target or target in ("", ".", ".."):
                raise APFSRefusal("unsupported", f"symlink {cur.name!r} escapes directory")
            target_key = _case_fold_ascii(target) if vol.case_insensitive else target
            nxt = lookup.get(target_key)
            if nxt is None:
                raise APFSRefusal("absent", f"dangling symlink {cur.name!r} -> {target!r}")
            cur = nxt
            hops += 1

    def read_dir_entry_file(
        self,
        vol: VolumeInfo,
        dir_entries: Sequence[DirEntry] | dict[str, DirEntry],
        entry: DirEntry,
        max_bytes: int,
        allow_compressed: bool = True,
    ) -> bytes | bytearray:
        """Read a regular file or same-directory relative symlink safely."""
        target = self.resolve_dir_entry(vol, dir_entries, entry)
        return self.read_file(vol, target.inode, max_bytes, allow_compressed=allow_compressed)
